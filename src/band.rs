use serde::{Deserialize, Serialize};

/// Admission band. `Focus` consumes from a reserved slice of resource quota so
/// short interactive checks cannot be starved by 20-min bulk builds. `Bulk` is
/// the default; only commands the user explicitly tags as focus get the boost.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Band {
    Focus,
    Bulk,
}

impl Default for Band {
    fn default() -> Self {
        Self::Bulk
    }
}

impl Band {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Focus => "focus",
            Self::Bulk => "bulk",
        }
    }
}
