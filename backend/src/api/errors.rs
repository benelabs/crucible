//! Standardized error response structures and response helpers for the Crucible API.

use axum::{
    http::{StatusCode, Uri},
    response::{Html, IntoResponse, Response},
    Json,
};
use serde::Serialize;

/// Standardized JSON error response returned by middlewares and fallbacks.
#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub code: String,
    pub message: String,
    pub timestamp: String,
}

/// Create a standardized axum JSON response with a timestamp.
pub fn make_error_response(status: StatusCode, code: &str, message: &str) -> Response {
    (
        status,
        Json(ErrorResponse {
            code: code.to_string(),
            message: message.to_string(),
            timestamp: chrono::Utc::now().to_rfc3339(),
        }),
    )
        .into_response()
}

/// Return JSON errors for API paths and an HTML page for unmatched browser paths.
pub async fn api_fallback(uri: Uri) -> Response {
    if uri.path() == "/api" || uri.path().starts_with("/api/") {
        make_error_response(
            StatusCode::NOT_FOUND,
            "not_found",
            "The requested resource was not found",
        )
    } else {
        (
            StatusCode::NOT_FOUND,
            Html("<!doctype html><html><body><h1>404 Not Found</h1></body></html>"),
        )
            .into_response()
    }
}
