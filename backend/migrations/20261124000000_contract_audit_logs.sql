-- Add contract_audit_logs table for recording contract deployment, upgrade,
-- and invocation events for compliance and forensics (#1532).
CREATE TABLE IF NOT EXISTS contract_audit_logs (
    id BIGSERIAL PRIMARY KEY,
    contract_id TEXT NOT NULL,
    event_type TEXT NOT NULL CHECK (event_type IN ('deployment', 'upgrade', 'invocation')),
    actor_id TEXT,
    network TEXT NOT NULL DEFAULT 'testnet',
    tx_hash TEXT,
    details JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_contract_audit_logs_contract_created
    ON contract_audit_logs (contract_id, created_at DESC);

CREATE INDEX IF NOT EXISTS idx_contract_audit_logs_event_created
    ON contract_audit_logs (event_type, created_at DESC);

CREATE INDEX IF NOT EXISTS idx_contract_audit_logs_actor_created
    ON contract_audit_logs (actor_id, created_at DESC);
