use serde::{Deserialize, Serialize};

/// Resource budget, separate from lane locks. Names are convention: `rust.cpu`,
/// `rust.ram`, `net.<host>`, `llm.<provider>.rpm`, etc. `units` is the request;
/// the daemon's quota tracker decides whether the bucket has room and how many
/// the grant actually awards (returned via `Grant.quota_slice`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Quota {
    pub name: String,
    pub units: f64,
}

impl Quota {
    pub fn new<S: Into<String>>(name: S, units: f64) -> Self {
        Self { name: name.into(), units }
    }
}
