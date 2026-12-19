use std::sync::Arc;

use axum::{
    body::Body,
    extract::State,
    http::{header, HeaderValue, Request},
    middleware::Next,
    response::Response,
};
use serde_json::Value;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenApiValidationMode {
    Warn,
    Strict,
}

impl OpenApiValidationMode {
    pub fn from_env() -> Self {
        match std::env::var("OPENAPI_RESPONSE_VALIDATION")
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase()
            .as_str()
        {
            "strict" => Self::Strict,
            _ => Self::Warn,
        }
    }
}

#[derive(Clone, Debug)]
pub struct OpenApiResponseValidator {
    spec: Arc<Value>,
    mode: OpenApiValidationMode,
}

impl OpenApiResponseValidator {
    pub fn new(spec: Value, mode: OpenApiValidationMode) -> Self {
        Self {
            spec: Arc::new(spec),
            mode,
        }
    }

    pub fn from_openapi(openapi: &utoipa::openapi::OpenApi, mode: OpenApiValidationMode) -> Self {
        let value = serde_json::to_value(openapi).unwrap_or(Value::Null);
        Self::new(value, mode)
    }

    pub fn mode(&self) -> OpenApiValidationMode {
        self.mode
    }

    /// Validates a JSON response payload against the matching OpenAPI operation.
    /// Returns a list of contract violations (empty when valid or when no schema is defined).
    pub fn validate_response(
        &self,
        method: &str,
        path: &str,
        status: u16,
        body: &Value,
    ) -> Vec<String> {
        let Some(operation) = self.find_operation(method, path) else {
            return Vec::new();
        };

        let Some(responses) = operation.get("responses").and_then(Value::as_object) else {
            return Vec::new();
        };

        let status_key = status.to_string();
        let Some(resp_obj) = responses
            .get(&status_key)
            .or_else(|| responses.get("default"))
        else {
            return vec![format!(
                "{} {} returned undocumented status {}",
                method.to_ascii_uppercase(),
                path,
                status
            )];
        };

        let Some(schema) = resp_obj
            .get("content")
            .and_then(|c| c.get("application/json"))
            .and_then(|j| j.get("schema"))
        else {
            return Vec::new();
        };

        let mut errors = Vec::new();
        self.validate_value(body, schema, "$", &mut errors);
        errors
    }

    fn find_operation(&self, method: &str, request_path: &str) -> Option<&Value> {
        let paths = self.spec.get("paths")?.as_object()?;
        let method_key = method.to_ascii_lowercase();

        if let Some(item) = paths.get(request_path) {
            if let Some(op) = item.get(&method_key) {
                return Some(op);
            }
        }

        for (template, item) in paths {
            if path_matches_template(template, request_path) {
                if let Some(op) = item.get(&method_key) {
                    return Some(op);
                }
            }
        }
        None
    }

    fn resolve_schema<'a>(&'a self, schema: &'a Value) -> &'a Value {
        if let Some(reference) = schema.get("$ref").and_then(Value::as_str) {
            if let Some(name) = reference.strip_prefix("#/components/schemas/") {
                if let Some(target) = self
                    .spec
                    .get("components")
                    .and_then(|c| c.get("schemas"))
                    .and_then(|s| s.get(name))
                {
                    return self.resolve_schema(target);
                }
            }
        }
        schema
    }

    fn validate_value(
        &self,
        value: &Value,
        raw_schema: &Value,
        pointer: &str,
        errors: &mut Vec<String>,
    ) {
        let schema = self.resolve_schema(raw_schema);

        if value.is_null() {
            if schema.get("nullable").and_then(Value::as_bool) == Some(true) {
                return;
            }
            if let Some(t) = schema.get("type").and_then(Value::as_str) {
                if t != "null" {
                    errors.push(format!("{pointer}: expected {t}, got null"));
                }
            }
            return;
        }

        if let Some(all_of) = schema.get("allOf").and_then(Value::as_array) {
            for sub in all_of {
                self.validate_value(value, sub, pointer, errors);
            }
            return;
        }

        if let Some(one_of) = schema.get("oneOf").and_then(Value::as_array) {
            let matched = one_of.iter().any(|sub| {
                let mut sub_errs = Vec::new();
                self.validate_value(value, sub, pointer, &mut sub_errs);
                sub_errs.is_empty()
            });
            if !matched {
                errors.push(format!("{pointer}: did not match any oneOf schema"));
            }
            return;
        }

        if let Some(expected_type) = schema.get("type").and_then(Value::as_str) {
            match expected_type {
                "string" if !value.is_string() => {
                    errors.push(format!("{pointer}: expected string"));
                }
                "integer" if !(value.is_i64() || value.is_u64()) => {
                    errors.push(format!("{pointer}: expected integer"));
                }
                "number" if !value.is_number() => {
                    errors.push(format!("{pointer}: expected number"));
                }
                "boolean" if !value.is_boolean() => {
                    errors.push(format!("{pointer}: expected boolean"));
                }
                "array" => {
                    if let Some(items) = value.as_array() {
                        if let Some(item_schema) = schema.get("items") {
                            for (idx, item) in items.iter().enumerate() {
                                self.validate_value(
                                    item,
                                    item_schema,
                                    &format!("{pointer}[{idx}]"),
                                    errors,
                                );
                            }
                        }
                    } else {
                        errors.push(format!("{pointer}: expected array"));
                    }
                }
                "object" => {
                    if let Some(obj) = value.as_object() {
                        if let Some(required) = schema.get("required").and_then(Value::as_array) {
                            for req in required.iter().filter_map(Value::as_str) {
                                if !obj.contains_key(req) {
                                    errors.push(format!("{pointer}.{req}: missing required field"));
                                }
                            }
                        }
                        if let Some(props) = schema.get("properties").and_then(Value::as_object) {
                            for (prop_key, prop_schema) in props {
                                if let Some(prop_val) = obj.get(prop_key) {
                                    self.validate_value(
                                        prop_val,
                                        prop_schema,
                                        &format!("{pointer}.{prop_key}"),
                                        errors,
                                    );
                                }
                            }
                        }
                    } else {
                        errors.push(format!("{pointer}: expected object"));
                    }
                }
                _ => {}
            }
        }
    }
}

fn path_matches_template(template: &str, actual: &str) -> bool {
    let t_segs: Vec<&str> = template.trim_matches('/').split('/').collect();
    let a_segs: Vec<&str> = actual.trim_matches('/').split('/').collect();
    if t_segs.len() != a_segs.len() {
        return false;
    }
    t_segs
        .iter()
        .zip(a_segs.iter())
        .all(|(t, a)| (t.starts_with('{') && t.ends_with('}')) || t == a)
}

const MAX_VALIDATION_BODY_BYTES: usize = 512 * 1024;

/// Middleware that validates outgoing JSON responses against the published OpenAPI schema.
pub async fn openapi_response_validation_middleware(
    State(validator): State<Arc<OpenApiResponseValidator>>,
    request: Request<Body>,
    next: Next,
) -> Response {
    let method = request.method().as_str().to_string();
    let path = request.uri().path().to_string();

    let response = next.run(request).await;
    let is_json = response
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .map(|v| v.starts_with("application/json"))
        .unwrap_or(false);
    if !is_json {
        return response;
    }

    let status = response.status().as_u16();
    let (mut parts, body) = response.into_parts();
    let bytes = match axum::body::to_bytes(body, MAX_VALIDATION_BODY_BYTES).await {
        Ok(b) => b,
        Err(_) => return Response::from_parts(parts, Body::empty()),
    };

    if let Ok(json_body) = serde_json::from_slice::<Value>(&bytes) {
        let errors = validator.validate_response(&method, &path, status, &json_body);
        if !errors.is_empty() {
            tracing::warn!(
                method = %method,
                path = %path,
                status,
                violations = ?errors,
                "OpenAPI response contract drift detected"
            );
            if validator.mode() == OpenApiValidationMode::Strict {
                let err_payload = serde_json::json!({
                    "code": "openapi_contract_violation",
                    "message": "Outgoing response violated published OpenAPI schema",
                    "violations": errors,
                });
                let err_bytes = serde_json::to_vec(&err_payload).unwrap_or_default();
                parts.status = axum::http::StatusCode::INTERNAL_SERVER_ERROR;
                parts.headers.remove(header::CONTENT_LENGTH);
                parts.headers.insert(
                    header::HeaderName::from_static("x-openapi-validation"),
                    HeaderValue::from_static("failed"),
                );
                return Response::from_parts(parts, Body::from(err_bytes));
            }
            parts.headers.insert(
                header::HeaderName::from_static("x-openapi-validation"),
                HeaderValue::from_static("drift"),
            );
        }
    }

    Response::from_parts(parts, Body::from(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{routing::get, Json, Router};
    use serde_json::json;
    use tower::ServiceExt;

    fn sample_spec() -> Value {
        json!({
            "openapi": "3.0.3",
            "paths": {
                "/api/v1/items/{id}": {
                    "get": {
                        "responses": {
                            "200": {
                                "content": {
                                    "application/json": {
                                        "schema": { "$ref": "#/components/schemas/Item" }
                                    }
                                }
                            }
                        }
                    }
                }
            },
            "components": {
                "schemas": {
                    "Item": {
                        "type": "object",
                        "required": ["id", "name"],
                        "properties": {
                            "id": { "type": "string" },
                            "name": { "type": "string" },
                            "count": { "type": "integer" }
                        }
                    }
                }
            }
        })
    }

    #[tokio::test]
    async fn validates_matching_response_and_flags_contract_drift() {
        let warn_validator =
            Arc::new(OpenApiResponseValidator::new(sample_spec(), OpenApiValidationMode::Warn));
        let app_valid = Router::new()
            .route(
                "/api/v1/items/{id}",
                get(|| async { Json(json!({ "id": "1", "name": "Widget", "count": 3 })) }),
            )
            .layer(axum::middleware::from_fn_with_state(
                warn_validator.clone(),
                openapi_response_validation_middleware,
            ));

        let ok_res = app_valid
            .oneshot(
                Request::builder()
                    .uri("/api/v1/items/42")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(ok_res.status(), axum::http::StatusCode::OK);
        assert!(ok_res.headers().get("x-openapi-validation").is_none());

        // Missing required `name` and wrong type for `count`
        let strict_validator =
            Arc::new(OpenApiResponseValidator::new(sample_spec(), OpenApiValidationMode::Strict));
        let app_drift = Router::new()
            .route(
                "/api/v1/items/{id}",
                get(|| async { Json(json!({ "id": "1", "count": "not-an-int" })) }),
            )
            .layer(axum::middleware::from_fn_with_state(
                strict_validator,
                openapi_response_validation_middleware,
            ));

        let drift_res = app_drift
            .oneshot(
                Request::builder()
                    .uri("/api/v1/items/42")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(drift_res.status(), axum::http::StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(
            drift_res.headers().get("x-openapi-validation").unwrap(),
            "failed"
        );
    }
}
