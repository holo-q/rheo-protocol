use serde::{Deserialize, Serialize};

/// Compiled-in route family. v1 ships only `Cargo`; `git` and `llm` join in
/// later cuts. No plugin system — routes are intentionally a closed enum so the
/// daemon's admission policy stays a single auditable surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Route {
    Cargo,
}

impl Route {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Cargo => "cargo",
        }
    }
}
