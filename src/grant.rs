use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::claim::Claim;

/// Admission outcome. `lease_id` identifies the hold for the eventual `Finish`
/// or `Release` message. `env_patch` is applied by the client wrapper before
/// exec — the cargo route returns `CARGO_BUILD_JOBS=N` here to throttle rustc
/// parallelism when multiple cargos run concurrently against different target
/// dirs (without this, 2 × 16-job cargos on 8 cores is slower than serial).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Grant {
    pub lease_id: String,
    pub claims: Vec<Claim>,
    #[serde(default)]
    pub quota_slice: HashMap<String, f64>,
    #[serde(default)]
    pub env_patch: HashMap<String, String>,
}
