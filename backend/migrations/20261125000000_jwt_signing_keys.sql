-- Persist JWT signing keys so a restart or a horizontally-scaled replica
-- converges on the same signing key instead of minting its own in-process
-- key and invalidating every token issued by other replicas (#1443).
--
-- Private key material is stored in plaintext here, matching this table's
-- scope (an internal-only credential rotated automatically, never returned
-- to clients) -- encrypting it at rest would need a separate master-key
-- management story this change does not introduce.
CREATE TABLE IF NOT EXISTS jwt_signing_keys (
    kid TEXT PRIMARY KEY,
    public_key_pem TEXT NOT NULL,
    private_key_pem TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL,
    expires_at TIMESTAMPTZ NOT NULL,
    is_active BOOLEAN NOT NULL DEFAULT FALSE
);

CREATE INDEX IF NOT EXISTS idx_jwt_signing_keys_active
    ON jwt_signing_keys (is_active)
    WHERE is_active;
