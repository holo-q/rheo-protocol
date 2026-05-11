use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::{band::Band, route::Route};

/// Submit payload. `argv` is the literal command tail (cargo's `["check",
/// "--bin", "foo"]` — without the `cargo` head), `cwd` is the absolute working
/// directory the client would use, `metadata` is a free-form bag for keys the
/// route can branch on (e.g. `target_dir_hint`). `parent_jid` lets nested jobs
/// (a build kicked from a higher-level orchestrator) inherit a band/quota.
/// `holder_pid` + `holder_start_ticks` identify the wrapper process that owns
/// the eventual `Finish`; the start tick prevents PID reuse from resurrecting a
/// stale lease after daemon restart.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobSpec {
    pub route: Route,
    #[serde(default)]
    pub band: Band,
    #[serde(default)]
    pub parent_jid: Option<String>,
    pub cwd: String,
    pub argv: Vec<String>,
    #[serde(default)]
    pub metadata: HashMap<String, String>,
    /// Optional hint for the route's estimator (e.g. "size:large"). The route
    /// is still allowed to override this with whatever Tier 0/1 decides.
    #[serde(default)]
    pub estimate_hint: Option<String>,
    #[serde(default)]
    pub holder_pid: Option<i64>,
    #[serde(default)]
    pub holder_start_ticks: Option<u64>,
    #[serde(default)]
    pub run_id: Option<String>,
    #[serde(default)]
    pub node_id: Option<String>,
}
