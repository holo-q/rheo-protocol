use serde::{Deserialize, Serialize};

use crate::lane::Lane;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClaimMode {
    Exclusive,
    Shared,
}

/// A hold the admission engine grants against a `Lane`. Exclusive locks the
/// lane outright (cargo compile); Shared lets multiple jobs proceed (read-only
/// metadata, future git read commands).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claim {
    pub lane: Lane,
    pub mode: ClaimMode,
}

impl Claim {
    pub fn exclusive(lane: Lane) -> Self {
        Self { lane, mode: ClaimMode::Exclusive }
    }
    pub fn shared(lane: Lane) -> Self {
        Self { lane, mode: ClaimMode::Shared }
    }
}
