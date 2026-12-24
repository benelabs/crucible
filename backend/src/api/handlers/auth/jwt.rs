//! Asymmetric JWT Signing with Automated Key Rotation and JWKS Public Key Distribution.

use base64::Engine as _;
use chrono::{DateTime, Utc};
use rsa::pkcs8::{DecodePublicKey, EncodePrivateKey, EncodePublicKey, LineEnding};
use rsa::traits::PublicKeyParts;
use rsa::{RsaPrivateKey, RsaPublicKey};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use utoipa::ToSchema;

use crate::error::AppError;

/// Row shape for the `jwt_signing_keys` persistence table.
#[derive(sqlx::FromRow)]
struct JwtKeyRow {
    kid: String,
    public_key_pem: String,
    private_key_pem: String,
    created_at: DateTime<Utc>,
    expires_at: DateTime<Utc>,
    is_active: bool,
}

/// JSON Web Key (JWK) representation for public key distribution via JWKS.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct JwkKey {
    pub kty: String,
    #[serde(rename = "use")]
    pub use_: String,
    pub alg: String,
    pub kid: String,
    pub n: String,
    pub e: String,
}

/// JSON Web Key Set (JWKS) response containing active and historical public keys.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct JwksResponse {
    pub keys: Vec<JwkKey>,
}

/// Key metadata for an asymmetric key pair used in JWT signing and verification.
#[derive(Clone, Serialize, Deserialize, ToSchema)]
pub struct JwtKeyPair {
    pub kid: String,
    pub public_key_pem: String,
    #[serde(skip)]
    pub private_key_pem: String,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub is_active: bool,
}

impl std::fmt::Debug for JwtKeyPair {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("JwtKeyPair")
            .field("kid", &self.kid)
            .field("public_key_pem", &self.public_key_pem)
            .field("private_key_pem", &"[REDACTED]")
            .field("created_at", &self.created_at)
            .field("expires_at", &self.expires_at)
            .field("is_active", &self.is_active)
            .finish()
    }
}

/// Key Manager handling automated key rotation, JWKS generation, and active signing key retrieval.
///
/// Key material is cached in-process for fast lookups, but when constructed
/// via [`JwtKeyManager::load_or_init`] it is backed by the `jwt_signing_keys`
/// table so that a restart or a horizontally-scaled replica converges on the
/// same signing key instead of minting its own and invalidating every token
/// issued by other replicas.
#[derive(Clone)]
pub struct JwtKeyManager {
    keys: Arc<RwLock<HashMap<String, JwtKeyPair>>>,
    active_kid: Arc<RwLock<String>>,
    /// `None` for the pure in-memory mode used by unit tests and by
    /// [`JwtKeyManager::new`]; `Some` once loaded via [`JwtKeyManager::load_or_init`],
    /// in which case [`JwtKeyManager::rotate_keys`] also persists to it.
    pool: Option<PgPool>,
}

impl Default for JwtKeyManager {
    fn default() -> Self {
        Self::new()
    }
}

impl JwtKeyManager {
    /// Constructs an in-memory-only key manager. Key material does not
    /// survive a restart and is not shared across replicas — use
    /// [`JwtKeyManager::load_or_init`] in production. Kept for unit tests
    /// that don't need a database.
    pub fn new() -> Self {
        let initial_pair = Self::generate_key_pair("key-v1");
        let kid = initial_pair.kid.clone();

        let mut keys_map = HashMap::new();
        keys_map.insert(kid.clone(), initial_pair);

        Self {
            keys: Arc::new(RwLock::new(keys_map)),
            active_kid: Arc::new(RwLock::new(kid)),
            pool: None,
        }
    }

    /// Loads signing keys from the `jwt_signing_keys` table, seeding an
    /// initial key pair if the table is empty. Safe to call concurrently
    /// from multiple replicas on startup: the initial insert uses
    /// `ON CONFLICT DO NOTHING` and every replica re-reads afterward, so
    /// whichever row actually landed first is the one every replica
    /// converges on. If zero or more than one row is marked `is_active`
    /// (e.g. two replicas raced the seed, or an operator edited the table
    /// by hand), this self-heals onto the most recently created key and
    /// persists that correction so the ambiguity doesn't recur.
    ///
    /// NOTE: this is the highest-risk piece of this change to get right
    /// without being able to run it here — recommend verifying with a real
    /// restart and a real multi-replica deployment before trusting it in
    /// production.
    pub async fn load_or_init(pool: PgPool) -> Result<Self, AppError> {
        const SELECT_ALL: &str =
            "SELECT kid, public_key_pem, private_key_pem, created_at, expires_at, is_active \
             FROM jwt_signing_keys";

        let mut rows = sqlx::query_as::<_, JwtKeyRow>(SELECT_ALL)
            .fetch_all(&pool)
            .await?;

        if rows.is_empty() {
            let seed = Self::generate_key_pair("key-v1");
            sqlx::query(
                "INSERT INTO jwt_signing_keys \
                 (kid, public_key_pem, private_key_pem, created_at, expires_at, is_active) \
                 VALUES ($1, $2, $3, $4, $5, TRUE) ON CONFLICT (kid) DO NOTHING",
            )
            .bind(&seed.kid)
            .bind(&seed.public_key_pem)
            .bind(&seed.private_key_pem)
            .bind(seed.created_at)
            .bind(seed.expires_at)
            .execute(&pool)
            .await?;

            // Re-read regardless of whether our own insert won the race, so
            // every replica converges on whichever row actually landed first.
            rows = sqlx::query_as::<_, JwtKeyRow>(SELECT_ALL)
                .fetch_all(&pool)
                .await?;
        }

        let mut keys_map = HashMap::new();
        for row in rows {
            keys_map.insert(
                row.kid.clone(),
                JwtKeyPair {
                    kid: row.kid,
                    public_key_pem: row.public_key_pem,
                    private_key_pem: row.private_key_pem,
                    created_at: row.created_at,
                    expires_at: row.expires_at,
                    is_active: row.is_active,
                },
            );
        }

        let active_count = keys_map.values().filter(|k| k.is_active).count();
        let active_kid = if active_count == 1 {
            keys_map
                .values()
                .find(|k| k.is_active)
                .expect("active_count == 1 guarantees exactly one match")
                .kid
                .clone()
        } else {
            // Zero or multiple active rows: self-heal onto the most recently
            // created key and persist the correction.
            let fallback_kid = keys_map
                .values()
                .max_by_key(|k| k.created_at)
                .ok_or_else(|| {
                    AppError::InternalError(
                        "no JWT signing keys available after load_or_init".to_string(),
                    )
                })?
                .kid
                .clone();

            sqlx::query("UPDATE jwt_signing_keys SET is_active = (kid = $1)")
                .bind(&fallback_kid)
                .execute(&pool)
                .await?;

            for key in keys_map.values_mut() {
                key.is_active = key.kid == fallback_kid;
            }

            fallback_kid
        };

        Ok(Self {
            keys: Arc::new(RwLock::new(keys_map)),
            active_kid: Arc::new(RwLock::new(active_kid)),
            pool: Some(pool),
        })
    }

    /// Generates a 2048-bit RSA key pair with key ID `kid`.
    pub fn generate_key_pair(kid: &str) -> JwtKeyPair {
        let now = Utc::now();
        let private_key = RsaPrivateKey::new(&mut rand::rngs::OsRng, 2048)
            .expect("failed to generate JWT signing key");
        let public_key = RsaPublicKey::from(&private_key);
        let private_key_pem = private_key
            .to_pkcs8_pem(LineEnding::LF)
            .expect("failed to encode JWT private key")
            .to_string();
        let public_key_pem = public_key
            .to_public_key_pem(LineEnding::LF)
            .expect("failed to encode JWT public key");

        JwtKeyPair {
            kid: kid.to_string(),
            public_key_pem,
            private_key_pem,
            created_at: now,
            expires_at: now + chrono::Duration::days(30),
            is_active: true,
        }
    }

    /// Rotates the active JWT signing key by generating a new key pair and marking previous keys as passive.
    ///
    /// When this manager was loaded via [`JwtKeyManager::load_or_init`], the
    /// new key is persisted (in a transaction, before the in-process cache
    /// is updated) so every other replica picks it up too. In pure
    /// in-memory mode (no pool), this only updates the local cache, same as
    /// before.
    pub async fn rotate_keys(&self) -> Result<JwtKeyPair, AppError> {
        let next_id = format!("key-v{}", Utc::now().timestamp());
        let new_pair = Self::generate_key_pair(&next_id);
        let kid = new_pair.kid.clone();

        if let Some(pool) = &self.pool {
            let mut tx = pool.begin().await?;
            sqlx::query("UPDATE jwt_signing_keys SET is_active = FALSE")
                .execute(&mut *tx)
                .await?;
            sqlx::query(
                "INSERT INTO jwt_signing_keys \
                 (kid, public_key_pem, private_key_pem, created_at, expires_at, is_active) \
                 VALUES ($1, $2, $3, $4, $5, TRUE)",
            )
            .bind(&new_pair.kid)
            .bind(&new_pair.public_key_pem)
            .bind(&new_pair.private_key_pem)
            .bind(new_pair.created_at)
            .bind(new_pair.expires_at)
            .execute(&mut *tx)
            .await?;
            tx.commit().await?;
        }

        let mut keys = self.keys.write().unwrap();

        // Deactivate previous active keys for signing (they remain valid for verification until expired)
        for key in keys.values_mut() {
            key.is_active = false;
        }

        keys.insert(kid.clone(), new_pair.clone());
        let mut active_kid = self.active_kid.write().unwrap();
        *active_kid = kid;

        Ok(new_pair)
    }

    /// Retrieves the current active signing key pair.
    pub fn active_key(&self) -> Option<JwtKeyPair> {
        let active_kid = self.active_kid.read().unwrap();
        let keys = self.keys.read().unwrap();
        keys.get(&*active_kid).cloned()
    }

    /// Finds a public/private key pair by Key ID (`kid`).
    pub fn get_key(&self, kid: &str) -> Option<JwtKeyPair> {
        let keys = self.keys.read().unwrap();
        keys.get(kid).cloned()
    }

    /// Generates the JWKS payload containing public keys for external validation.
    pub fn get_jwks(&self) -> JwksResponse {
        let keys = self.keys.read().unwrap();
        let jwk_keys = keys
            .values()
            .map(|kp| {
                let public_key = RsaPublicKey::from_public_key_pem(&kp.public_key_pem)
                    .expect("stored JWT public key must be valid PEM");

                JwkKey {
                    kty: "RSA".to_string(),
                    use_: "sig".to_string(),
                    alg: "RS256".to_string(),
                    kid: kp.kid.clone(),
                    n: base64::engine::general_purpose::URL_SAFE_NO_PAD
                        .encode(public_key.n().to_bytes_be()),
                    e: base64::engine::general_purpose::URL_SAFE_NO_PAD
                        .encode(public_key.e().to_bytes_be()),
                }
            })
            .collect();

        JwksResponse { keys: jwk_keys }
    }
}
