use axum::{
    body::Body,
    http::{header, HeaderName, HeaderValue, Request},
    middleware::Next,
    response::{IntoResponse, Response},
};
use tracing::Instrument;
use uuid::Uuid;

pub const REQUEST_ID_HEADER: &str = "x-request-id";

#[derive(Clone, Debug)]
pub struct RequestId(pub String);

/// Middleware that generates or propagates a unique Request ID for each incoming HTTP request.
///
/// It ensures that:
/// 1. An X-Request-ID header exists on the incoming request. If not, it generates a new UUID.
/// 2. The Request ID is stored in request Extensions so other handlers/middlewares can access it.
/// 3. The request processing is wrapped in a tracing span tagged with request_id.
/// 4. The response contains the X-Request-ID header.
pub async fn request_id_middleware(mut request: Request<Body>, next: Next) -> impl IntoResponse {
    let header_name = HeaderName::from_static(REQUEST_ID_HEADER);

    let request_id = request
        .headers()
        .get(&header_name)
        .and_then(|val| val.to_str().ok())
        .map(|s| s.to_string())
        .unwrap_or_else(|| Uuid::new_v4().to_string());

    let header_val =
        HeaderValue::from_str(&request_id).unwrap_or_else(|_| HeaderValue::from_static(""));
    request
        .headers_mut()
        .insert(header_name.clone(), header_val.clone());

    request
        .extensions_mut()
        .insert(RequestId(request_id.clone()));

    let span = tracing::info_span!("request", request_id = %request_id);

    let mut response = async move { next.run(request).await }
        .instrument(span)
        .await
        .into_response();

    response.headers_mut().insert(header_name, header_val);

    inject_request_id(response, &request_id).await
}

/// Upper bound for error bodies that are buffered to inject the request id.
const MAX_ERROR_BODY_BYTES: usize = 64 * 1024;

/// Helper to check if a Content-Type header value is a JSON media type
/// (`application/json` or `application/problem+json`), matched exactly after
/// splitting off any parameters (e.g. `; charset=utf-8`).
///
/// A plain `starts_with` check wrongly treats values such as
/// `application/jsonfoo` as JSON (buffering an error body for no reason) and
/// misses case variants like `Application/JSON`, which then skip request-id
/// injection. Splitting on `;` and comparing the media type
/// case-insensitively avoids both, mirroring the strict Content-Type check in
/// `middleware/content_type.rs`.
fn is_json_media_type(value: &str) -> bool {
    let media_type = value.split(';').next().unwrap_or("").trim();
    media_type.eq_ignore_ascii_case("application/json")
        || media_type.eq_ignore_ascii_case("application/problem+json")
}

/// For 4xx/5xx JSON responses carrying the shared error shape, fill in the
/// `request_id` field so clients can correlate the failure. Bodies that are
/// not JSON objects with `code` and `message` are passed through unchanged.
async fn inject_request_id(response: Response, request_id: &str) -> Response {
    let is_error = response.status().is_client_error() || response.status().is_server_error();
    let is_json = response
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .map(is_json_media_type)
        .unwrap_or(false);
    if !is_error || !is_json {
        return response;
    }

    let (mut parts, body) = response.into_parts();
    let bytes = match axum::body::to_bytes(body, MAX_ERROR_BODY_BYTES).await {
        Ok(b) => b,
        // Body exceeded the cap or failed to read; nothing sensible to return.
        Err(_) => return Response::from_parts(parts, Body::empty()),
    };

    let patched = serde_json::from_slice::<serde_json::Value>(&bytes)
        .ok()
        .and_then(|mut v| {
            let obj = v.as_object_mut()?;
            if obj.contains_key("code")
                && obj.contains_key("message")
                && !obj.contains_key("request_id")
            {
                obj.insert(
                    "request_id".to_string(),
                    serde_json::Value::String(request_id.to_string()),
                );
                serde_json::to_vec(&v).ok()
            } else {
                None
            }
        });

    match patched {
        Some(new_bytes) => {
            parts.headers.remove(header::CONTENT_LENGTH);
            Response::from_parts(parts, Body::from(new_bytes))
        }
        None => Response::from_parts(parts, Body::from(bytes)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{routing::get, Router};
    use tower::ServiceExt;

    #[test]
    fn test_is_json_media_type_matches_json_media_types_exactly() {
        // Exact matches, with parameters and case variants.
        assert!(is_json_media_type("application/json"));
        assert!(is_json_media_type("application/json; charset=utf-8"));
        assert!(is_json_media_type("APPLICATION/JSON"));
        assert!(is_json_media_type("Application/Json ; charset=UTF-8"));
        assert!(is_json_media_type("application/problem+json"));
        assert!(is_json_media_type("application/problem+json; charset=utf-8"));
    }

    #[test]
    fn test_is_json_media_type_rejects_prefix_lookalikes() {
        // A starts_with check would accept these as JSON.
        assert!(!is_json_media_type("application/jsonfoo"));
        assert!(!is_json_media_type("application/json5"));
        assert!(!is_json_media_type("application/problem+jsonx"));
        assert!(!is_json_media_type("application/json-patch+json"));
        assert!(!is_json_media_type("text/plain"));
        assert!(!is_json_media_type(""));
    }

    #[tokio::test]
    async fn test_request_id_middleware_generates_id() {
        let app = Router::new()
            .route(
                "/",
                get(|req: Request<Body>| async move {
                    let req_id = req.extensions().get::<RequestId>().cloned();
                    assert!(req_id.is_some());
                    "OK"
                }),
            )
            .layer(axum::middleware::from_fn(request_id_middleware));

        let response = app
            .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
            .await
            .unwrap();

        assert!(response.headers().contains_key(REQUEST_ID_HEADER));
        let header_val = response
            .headers()
            .get(REQUEST_ID_HEADER)
            .unwrap()
            .to_str()
            .unwrap();
        assert!(Uuid::parse_str(header_val).is_ok());
    }

    #[tokio::test]
    async fn test_request_id_middleware_propagates_existing_id() {
        let existing_id = "test-req-id-12345";
        let app = Router::new()
            .route(
                "/",
                get(move |req: Request<Body>| async move {
                    let req_id = req.extensions().get::<RequestId>().cloned().unwrap();
                    assert_eq!(req_id.0, existing_id);
                    "OK"
                }),
            )
            .layer(axum::middleware::from_fn(request_id_middleware));

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/")
                    .header(REQUEST_ID_HEADER, existing_id)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(
            response
                .headers()
                .get(REQUEST_ID_HEADER)
                .unwrap()
                .to_str()
                .unwrap(),
            existing_id
        );
    }

    fn error_json_app(content_type: &'static str) -> Router {
        use axum::http::StatusCode;
        use axum::response::IntoResponse;

        async fn error_handler(content_type: &'static str) -> axum::response::Response {
            let body = serde_json::json!({"code": "not_found", "message": "missing"});
            let mut response = (StatusCode::NOT_FOUND, axum::Json(body)).into_response();
            response.headers_mut().insert(
                axum::http::header::CONTENT_TYPE,
                axum::http::HeaderValue::from_static(content_type),
            );
            response
        }

        Router::new()
            .route(
                "/error",
                get(move || error_handler(content_type)),
            )
            .layer(axum::middleware::from_fn(request_id_middleware))
    }

    async fn error_body_with_content_type(content_type: &'static str) -> serde_json::Value {
        let app = error_json_app(content_type);
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/error")
                    .header("x-request-id", "req-123")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        serde_json::from_slice(&bytes).unwrap()
    }

    #[tokio::test]
    async fn test_request_id_injected_into_error_json_with_exact_content_type() {
        for ct in [
            "application/json",
            "application/json; charset=utf-8",
            "APPLICATION/JSON",
        ] {
            let body = error_body_with_content_type(ct).await;
            assert_eq!(body["request_id"], "req-123", "content-type {ct}");
        }
    }

    #[tokio::test]
    async fn test_request_id_not_injected_for_prefix_lookalike_content_type() {
        // `application/jsonfoo` is not a JSON media type; the response body
        // must pass through without the request-id injection buffering it.
        let body = error_body_with_content_type("application/jsonfoo").await;
        assert!(body.get("request_id").is_none());
        assert_eq!(body["code"], "not_found");
    }
}
