use serde::{Deserialize, Serialize};

use crate::{job_spec::JobSpec, topology::{NodeSpec, NodeUpdate, RunSpec}};

/// Inspection scope. `Snapshot` returns full daemon state (jobs, lanes, route
/// summary); the others narrow to a single key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InspectKind {
    Snapshot,
    Job,
    Lane,
    Route,
    Graph,
}

/// Client → daemon. Tagged enum so the wire is a self-describing JSON object,
/// e.g. `{"type":"submit","spec":{...}}`. Cut 1 implements Submit, Await,
/// Finish, Subscribe, Ping, Inspect. The rest return an Error::NotImplemented
/// stub so wrapper authors can probe what's live without breaking.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Message {
    Submit { spec: JobSpec },
    Await { jid: String },
    Update { jid: String, progress_pct: Option<u8>, message: Option<String> },
    Finish { lease_id: String, duration_ms: u64, exit_code: i32 },
    Release { lease_id: String },
    Cancel { jid: String },
    Inspect { kind: InspectKind, key: Option<String> },
    AnnounceRun { spec: RunSpec },
    AnnounceNodes { run_id: String, nodes: Vec<NodeSpec> },
    UpdateNode { node_id: String, update: NodeUpdate },
    AttachJob { node_id: String, jid: String },
    InspectGraph { run_id: Option<String> },
    Routes,
    Subscribe,
    Ping,
    Resume { jid: String },
}
