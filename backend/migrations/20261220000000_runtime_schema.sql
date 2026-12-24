-- Complete the persisted schema previously created by runtime helpers.

ALTER TYPE user_role ADD VALUE IF NOT EXISTS 'developer';
ALTER TYPE user_role ADD VALUE IF NOT EXISTS 'auditor';
ALTER TYPE user_role ADD VALUE IF NOT EXISTS 'viewer';

CREATE TABLE feature_flags (
    key         TEXT PRIMARY KEY,
    enabled     BOOLEAN NOT NULL DEFAULT FALSE,
    description TEXT NOT NULL DEFAULT '',
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE cache_metrics (
    id UUID PRIMARY KEY,
    namespace TEXT NOT NULL,
    cache_key TEXT NOT NULL,
    operation TEXT NOT NULL,
    hit BOOLEAN,
    latency_ms BIGINT NOT NULL CHECK (latency_ms >= 0),
    payload_bytes BIGINT CHECK (payload_bytes >= 0),
    recorded_at TIMESTAMPTZ NOT NULL,
    metadata JSONB NOT NULL DEFAULT '{}'::jsonb
);

CREATE INDEX idx_cache_metrics_namespace_time
    ON cache_metrics(namespace, recorded_at DESC);
CREATE INDEX idx_cache_metrics_operation_time
    ON cache_metrics(operation, recorded_at DESC);

CREATE TABLE indexed_ledger_headers (
    sequence BIGINT PRIMARY KEY,
    block_hash TEXT NOT NULL,
    parent_hash TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_indexed_ledger_headers_hash
    ON indexed_ledger_headers(block_hash);

CREATE TABLE backups (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    status TEXT NOT NULL DEFAULT 'pending',
    file_path TEXT,
    size_bytes BIGINT,
    error_message TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_backups_created_at ON backups(created_at DESC);
