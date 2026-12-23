//! Distributed maintenance-mode enforcement.
//!
//! Maintenance mode used to be a process-local `AtomicBool`
//! (`crate::api::handlers::admin::MAINTENANCE_MODE`) that nothing in the
//! router ever consulted: toggling it had no effect on traffic, and in a
//! multi-replica deployment each replica had its own independent flag
//! anyway. This module replaces both problems: the flag lives in Redis
//! (shared across every replica) and this middleware actually rejects
//! requests while it is set.

use axum::{
    extract::{Request, State},
    http::StatusCode,
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
use redis::{AsyncCommands, Client as RedisClient};

use crate::error::AppError;

/// Redis key holding the distributed maintenance-mode flag. Presence of the
/// key (any value) means maintenance mode is on; absence means it's off.
pub const MAINTENANCE_MODE_KEY: &str = "system:maintenance_mode";

/// Paths exempt from the maintenance-mode block.
///
/// - `/api/v1/admin/*` — an admin must still be able to reach the very
///   endpoint that turns maintenance mode off (and check its status via
///   `system-stats`); otherwise enabling it would be a one-way door.
/// - `/api/v1/profiling/health` and `/api/v1/health/*` — orchestration
///   liveness/readiness probes must keep passing during a drain, or the
///   platform will kill replicas it thinks are unhealthy instead of
///   leaving them up to finish draining.
/// - `/metrics`, `/api/v1/metrics`, `/api/v1/profiling/prometheus` —
///   monitoring must stay observable precisely during an incident/drain,
///   not go dark the moment maintenance mode is enabled.
fn is_exempt(path: &str) -> bool {
    path.starts_with("/api/v1/admin")
        || path == "/api/v1/profiling/health"
        || path.starts_with("/api/v1/health")
        || path == "/metrics"
        || path == "/api/v1/metrics"
        || path == "/api/v1/profiling/prometheus"
}

#[derive(Clone)]
pub struct MaintenanceState {
    pub redis: RedisClient,
}

/// Rejects non-exempt requests with `503` while maintenance mode is enabled.
pub async fn maintenance_mode_middleware(
    State(state): State<MaintenanceState>,
    request: Request,
    next: Next,
) -> Result<Response, AppError> {
    if is_exempt(request.uri().path()) {
        return Ok(next.run(request).await);
    }

    let mut conn = state.redis.get_multiplexed_async_connection().await?;
    let enabled: bool = conn.exists(MAINTENANCE_MODE_KEY).await?;

    if enabled {
        return Ok((
            StatusCode::SERVICE_UNAVAILABLE,
            Json(serde_json::json!({
                "error": "The service is temporarily in maintenance mode. Please retry shortly."
            })),
        )
            .into_response());
    }

    Ok(next.run(request).await)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn admin_routes_are_exempt() {
        assert!(is_exempt("/api/v1/admin/maintenance"));
        assert!(is_exempt("/api/v1/admin/system-stats"));
    }

    #[test]
    fn health_and_metrics_are_exempt() {
        assert!(is_exempt("/api/v1/profiling/health"));
        assert!(is_exempt("/api/v1/health/deploy"));
        assert!(is_exempt("/metrics"));
        assert!(is_exempt("/api/v1/metrics"));
        assert!(is_exempt("/api/v1/profiling/prometheus"));
    }

    #[test]
    fn ordinary_api_routes_are_not_exempt() {
        assert!(!is_exempt("/api/v1/contracts/compile"));
        assert!(!is_exempt("/api/v1/dashboard/metrics"));
        assert!(!is_exempt("/"));
    }
}
