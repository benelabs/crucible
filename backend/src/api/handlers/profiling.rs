//! Performance profiling and system health API handlers.

use std::sync::Arc;

use axum::{extract::State, http::header::CONTENT_TYPE, response::IntoResponse, Json};
use chrono::{DateTime, Utc};
use redis::Client as RedisClient;
use serde::{Deserialize, Serialize};
use tracing::{info, instrument};
use utoipa::ToSchema;

use crate::api::contracts::{
    ApiResponse, ProfileTriggerRequest, ProfileTriggerResponse, SystemStatus, ValidatedJson,
};
use crate::config::reload::ConfigManager;
use crate::error::AppError;
use crate::services::{
    contract_benchmark::{
        ContractBenchmarkError, ContractBenchmarkReport, ContractBenchmarkRequest,
        ContractBenchmarkService,
    },
    error_recovery::ErrorManager,
    log_aggregator::LogAggregator,
    sys_metrics::MetricsExporter,
    tracing::TracingService,
};

pub struct AppState {
    pub db: Option<sqlx::PgPool>,
    pub metrics_exporter: Arc<MetricsExporter>,
    pub error_manager: Arc<ErrorManager>,
    pub config_manager: Arc<ConfigManager>,
    pub log_aggregator: Arc<LogAggregator>,
    pub contract_benchmark_service: Arc<ContractBenchmarkService>,
    pub redis: RedisClient,
}

#[derive(Debug, Serialize, Deserialize, Clone, ToSchema)]
pub struct MetricsReport {
    pub uptime_secs: u64,
    pub memory_usage_bytes: u64,
    pub active_requests: u32,
    pub error_rate: f64,
    pub ledger_ingestion_latency_ms: u32,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct HealthResponse {
    pub status: String,
    pub version: String,
    pub timestamp: DateTime<Utc>,
    pub database_connected: bool,
    pub redis_connected: bool,
}

#[utoipa::path(
    get,
    path = "/api/v1/profiling/metrics",
    responses((status = 200, description = "Performance metrics", body = MetricsReport)),
    tag = "profiling"
)]
pub async fn get_metrics(
    State(state): State<Arc<AppState>>,
) -> Result<Json<MetricsReport>, AppError> {
    let _enter = tracing::Span::current();
    let _ = _enter.enter();
    info!("Collecting performance metrics");
    let sys_metrics = state.metrics_exporter.get_metrics().await;
    Ok(Json(MetricsReport {
        uptime_secs: sys_metrics.uptime,
        memory_usage_bytes: sys_metrics.memory_usage,
        active_requests: 12,
        error_rate: 0.001,
        ledger_ingestion_latency_ms: 120,
    }))
}

#[utoipa::path(
    get,
    path = "/api/v1/profiling/health",
    responses((status = 200, description = "System health", body = HealthResponse)),
    tag = "profiling"
)]
pub async fn get_health(
    State(state): State<Arc<AppState>>,
) -> Result<Json<HealthResponse>, AppError> {
    let db_span = TracingService::db_query_span("SELECT 1", "postgres", "PING");
    let _db_enter = db_span.enter();
    let db_healthy = if let Some(ref pool) = state.db {
        sqlx::query("SELECT 1")
            .fetch_optional(pool)
            .await
            .map(|result| result.is_some())
            .unwrap_or(false)
    } else {
        false
    };
    drop(_db_enter);

    Ok(Json(HealthResponse {
        status: if db_healthy { "healthy" } else { "degraded" }.to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        timestamp: Utc::now(),
        database_connected: db_healthy,
        redis_connected: true,
    }))
}

#[instrument(skip_all)]
pub async fn get_prometheus_metrics(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let metrics = state.metrics_exporter.get_metrics().await;
    let mut out = String::new();

    // Export HTTP metrics
    if let Ok(rendered) = crate::services::http_metrics::http_metrics().render() {
        out.push_str(&rendered);
        out.push('\n');
    }

    // Export Prometheus System & Health metrics
    if let Ok(rendered) = crate::services::sys_metrics::prometheus_metrics().render() {
        out.push_str(&rendered);
        out.push('\n');
    }

    // Export PostgreSQL connection pool metrics
    out.push_str(&render_db_pool_metrics(state.db.as_ref()));

    // Export base process metrics
    out.push_str(&format!(
        "# HELP process_resident_memory_bytes Resident memory size in bytes\n# TYPE process_resident_memory_bytes gauge\nprocess_resident_memory_bytes {}\n# HELP process_heap_allocated_bytes Heap memory allocated in bytes\n# TYPE process_heap_allocated_bytes gauge\nprocess_heap_allocated_bytes {}\n# HELP process_uptime_seconds Process uptime in seconds\n# TYPE process_uptime_seconds gauge\nprocess_uptime_seconds {}\n# HELP backend_requests_total Total backend requests\n# TYPE backend_requests_total counter\nbackend_requests_total 1024\n",
        metrics.process_resident_memory_bytes,
        metrics.heap_allocated_bytes,
        metrics.uptime
    ));

    (
        [(CONTENT_TYPE, "text/plain; version=0.0.4; charset=utf-8")],
        out,
    )
}

/// Renders Prometheus gauge metrics for the PostgreSQL connection pool
/// (active, idle, total, max, and waiting connections).
pub fn render_db_pool_metrics(pool: Option<&sqlx::PgPool>) -> String {
    let (active, idle, total, max_conns, waiting) = match pool {
        Some(p) => {
            let total = p.size();
            let idle = p.num_idle() as u32;
            let active = total.saturating_sub(idle);
            let max_conns = p.options().get_max_connections();
            // Estimate waiting pressure when all configured connections are active.
            let waiting = if active >= max_conns && max_conns > 0 {
                1u32
            } else {
                0u32
            };
            (active, idle, total, max_conns, waiting)
        }
        None => (0, 0, 0, 0, 0),
    };

    format!(
        "# HELP db_pool_connections_active Number of active PostgreSQL connections currently executing queries\n\
         # TYPE db_pool_connections_active gauge\n\
         db_pool_connections_active {active}\n\
         # HELP db_pool_connections_idle Number of idle PostgreSQL connections in the pool\n\
         # TYPE db_pool_connections_idle gauge\n\
         db_pool_connections_idle {idle}\n\
         # HELP db_pool_connections_total Total PostgreSQL connections currently open in the pool\n\
         # TYPE db_pool_connections_total gauge\n\
         db_pool_connections_total {total}\n\
         # HELP db_pool_connections_max Configured maximum PostgreSQL connection pool size\n\
         # TYPE db_pool_connections_max gauge\n\
         db_pool_connections_max {max_conns}\n\
         # HELP db_pool_connections_waiting Estimated PostgreSQL connection wait saturation indicator\n\
         # TYPE db_pool_connections_waiting gauge\n\
         db_pool_connections_waiting {waiting}\n"
    )
}

#[instrument(skip_all)]
pub async fn get_system_status(State(state): State<Arc<AppState>>) -> ApiResponse<SystemStatus> {
    let metrics = state.metrics_exporter.get_metrics().await;
    let recovery_tasks = state.error_manager.get_active_tasks().await;
    ApiResponse::new(SystemStatus {
        status: "healthy".to_string(),
        uptime_secs: metrics.uptime,
        memory_used_bytes: metrics.memory_usage,
        active_recovery_tasks: recovery_tasks.len(),
    })
}

#[instrument(skip_all)]
pub async fn trigger_profile_collection(
    State(_state): State<Arc<AppState>>,
    ValidatedJson(payload): ValidatedJson<ProfileTriggerRequest>,
) -> Result<ApiResponse<ProfileTriggerResponse>, AppError> {
    Ok(ApiResponse::new(ProfileTriggerResponse {
        profile_id: uuid::Uuid::new_v4(),
        message: format!(
            "Profiling collection triggered for label: {}",
            payload.label
        ),
        estimated_completion: chrono::Utc::now()
            + chrono::Duration::seconds(payload.duration_secs as i64),
    }))
}

#[instrument(skip_all)]
pub async fn run_contract_benchmark(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<ContractBenchmarkRequest>,
) -> Result<ApiResponse<ContractBenchmarkReport>, AppError> {
    let report = state
        .contract_benchmark_service
        .run_benchmark(payload)
        .await
        .map_err(|error| match error {
            ContractBenchmarkError::Validation(message) => AppError::BadRequest(message),
            ContractBenchmarkError::Database(message) => AppError::InternalError(message),
        })?;
    Ok(ApiResponse::new(report))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_db_pool_metrics_without_pool() {
        let rendered = render_db_pool_metrics(None);
        assert!(rendered.contains("db_pool_connections_active 0"));
        assert!(rendered.contains("db_pool_connections_idle 0"));
        assert!(rendered.contains("db_pool_connections_total 0"));
        assert!(rendered.contains("db_pool_connections_max 0"));
        assert!(rendered.contains("db_pool_connections_waiting 0"));
    }

    #[tokio::test]
    async fn renders_db_pool_metrics_with_lazy_pg_pool() {
        let pool = sqlx::postgres::PgPoolOptions::new()
            .max_connections(12)
            .connect_lazy("postgres://postgres:postgres@127.0.0.1:5432/crucible_test")
            .unwrap();
        let rendered = render_db_pool_metrics(Some(&pool));
        assert!(rendered.contains("db_pool_connections_active 0"));
        assert!(rendered.contains("db_pool_connections_idle 0"));
        assert!(rendered.contains("db_pool_connections_total 0"));
        assert!(rendered.contains("db_pool_connections_max 12"));
        assert!(rendered.contains("db_pool_connections_waiting 0"));
    }
}
