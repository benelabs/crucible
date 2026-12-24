//! Background worker modules for the Crucible backend.
//!
//! This module groups all async worker implementations including retry logic,
//! job processing, and other background task utilities.

pub mod cache_warm;
pub mod dlq;
pub mod error;
pub mod executor;
pub mod health;
pub mod ingestion;
pub mod job_history;
pub mod jobs;
pub mod priority;
pub mod progress;
pub mod retry;
pub mod scheduler;
pub mod webhook;

pub use cache_warm::CacheWarmWorker;
pub use dlq::{DeadLetterJob, DeadLetterQueue};
pub use executor::TaskExecutor;
pub use health::WorkerHealthMonitor;
pub use progress::JobProgressTracker;
pub use scheduler::{JobContext, JobDefinition, JobHandler, Scheduler, SchedulerHandle};
pub use webhook::WebhookDispatcherWorker;

use futures_util::FutureExt;
use std::panic::AssertUnwindSafe;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::watch;
use tokio::task::JoinHandle;
use tracing::{error, info, warn};

/// Graceful shutdown coordinator for background workers.
#[derive(Clone)]
pub struct ShutdownCoordinator {
    shutdown_tx: Arc<watch::Sender<bool>>,
    active_tasks: Arc<tokio::sync::Mutex<Vec<tokio::task::JoinHandle<()>>>>,
}

impl Default for ShutdownCoordinator {
    fn default() -> Self {
        Self::new()
    }
}

impl ShutdownCoordinator {
    pub fn new() -> Self {
        let (tx, _) = watch::channel(false);
        Self {
            shutdown_tx: Arc::new(tx),
            active_tasks: Arc::new(tokio::sync::Mutex::new(Vec::new())),
        }
    }

    /// Returns a receiver to monitor shutdown signal.
    pub fn subscribe(&self) -> watch::Receiver<bool> {
        self.shutdown_tx.subscribe()
    }

    /// Returns true if graceful shutdown has already been initiated.
    pub fn is_shutting_down(&self) -> bool {
        *self.shutdown_tx.borrow()
    }

    /// Broadcasts shutdown signal to all background workers without waiting.
    pub fn signal_shutdown(&self) {
        let _ = self.shutdown_tx.send(true);
    }

    /// Register a handle of a running background task.
    pub async fn register(&self, handle: tokio::task::JoinHandle<()>) {
        self.active_tasks.lock().await.push(handle);
    }

    /// Triggers shutdown and waits for registered tasks to complete within the grace period.
    pub async fn shutdown_with_grace(&self, grace_period: Duration) {
        info!("Graceful shutdown initiated. Signaling workers...");
        let _ = self.shutdown_tx.send(true);

        let mut tasks = self.active_tasks.lock().await;
        let mut tasks = tasks.drain(..).collect::<Vec<_>>();

        info!(
            "Waiting for active jobs to complete (grace period: {:?})...",
            grace_period
        );
        match tokio::time::timeout(
            grace_period,
            futures_util::future::join_all(tasks.iter_mut()),
        )
        .await
        {
            Ok(results) => {
                log_task_results(results);
                info!("All registered tasks completed.");
            }
            Err(_) => {
                warn!("Grace period exceeded. Aborting remaining background tasks.");
                for task in &tasks {
                    task.abort();
                }
                log_task_results(futures_util::future::join_all(tasks.iter_mut()).await);
            }
        }
    }
}

fn log_task_results(results: Vec<Result<(), tokio::task::JoinError>>) {
    for result in results {
        if let Err(error) = result {
            if error.is_panic() {
                error!(error = %error, "Background task panicked");
            } else if !error.is_cancelled() {
                error!(error = %error, "Background task failed to join");
            }
        }
    }
}

/// Run a background task repeatedly, restarting completed or failed runs with capped backoff.
pub fn spawn_supervised<F, Fut, E>(
    task_name: &'static str,
    mut shutdown: watch::Receiver<bool>,
    mut task_factory: F,
) -> JoinHandle<()>
where
    F: FnMut() -> Fut + Send + 'static,
    Fut: std::future::Future<Output = Result<(), E>> + Send + 'static,
    E: std::fmt::Display + Send + 'static,
{
    tokio::spawn(async move {
        let mut backoff = Duration::from_secs(1);
        loop {
            if *shutdown.borrow() {
                return;
            }

            let result = tokio::select! {
                biased;
                _ = shutdown.changed() => return,
                result = AssertUnwindSafe(async { task_factory().await }).catch_unwind() => result,
            };

            match result {
                Ok(Ok(())) => warn!(
                    task = task_name,
                    "Background task exited unexpectedly; restarting"
                ),
                Ok(Err(error)) => error!(
                    task = task_name,
                    error = %error,
                    "Background task failed; restarting"
                ),
                Err(_) => error!(task = task_name, "Background task panicked; restarting"),
            }

            tokio::select! {
                biased;
                _ = shutdown.changed() => return,
                _ = tokio::time::sleep(backoff) => {}
            }
            backoff = (backoff * 2).min(Duration::from_secs(30));
        }
    })
}

/// Helper function to wait for standard termination signals (SIGINT / SIGTERM).
#[cfg(unix)]
pub async fn wait_for_signals() -> std::io::Result<()> {
    use tokio::signal::unix::{signal, SignalKind};
    let mut sigint = signal(SignalKind::interrupt())?;
    let mut sigterm = signal(SignalKind::terminate())?;

    tokio::select! {
        _ = sigint.recv() => {
            info!("Received SIGINT signal");
        }
        _ = sigterm.recv() => {
            info!("Received SIGTERM signal");
        }
    }
    Ok(())
}

/// Helper function to wait for Ctrl+C on non-Unix platforms.
#[cfg(not(unix))]
pub async fn wait_for_signals() -> std::io::Result<()> {
    tokio::signal::ctrl_c().await?;
    info!("Received Ctrl+C signal");
    Ok(())
}

#[cfg(test)]
mod shutdown_tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};
    use tokio::time::sleep;

    #[tokio::test]
    async fn test_shutdown_coordinator_waits_for_completion() {
        let coordinator = ShutdownCoordinator::new();
        let job_completed = Arc::new(AtomicBool::new(false));
        let job_completed_clone = job_completed.clone();
        let rx = coordinator.subscribe();

        let handle = tokio::spawn(async move {
            loop {
                if *rx.borrow() {
                    sleep(Duration::from_millis(50)).await;
                    job_completed_clone.store(true, Ordering::SeqCst);
                    break;
                }
                sleep(Duration::from_millis(10)).await;
            }
        });

        coordinator.register(handle).await;
        coordinator
            .shutdown_with_grace(Duration::from_millis(200))
            .await;

        assert!(job_completed.load(Ordering::SeqCst));
    }
}
