use serde::{Deserialize, Serialize};

use crate::job_state::JobState;

/// Durable transition signal. Subscribers (bob in Cut 3, `spaceship router
/// watch` for the user) receive these as snapshots are emitted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EventKind {
    Submitted,
    Queued,
    Granted,
    Started,
    Progress,
    Released,
    Finished,
    Canceled,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Event {
    pub jid: String,
    pub kind: EventKind,
    pub ts_ms: u64,
    /// Snapshot of the job's state at event time (denormalized so subscribers
    /// don't have to maintain a parallel index of jids → states).
    pub state: JobState,
    #[serde(default)]
    pub message: Option<String>,
}
