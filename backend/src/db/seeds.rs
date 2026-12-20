//! Database seed utilities for development and testing environments.
//!
//! This module provides functions to populate the database with well-known
//! baseline data so that the application can be exercised without manual
//! setup. Seeds are idempotent – running them multiple times is safe.
//!
//! # Example
//! ```rust,no_run
//! use sqlx::PgPool;
//! use backend::db::seeds::run_all;
//!
//! # async fn example(pool: &PgPool) -> anyhow::Result<()> {
//! run_all(pool).await?;
//! # Ok(())
//! # }
//! ```

#![allow(dead_code)]

use chrono::Utc;
use sqlx::PgPool;
use thiserror::Error;
use tracing::{info, warn};

// ---------------------------------------------------------------------------
// Error type
// ---------------------------------------------------------------------------

/// Errors that can occur while seeding the database.
#[derive(Debug, Error)]
pub enum SeedError {
    /// A SQLx database error occurred.
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),

    /// A seed step failed for a domain-specific reason.
    #[error("Seed step failed ({step}): {reason}")]
    StepFailed {
        /// Name of the seed step that failed.
        step: String,
        /// Human-readable reason.
        reason: String,
    },
    /// Multiple seed errors collected while running multiple steps.
    #[error("Multiple seed errors: {0:?}")]
    Multiple(Vec<SeedError>),
}

// ---------------------------------------------------------------------------
// Seed data definitions
// ---------------------------------------------------------------------------

/// A minimal user record used for seeding.
#[derive(Debug, Clone)]
pub struct SeedUser {
    pub address: String,
    pub role: &'static str,
}

/// A minimal feature-flag record used for seeding.
#[derive(Debug, Clone)]
pub struct SeedFlag {
    pub key: String,
    pub enabled: bool,
    pub description: String,
}

fn default_users() -> Vec<SeedUser> {
    vec![
        SeedUser {
            address: "seed-admin".to_string(),
            role: "admin",
        },
        SeedUser {
            address: "seed-dev".to_string(),
            role: "developer",
        },
    ]
}

fn default_flags() -> Vec<SeedFlag> {
    vec![
        SeedFlag {
            key: "new_dashboard".to_string(),
            enabled: false,
            description: "Enable the redesigned dashboard UI".to_string(),
        },
        SeedFlag {
            key: "beta_api".to_string(),
            enabled: true,
            description: "Expose beta API endpoints".to_string(),
        },
    ]
}

// ---------------------------------------------------------------------------
// Individual seed steps
// ---------------------------------------------------------------------------

/// Insert development users into the migrated `users` table.
///
/// # Errors
/// Returns [`SeedError::Database`] if the query fails.
pub async fn seed_users(pool: &PgPool) -> Result<usize, SeedError> {
    let users = default_users();
    let mut inserted = 0usize;

    for user in &users {
        let rows = sqlx::query(
            r#"
            INSERT INTO users (address, role)
            VALUES ($1, $2::user_role)
            ON CONFLICT (address) DO NOTHING
            "#,
        )
        .bind(&user.address)
        .bind(user.role)
        .execute(pool)
        .await?
        .rows_affected();

        if rows > 0 {
            inserted += 1;
            info!(address = %user.address, role = user.role, "Seeded user");
        } else {
            warn!(address = %user.address, "User already exists – skipping");
        }
    }

    info!(count = inserted, "seed_users complete");
    Ok(inserted)
}

/// Insert development feature flags into the migrated table.
///
/// # Errors
/// Returns [`SeedError::Database`] if the query fails.
pub async fn seed_feature_flags(pool: &PgPool) -> Result<usize, SeedError> {
    let flags = default_flags();
    let mut inserted = 0usize;

    for flag in &flags {
        let rows = sqlx::query(
            r#"
            INSERT INTO feature_flags (key, enabled, description, updated_at)
            VALUES ($1, $2, $3, $4)
            ON CONFLICT DO NOTHING
            "#,
        )
        .bind(&flag.key)
        .bind(flag.enabled)
        .bind(&flag.description)
        .bind(Utc::now())
        .execute(pool)
        .await?
        .rows_affected();

        if rows > 0 {
            inserted += 1;
            info!(key = %flag.key, enabled = flag.enabled, "Seeded feature flag");
        } else {
            warn!(key = %flag.key, "Feature flag already exists – skipping");
        }
    }

    info!(count = inserted, "seed_feature_flags complete");
    Ok(inserted)
}

// ---------------------------------------------------------------------------
// Orchestrator
// ---------------------------------------------------------------------------

/// Run all seed steps in order.
///
/// Each step is idempotent. A failure in one step does **not** abort the
/// remaining steps – all errors are collected and returned together.
///
/// # Errors
/// Returns the first [`SeedError`] encountered, if any.
pub async fn run_all(pool: &PgPool) -> Result<(), SeedError> {
    info!("Starting database seed");
    // Run each step and collect errors so one failing step doesn't abort the rest.
    let mut errors: Vec<SeedError> = Vec::new();

    if let Err(e) = seed_users(pool).await {
        errors.push(SeedError::StepFailed {
            step: "seed_users".to_string(),
            reason: e.to_string(),
        });
    }

    if let Err(e) = seed_feature_flags(pool).await {
        errors.push(SeedError::StepFailed {
            step: "seed_feature_flags".to_string(),
            reason: e.to_string(),
        });
    }

    if errors.is_empty() {
        info!("Database seed complete");
        Ok(())
    } else if errors.len() == 1 {
        Err(errors.remove(0))
    } else {
        Err(SeedError::Multiple(errors))
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    // Unit tests that do not require a live database.

    #[test]
    fn test_default_users_are_valid() {
        let users = default_users();
        assert!(!users.is_empty());
        for u in &users {
            assert!(!u.address.is_empty());
            assert!(matches!(
                u.role,
                "admin" | "developer" | "auditor" | "viewer" | "user" | "guest"
            ));
        }
    }

    #[test]
    fn test_default_flags_are_valid() {
        let flags = default_flags();
        assert!(!flags.is_empty());
        for f in &flags {
            assert!(!f.key.is_empty());
            assert!(!f.description.is_empty());
        }
    }

    #[test]
    fn test_seed_error_display() {
        let err = SeedError::StepFailed {
            step: "seed_users".to_string(),
            reason: "connection refused".to_string(),
        };
        let msg = err.to_string();
        assert!(msg.contains("seed_users"));
        assert!(msg.contains("connection refused"));
    }

    #[test]
    fn test_default_user_addresses_are_deterministic() {
        let a = default_users();
        let b = default_users();
        for (u1, u2) in a.iter().zip(b.iter()) {
            assert_eq!(u1.address, u2.address);
        }
    }

    #[test]
    fn test_no_duplicate_user_addresses() {
        let users = default_users();
        let mut addresses: Vec<&str> = users.iter().map(|u| u.address.as_str()).collect();
        addresses.sort_unstable();
        addresses.dedup();
        assert_eq!(addresses.len(), users.len());
    }

    #[test]
    fn test_no_duplicate_flag_keys() {
        let flags = default_flags();
        let mut keys: Vec<&str> = flags.iter().map(|f| f.key.as_str()).collect();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), flags.len());
    }
}
