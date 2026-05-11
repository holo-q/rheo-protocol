use std::collections::HashMap;

use serde::{Deserialize, Serialize};

/// Producer-announced work graph node. Renderers should not infer topology from
/// labels; `run_id`, `parent_id`, and `ordinal` are the contract.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkNode {
    pub node_id: String,
    pub run_id: String,
    #[serde(default)]
    pub parent_id: Option<String>,
    pub kind: WorkNodeKind,
    pub label: String,
    pub state: WorkNodeState,
    #[serde(default)]
    pub progress_pct: Option<u8>,
    #[serde(default)]
    pub message: Option<String>,
    pub ordinal: i64,
    pub created_ms: u64,
    #[serde(default)]
    pub started_ms: Option<u64>,
    #[serde(default)]
    pub finished_ms: Option<u64>,
    #[serde(default)]
    pub metadata: HashMap<String, String>,
    #[serde(default)]
    pub attached_jids: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkNodeKind {
    Run,
    Group,
    Step,
}

impl WorkNodeKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Run => "run",
            Self::Group => "group",
            Self::Step => "step",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkNodeState {
    Planned,
    Queued,
    Running,
    Done,
    Failed,
    Stale,
    Canceled,
}

impl Default for WorkNodeState {
    fn default() -> Self {
        Self::Planned
    }
}

impl WorkNodeState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Planned => "planned",
            Self::Queued => "queued",
            Self::Running => "running",
            Self::Done => "done",
            Self::Failed => "failed",
            Self::Stale => "stale",
            Self::Canceled => "canceled",
        }
    }

    pub fn is_terminal(self) -> bool {
        matches!(self, Self::Done | Self::Failed | Self::Stale | Self::Canceled)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunSpec {
    #[serde(default)]
    pub run_id: Option<String>,
    pub label: String,
    #[serde(default)]
    pub metadata: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeSpec {
    #[serde(default)]
    pub node_id: Option<String>,
    #[serde(default)]
    pub parent_id: Option<String>,
    pub kind: WorkNodeKind,
    pub label: String,
    #[serde(default)]
    pub ordinal: i64,
    #[serde(default)]
    pub metadata: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeUpdate {
    #[serde(default)]
    pub state: Option<WorkNodeState>,
    #[serde(default)]
    pub progress_pct: Option<u8>,
    #[serde(default)]
    pub message: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TopologyEventKind {
    Announced,
    Updated,
    Attached,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TopologyEvent {
    pub node_id: String,
    pub run_id: String,
    pub kind: TopologyEventKind,
    pub ts_ms: u64,
    #[serde(default)]
    pub node: Option<WorkNode>,
    #[serde(default)]
    pub jid: Option<String>,
    #[serde(default)]
    pub message: Option<String>,
}
