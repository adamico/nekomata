//! Per-frame delta time handed to `_update` / `_draw`.

/// Longest frame step the game ever sees, in seconds. A stalled loop
/// (backgrounded web tab, laptop sleep, debugger breakpoint, window
/// drag) would otherwise resume with one huge dt and teleport objects
/// through walls.
pub const MAX_FRAME_DT: f32 = 0.1;

/// Caps a raw frame time at [`MAX_FRAME_DT`]; shorter frames pass
/// through unchanged.
pub fn clamp(raw: f32) -> f32 {
    raw.min(MAX_FRAME_DT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn large_dt_is_capped_at_a_tenth_of_a_second() {
        assert_eq!(clamp(2.5), 0.1);
        assert_eq!(clamp(0.25), 0.1);
    }

    #[test]
    fn normal_dt_passes_through() {
        assert_eq!(clamp(1.0 / 60.0), 1.0 / 60.0);
        assert_eq!(clamp(0.1), 0.1);
        assert_eq!(clamp(0.0), 0.0);
    }
}
