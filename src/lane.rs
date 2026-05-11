use serde::{Deserialize, Serialize};

/// Canonical contention domain key. For cargo this is
/// `"cargo:target:/abs/path/to/target"` — the EFFECTIVE target dir, not the
/// project root, because cargo's exclusive lock is on the build dir
/// (`cargo/core/compiler/layout.rs:226-283`). Two cargos against the same
/// target serialize regardless of which workspace launched them.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Lane(pub String);

impl Lane {
    pub fn new<S: Into<String>>(s: S) -> Self {
        Self(s.into())
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for Lane {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
