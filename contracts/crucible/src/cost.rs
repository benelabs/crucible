//! Helpers for measuring and reporting contract execution costs.
//! Cost reports for measured Soroban contract calls.
//!
//! The direct `soroban-env-host` dependency is restricted to the `std` feature:
//! host-only checkpoint, authorization, and event-topic helpers need SDK 28
//! host types (`Host`, `storage::AccessType`, `AuthorizationManager`, `Compare`)
//! that `soroban-sdk` does not re-export. No-std WASM builds do not use them.

/// Fee breakdown returned by the Soroban host.
/// Mirrors the fields previously exposed by `soroban_env_host::FeeEstimate`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeeEstimate {
    pub total: i64,
    pub instructions: i64,
    pub disk_read_entries: i64,
    pub write_entries: i64,
    pub disk_read_bytes: i64,
    pub write_bytes: i64,
    pub contract_events: i64,
    pub persistent_entry_rent: i64,
    pub temporary_entry_rent: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CostReport {
    instructions: u64,
    memory: u64,
    fee_stroops: Option<i128>,
}

impl std::fmt::Display for CostReport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let instructions_str = format_with_commas(self.instructions);
        let memory_str = format_with_commas(self.memory);
        let fee_str = format!("{} str", self.fee_stroops());
        let source = if self.uses_sdk_fee_estimate() {
            "SDK"
        } else {
            "heuristic"
        };
        writeln!(f, "+---------------------+-----------+")?;
        writeln!(f, "| Metric              | Value     |")?;
        writeln!(f, "+---------------------+-----------+")?;
        writeln!(f, "| Instructions        | {:>9} |", instructions_str)?;
        writeln!(f, "| Memory (bytes)      | {:>9} |", memory_str)?;
        writeln!(f, "| Estimated fee       | {:>9} |", fee_str)?;
        writeln!(f, "| Fee source          | {:>9} |", source)?;
        write!(f, "+---------------------+-----------+")
    }
}

impl CostReport {
    pub fn new(instructions: u64, memory: u64) -> Self {
        Self {
            instructions,
            memory,
            fee_stroops: None,
        }
    }

    pub fn new_with_fee_estimate(instructions: u64, memory: u64, fee_stroops: i128) -> Self {
        Self {
            instructions,
            memory,
            fee_stroops: Some(fee_stroops),
        }
    }

    pub fn uses_sdk_fee_estimate(&self) -> bool {
        self.fee_stroops.is_some()
    }

    pub fn instructions(&self) -> u64 { self.instructions }
    pub fn memory_bytes(&self) -> u64 { self.memory }
    pub fn fee_stroops(&self) -> i64 {
        self.fee_stroops
            .map(|fee| i64::try_from(fee).unwrap_or(i64::MAX))
            .unwrap_or_else(|| crate::sim::BudgetProfile::current().instruction_fee(self.instructions))
    }
    pub fn report(&self) -> String {
        format!("Instructions: {}\nMemory: {} bytes\nFee: {} stroops",
            format_with_commas(self.instructions),
            format_with_commas(self.memory),
            self.fee_stroops())
    }
}

fn format_with_commas(n: u64) -> String {
    let s = n.to_string();
    let chars: Vec<char> = s.chars().collect();
    let len = chars.len();
    let mut result = String::new();
    for (i, &c) in chars.iter().enumerate() {
        result.push(c);
        if (len - i - 1) > 0 && (len - i - 1) % 3 == 0 { result.push(','); }
    }
    result
}

#[cfg(feature = "snapshots")]
use serde::{Deserialize, Serialize};

#[cfg(feature = "snapshots")]
#[derive(Serialize, Deserialize)]
struct CostSnapshot {
    name: String,
    instructions: u64,
    memory_bytes: u64,
    fee_stroops: i64,
}

/// Per-test tolerance overrides for cost snapshot assertions.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CostSnapshotTolerance {
    pub instructions: f64,
    pub memory_bytes: f64,
}

impl Default for CostSnapshotTolerance {
    fn default() -> Self {
        Self {
            instructions: 0.05,
            memory_bytes: 0.05,
        }
    }
}

impl CostSnapshotTolerance {
    pub fn uniform(tolerance: f64) -> Self {
        Self {
            instructions: tolerance,
            memory_bytes: tolerance,
        }
    }

    pub fn new(instructions: f64, memory_bytes: f64) -> Self {
        Self {
            instructions,
            memory_bytes,
        }
    }
}

#[cfg(feature = "snapshots")]
thread_local! {
    static SNAPSHOT_TOLERANCE_OVERRIDE: std::cell::RefCell<Option<CostSnapshotTolerance>> =
        const { std::cell::RefCell::new(None) };
}

/// Runs `f` with a per-test cost snapshot tolerance override applied to
/// `CostReport::assert_snapshot` calls on the current thread.
#[cfg(feature = "snapshots")]
pub fn with_cost_snapshot_tolerance<R>(tolerance: CostSnapshotTolerance, f: impl FnOnce() -> R) -> R {
    struct ResetGuard(Option<CostSnapshotTolerance>);
    impl Drop for ResetGuard {
        fn drop(&mut self) {
            SNAPSHOT_TOLERANCE_OVERRIDE.with(|cell| {
                *cell.borrow_mut() = self.0;
            });
        }
    }
    let previous = SNAPSHOT_TOLERANCE_OVERRIDE.with(|cell| cell.borrow_mut().replace(tolerance));
    let _guard = ResetGuard(previous);
    f()
}

/// Returns the active per-test tolerance override, or `CostSnapshotTolerance::default()`.
#[cfg(feature = "snapshots")]
pub fn current_cost_snapshot_tolerance() -> CostSnapshotTolerance {
    SNAPSHOT_TOLERANCE_OVERRIDE
        .with(|cell| *cell.borrow())
        .unwrap_or_default()
}

#[cfg(feature = "snapshots")]
impl CostReport {
    pub fn assert_snapshot(&self, name: &str) {
        self.assert_snapshot_with_tolerances(name, current_cost_snapshot_tolerance());
    }
    pub fn assert_snapshot_with_tolerance(&self, name: &str, tolerance: f64) {
        self.assert_snapshot_with_tolerances(name, CostSnapshotTolerance::uniform(tolerance));
    }
    pub fn assert_snapshot_with_tolerances(&self, name: &str, tolerance: CostSnapshotTolerance) {
        use std::fs;
        use std::path::PathBuf;
        let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_else(|_| ".".to_string());
        let snap_dir = PathBuf::from(&manifest_dir).join("test_snapshots").join("cost");
        let snap_path = snap_dir.join(format!("{}.json", name));
        let update = std::env::var("CRUCIBLE_UPDATE_SNAPSHOTS").map(|v| v == "1").unwrap_or(false);
        if !snap_path.exists() || update {
            fs::create_dir_all(&snap_dir).unwrap();
            let snap = CostSnapshot { name: name.to_string(), instructions: self.instructions, memory_bytes: self.memory, fee_stroops: self.fee_stroops() };
            let json = serde_json::to_string_pretty(&snap).unwrap();
            fs::write(&snap_path, json).unwrap();
            return;
        }
        let contents = fs::read_to_string(&snap_path).unwrap();
        let saved: CostSnapshot = serde_json::from_str(&contents).unwrap();
        check_tolerance("instructions", saved.instructions, self.instructions, tolerance.instructions, name);
        check_tolerance("memory_bytes", saved.memory_bytes, self.memory, tolerance.memory_bytes, name);
    }
}

#[cfg(feature = "snapshots")]
fn check_tolerance(metric: &str, saved: u64, current: u64, tolerance: f64, name: &str) {
    if saved == 0 { return; }
    let ratio = current as f64 / saved as f64;
    if ratio > 1.0 + tolerance {
        panic!("cost regression in '{}': {} {} -> {} ({:.1}% > {:.1}%)", name, metric, saved, current, (ratio-1.0)*100.0, tolerance*100.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_new() {
        let r = CostReport::new(1000, 500);
        assert_eq!(r.instructions(), 1000);
    }
    #[test]
    fn test_commas() {
        assert_eq!(format_with_commas(1234), "1,234");
    }

    #[cfg(feature = "snapshots")]
    #[test]
    fn test_per_test_snapshot_tolerance_override_allows_custom_thresholds() {
        let unique = format!(
            "tolerance_override_test_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        );
        let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_else(|_| ".".to_string());
        let snap_path = std::path::PathBuf::from(&manifest_dir)
            .join("test_snapshots")
            .join("cost")
            .join(format!("{unique}.json"));

        // Seed baseline snapshot: 1000 instructions, 1000 memory_bytes
        CostReport::new(1000, 1000).assert_snapshot(&unique);

        // 15% instruction increase + 10% memory increase exceeds default 5%
        let drifted = CostReport::new(1150, 1100);
        let default_res = std::panic::catch_unwind(|| drifted.assert_snapshot(&unique));
        assert!(default_res.is_err(), "default 5% tolerance should reject 15% drift");

        // Per-test override (20% instructions, 12% memory) permits it and restores default afterward
        with_cost_snapshot_tolerance(CostSnapshotTolerance::new(0.20, 0.12), || {
            drifted.assert_snapshot(&unique);
        });
        assert_eq!(current_cost_snapshot_tolerance(), CostSnapshotTolerance::default());

        let _ = std::fs::remove_file(snap_path);
    }
}
