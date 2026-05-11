use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::{event::Event, grant::Grant, job::Job, lane::Lane, topology::{TopologyEvent, WorkNode}};

/// Daemon → client. Untagged-on-failure would lose the type; we always tag.
/// `Snapshot` carries the inspect result (route-aware shape lives inside the
/// `payload` field — concrete types per inspect kind, not a `Value` bag).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Response {
    Accepted { jid: String },
    RunAccepted { run_id: String },
    NodesAccepted { node_ids: Vec<String> },
    Grant { grant: Grant },
    Snapshot { snapshot: Snapshot },
    Event { event: Event },
    Topology { event: TopologyEvent },
    Pong,
    Ok,
    Error { message: String },
}

/// Concrete inspect payloads. Avoids serde_json::Value as a return type per
/// holoq style ("avoid Dict/Any"). Add variants when new inspect kinds land.
///
/// Cut 2 adds `Routes` — surface the per-route quota shape so `rheo routes`
/// can render the focus reserve breakdown without a sidecar inspect call.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Snapshot {
    Full {
        jobs: Vec<Job>,
        lanes: Vec<LaneStatus>,
    },
    Job { job: Job },
    Lane { lane: LaneStatus },
    Routes { routes: Vec<RouteStatus> },
    Graph { nodes: Vec<WorkNode> },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LaneStatus {
    pub lane: Lane,
    pub holder_jid: Option<String>,
    pub waiting: Vec<String>,
}

/// Live shape of a route — its quota buckets and the lanes currently held
/// under it. Powers `rheo routes`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RouteStatus {
    /// Wire name (`cargo`, `git`, `llm`).
    pub name: String,
    pub quotas: HashMap<String, QuotaBucketStatus>,
    pub lanes: Vec<LaneStatus>,
    pub active_jobs: u32,
}

/// Snapshot of one quota bucket. Mirrors `rheo::quota::Bucket` but lives in
/// the protocol crate so admin clients can deserialize without a daemon
/// build-dep.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuotaBucketStatus {
    pub capacity: f64,
    pub reserved_for_focus: f64,
    pub in_use_focus: f64,
    pub in_use_bulk: f64,
}
