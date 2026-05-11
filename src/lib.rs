//! rheo wire protocol — one type per file, re-exported flat.
//!
//! The whole point of this crate is to be tiny and dependency-free so that
//! `cargo-shim`, `rheod`, future `rheoctl`, and bob's subscriber can all share
//! the same vocabulary without dragging an async runtime or a database client
//! into their build graph.

pub mod band;
pub mod claim;
pub mod estimate;
pub mod event;
pub mod grant;
pub mod job;
pub mod job_spec;
pub mod job_state;
pub mod lane;
pub mod message;
pub mod quota;
pub mod response;
pub mod route;
pub mod topology;

pub use band::Band;
pub use claim::{Claim, ClaimMode};
pub use estimate::Estimate;
pub use event::{Event, EventKind};
pub use grant::Grant;
pub use job::Job;
pub use job_spec::JobSpec;
pub use job_state::JobState;
pub use lane::Lane;
pub use message::{InspectKind, Message};
pub use quota::Quota;
pub use response::{LaneStatus, QuotaBucketStatus, Response, RouteStatus, Snapshot};
pub use route::Route;
pub use topology::{
    NodeSpec, NodeUpdate, RunSpec, TopologyEvent, TopologyEventKind, WorkNode, WorkNodeKind,
    WorkNodeState,
};

/// Newline-terminated JSON serialization helper. The wire format is exactly
/// `serde_json::to_string(msg) + "\n"` — keep it boring so any client can speak
/// it without pulling this crate.
pub fn encode_line<T: serde::Serialize>(value: &T) -> Result<String, serde_json::Error> {
    let mut s = serde_json::to_string(value)?;
    s.push('\n');
    Ok(s)
}
