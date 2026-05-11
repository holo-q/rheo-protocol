use serde::{Deserialize, Serialize};

use crate::{band::Band, estimate::Estimate, job_state::JobState, lane::Lane, route::Route};

/// Server-side instance. `jid` is daemon-assigned (`route-shortid`). `lane` is
/// resolved post-classify so consumers can group/queue without re-running
/// route logic. Timestamps are unix milliseconds; `progress_pct` is 0..=100
/// when known, `None` otherwise.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Job {
    pub jid: String,
    pub route: Route,
    pub lane: Option<Lane>,
    pub band: Band,
    pub state: JobState,
    pub submitted_ms: u64,
    #[serde(default)]
    pub granted_ms: Option<u64>,
    #[serde(default)]
    pub finished_ms: Option<u64>,
    #[serde(default)]
    pub estimate: Option<Estimate>,
    #[serde(default)]
    pub progress_pct: Option<u8>,
    #[serde(default)]
    pub argv: Vec<String>,
    #[serde(default)]
    pub cwd: Option<String>,
    #[serde(default)]
    pub exit_code: Option<i32>,
    #[serde(default)]
    pub run_id: Option<String>,
    #[serde(default)]
    pub node_id: Option<String>,
}
