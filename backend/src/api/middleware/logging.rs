use chrono::Utc;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

static SECRET_KEY_REGEX: OnceLock<Regex> = OnceLock::new();
static SENSITIVE_CREDENTIALS_REGEX: OnceLock<Regex> = OnceLock::new();

/// Structured log entry conforming to Elastic Common Schema (ECS) with PII sanitization.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct StructuredLog {
    pub timestamp: String,
    pub level: String,
    pub trace_id: String,
    pub message: String,
    pub context: serde_json::Value,
}

/// Redacts sensitive query parameters (e.g. `token=`, `secret=`, `api_key=`, `password=`) from a query string.
pub fn sanitize_query_string(query: &str) -> String {
    let re = SENSITIVE_CREDENTIALS_REGEX.get_or_init(|| {
        Regex::new(
            r"(?i)(token|secret|api_key|apikey|password|auth|access_token)=([^& \t\r\n\x22]*)",
        )
        .unwrap()
    });
    re.replace_all(query, "$1=[REDACTED]").to_string()
}

/// Formats a URI path and its query string, redacting any sensitive parameters before logging.
pub fn sanitize_uri_for_log(uri: &axum::http::Uri) -> String {
    let path = uri.path();
    if let Some(query) = uri.query() {
        let sanitized_query = sanitize_query_string(query);
        format!("{}?{}", path, sanitized_query)
    } else {
        path.to_string()
    }
}

/// Scrubs 56-character Stellar secret keys (`S...`) and sensitive query parameters from log messages.
pub fn sanitize_log_message(msg: &str) -> String {
    let sec_re = SECRET_KEY_REGEX.get_or_init(|| Regex::new(r"S[A-Z2-7]{55}").unwrap());
    let scrubbed = sec_re.replace_all(msg, "[REDACTED_SECRET_KEY]");
    let cred_re = SENSITIVE_CREDENTIALS_REGEX.get_or_init(|| {
        Regex::new(
            r"(?i)(token|secret|api_key|apikey|password|auth|access_token)=([^& \t\r\n\x22]*)",
        )
        .unwrap()
    });
    cred_re.replace_all(&scrubbed, "$1=[REDACTED]").to_string()
}

/// Formats a log message into structured JSON conforming to ECS with PII sanitization.
pub fn format_structured_log(
    level: &str,
    trace_id: &str,
    message: &str,
    context: serde_json::Value,
) -> String {
    let sanitized_msg = sanitize_log_message(message);
    let log_entry = StructuredLog {
        timestamp: Utc::now().to_rfc3339(),
        level: level.to_string(),
        trace_id: trace_id.to_string(),
        message: sanitized_msg,
        context,
    };
    serde_json::to_string(&log_entry).unwrap_or_else(|_| message.to_string())
}

/// Middleware to log HTTP requests and responses with PII sanitization and structured JSON output.
use crate::api::handlers::profiling::AppState;
use crate::api::middleware::request_id::{RequestId, REQUEST_ID_HEADER};
use crate::services::http_metrics::http_metrics;
use crate::services::tracing::TracingService;
use axum::{
    body::Body,
    extract::{MatchedPath, State},
    http::Request,
    middleware::Next,
    response::IntoResponse,
};
use std::{sync::Arc, time::Instant};
use tracing::Instrument;

/// Sanitize a string for safe log output by neutralizing control characters.
///
/// Replaces:
/// - `\n` (newline) → space
/// - `\r` (carriage return) → space
/// - `\t` (tab) → space
/// - All other ASCII control characters (0x00–0x1F, 0x7F) → space, except `\0` which is dropped
///
/// This prevents log injection attacks where user-controlled input
/// contains fake log entries via embedded newlines. Control characters are substituted rather
/// than deleted so a smuggled ANSI introducer (`\x1b`) cannot splice the surrounding tokens into
/// a terminal escape sequence, while `\0` is dropped outright because it is a truncation vector
/// with no printable meaning.
pub fn sanitize_for_log(input: &str) -> String {
    input
        .chars()
        .filter(|c| *c != '\0')
        .map(|c| if c.is_ascii_control() { ' ' } else { c })
        .collect()
}

/// Middleware to log HTTP requests and responses.
///
/// This middleware captures:
/// - Request method, URI, and HTTP version
/// - Request headers (filtered for security)
/// - Response status code
/// - Processing latency
///
/// It uses `tracing` for structured logging and integrates with the `LogAggregator` service.
pub async fn logging_middleware(
    State(state): State<Arc<AppState>>,
    request: Request<Body>,
    next: Next,
) -> impl IntoResponse {
    let start_time = Instant::now();
    let method = request.method().clone();
    let uri = request.uri().clone();
    let version = request.version();
    let raw_route = request
        .extensions()
        .get::<MatchedPath>()
        .map(MatchedPath::as_str)
        .unwrap_or_else(|| uri.path());
    let metric_route = crate::services::http_metrics::normalize_route(raw_route);

    let request_id = request
        .extensions()
        .get::<RequestId>()
        .map(|id| id.0.clone())
        .or_else(|| {
            request
                .headers()
                .get(REQUEST_ID_HEADER)
                .and_then(|v| v.to_str().ok())
                .map(str::to_string)
        })
        .unwrap_or_else(|| "unknown".to_string());
    let sanitized_request_id = sanitize_for_log(&request_id);

    let request_target = sanitize_for_log(&sanitize_uri_for_log(&uri));
    let path = sanitize_for_log(uri.path());
    let span = TracingService::http_request_span(method.as_str(), &path, None);
    span.record("request_id", sanitized_request_id.as_str());
    TracingService::extract_and_attach_trace_context(request.headers(), &span);

    let value = span.clone();
    async move {
        // Log the incoming request
        tracing::debug!(request_id = %sanitized_request_id, target = %request_target, "Incoming request");

        let response = next.run(request).await;

        let latency = start_time.elapsed();
        let status = response.status();
        http_metrics().observe(&metric_route, method.as_str(), status.as_u16(), latency);
        value.record("http.status_code", status.as_u16());
        if status.is_server_error() {
            TracingService::record_error(&value, status.as_str(), "http_server_error");
            crate::services::sys_metrics::record_error_rate("http_gateway", status.as_str());
        }

        // Log the response
        tracing::info!(
            request_id = %sanitized_request_id,
            latency_ms = latency.as_millis(),
            status = status.as_u16(),
            target = %request_target,
            ?version,
            "Finished processing request"
        );

        // Format structured log message with secret key & credential sanitization
        let raw_log = format!(
            "[request_id={}] {} {} finished with {} in {:?}",
            sanitized_request_id,
            sanitize_for_log(method.as_str()),
            request_target,
            status,
            latency
        );
        let sanitized_message = sanitize_log_message(&raw_log);

        // We don't want to block the response on logging persistence
        let aggregator = state.log_aggregator.clone();
        tokio::spawn(async move {
            if let Err(e) = aggregator
                .log("INFO", &sanitized_message, "api_gateway")
                .await
            {
                tracing::error!(error = %e, "Failed to send log to aggregator");
            }
        });

        response
    }
    .instrument(span)
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sanitize_for_log_preserves_normal_text() {
        let input = "GET /api/v1/users";
        assert_eq!(sanitize_for_log(input), "GET /api/v1/users");
    }

    #[test]
    fn test_sanitize_for_log_replaces_newline_with_space() {
        let input = "POST /api\nX-Injected: true";
        let result = sanitize_for_log(input);
        assert!(!result.contains('\n'));
        assert!(result.contains("true"));
    }

    #[test]
    fn test_sanitize_for_log_replaces_carriage_return() {
        let input = "data\r\nInjected";
        let result = sanitize_for_log(input);
        assert!(!result.contains('\r'));
        assert!(result.contains("Injected"));
    }

    #[test]
    fn test_sanitize_for_log_replaces_tab() {
        let input = "GET\t/path";
        let result = sanitize_for_log(input);
        assert!(!result.contains('\t'));
        assert_eq!(result, "GET /path");
    }

    #[test]
    fn test_sanitize_for_log_strips_control_characters() {
        let input = format!("GET{} /path\x00null", '\x1b');
        let result = sanitize_for_log(&input);
        assert!(!result.contains('\x1b'));
        assert!(!result.contains('\x00'));
        assert_eq!(result, "GET  /pathnull");
    }

    #[test]
    fn test_sanitize_for_log_handles_empty_string() {
        assert_eq!(sanitize_for_log(""), "");
    }

    #[test]
    fn test_sanitize_for_log_preserves_unicode() {
        let input = "GET /café/🚀";
        assert_eq!(sanitize_for_log(input), input);
    }

    #[test]
    fn test_sanitize_for_log_mixed_injection_attempt() {
        let input = "GET /\nHTTP/1.1\r\nX-User: admin\r\n";
        let result = sanitize_for_log(input);
        assert!(!result.contains('\n'));
        assert!(!result.contains('\r'));
        assert!(result.contains("HTTP/1.1"));
        assert!(result.contains("X-User"));
    }

    use crate::services::{
        contract_benchmark::ContractBenchmarkService, error_recovery::ErrorManager,
        log_aggregator::LogAggregator, sys_metrics::MetricsExporter,
    };
    use axum::{routing::get, Router};
    use hyper::StatusCode;
    use redis::Client as RedisClient;
    use tower::ServiceExt;

    #[tokio::test]
    async fn test_logging_middleware_success() {
        // Mock dependencies
        let metrics_exporter = Arc::new(MetricsExporter::new());
        let error_manager = Arc::new(ErrorManager::new());
        let (log_aggregator, _rx) = LogAggregator::new();
        let log_aggregator = Arc::new(log_aggregator);

        let redis = RedisClient::open("redis://localhost").unwrap();
        let config = crate::config::AppConfig::default();
        let config_manager = Arc::new(crate::config::reload::ConfigManager::new(config));

        let state = Arc::new(AppState {
            db: None,
            metrics_exporter,
            error_manager,
            config_manager: config_manager.clone(),
            log_aggregator,
            contract_benchmark_service: Arc::new(ContractBenchmarkService::new()),
            redis,
        });

        let app = Router::new()
            .route("/", get(|| async { "OK" }))
            .layer(axum::middleware::from_fn_with_state(
                state.clone(),
                logging_middleware,
            ))
            .with_state(state);

        let response = app
            .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
    }

    #[test]
    fn test_stellar_secret_key_sanitization() {
        let raw_log = "Submitting tx with secret key SAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABBB";
        let sanitized = sanitize_log_message(raw_log);
        assert!(!sanitized.contains("SAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABBB"));
        assert!(sanitized.contains("[REDACTED_SECRET_KEY]"));
    }

    #[test]
    fn test_format_structured_log_json() {
        let json_str = format_structured_log(
            "INFO",
            "trace-123",
            "User login success",
            serde_json::json!({"user_id": 42}),
        );
        let parsed: StructuredLog = serde_json::from_str(&json_str).unwrap();
        assert_eq!(parsed.level, "INFO");
        assert_eq!(parsed.trace_id, "trace-123");
        assert_eq!(parsed.message, "User login success");
        assert_eq!(parsed.context["user_id"], 42);
    }

    #[test]
    fn test_sensitive_credentials_query_sanitization() {
        let raw_query = "token=secret123&page=1&api_key=mykey456&secret=topsecret&filter=active";
        let sanitized = sanitize_query_string(raw_query);
        assert_eq!(
            sanitized,
            "token=[REDACTED]&page=1&api_key=[REDACTED]&secret=[REDACTED]&filter=active"
        );
        assert!(!sanitized.contains("secret123"));
        assert!(!sanitized.contains("mykey456"));
        assert!(!sanitized.contains("topsecret"));
    }

    #[test]
    fn test_sanitize_uri_for_log() {
        let uri: axum::http::Uri = "/api/v1/resource?token=sec123&sort=asc".parse().unwrap();
        let sanitized = sanitize_uri_for_log(&uri);
        assert_eq!(sanitized, "/api/v1/resource?token=[REDACTED]&sort=asc");
    }

    #[test]
    fn test_sanitize_log_message_redacts_credentials_and_stellar_keys() {
        let raw_log = "GET /api/v1?token=token_xyz with key SAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABBB";
        let sanitized = sanitize_log_message(raw_log);
        assert!(sanitized.contains("token=[REDACTED]"));
        assert!(sanitized.contains("[REDACTED_SECRET_KEY]"));
        assert!(!sanitized.contains("token_xyz"));
        assert!(!sanitized.contains("SAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABBB"));
    }

    #[tokio::test]
    async fn test_request_id_propagates_through_logging_middleware_to_aggregator() {
        use axum::{routing::get, Router};
        use tower::ServiceExt;

        let config = Arc::new(crate::config::reload::ConfigManager::new(
            crate::config::AppConfig::default(),
        ));
        let (log_aggregator, mut log_rx) = LogAggregator::new();
        let state = Arc::new(AppState {
            db: None,
            metrics_exporter: Arc::new(MetricsExporter::new()),
            error_manager: Arc::new(ErrorManager::new()),
            config_manager: config,
            log_aggregator: Arc::new(log_aggregator),
            contract_benchmark_service: Arc::new(ContractBenchmarkService::new()),
            redis: redis::Client::open("redis://127.0.0.1:6379").unwrap(),
        });

        let app = Router::new()
            .route("/ping", get(|| async { "pong" }))
            .layer(axum::middleware::from_fn_with_state(state, logging_middleware))
            .layer(axum::middleware::from_fn(
                crate::api::middleware::request_id::request_id_middleware,
            ));

        let res = app
            .oneshot(
                Request::builder()
                    .uri("/ping")
                    .header(REQUEST_ID_HEADER, "req-trace-999")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(res.status(), axum::http::StatusCode::OK);
        assert_eq!(res.headers().get(REQUEST_ID_HEADER).unwrap(), "req-trace-999");

        let entry = tokio::time::timeout(std::time::Duration::from_secs(2), log_rx.recv())
            .await
            .expect("expected log entry")
            .expect("channel open");
        assert!(entry.message.contains("request_id=req-trace-999"));
    }
}
