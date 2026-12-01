//! Exponential backoff shared by the sync clients. The caller owns the
//! retry limit, random source and connection lifecycle.

/// A `document::eval` script that sends `true` each time the app comes to
/// the front and `false` as it leaves (hidden, page left). Pull on `true`;
/// push the outbox right away on `false`, so the place the learner was at
/// reaches the other devices before the network goes.
pub const FOREGROUND_JS: &str = include_str!("foreground.js");

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Backoff<const MAX_MS: u64> {
    attempt: u32,
}

impl<const LIMIT_MS: u64> Backoff<LIMIT_MS> {
    pub const MAX_MS: u64 = LIMIT_MS;

    /// Delay before the next attempt. With uniform jitter between zero and
    /// one, retries wait between 50% and 100% of the capped delay.
    pub fn next_delay_ms(&mut self, jitter: f64) -> u64 {
        let base = 1000u64
            .saturating_mul(1 << self.attempt.min(20))
            .min(Self::MAX_MS);
        self.attempt = self.attempt.saturating_add(1);
        (base as f64 * (0.5 + jitter.clamp(0.0, 1.0) / 2.0)) as u64
    }

    /// Restart after reaching a live connection.
    pub fn reset(&mut self) {
        self.attempt = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn follows_existing_retry_policy<const LIMIT_MS: u64>() {
        let mut backoff = Backoff::<LIMIT_MS>::default();
        assert_eq!(backoff.next_delay_ms(0.0), 500);
        assert_eq!(backoff.next_delay_ms(0.5), 1_500);
        assert_eq!(backoff.next_delay_ms(1.0), 4_000);
        for _ in 0..50 {
            backoff.next_delay_ms(1.0);
        }
        assert_eq!(backoff.next_delay_ms(-1.0), LIMIT_MS / 2);
        assert_eq!(backoff.next_delay_ms(2.0), LIMIT_MS);
        backoff.reset();
        assert_eq!(backoff.next_delay_ms(1.0), 1_000);
    }

    #[test]
    fn the_foreground_script_reports_leaving_as_well_as_coming_back() {
        for event in [
            "visibilitychange",
            "focus",
            "pageshow",
            "online",
            "pagehide",
        ] {
            assert!(FOREGROUND_JS.contains(&format!("\"{event}\"")), "{event}");
        }
        assert!(FOREGROUND_JS.contains("dioxus.send(false)"));
    }

    #[test]
    fn both_product_limits_preserve_the_jitter_and_reset_contract() {
        follows_existing_retry_policy::<60_000>();
        follows_existing_retry_policy::<300_000>();
    }
}
