use serde::{Deserialize, Serialize};

/// Lifecycle states. Mirrored from `bob-protocol::JobState` so bob can render
/// rheo events without a translation layer in Cut 3. Keep these aligned — if
/// either side adds a state, both sides update.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobState {
    Submitted,
    Queued,
    Waiting,
    Granted,
    Running,
    Done,
    Failed,
    Stale,
    Canceled,
}

impl JobState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Submitted => "submitted",
            Self::Queued => "queued",
            Self::Waiting => "waiting",
            Self::Granted => "granted",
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
