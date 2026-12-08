//! Debounce for manual resets (F5 / Ctrl+R / Cmd+R).
//!
//! Each reset rebuilds the Lua state, so mashing the key would queue
//! back-to-back rebuilds and stall the game. The gate runs on real
//! time, not game time: hitstop, slow-mo, the pause menu and focus pause
//! all freeze game time, and the debounce must keep working through
//! them. Resets chosen from the pause menu are not debounced.

/// Shortest real-time gap, in seconds, between two manual resets.
pub const MIN_RESET_GAP: f64 = 0.15;

/// Whether a manual reset requested at real time `now` may fire.
pub fn allows(last_reset_at: Option<f64>, now: f64) -> bool {
    last_reset_at.is_none_or(|last| now - last >= MIN_RESET_GAP)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_reset_always_fires() {
        assert!(allows(None, 0.0));
        assert!(allows(None, 0.01));
    }

    #[test]
    fn second_press_within_threshold_is_ignored() {
        assert!(!allows(Some(10.0), 10.0));
        assert!(!allows(Some(10.0), 10.1));
    }

    #[test]
    fn press_after_threshold_fires() {
        assert!(allows(Some(10.0), 10.15));
        assert!(allows(Some(10.0), 11.0));
    }
}
