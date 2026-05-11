use serde::{Deserialize, Serialize};

/// Rolling EMA of a probe key's runtime (per route + key). Used to assign
/// duration hints for queueing UX and to prioritize focus-band admission. Tier
/// 0 (subcommand whitelist) bypasses estimation; Tier 1 reads this from the
/// store. No Tier 3 fingerprint walking — that was measured at 23-27s on real
/// projects (howm, babel) and was the audit's BLOCKER.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct Estimate {
    pub duration_ms_ema: f64,
    pub samples: u32,
}

impl Estimate {
    /// Standard EMA with alpha = 2/(N+1), N capped at 20 — recent runs
    /// dominate, but old samples bleed in to keep the trace stable.
    pub fn update(&mut self, sample_ms: f64) {
        let n = self.samples.min(20).max(1) as f64;
        let alpha = 2.0 / (n + 1.0);
        if self.samples == 0 {
            self.duration_ms_ema = sample_ms;
        } else {
            self.duration_ms_ema = alpha * sample_ms + (1.0 - alpha) * self.duration_ms_ema;
        }
        self.samples = self.samples.saturating_add(1);
    }
}
