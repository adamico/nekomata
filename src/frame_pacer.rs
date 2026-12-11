//! The web **frame cap** pacer.
//!
//! Desktop and Android cap the frame rate through raylib's target FPS,
//! but raylib waits with `emscripten_sleep` there, which would park the
//! wasm inside the browser's frame callback. So on web each
//! `requestAnimationFrame` callback asks a [`FramePacer`] whether to run
//! a frame or skip it.

/// Decides, per display refresh, whether the game runs a frame.
///
/// It keeps a time accumulator, so the average rate stays at the cap
/// without drift even where the display rate isn't a multiple of it
/// (144 Hz at 60 shows frames for an uneven number of refreshes, a
/// slight judder). It never runs more than one frame per refresh, and
/// after a long stall (a background tab) it drops the backlog instead of
/// bursting to catch up.
pub struct FramePacer {
    /// Seconds between frames at the cap.
    interval: f64,
    /// Time owed to the next frame, in seconds.
    acc: f64,
    /// Timestamp of the previous refresh, in seconds.
    last: Option<f64>,
}

/// How early, as a share of the frame interval, a refresh may still run
/// the frame. Absorbs timestamp jitter, so a refresh landing a hair
/// before the interval (16.6 ms at a 16.67 ms cap) isn't skipped. Running
/// early is paid back from the accumulator, so it doesn't change the
/// average rate.
const EARLY_SLACK: f64 = 0.2;

impl FramePacer {
    /// A pacer for a cap of `max_fps` frames per second (positive).
    pub fn new(max_fps: u32) -> Self {
        FramePacer {
            interval: 1.0 / f64::from(max_fps.max(1)),
            acc: 0.0,
            last: None,
        }
    }

    /// Called once per display refresh with a monotonic timestamp in
    /// seconds. Returns true when this refresh should run a frame.
    pub fn tick(&mut self, now: f64) -> bool {
        let Some(last) = self.last.replace(now) else {
            // First refresh: run straight away.
            return true;
        };
        // A clock that steps backwards counts as no time passing.
        self.acc += (now - last).max(0.0);
        if self.acc < self.interval * (1.0 - EARLY_SLACK) {
            return false;
        }
        self.acc -= self.interval;
        // Still a whole frame or more behind: a stall, or a display
        // slower than the cap. Drop the backlog rather than owe frames.
        if self.acc >= self.interval {
            self.acc = 0.0;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Frames run over `seconds` of a display refreshing at `hz`.
    fn frames_run(max_fps: u32, hz: f64, seconds: f64) -> u32 {
        let mut pacer = FramePacer::new(max_fps);
        let refreshes = (hz * seconds).round() as u32;
        (0..refreshes)
            .filter(|&i| pacer.tick(i as f64 / hz))
            .count() as u32
    }

    #[test]
    fn a_60hz_display_runs_every_refresh_at_cap_60() {
        assert_eq!(frames_run(60, 60.0, 1.0), 60);
    }

    #[test]
    fn a_second_runs_the_cap_within_one_frame_on_common_displays() {
        for max_fps in [60, 30] {
            for hz in [60.0, 120.0, 144.0] {
                let n = frames_run(max_fps, hz, 1.0);
                assert!(
                    n.abs_diff(max_fps) <= 1,
                    "cap {max_fps} on {hz} Hz ran {n} frames in a second"
                );
            }
        }
    }

    #[test]
    fn a_minute_has_no_drift() {
        for max_fps in [60, 30] {
            for hz in [60.0, 120.0, 144.0, 75.0, 165.0] {
                let n = frames_run(max_fps, hz, 60.0);
                assert!(
                    n.abs_diff(max_fps * 60) <= 1,
                    "cap {max_fps} on {hz} Hz ran {n} frames in a minute"
                );
            }
        }
    }

    #[test]
    fn timestamp_jitter_does_not_drop_frames_when_display_matches_cap() {
        let mut pacer = FramePacer::new(60);
        // Refreshes alternating 1 ms early and 1 ms late.
        let ran = (0..600)
            .filter(|&i| {
                let wobble = if i % 2 == 0 { -0.001 } else { 0.001 };
                pacer.tick(i as f64 / 60.0 + wobble)
            })
            .count();
        assert_eq!(ran, 600);
    }

    #[test]
    fn a_long_stall_runs_one_frame_then_resumes_the_cap() {
        let mut pacer = FramePacer::new(60);
        let hz = 144.0;
        for i in 0..144 {
            pacer.tick(i as f64 / hz);
        }
        // A five-second background tab, then refreshes resume.
        let resume = 1.0 + 5.0;
        let ran: Vec<bool> = (0..144)
            .map(|i| pacer.tick(resume + i as f64 / hz))
            .collect();
        assert!(ran[0], "the first refresh after the stall runs a frame");
        assert!(
            !ran[1],
            "the next refresh doesn't burst to catch up on the stall"
        );
        let n = ran.iter().filter(|&&r| r).count();
        assert!(
            n.abs_diff(60) <= 1,
            "{n} frames in the second after the stall"
        );
    }

    #[test]
    fn a_display_slower_than_the_cap_runs_every_refresh() {
        // A throttled 30 Hz browser at cap 60 can't go faster than its
        // refreshes, and must not stack up owed frames either.
        assert_eq!(frames_run(60, 30.0, 10.0), 300);
    }
}
