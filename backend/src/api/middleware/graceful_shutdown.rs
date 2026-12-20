use std::sync::{
    atomic::{AtomicBool, AtomicUsize, Ordering},
    Arc,
};
use std::time::Duration;

use axum::{
    body::Body,
    extract::State,
    http::{header, HeaderValue, Request, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
};
use tokio::sync::Notify;

/// Outcome of draining in-flight HTTP requests during graceful shutdown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrainOutcome {
    Drained,
    TimedOut { remaining: usize },
}

/// Tracks active in-flight HTTP requests and coordinates bounded graceful
/// shutdown draining.
#[derive(Debug, Default)]
pub struct ShutdownDrainTracker {
    in_flight: AtomicUsize,
    shutting_down: AtomicBool,
    drained_notify: Notify,
}

struct InFlightGuard<'a>(&'a ShutdownDrainTracker);

impl Drop for InFlightGuard<'_> {
    fn drop(&mut self) {
        let prev = self.0.in_flight.fetch_sub(1, Ordering::AcqRel);
        if prev == 1 && self.0.shutting_down.load(Ordering::Acquire) {
            self.0.drained_notify.notify_waiters();
        }
    }
}

impl ShutdownDrainTracker {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn in_flight_count(&self) -> usize {
        self.in_flight.load(Ordering::Acquire)
    }

    pub fn is_shutting_down(&self) -> bool {
        self.shutting_down.load(Ordering::Acquire)
    }

    /// Marks the server as shutting down so new requests receive `503 Service Unavailable`,
    /// then waits up to `timeout` for all currently in-flight requests to finish.
    pub async fn begin_shutdown_and_drain(&self, timeout: Duration) -> DrainOutcome {
        self.shutting_down.store(true, Ordering::Release);

        if self.in_flight.load(Ordering::Acquire) == 0 {
            return DrainOutcome::Drained;
        }

        let wait_fut = async {
            loop {
                let notified = self.drained_notify.notified();
                if self.in_flight.load(Ordering::Acquire) == 0 {
                    return;
                }
                notified.await;
            }
        };

        match tokio::time::timeout(timeout, wait_fut).await {
            Ok(()) => DrainOutcome::Drained,
            Err(_) => DrainOutcome::TimedOut {
                remaining: self.in_flight.load(Ordering::Acquire),
            },
        }
    }
}

/// Axum middleware that tracks active in-flight requests and rejects new
/// requests with `503 Service Unavailable` once shutdown has been initiated.
pub async fn graceful_shutdown_middleware(
    State(tracker): State<Arc<ShutdownDrainTracker>>,
    request: Request<Body>,
    next: Next,
) -> Response {
    if tracker.is_shutting_down() {
        let body = serde_json::json!({
            "code": "service_unavailable",
            "message": "Server is shutting down",
        });
        let mut response = (StatusCode::SERVICE_UNAVAILABLE, axum::Json(body)).into_response();
        response
            .headers_mut()
            .insert(header::CONNECTION, HeaderValue::from_static("close"));
        return response;
    }

    tracker.in_flight.fetch_add(1, Ordering::AcqRel);
    let _guard = InFlightGuard(&tracker);
    next.run(request).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{routing::get, Router};
    use tower::ServiceExt;

    #[tokio::test]
    async fn drains_in_flight_requests_and_rejects_new_requests_with_503() {
        let tracker = Arc::new(ShutdownDrainTracker::new());
        let (entered_tx, entered_rx) = tokio::sync::oneshot::channel::<()>();
        let (release_tx, release_rx) = tokio::sync::oneshot::channel::<()>();
        let entered_tx = Arc::new(tokio::sync::Mutex::new(Some(entered_tx)));
        let release_rx = Arc::new(tokio::sync::Mutex::new(Some(release_rx)));

        let app = Router::new()
            .route(
                "/slow",
                get({
                    let entered_tx = entered_tx.clone();
                    let release_rx = release_rx.clone();
                    move || async move {
                        if let Some(tx) = entered_tx.lock().await.take() {
                            let _ = tx.send(());
                        }
                        if let Some(rx) = release_rx.lock().await.take() {
                            let _ = rx.await;
                        }
                        "done"
                    }
                }),
            )
            .layer(axum::middleware::from_fn_with_state(
                tracker.clone(),
                graceful_shutdown_middleware,
            ));

        let slow_task = tokio::spawn({
            let app = app.clone();
            async move {
                app.oneshot(Request::builder().uri("/slow").body(Body::empty()).unwrap())
                    .await
                    .unwrap()
            }
        });

        entered_rx.await.unwrap();
        assert_eq!(tracker.in_flight_count(), 1);

        let drain_task = tokio::spawn({
            let tracker = tracker.clone();
            async move {
                tracker
                    .begin_shutdown_and_drain(Duration::from_secs(2))
                    .await
            }
        });

        // Give begin_shutdown_and_drain a moment to flip the flag
        tokio::task::yield_now().await;
        assert!(tracker.is_shutting_down());

        // New requests during shutdown must be rejected with 503
        let rejected = app
            .oneshot(Request::builder().uri("/slow").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(rejected.status(), StatusCode::SERVICE_UNAVAILABLE);

        // Release the in-flight request and confirm clean drain
        release_tx.send(()).unwrap();
        let slow_res = slow_task.await.unwrap();
        assert_eq!(slow_res.status(), StatusCode::OK);
        assert_eq!(drain_task.await.unwrap(), DrainOutcome::Drained);
        assert_eq!(tracker.in_flight_count(), 0);
    }

    #[tokio::test]
    async fn returns_timed_out_when_in_flight_request_exceeds_drain_timeout() {
        let tracker = Arc::new(ShutdownDrainTracker::new());
        tracker.in_flight.fetch_add(1, Ordering::AcqRel);

        let outcome = tracker
            .begin_shutdown_and_drain(Duration::from_millis(30))
            .await;
        assert_eq!(outcome, DrainOutcome::TimedOut { remaining: 1 });
    }
}
