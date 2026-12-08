//! Regression tests for #1386: the escrow contract template served by
//! `GET /api/v1/contracts/templates` must not `unwrap()` contract storage.
//! A `release`/`refund` call on an escrow that was never created used to
//! panic inside the contract; it must now fail with a clear error.

use axum::{
    body::Body,
    http::{Request, StatusCode},
    routing::get,
    Router,
};
use backend::api::handlers::contracts::get_templates;
use serde_json::Value;

async fn templates() -> Vec<Value> {
    let app = Router::new().route("/api/v1/contracts/templates", get(get_templates));
    let response = app
        .oneshot(
            Request::get("/api/v1/contracts/templates")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let json: Value = serde_json::from_slice(&body).unwrap();
    json["data"].as_array().unwrap().clone()
}

fn escrow_source(templates: &[Value]) -> String {
    templates
        .iter()
        .find(|t| t["id"] == "escrow")
        .map(|t| t["sourceCode"].as_str().unwrap().to_string())
        .unwrap()
}

#[tokio::test]
async fn escrow_template_reads_arbiter_without_unwrap() {
    let source = escrow_source(&templates().await);
    // The old template read instance storage with .unwrap(), so a release or
    // refund before create_escrow panicked the contract (#1386).
    assert!(
        !source.contains(".unwrap()"),
        "the escrow template must not unwrap() contract storage reads"
    );
}

#[tokio::test]
async fn escrow_template_refuses_an_uninitialized_escrow() {
    let source = escrow_source(&templates().await);
    // The arbiter is read as an Option and a missing key fails with a clear
    // error instead of a panic.
    assert!(
        source.contains("Option<Address>"),
        "the arbiter must be read as an Option<Address>"
    );
    assert!(
        source.contains("escrow not initialized"),
        "a missing arbiter must fail with 'escrow not initialized'"
    );
    // The authorization check must still be there for the initialized case.
    assert!(
        source.contains("unauthorized arbiter"),
        "the unauthorized-arbiter check must stay"
    );
}

#[tokio::test]
async fn escrow_template_still_creates_and_checks_status() {
    let source = escrow_source(&templates().await);
    // The template keeps its shape: create_escrow stores the parties and the
    // amount, and release/refund still move the status.
    for needle in [
        "pub fn create_escrow",
        "pub fn release",
        "pub fn refund",
        "require_auth",
    ] {
        assert!(source.contains(needle), "the template must keep {needle}");
    }
}
