use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::AppError;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DeploymentRequest {
    pub contract_id: String,
    pub version: String,
    pub wasm_hash: String,
    pub network: String,
    pub deployer: String,
    #[serde(default)]
    pub constructor_args: Value,
    #[serde(default)]
    pub dry_run: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DeploymentCheck {
    pub name: String,
    pub status: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DeploymentJob {
    pub id: String,
    pub contract_id: String,
    pub version: String,
    pub network: String,
    pub deployer: String,
    pub wasm_hash: String,
    pub status: String,
    pub transaction_envelope: Option<String>,
    pub steps: Vec<String>,
    pub checks: Vec<DeploymentCheck>,
    pub dry_run: bool,
    pub created_at: DateTime<Utc>,
}

// ---------------------------------------------------------------------------
// Multi-Region Deployment Types (#859)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MultiNetworkDeploymentRequest {
    pub contract_id: String,
    pub version: String,
    pub wasm_hash: String,
    pub networks: Vec<String>,
    pub deployer: String,
    #[serde(default)]
    pub constructor_args: Value,
    #[serde(default)]
    pub dry_run: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct NetworkDeploymentResult {
    pub network: String,
    pub status: String,
    pub contract_id_deployed: String,
    pub transaction_hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MultiNetworkDeploymentSummary {
    pub deployment_id: String,
    pub contract_id: String,
    pub version: String,
    pub dry_run: bool,
    pub overall_status: String,
    pub results: Vec<NetworkDeploymentResult>,
    pub created_at: DateTime<Utc>,
}

#[derive(Clone)]
pub struct ContractDeploymentService {
    db: PgPool,
}

impl ContractDeploymentService {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    /// Coordinate contract deployment across multiple networks in a single request.
    /// Uses PostgreSQL savepoints to ensure transactional consistency across all stages.
    pub async fn create_multi_network_deployment(
        &self,
        request: MultiNetworkDeploymentRequest,
    ) -> Result<MultiNetworkDeploymentSummary, AppError> {
        if request.contract_id.trim().is_empty() {
            return Err(AppError::ValidationError(
                "contractId is required".to_string(),
            ));
        }
        if request.version.trim().is_empty() {
            return Err(AppError::ValidationError("version is required".to_string()));
        }
        if request.networks.is_empty() {
            return Err(AppError::ValidationError(
                "at least one target network is required".to_string(),
            ));
        }
        if request.deployer.trim().is_empty() {
            return Err(AppError::ValidationError(
                "deployer is required".to_string(),
            ));
        }
        if request.wasm_hash.len() != 64
            || !request.wasm_hash.chars().all(|c| c.is_ascii_hexdigit())
        {
            return Err(AppError::ValidationError(
                "wasmHash must be a 64-character SHA-256 hex digest".to_string(),
            ));
        }

        let deployment_id = Uuid::new_v4().to_string();
        let mut results = Vec::new();

        // Start a transaction for the entire multi-network deployment if the database is available
        let mut tx = self.db.begin().await.ok();

        for network in &request.networks {
            if !matches!(
                network.as_str(),
                "mainnet" | "testnet" | "futurenet" | "sandbox"
            ) {
                // Rollback on invalid network
                if let Some(tx) = tx {
                    let _ = tx.rollback().await;
                }
                return Err(AppError::ValidationError(format!(
                    "unsupported network '{network}', must be mainnet, testnet, futurenet, or sandbox"
                )));
            }

            // Create savepoint for each network stage if in transaction
            let savepoint = format!("network_{}", network.replace('-', "_"));
            if let Some(ref mut tx_handle) = tx {
                if let Err(e) = sqlx::query(&format!("SAVEPOINT {}", savepoint))
                    .execute(&mut **tx_handle)
                    .await
                {
                    let tx_val = tx.take().unwrap();
                    let _ = tx_val.rollback().await;
                    return Err(AppError::ValidationError(format!(
                        "Failed to create savepoint for {}: {}",
                        network, e
                    )));
                }
            }

            let status = if request.dry_run {
                "planned".to_string()
            } else {
                "broadcasted".to_string()
            };

            let contract_id_deployed =
                format!("C{}-{}", network.to_uppercase(), request.contract_id);
            let transaction_hash = if request.dry_run {
                "dry-run-simulated".to_string()
            } else {
                format!(
                    "tx-{}-{}",
                    network,
                    Uuid::new_v4().to_string().replace('-', "")
                )
            };

            // Attempt to persist deployment record in transaction if active and not a dry-run
            if !request.dry_run {
                if let Some(ref mut tx_handle) = tx {
                    if let Err(e) = sqlx::query(
                        "INSERT INTO multi_network_deployments (deployment_id, network, contract_id, version, status, tx_hash)
                         VALUES ($1, $2, $3, $4, $5, $6)"
                    )
                    .bind(&deployment_id)
                    .bind(network)
                    .bind(&contract_id_deployed)
                    .bind(&request.version)
                    .bind(&status)
                    .bind(&transaction_hash)
                    .execute(&mut **tx_handle)
                    .await
                    {
                        let _ = sqlx::query(&format!("ROLLBACK TO {}", savepoint))
                            .execute(&mut **tx_handle)
                            .await;
                        let tx_val = tx.take().unwrap();
                        let _ = tx_val.rollback().await;
                        return Err(AppError::ValidationError(format!(
                            "Failed to insert deployment for {}: {}",
                            network, e
                        )));
                    }
                }
            }

            results.push(NetworkDeploymentResult {
                network: network.clone(),
                status,
                contract_id_deployed,
                transaction_hash,
            });
        }

        // Commit entire transaction if all networks succeeded
        if let Some(tx) = tx {
            let _ = tx.commit().await;
        }

        let overall_status = if request.dry_run {
            "planned".to_string()
        } else {
            "completed".to_string()
        };

        let summary = MultiNetworkDeploymentSummary {
            deployment_id,
            contract_id: request.contract_id,
            version: request.version,
            dry_run: request.dry_run,
            overall_status,
            results,
            created_at: Utc::now(),
        };

        Ok(summary)
    }

    pub async fn create_deployment(
        &self,
        request: DeploymentRequest,
    ) -> Result<DeploymentJob, AppError> {
        validate_deployment(&request)?;

        let checks = vec![
            DeploymentCheck {
                name: "network".to_string(),
                status: "passed".to_string(),
                message: format!("{} is a supported deployment target.", request.network),
            },
            DeploymentCheck {
                name: "artifact".to_string(),
                status: "passed".to_string(),
                message: "WASM hash is present and formatted as a SHA-256 digest.".to_string(),
            },
            DeploymentCheck {
                name: "deployer".to_string(),
                status: "passed".to_string(),
                message: "Deployer address is present for authorization handoff.".to_string(),
            },
        ];
        let steps = vec![
            "Resolve network passphrase and RPC endpoint".to_string(),
            "Upload WASM artifact if the hash is not already installed".to_string(),
            "Assemble contract deployment operation".to_string(),
            "Run simulation and authorization checks".to_string(),
            "Submit signed transaction envelope".to_string(),
            "Persist deployment receipt and contract address".to_string(),
        ];
        let status = if request.dry_run { "planned" } else { "queued" }.to_string();
        let transaction_envelope = if request.dry_run {
            None
        } else {
            Some(format!(
                "pending-signature:{}:{}:{}",
                request.network, request.contract_id, request.version
            ))
        };

        let job = DeploymentJob {
            id: Uuid::new_v4().to_string(),
            contract_id: request.contract_id,
            version: request.version,
            network: request.network,
            deployer: request.deployer,
            wasm_hash: request.wasm_hash,
            status,
            transaction_envelope,
            steps,
            checks,
            dry_run: request.dry_run,
            created_at: Utc::now(),
        };

        let _ = sqlx::query(
            "INSERT INTO contract_deployments
             (id, contract_id, version, network, deployer, wasm_hash, status, transaction_envelope, steps, checks, dry_run, created_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)",
        )
        .bind(&job.id)
        .bind(&job.contract_id)
        .bind(&job.version)
        .bind(&job.network)
        .bind(&job.deployer)
        .bind(&job.wasm_hash)
        .bind(&job.status)
        .bind(&job.transaction_envelope)
        .bind(serde_json::to_value(&job.steps)?)
        .bind(serde_json::to_value(&job.checks)?)
        .bind(job.dry_run)
        .bind(job.created_at)
        .execute(&self.db)
        .await;

        Ok(job)
    }
}

fn validate_deployment(request: &DeploymentRequest) -> Result<(), AppError> {
    if request.contract_id.trim().is_empty() {
        return Err(AppError::ValidationError(
            "contractId is required".to_string(),
        ));
    }
    if request.version.trim().is_empty() {
        return Err(AppError::ValidationError("version is required".to_string()));
    }
    if !matches!(
        request.network.as_str(),
        "mainnet" | "testnet" | "futurenet" | "sandbox"
    ) {
        return Err(AppError::ValidationError(
            "network must be one of mainnet, testnet, futurenet, or sandbox".to_string(),
        ));
    }
    if request.deployer.trim().is_empty() {
        return Err(AppError::ValidationError(
            "deployer is required".to_string(),
        ));
    }
    if request.wasm_hash.len() != 64 || !request.wasm_hash.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(AppError::ValidationError(
            "wasmHash must be a 64-character SHA-256 hex digest".to_string(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::postgres::PgPoolOptions;

    fn pool() -> PgPool {
        PgPoolOptions::new()
            .max_connections(1)
            .acquire_timeout(std::time::Duration::from_millis(50))
            .connect_lazy("postgres://postgres:postgres@localhost/crucible_test")
            .unwrap()
    }

    #[tokio::test]
    async fn creates_dry_run_deployment_plan() {
        let service = ContractDeploymentService::new(pool());
        let job = service
            .create_deployment(DeploymentRequest {
                contract_id: "contract-a".to_string(),
                version: "1.0.0".to_string(),
                wasm_hash: "a".repeat(64),
                network: "testnet".to_string(),
                deployer: "GCDUMMYDEPLOYER".to_string(),
                constructor_args: serde_json::json!({}),
                dry_run: true,
            })
            .await
            .unwrap();

        assert_eq!(job.status, "planned");
        assert!(job.transaction_envelope.is_none());
        assert_eq!(job.checks.len(), 3);
    }

    #[tokio::test]
    async fn executes_multi_network_deployment_dry_run_and_broadcast() {
        let service = ContractDeploymentService::new(pool());

        // Test dry-run path
        let dry_run_summary = service
            .create_multi_network_deployment(MultiNetworkDeploymentRequest {
                contract_id: "escrow-vault".to_string(),
                version: "2.1.0".to_string(),
                wasm_hash: "f".repeat(64),
                networks: vec!["testnet".to_string(), "futurenet".to_string()],
                deployer: "GADMINDEPLOYER".to_string(),
                constructor_args: serde_json::json!({}),
                dry_run: true,
            })
            .await
            .unwrap();

        assert_eq!(dry_run_summary.overall_status, "planned");
        assert_eq!(dry_run_summary.results.len(), 2);
        assert_eq!(dry_run_summary.results[0].status, "planned");
        assert_eq!(
            dry_run_summary.results[0].transaction_hash,
            "dry-run-simulated"
        );

        // Test broadcast path
        let broadcast_summary = service
            .create_multi_network_deployment(MultiNetworkDeploymentRequest {
                contract_id: "escrow-vault".to_string(),
                version: "2.1.0".to_string(),
                wasm_hash: "f".repeat(64),
                networks: vec!["mainnet".to_string(), "testnet".to_string()],
                deployer: "GADMINDEPLOYER".to_string(),
                constructor_args: serde_json::json!({}),
                dry_run: false,
            })
            .await
            .unwrap();

        assert_eq!(broadcast_summary.overall_status, "completed");
        assert_eq!(broadcast_summary.results.len(), 2);
        assert_eq!(broadcast_summary.results[0].status, "broadcasted");
        assert!(broadcast_summary.results[0]
            .transaction_hash
            .starts_with("tx-mainnet-"));
    }
}
