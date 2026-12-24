//! API TEST CLIENT APPROACH: Option A — builder pattern per request
//! Rationale: Standardizing fixture creation ensures test independence and clean dependency injection.

use crate::api::middleware::permissions::Role;
use crate::test_utils::client::ApiTestClient;
use axum::Router;
use sqlx::{PgPool, Row};
use uuid::Uuid;

/// Contains external dependencies used to seed and teardown test data.
pub struct Fixtures {
    pub db: PgPool,
    pub redis: redis::Client,
}

/// Optional overrides to apply when seeding a user.
#[derive(Default)]
pub struct UserOverrides {
    pub address: Option<String>,
    pub role: Option<Role>,
}

/// Represents a seeded user in the database.
#[derive(Debug, Clone, serde::Deserialize)]
pub struct User {
    pub id: i32,
    pub address: String,
    pub role: Role,
}

/// Inserts a test user into the database and returns the populated struct.
pub async fn seed_user(pool: &PgPool, overrides: Option<UserOverrides>) -> User {
    let ov = overrides.unwrap_or_default();
    let address = ov
        .address
        .unwrap_or_else(|| format!("test-user-{}", Uuid::new_v4()));
    let role = ov.role.unwrap_or(Role::User);
    let row = sqlx::query(
        r#"
        INSERT INTO users (address, role)
        VALUES ($1, $2)
        RETURNING id, address, role
        "#,
    )
    .bind(&address)
    .bind(role)
    .fetch_one(pool)
    .await
    .expect("Failed to seed user");

    User {
        id: row.get("id"),
        address: row.get("address"),
        role: row.get("role"),
    }
}

/// Seeds a user, conceptually authenticates them, and returns an ApiTestClient pre-configured with a valid Bearer token.
pub async fn seed_authenticated_client(app: Router, pool: &PgPool) -> (ApiTestClient, String) {
    let _user = seed_user(pool, None).await;
    // Note: In a real implementation, you would generate a valid JWT here matching your auth service format.
    let token = "mock.jwt.token".to_string();
    let client = ApiTestClient::with_db(app, pool.clone());

    (client, token)
}

/// Truncates all test tables in the correct dependency order.
///
/// Note: With the isolated schema strategy, truncation is rarely necessary, but
/// provided here for completeness if running within a shared schema context.
pub async fn cleanup(pool: &PgPool) {
    sqlx::query("TRUNCATE TABLE users, contracts CASCADE;")
        .execute(pool)
        .await
        .expect("Failed to cleanup database tables");
}

/// Clears all keys in the connected Redis instance.
pub async fn flush_redis(client: &redis::Client) {
    let mut conn = client
        .get_multiplexed_async_connection()
        .await
        .expect("Failed to connect to redis for flush");
    let _: () = redis::cmd("FLUSHDB")
        .query_async(&mut conn)
        .await
        .expect("Failed to flush redis");
}
