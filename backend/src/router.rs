//! Top-level HTTP router construction.
//!
//! Keeping route composition in a standalone, side-effect-free function
//! allows the full route tree to be constructed and exercised in unit
//! tests without booting a database, Redis connection, or HTTP listener.

use std::sync::Arc;
use std::time::Duration;

use axum::{
    extract::{DefaultBodyLimit, Request, State},
    http::StatusCode,
    middleware,
    middleware::Next,
    response::Response,
    routing::{get, post},
    Router,
};
use redis::Client as RedisClient;
use sqlx::PgPool;
use tower_http::{
    cors::{AllowOrigin, Any, CorsLayer},
    trace::TraceLayer,
};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use crate::{
    api::handlers::{
        admin, alerts,
        auth::{self as auth_handlers, AuthState},
        contracts as contract_handlers, coverage, dashboard,
        dashboard::get_dashboard, deploy_health, errors, profiling, sandbox, stellar,
        ws::ws_dashboard_handler,
    },
    api::middleware::{
        auth::{require_admin_auth, AdminAuthState},
        content_type::require_json_content_type,
        idempotency::idempotency_middleware,
        logging::logging_middleware,
        maintenance::{maintenance_mode_middleware, MaintenanceState},
        openapi_validator::{
            openapi_response_validation_middleware, OpenApiResponseValidator, OpenApiValidationMode,
        },
        rate_limit::{rate_limit_middleware, TokenBucketRateLimiter},
        request_id::request_id_middleware,
    },
    app_state::ApplicationStates,
    config::{
        reload::{handle_get_config, handle_reload, ConfigManager},
        AppConfig,
    },
    services::{audit, sandbox::ContractSandboxService},
};

#[derive(OpenApi)]
#[openapi(
    paths(
        profiling::get_metrics,
        profiling::get_health,
        alerts::ingest_alert,
        dashboard::get_dashboard_metrics,
        dashboard::get_contract_stats,
        dashboard::get_batch_contract_stats,
        audit::list_audit_reports,
        audit::get_audit_report,
        auth_handlers::get_jwks,
        auth_handlers::revoke_token,
        auth_handlers::rotate_keys,
    ),
    components(schemas(
        profiling::MetricsReport,
        profiling::HealthResponse,
        alerts::AlertIngestRequest,
        alerts::AlertIngestResponse,
        dashboard::DashboardMetrics,
        dashboard::ContractStats,
        dashboard::BatchContractStatsRequest,
        dashboard::BatchContractStatsResponse,
        audit::AuditEventRecord,
        audit::AuditEventRequest,
        auth_handlers::JwksResponse,
        auth_handlers::JwkKey,
        auth_handlers::RevokeTokenRequest,
        auth_handlers::JwtKeyPair,
        crate::api::errors::ErrorResponse,
    )),
    tags(
        (name = "profiling", description = "Performance and health monitoring endpoints"),
        (name = "dashboard", description = "Dashboard metrics and analytics endpoints"),
        (name = "alerts", description = "Alert ingestion endpoints"),
        (name = "auth", description = "JWKS distribution and token revocation endpoints"),
    )
)]
struct ApiDoc;

/// Build the complete Axum [`Router`] for the backend API.
///
/// This function performs no I/O of its own (no listener binding, no
/// connection establishment) — it only wires already-constructed state and
/// services into route handlers. That makes it safe to call from unit tests
/// with lazily-connected pools/clients, since nothing here actually talks
/// to the network until a request is dispatched through the router.
pub fn build_router(
    states: ApplicationStates,
    config_manager: Arc<ConfigManager>,
    db_pool: PgPool,
    redis_client: RedisClient,
    sandbox_service: Arc<ContractSandboxService>,
    config: &AppConfig,
    auth_state: AuthState,
) -> Router {
    let ApplicationStates {
        profiling: profiling_state,
        dashboard: dashboard_state,
        coverage: coverage_state,
        websocket: ws_state,
        audit: audit_service,
    } = states;

    let admin_auth_state = Arc::new(
        AdminAuthState::from_env()
            .with_redis(redis_client.clone())
            .with_db(db_pool.clone()),
    );

    let dlq_coordinator = Arc::new(crate::workers::retry::DlqCoordinator::new(Arc::new(
        redis_client.clone(),
    )));
    stellar::init_faucet_pool_with_redis(redis_client.clone());
    TokenBucketRateLimiter::init_global(Some(redis_client.clone()));
    let deploy_health_state = Arc::new(deploy_health::DeployHealthState::new(
        db_pool.clone(),
        redis_client.clone(),
    ));

    let contracts_router = Router::new()
        .route("/compile", post(contract_handlers::compile_contract))
        .route("/verify-bytecode", post(contract_handlers::verify_bytecode))
        .route("/bytecode/verify", post(contract_handlers::verify_bytecode))
        .route(
            "/analyze-dependencies",
            post(contract_handlers::analyze_dependencies),
        )
        .route(
            "/compliance-check",
            post(contract_handlers::check_compliance),
        )
        .route(
            "/logs",
            post(contract_handlers::log_contract_call).get(contract_handlers::get_contract_logs),
        )
        .route(
            "/upgrade-plan",
            post(contract_handlers::create_upgrade_plan),
        )
        .route("/templates", get(contract_handlers::get_templates))
        .with_state(profiling_state.clone());

    let openapi_validator = Arc::new(OpenApiResponseValidator::from_openapi(
        &ApiDoc::openapi(),
        OpenApiValidationMode::from_env(),
    ));

    let admin_router = Router::new()
        .route("/system-stats", get(admin::get_system_stats))
        .route("/maintenance", post(admin::set_maintenance_mode))
        .route("/logs", get(admin::get_admin_logs))
        .route("/users/suspend", post(admin::suspend_user))
        .route("/roles/revoke", post(admin::revoke_user_role))
        .route(
            "/users/{id}/role",
            put(admin::update_user_role)
                .post(admin::update_user_role)
                .get(admin::get_user_role),
        )
        .route("/roles/elevate", post(admin::elevate_user_role))
        .route(
            "/audit/role-elevations",
            get(admin::get_role_elevation_audit_logs),
        )
        .route_layer(middleware::from_fn_with_state(
            admin_auth_state.clone(),
            require_admin_auth,
        ))
        .with_state(profiling_state.clone());

    let cors = build_cors_layer(config);

    let maintenance_state = MaintenanceState {
        redis: redis_client.clone(),
    };

    Router::new()
        .route("/", get(|| async { "Crucible Backend API" }))
        .route(
            "/metrics",
            get(profiling::get_prometheus_metrics).route_layer(middleware::from_fn_with_state(
                admin_auth_state.clone(),
                require_admin_auth,
            )),
        )
        .route("/.well-known/stellar.toml", get(stellar::get_stellar_toml))
        .route("/api/stellar/faucet", post(stellar::fund_testnet_account))
        .route(
            "/api/stellar/faucet/status",
            get(stellar::get_faucet_status),
        )
        .route("/api/v1/faucet", post(stellar::fund_testnet_account))
        .route("/api/v1/faucet/status", get(stellar::get_faucet_status))
        .merge(
            Router::new()
                .route(
                    "/api/v1/jobs/dlq/replay",
                    post(crate::workers::retry::handle_dlq_replay),
                )
                // Replaying dead-letter-queue jobs is an operational action,
                // not something any caller should be able to trigger just
                // by knowing the path — it previously relied on obscurity
                // alone.
                .route_layer(middleware::from_fn_with_state(
                    admin_auth_state.clone(),
                    require_admin_auth,
                ))
                .with_state(dlq_coordinator),
        )
        .merge(
            Router::new()
                .route("/api/config", get(handle_get_config))
                .route("/api/config/reload", post(handle_reload))
                .route_layer(middleware::from_fn_with_state(
                    admin_auth_state.clone(),
                    require_admin_auth,
                ))
                .with_state(config_manager),
        )
        .nest(
            "/api/v1/profiling",
            Router::new()
                .route(
                    "/metrics",
                    get(
                        |state: axum::extract::State<
                            std::sync::Arc<crate::api::handlers::profiling::AppState>,
                        >| async move { profiling::get_metrics(state).await },
                    ),
                )
                .route(
                    "/health",
                    get(
                        |state: axum::extract::State<
                            std::sync::Arc<crate::api::handlers::profiling::AppState>,
                        >| async move { profiling::get_health(state).await },
                    ),
                )
                .route(
                    "/prometheus",
                    get(profiling::get_prometheus_metrics).route_layer(
                        middleware::from_fn_with_state(
                            admin_auth_state.clone(),
                            require_admin_auth,
                        ),
                    ),
                )
                .route(
                    "/status",
                    get(
                        |state: axum::extract::State<
                            std::sync::Arc<crate::api::handlers::profiling::AppState>,
                        >| async move {
                            profiling::get_system_status(state).await
                        },
                    ),
                )
                .route(
                    "/profile",
                    post(profiling::trigger_profile_collection),
                )
                .route(
                    "/contracts/benchmark",
                    post(profiling::run_contract_benchmark),
                )
                .with_state(profiling_state.clone()),
        )
        .route("/api/status", get(profiling::get_system_status))
        .route("/api/profile", post(profiling::trigger_profile_collection))
        .route(
            "/api/alerts/ingest",
            post(alerts::ingest_alert)
                .route_layer(middleware::from_fn_with_state(
                    profiling_state.clone(),
                    idempotency_middleware,
                ))
                .route_layer(middleware::from_fn(alerts::alert_auth_middleware)),
        )
        .route(
            "/api/v1/alerts/ingest",
            post(alerts::ingest_alert)
                .route_layer(middleware::from_fn_with_state(
                    profiling_state.clone(),
                    idempotency_middleware,
                ))
                .route_layer(middleware::from_fn(alerts::alert_auth_middleware)),
        )
        .with_state(profiling_state.clone())
        .nest(
            "/api/v1/dashboard",
            Router::new()
                .route("/", get(get_dashboard))
                .route("/metrics", get(dashboard::get_dashboard_metrics))
                .route(
                    "/contracts/{contract_id}/stats",
                    get(dashboard::get_contract_stats),
                )
                .route(
                    "/contracts/stats/batch",
                    post(dashboard::get_batch_contract_stats),
                )
                .route(
                    "/contracts/stats",
                    get(dashboard::get_batch_contract_stats_query)
                        .post(dashboard::get_batch_contract_stats),
                )
                .with_state(dashboard_state.clone()),
        )
        .nest(
            "/api/v1/audit",
            audit::routes(audit_service).route_layer(middleware::from_fn_with_state(
                admin_auth_state,
                require_admin_auth,
            )),
        )
        .nest("/api/v1/metrics", crate::services::metrics::router())
        .nest("/api/v1/audit", audit::routes(audit_service))
        .nest(
            "/api/v1/metrics",
            crate::services::metrics::router().route_layer(middleware::from_fn_with_state(
                admin_auth_state.clone(),
                require_admin_auth,
            )),
        )
        .nest("/api/v1/contracts", contracts_router)
        .route("/api/v1/networks", get(contract_handlers::get_networks))
        .nest("/api/v1/admin", admin_router)
        .nest(
            "/api/v1/auth",
            auth_handlers::routes(auth_state, admin_auth_state.clone()),
        )
        .nest(
            "/api/v1/errors",
            errors::error_analytics_routes(db_pool, redis_client),
        )
        .nest("/api/v1/sandbox", sandbox::routes(sandbox_service))
        .nest(
            "/api/v1/coverage",
            Router::new()
                .route("/", post(coverage::submit_coverage))
                .route("/lcov", post(coverage::submit_lcov_coverage))
                .route(
                    "/{contract_id}/history",
                    get(coverage::get_coverage_progression),
                )
                .route(
                    "/progression/{contract_id}",
                    get(coverage::get_coverage_progression),
                )
                .route("/{project}", get(coverage::get_latest_coverage))
                .with_state(coverage_state),
        )
        .nest(
            "/api/v1/health",
            Router::new()
                .route("/deploy", get(deploy_health::get_deploy_health))
                .with_state(deploy_health_state.clone()),
        )
        .nest(
            "/api/v1/deployments",
            Router::new()
                .route("/", post(deploy_health::create_deployment))
                .route("/{id}", get(deploy_health::get_deployment))
                .route(
                    "/contract/{contract_id}",
                    get(deploy_health::list_deployments_for_contract),
                )
                .route(
                    "/{id}/status",
                    axum::routing::patch(deploy_health::update_deployment_status),
                )
                .with_state(deploy_health_state),
        )
        .route(
            "/api/v1/ws/dashboard",
            get(ws_dashboard_handler).with_state(ws_state),
        )
        .route(
            "/api/v1/graphql",
            post(crate::api::handlers::graphql::graphql_handler),
        )
        .route(
            "/api/dashboard",
            get(get_dashboard).with_state(dashboard_state),
        )
        .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .fallback(crate::api::errors::api_fallback)
        .layer(middleware::from_fn_with_state(
            openapi_validator,
            openapi_response_validation_middleware,
        ))
        .layer(middleware::from_fn_with_state(
            profiling_state,
            logging_middleware,
        ))
        .layer(middleware::from_fn(request_id_middleware))
        .layer(middleware::from_fn(require_json_content_type))
        .layer(middleware::from_fn(security_headers_middleware))
        .layer(TraceLayer::new_for_http())
        // Rate limiting runs right after CORS (the outermost layer) and
        // before tracing/content-type/logging/OpenAPI validation, so a
        // flooding or credential-stuffing client is rejected as cheaply as
        // possible, before any of that per-request work happens.
        .layer(middleware::from_fn(rate_limit_middleware))
        .layer(cors)
        .layer(middleware::from_fn_with_state(
            Duration::from_millis(config.server.request_timeout_ms),
            request_timeout_middleware,
        ))
        .layer(DefaultBodyLimit::max(config.server.max_body_size))
}

async fn request_timeout_middleware(
    State(timeout): State<Duration>,
    request: Request,
    next: Next,
) -> Response {
    match tokio::time::timeout(timeout, next.run(request)).await {
        Ok(response) => response,
        Err(_) => crate::api::errors::make_error_response(
            StatusCode::REQUEST_TIMEOUT,
            "request_timeout",
            "The request exceeded the configured time limit",
        ),
    }
            maintenance_state,
            maintenance_mode_middleware,
        ))
        .fallback(crate::api::errors::api_fallback)
}

async fn security_headers_middleware(
    request: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    let mut response = next.run(request).await;
    let headers = response.headers_mut();
    headers.insert(
        axum::http::header::X_CONTENT_TYPE_OPTIONS,
        axum::http::HeaderValue::from_static("nosniff"),
    );
    headers.insert(
        axum::http::header::X_FRAME_OPTIONS,
        axum::http::HeaderValue::from_static("DENY"),
    );
    headers.insert(
        axum::http::header::CONTENT_SECURITY_POLICY,
        axum::http::HeaderValue::from_static("default-src 'self'"),
    );
    headers.insert(
        axum::http::header::STRICT_TRANSPORT_SECURITY,
        axum::http::HeaderValue::from_static("max-age=31536000; includeSubDomains"),
    );
    response
}

fn build_cors_layer(config: &AppConfig) -> CorsLayer {
    // Explicitly validate CORS invariants: reject wildcard origin with allow_credentials across all environments.
    if let Err(e) = config.cors.validate() {
        panic!("Invalid CORS configuration: {e}");
    }

    if config.cors.is_wildcard_origin() {
        CorsLayer::new()
            .allow_origin(Any)
            .allow_methods(Any)
            .allow_headers(Any)
    } else {
        let origins: Vec<axum::http::HeaderValue> = config
            .cors
            .allowed_origins
            .iter()
            .map(|o| {
                o.parse()
                    .unwrap_or_else(|_| panic!("Invalid CORS origin: {}", o))
            })
            .collect();
        let mut layer = CorsLayer::new()
            .allow_origin(AllowOrigin::list(origins))
            .allow_methods(Any)
            .allow_headers(Any);
        if config.cors.allow_credentials {
            layer = layer.allow_credentials(true);
        }
        layer
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        app_state::build_application_states,
        config::Environment,
        services::{
            contract_benchmark::ContractBenchmarkService, error_recovery::ErrorManager,
            log_aggregator::LogAggregator, log_alerts::AlertManager, sys_metrics::MetricsExporter,
        },
    };
    use axum::{body::Body, http::Request};
    use tower::ServiceExt;

    fn test_config() -> AppConfig {
        AppConfig::load_isolated(Environment::Development).expect("config")
    }

    // Lazy connections: no real DB/Redis required to construct the router.
    fn test_db_pool() -> PgPool {
        PgPool::connect_lazy("postgres://postgres:postgres@localhost/crucible_test")
            .expect("lazy db pool")
    }

    fn test_redis_client() -> RedisClient {
        RedisClient::open("redis://127.0.0.1:6379").expect("redis client")
    }

    fn test_shared_services(config: &AppConfig) -> crate::app_state::SharedServices {
        crate::app_state::SharedServices {
            metrics_exporter: Arc::new(MetricsExporter::new()),
            error_manager: Arc::new(ErrorManager::new()),
            alert_manager: Arc::new(AlertManager::new()),
            log_aggregator: Arc::new(LogAggregator::new().0),
            contract_benchmark_service: Arc::new(ContractBenchmarkService::new()),
            config_manager: Arc::new(ConfigManager::new(config.clone())),
        }
    }

    fn test_router() -> Router {
        let config = test_config();
        let services = test_shared_services(&config);
        let states = build_application_states(test_db_pool(), test_redis_client(), &services);

        build_router(
            states,
            services.config_manager.clone(),
            test_db_pool(),
            test_redis_client(),
            Arc::new(ContractSandboxService::default()),
            &config,
            AuthState {
                key_manager: Arc::new(auth_handlers::jwt::JwtKeyManager::new()),
                blocklist: Arc::new(auth_handlers::TokenBlocklistService::new(Arc::new(
                    test_redis_client(),
                ))),
            },
        )
    }

    #[tokio::test]
    async fn build_router_constructs_with_test_state() {
        // Constructing the router exercises every `.route`, `.nest`, and
        // `.layer` call. If any handler/state pairing is wrong, or any path
        // syntax is invalid, this panics at build time rather than at
        // runtime in production.
        let _router: Router = test_router();
    }

    #[tokio::test]
    async fn build_router_serves_root_route() {
        let response = test_router()
            .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
            .await
            .unwrap();

        assert_eq!(response.status(), axum::http::StatusCode::OK);
    }

    #[tokio::test]
    async fn build_router_returns_json_for_unknown_api_paths() {
        let response = test_router()
            .oneshot(
                Request::builder()
                    .uri("/api/unknown")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), axum::http::StatusCode::NOT_FOUND);
        assert!(response.headers()[axum::http::header::CONTENT_TYPE]
            .to_str()
            .unwrap()
            .starts_with("application/json"));
    }

    #[tokio::test]
    async fn build_router_returns_html_for_unknown_non_api_paths() {
        let response = test_router()
            .oneshot(
                Request::builder()
                    .uri("/unknown")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), axum::http::StatusCode::NOT_FOUND);
        assert!(response.headers()[axum::http::header::CONTENT_TYPE]
            .to_str()
            .unwrap()
            .starts_with("text/html"));
    }

    #[tokio::test]
    async fn request_timeout_middleware_returns_request_timeout() {
        let app = Router::new()
            .route(
                "/",
                get(|| async {
                    tokio::time::sleep(Duration::from_millis(100)).await;
                    "completed"
                }),
            )
            .layer(middleware::from_fn_with_state(
                Duration::from_millis(10),
                request_timeout_middleware,
            ));

        let response = app
            .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
            .await
            .unwrap();

        assert_eq!(response.status(), axum::http::StatusCode::REQUEST_TIMEOUT);
    }

    #[tokio::test]
    async fn default_body_limit_rejects_oversized_requests() {
        let app = Router::new()
            .route("/", post(|_: String| async { "completed" }))
            .layer(DefaultBodyLimit::max(4));

        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/")
                    .body(Body::from("12345"))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), axum::http::StatusCode::PAYLOAD_TOO_LARGE);
    }

    #[tokio::test]
    async fn build_router_rejects_post_without_json_content_type() {
        let response = test_router()
            .oneshot(
                Request::builder()
                    .uri("/api/alerts/ingest")
                    .method("POST")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(
            response.status(),
            axum::http::StatusCode::UNSUPPORTED_MEDIA_TYPE
        );
    }

    #[tokio::test]
    async fn build_router_rejects_post_with_text_plain_content_type() {
        let response = test_router()
            .oneshot(
                Request::builder()
                    .uri("/api/alerts/ingest")
                    .method("POST")
                    .header("Content-Type", "text/plain")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(
            response.status(),
            axum::http::StatusCode::UNSUPPORTED_MEDIA_TYPE
        );
    }

    #[tokio::test]
    async fn build_router_allows_bodyless_config_reload_past_content_type_check() {
        let response = test_router()
            .oneshot(
                Request::builder()
                    .uri("/api/config/reload")
                    .method("POST")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        // Auth middleware rejects the unauthenticated call; it must not be rejected
        // earlier with 415 by the content-type middleware.
        assert_eq!(response.status(), axum::http::StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn profiling_profile_endpoint_uses_request_body() {
        // Submitting valid values should reach the handler (not use hard-coded zeros).
        let body = serde_json::json!({
            "label": "ci-run",
            "duration_secs": 30,
            "sample_rate_hz": 50
        })
        .to_string();

        let response = test_router()
            .oneshot(
                Request::builder()
                    .uri("/api/v1/profiling/profile")
                    .method("POST")
                    .header("Content-Type", "application/json")
                    .body(Body::from(body))
                    .unwrap(),
            )
            .await
            .unwrap();

        // Handler processes the real payload and returns 200.
        assert_eq!(response.status(), axum::http::StatusCode::OK);
    }

    #[tokio::test]
    async fn profiling_profile_endpoint_rejects_invalid_body() {
        // duration_secs: 0 is invalid per ProfileTriggerRequest::validate.
        let body = serde_json::json!({
            "label": "bad",
            "duration_secs": 0,
            "sample_rate_hz": 50
        })
        .to_string();

        let response = test_router()
            .oneshot(
                Request::builder()
                    .uri("/api/v1/profiling/profile")
                    .method("POST")
                    .header("Content-Type", "application/json")
                    .body(Body::from(body))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), axum::http::StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn profiling_benchmark_endpoint_uses_request_body() {
        // Empty samples array should be rejected (service validates >= 1 sample).
        let body = serde_json::json!({
            "contract_id": "my-contract",
            "benchmark_name": "smoke",
            "samples": []
        })
        .to_string();

        let response = test_router()
            .oneshot(
                Request::builder()
                    .uri("/api/v1/profiling/contracts/benchmark")
                    .method("POST")
                    .header("Content-Type", "application/json")
                    .body(Body::from(body))
                    .unwrap(),
            )
            .await
            .unwrap();

        // Service rejects empty samples with 400 Bad Request.
        assert_eq!(response.status(), axum::http::StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn build_router_protects_admin_user_mutations() {
        for uri in [
            "/api/v1/admin/users/suspend",
            "/api/v1/admin/roles/revoke",
            "/api/v1/admin/users/42/role",
        ] {
            let response = test_router()
                .oneshot(
                    Request::builder()
                        .uri(uri)
                        .method("POST")
                        .header("Content-Type", "application/json")
                        .body(Body::from("{}"))
                        .unwrap(),
                )
                .await
                .unwrap();

            assert_eq!(
                response.status(),
                axum::http::StatusCode::UNAUTHORIZED,
                "route {uri} must require admin auth"
            );
        }
    }
}
