// Match the backend library's documented lint baseline.
#![allow(
    clippy::type_complexity,
    clippy::too_many_arguments,
    clippy::should_implement_trait
)]

use std::net::SocketAddr;
use std::panic::AssertUnwindSafe;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::{
    convert::Infallible,
    future::Future,
    io,
    net::SocketAddr,
    pin::Pin,
    sync::Arc,
    task::{Context, Poll},
    time::Duration,
};

use anyhow::Context;
use apalis::prelude::*;
use apalis_redis::RedisStorage;
use futures_util::FutureExt;
use axum::{
    body::Body,
    middleware,
    routing::{get, post},
    Router,
};
use backend::api::handlers::dashboard::get_dashboard;
use backend::api::handlers::ws::ws_dashboard_handler;
use utoipa::OpenApi;

use backend::{
    api::handlers::{
        auth::{jwt::JwtKeyManager, revocation::TokenBlocklistService, AuthState},
        dashboard, profiling,
    },
    app_state::{build_application_states, SharedServices},
    config::{reload::ConfigManager, AppConfig, Environment},
    jobs::{monitor_transaction, TransactionMonitorJob},
    router::build_router,
    services::audit,
    services::{
        contract_benchmark::ContractBenchmarkService,
        error_recovery::ErrorManager,
        log_aggregator::LogAggregator,
        log_alerts::AlertManager,
        sandbox::{ContractSandboxService, SandboxBudget, SandboxLimits},
        sys_metrics::MetricsExporter,
        tracing::{TracingConfig, TracingService},
    },
};
use hyper::{body::Incoming, service::service_fn, Request};
use hyper_util::{
    rt::{TokioExecutor, TokioIo, TokioTimer},
    server::conn::auto,
};
use redis::aio::ConnectionManager;
use redis::Client as RedisClient;
use tokio::{signal, sync::oneshot};
use sqlx::PgPool;
use tokio::{
    io::{AsyncRead, AsyncWrite, ReadBuf},
    net::{TcpListener, TcpStream},
    signal,
    sync::{watch, OwnedSemaphorePermit, Semaphore},
    task::JoinSet,
};
use tokio_util::sync::CancellationToken;
use tower::ServiceExt;

use tracing::info_span;

/// OpenAPI document served at `/swagger-ui`.
#[derive(OpenApi)]
#[openapi(
    paths(
        profiling::get_metrics,
        profiling::get_health,
        dashboard::get_dashboard_metrics,
        dashboard::get_contract_stats,
        dashboard::get_batch_contract_stats,
        audit::list_audit_reports,
        audit::get_audit_report,
    ),
    components(schemas(
        profiling::MetricsReport,
        profiling::HealthResponse,
        dashboard::DashboardMetrics,
        dashboard::ContractStats,
        dashboard::BatchContractStatsRequest,
        dashboard::BatchContractStatsResponse,
        audit::AuditEventRecord,
        audit::AuditEventRequest,
        backend::api::errors::ErrorResponse,
        SandboxLimits,
        SandboxBudget,
    )),
    tags(
        (name = "profiling", description = "Performance and health monitoring endpoints"),
        (name = "dashboard", description = "Dashboard metrics and analytics endpoints")
    )
)]
#[allow(dead_code)]
struct ApiDoc;

#[tokio::main]
async fn main() {
    if let Err(error) = run().await {
        eprintln!(
            "{}",
            serde_json::json!({
                "level": "FATAL",
                "event": "backend_startup_failed",
                "error": format!("{error:#}"),
            })
        );
        std::process::exit(1);
    }
}

async fn run() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    let env = Environment::from_env();
    let config = AppConfig::load(env)
        .with_context(|| format!("loading application configuration for {}", env.as_str()))?;

    let tracing_config = TracingConfig::new(
        "crucible-backend".to_string(),
        env!("CARGO_PKG_VERSION").to_string(),
    )
    .with_environment(env.as_str().to_string())
    .with_otlp_endpoint(config.observability.tracing_endpoint.clone().context(
        "observability.tracing_endpoint is required; set APP_OBSERVABILITY__TRACING_ENDPOINT",
    )?);

    let _tracing_guard =
        TracingService::init(tracing_config).context("initializing OpenTelemetry tracing")?;
    let _enter = info_span!("app.startup").entered();

    let db_pool = config
        .database
        .to_sqlx_pool_options()
        .connect(&config.database.url)
        .await
        .context("connecting to PostgreSQL")?;
    tracing::info!("Database connection established");

    let redis_client =
        RedisClient::open(config.redis.url.clone()).context("creating Redis client")?;

    let metrics_exporter = Arc::new(MetricsExporter::new());
    let error_manager = Arc::new(ErrorManager::new());
    let alert_manager = Arc::new(AlertManager::new());
    let (log_aggregator, log_receiver) = LogAggregator::new();
    let log_aggregator = Arc::new(log_aggregator);
    let sandbox_service = Arc::new(ContractSandboxService::new(config.sandbox));
    let contract_benchmark_service = Arc::new(ContractBenchmarkService::with_db(db_pool.clone()));
    let config_manager = Arc::new(ConfigManager::new(config.clone()));

    let shutdown_coordinator = backend::workers::ShutdownCoordinator::new();

    let collector_handle = backend::workers::spawn_supervised(
        "metrics-collector",
        shutdown_coordinator.subscribe(),
        {
            let metrics_exporter = metrics_exporter.clone();
            move || {
                let metrics_exporter = metrics_exporter.clone();
                async move {
                    MetricsExporter::run_collector(metrics_exporter).await;
                    Ok::<(), std::convert::Infallible>(())
                }
            }
        },
    );
    let (aggregator_failure_tx, aggregator_failure_rx) = oneshot::channel();
    let aggregator_shutdown = shutdown_coordinator.subscribe();
    let aggregator_handle = tokio::spawn(async move {
        let result = AssertUnwindSafe(LogAggregator::run_worker_with_shutdown(
            log_receiver,
            aggregator_shutdown.clone(),
        ))
        .catch_unwind()
        .await;

        match result {
            Ok(()) if *aggregator_shutdown.borrow() => {}
            Ok(()) => {
                tracing::error!("Log aggregator exited before shutdown");
                let _ = aggregator_failure_tx.send("log-aggregator");
            }
            Err(_) => {
                tracing::error!("Log aggregator panicked");
                let _ = aggregator_failure_tx.send("log-aggregator");
            }
        }
    });
    shutdown_coordinator.register(collector_handle).await;
    shutdown_coordinator.register(aggregator_handle).await;

    let conn = backend::db::redis::connect_with_retry(&redis_client, &config.redis)
        .await
        .context("connecting to Redis for the job worker")?;
    let storage: RedisStorage<TransactionMonitorJob> = RedisStorage::new(conn);
    tracing::info!("Redis connection established");

    let worker_storage = storage.clone();
    let worker_handle = backend::workers::spawn_supervised(
        "monitor-worker",
        shutdown_coordinator.subscribe(),
        move || {
            let worker = WorkerBuilder::new("monitor-worker")
                .backend(worker_storage.clone())
                .build_fn(monitor_transaction);
            async move { worker.run().await.map(|_| ()) }
        },
    );
    shutdown_coordinator.register(worker_handle).await;

    let health_cache = backend::db::redis::connect_with_retry(&redis_client, &config.redis).await?;
    let health_queue = backend::db::redis::connect_with_retry(&redis_client, &config.redis).await?;
    let worker = WorkerBuilder::new("monitor-worker")
        .backend(storage)
        .build_fn(monitor_transaction);

    let health_cache = backend::db::redis::connect_with_retry(&redis_client, &config.redis)
        .await
        .context("connecting to Redis for the health cache")?;
    let health_queue = backend::db::redis::connect_with_retry(&redis_client, &config.redis)
        .await
        .context("connecting to Redis for the health queue")?;

    let _health_state = backend::api::handlers::health::HealthState {
        db: db_pool.clone(),
        cache: health_cache,
        queue: health_queue,
        soroban_rpc_url: None,
    };

    let shared_services = SharedServices {
        metrics_exporter,
        error_manager,
        alert_manager,
        log_aggregator,
        contract_benchmark_service,
        config_manager: config_manager.clone(),
    };

    let states = build_application_states(db_pool.clone(), redis_client.clone(), &shared_services);

    let drain_tracker =
        Arc::new(backend::api::middleware::graceful_shutdown::ShutdownDrainTracker::new());
    // Load (or seed) persisted JWT signing keys from Postgres so a restart
    // or another replica converges on the same signing key instead of each
    // minting its own in-process key and invalidating every issued token
    // (#1443). This is the highest-risk piece of this change to get right
    // without a live multi-replica test here — verify with a real restart
    // and a real second replica before trusting it in production.
    let key_manager = Arc::new(JwtKeyManager::load_or_init(db_pool.clone()).await?);
    let auth_state = AuthState {
        key_manager,
        blocklist: Arc::new(TokenBlocklistService::new(Arc::new(redis_client.clone()))),
    };

    let drain_tracker = Arc::new(backend::api::middleware::graceful_shutdown::ShutdownDrainTracker::new());

    let app = build_router(
        states,
        config_manager,
        db_pool.clone(),
        redis_client.clone(),
        sandbox_service,
        &config,
        auth_state,
    )
    .layer(axum::middleware::from_fn_with_state(
        drain_tracker.clone(),
        backend::api::middleware::graceful_shutdown::graceful_shutdown_middleware,
    ));

    let addr: SocketAddr = format!("{}:{}", config.server.host, config.server.port)
        .parse()
        .context("parsing configured HTTP listener address")?;
    tracing::info!("Crucible backend listening on {addr}");
    let listener = tokio::net::TcpListener::bind(&addr).await?;

    let drain_timeout = std::time::Duration::from_secs(
        std::env::var("HTTP_DRAIN_TIMEOUT_SECS")
            .ok()
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(config.server.worker_grace_period_secs.max(1)),
    );
    let drain_tracker_for_signal = drain_tracker.clone();
    let fatal_background_exit = Arc::new(AtomicBool::new(false));
    let fatal_background_exit_for_shutdown = fatal_background_exit.clone();

    let res = axum::serve(listener, app)
        .with_graceful_shutdown(async move {
            tokio::select! {
                biased;
                failure = aggregator_failure_rx => {
                    if let Ok(task) = failure {
                        tracing::error!(
                            task,
                            "Unrecoverable background task exit; stopping the HTTP server"
                        );
                        fatal_background_exit_for_shutdown.store(true, Ordering::SeqCst);
                    }
                }
                _ = shutdown_signal() => {}
            }
            match drain_tracker_for_signal
                .begin_shutdown_and_drain(drain_timeout)
                .await
            {
                backend::api::middleware::graceful_shutdown::DrainOutcome::Drained => {
                    tracing::info!("All in-flight HTTP requests drained cleanly");
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .with_context(|| format!("binding HTTP listener to {addr}"))?;

    let result = tokio::select! {
        res = serve_with_connection_limit(
            listener,
            app,
            config.server.max_connections,
            config.server.request_timeout_ms,
            shutdown_signal(),
        ) => {
            db_pool.close().await;
            res
        },
        _ = worker.run() => Ok(()),
    };

    result.context("HTTP server failed")?;
    Ok(())
}

async fn serve_with_connection_limit(
    listener: TcpListener,
    app: Router,
    max_connections: usize,
    request_timeout_ms: u64,
    shutdown: impl Future<Output = ()>,
) -> io::Result<()> {
    if max_connections == 0 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "max_connections must be greater than zero",
        ));
    }

    let (shutdown_tx, _) = watch::channel(());
    let connection_slots = Arc::new(Semaphore::new(max_connections));
    let mut connections = JoinSet::new();
    tokio::pin!(shutdown);

    loop {
        let permit = tokio::select! {
            _ = &mut shutdown => {
                let _ = shutdown_tx.send(());
                break;
            }
            permit = connection_slots.clone().acquire_owned() => {
                permit.map_err(|error| io::Error::new(io::ErrorKind::Other, error))?
            }
        };

        let accepted = tokio::select! {
            _ = &mut shutdown => {
                drop(permit);
                let _ = shutdown_tx.send(());
                break;
            }
            accepted = listener.accept() => accepted?,
        };

        while let Some(result) = connections.try_join_next() {
            if let Err(error) = result {
                tracing::warn!(%error, "HTTP connection task failed");
            }
        }

        let (stream, _) = accepted;
        connections.spawn(serve_connection(
            ConnectionStream {
                stream,
                _permit: permit,
            },
            app.clone(),
            Duration::from_millis(request_timeout_ms),
            shutdown_tx.subscribe(),
        ));
    }

    while let Some(result) = connections.join_next().await {
        if let Err(error) = result {
            tracing::warn!(%error, "HTTP connection task failed during shutdown");
        }
    }

    Ok(())
}

struct ConnectionStream {
    stream: TcpStream,
    _permit: OwnedSemaphorePermit,
}

impl AsyncRead for ConnectionStream {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buffer: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        Pin::new(&mut self.stream).poll_read(cx, buffer)
    }
}

impl AsyncWrite for ConnectionStream {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buffer: &[u8],
    ) -> Poll<io::Result<usize>> {
        Pin::new(&mut self.stream).poll_write(cx, buffer)
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.stream).poll_flush(cx)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.stream).poll_shutdown(cx)
    }
}

async fn serve_connection(
    stream: ConnectionStream,
    app: Router,
    request_timeout: Duration,
    mut shutdown: watch::Receiver<()>,
) {
    let service = service_fn(move |request: Request<Incoming>| {
        let app = app.clone();
        async move {
            let response = match app.oneshot(request.map(Body::new)).await {
                Ok(response) => response,
                Err(never) => match never {},
            };
            Ok::<_, Infallible>(response)
        }
    });

    let io = TokioIo::new(stream);
    let mut builder = auto::Builder::new(TokioExecutor::new());
    builder
        .http1()
        .timer(TokioTimer::new())
        .header_read_timeout(request_timeout);
    let connection = builder.serve_connection_with_upgrades(io, service);
    tokio::pin!(connection);

    loop {
        tokio::select! {
            result = &mut connection => {
                if let Err(error) = result {
                    tracing::trace!(%error, "HTTP connection closed with an error");
                }
                break;
            }
            changed = shutdown.changed() => {
                if changed.is_err() {
                    break;
                }
                connection.as_mut().graceful_shutdown();
            }
        })
        .await;
    let worker_grace_period =
        std::time::Duration::from_secs(config.server.worker_grace_period_secs);
    tracing::info!(
        "Server stopping; waiting for background workers to drain (grace period: {}s)...",
        config.server.worker_grace_period_secs
    );
    shutdown_coordinator
        .shutdown_with_grace(worker_grace_period)
        .await;
    tracing::info!("Closing database connection pool");
    db_pool.close().await;

    if fatal_background_exit.load(Ordering::SeqCst) {
        anyhow::bail!("Unrecoverable background task exit");
    }
    res?;
    Ok(())
        }
    }
}

async fn shutdown_signal() {
    let ctrl_c = signal::ctrl_c();

    #[cfg(unix)]
    match signal::unix::signal(signal::unix::SignalKind::terminate()) {
        Ok(mut terminate) => {
            tokio::select! {
                result = ctrl_c => {
                    if let Err(error) = result {
                        tracing::warn!(signal = "ctrl_c", %error, "Shutdown signal handler unavailable; waiting for SIGTERM");
                        terminate.recv().await;
                    }
                },
                _ = terminate.recv() => {},
            }
        }

        Err(error) => {
            tracing::warn!(signal = "SIGTERM", %error, "Shutdown signal handler unavailable; relying on Ctrl+C");
            if let Err(error) = ctrl_c.await {
                tracing::error!(signal = "ctrl_c", %error, "No supported shutdown signal handler is available");
                std::future::pending::<()>().await;
            }
        }
    }

    #[cfg(not(unix))]
    if let Err(error) = ctrl_c.await {
        tracing::error!(signal = "ctrl_c", %error, "No supported shutdown signal handler is available");
        std::future::pending::<()>().await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{routing::get, Router};
    use tokio::{
        io::{AsyncReadExt, AsyncWriteExt},
        sync::oneshot,
        time::{timeout, Duration},
    };

    #[tokio::test]
    async fn server_does_not_accept_more_than_configured_connections() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let app = Router::new().route("/", get(|| async { "ok" }));
        let (shutdown_tx, shutdown_rx) = oneshot::channel();
        let server = tokio::spawn(serve_with_connection_limit(
            listener,
            app,
            1,
            1000,
            async move {
                let _ = shutdown_rx.await;
            },
        ));

        let mut first = TcpStream::connect(address).await.unwrap();
        first
            .write_all(b"GET / HTTP/1.1\r\nHost: localhost\r\n\r\n")
            .await
            .unwrap();
        let mut response = [0; 256];
        let first_response = timeout(Duration::from_secs(1), first.read(&mut response))
            .await
            .expect("first connection should be served")
            .unwrap();
        assert!(std::str::from_utf8(&response[..first_response])
            .unwrap()
            .starts_with("HTTP/1.1 200"));

        let mut second = TcpStream::connect(address).await.unwrap();
        second
            .write_all(b"GET / HTTP/1.1\r\nHost: localhost\r\n\r\n")
            .await
            .unwrap();
        assert!(
            timeout(Duration::from_millis(50), second.read(&mut response))
                .await
                .is_err()
        );

        drop(first);
        let second_response = timeout(Duration::from_secs(1), second.read(&mut response))
            .await
            .expect("connection slot should be released")
            .unwrap();
        assert!(std::str::from_utf8(&response[..second_response])
            .unwrap()
            .starts_with("HTTP/1.1 200"));

        let _ = shutdown_tx.send(());
        server.await.unwrap().unwrap();
    }
}
