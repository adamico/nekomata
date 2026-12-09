//! Finger tracking for the raw touch API (`input.touch*`).
//!
//! Pure: the session reads the raw touch points once per frame (the
//! browser's on the web, raylib's on native) and feeds them in as
//! [`RawTouch`]es; [`FingerTracker::update`] turns them into
//! stable 1-based touch points.

/// How many touch points the engine tracks: raylib's `MAX_TOUCH_POINTS`.
pub const MAX_TOUCHES: usize = 8;

/// One finger as reported this frame: its per-finger id (the browser's
/// `Touch.identifier` on the web) and its position in window pixels.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct RawTouch {
    pub id: i32,
    pub x: f32,
    pub y: f32,
}

/// One tracked touch point this frame. `pos` is in window pixels as the
/// tracker produces it, and in game pixels once the input snapshot has
/// converted it.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct TouchPoint<P = (f32, f32)> {
    pub held: bool,
    pub pressed: bool,
    pub released: bool,
    pub pos: P,
}

/// Touch points by index: element `i` is touch point `i + 1`, `None`
/// when no finger has that index.
pub type TouchFrame<P = (f32, f32)> = [Option<TouchPoint<P>>; MAX_TOUCHES];

/// What the tracker knows about one touch point index.
#[derive(Copy, Clone, Default)]
enum TrackedFinger {
    #[default]
    Free,
    /// A finger is down. `fresh` on the frame it landed.
    Down {
        id: i32,
        pos: (f32, f32),
        fresh: bool,
    },
    /// The finger lifted this frame at `pos`. Freed next frame.
    Lifted { pos: (f32, f32) },
}

/// Follows fingers across frames by their per-finger id, never by
/// list position (raylib renumbers its slots when a finger lifts, and the
/// browser's list shifts too). Each finger keeps its index until it
/// lifts; a new finger takes the lowest free index. Fingers beyond
/// [`MAX_TOUCHES`] are ignored until an index frees.
#[derive(Default)]
pub struct FingerTracker {
    fingers: [TrackedFinger; MAX_TOUCHES],
}

impl FingerTracker {
    pub fn new() -> Self {
        Self::default()
    }

    /// Advances one frame with this frame's raw touch points and returns
    /// the touch points by index.
    pub fn update(&mut self, raw: &[RawTouch]) -> TouchFrame {
        for finger in &mut self.fingers {
            *finger = match *finger {
                TrackedFinger::Free | TrackedFinger::Lifted { .. } => TrackedFinger::Free,
                TrackedFinger::Down { id, pos, .. } => match raw.iter().find(|r| r.id == id) {
                    Some(r) => TrackedFinger::Down {
                        id,
                        pos: (r.x, r.y),
                        fresh: false,
                    },
                    None => TrackedFinger::Lifted { pos },
                },
            };
        }
        for r in raw {
            let tracked = self
                .fingers
                .iter()
                .any(|s| matches!(s, TrackedFinger::Down { id, .. } if *id == r.id));
            if tracked {
                continue;
            }
            if let Some(free) = self
                .fingers
                .iter_mut()
                .find(|s| matches!(s, TrackedFinger::Free))
            {
                *free = TrackedFinger::Down {
                    id: r.id,
                    pos: (r.x, r.y),
                    fresh: true,
                };
            }
        }
        self.fingers.map(|finger| match finger {
            TrackedFinger::Free => None,
            TrackedFinger::Down { pos, fresh, .. } => Some(TouchPoint {
                held: true,
                pressed: fresh,
                released: false,
                pos,
            }),
            TrackedFinger::Lifted { pos } => Some(TouchPoint {
                held: false,
                pressed: false,
                released: true,
                pos,
            }),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn finger(id: i32, x: f32, y: f32) -> RawTouch {
        RawTouch { id, x, y }
    }

    fn down(x: f32, y: f32, pressed: bool) -> Option<TouchPoint> {
        Some(TouchPoint {
            held: true,
            pressed,
            released: false,
            pos: (x, y),
        })
    }

    fn lifted(x: f32, y: f32) -> Option<TouchPoint> {
        Some(TouchPoint {
            held: false,
            pressed: false,
            released: true,
            pos: (x, y),
        })
    }

    #[test]
    fn one_finger_presses_holds_and_releases_at_index_1() {
        let mut t = FingerTracker::new();
        assert_eq!(
            t.update(&[finger(7, 10.0, 20.0)])[0],
            down(10.0, 20.0, true)
        );
        assert_eq!(
            t.update(&[finger(7, 12.0, 22.0)])[0],
            down(12.0, 22.0, false)
        );
        // Release frame keeps the last position seen.
        assert_eq!(t.update(&[])[0], lifted(12.0, 22.0));
        // Then the index is free.
        assert_eq!(t.update(&[]), [None; MAX_TOUCHES]);
    }

    /// raylib on the web shifts its slots down when a finger lifts, so the
    /// second finger moves from raylib slot 1 to slot 0. It must keep
    /// index 2, and the released edge must land on index 1.
    #[test]
    fn when_the_first_of_two_fingers_lifts_the_second_keeps_its_index() {
        let mut t = FingerTracker::new();
        t.update(&[finger(3, 1.0, 1.0)]);
        let f = t.update(&[finger(3, 1.0, 1.0), finger(9, 50.0, 50.0)]);
        assert_eq!(f[1], down(50.0, 50.0, true));
        let f = t.update(&[finger(9, 51.0, 50.0)]);
        assert_eq!(f[0], lifted(1.0, 1.0));
        assert_eq!(f[1], down(51.0, 50.0, false));
        let f = t.update(&[finger(9, 52.0, 50.0)]);
        assert_eq!(f[0], None);
        assert_eq!(f[1], down(52.0, 50.0, false));
    }

    #[test]
    fn a_new_finger_takes_the_lowest_free_index() {
        let mut t = FingerTracker::new();
        t.update(&[
            finger(1, 0.0, 0.0),
            finger(2, 0.0, 0.0),
            finger(3, 0.0, 0.0),
        ]);
        t.update(&[finger(1, 0.0, 0.0), finger(3, 0.0, 0.0)]); // index 2 lifts
        t.update(&[finger(1, 0.0, 0.0), finger(3, 0.0, 0.0)]); // index 2 frees
        let f = t.update(&[
            finger(1, 0.0, 0.0),
            finger(3, 0.0, 0.0),
            finger(4, 9.0, 9.0),
        ]);
        assert_eq!(f[1], down(9.0, 9.0, true));
        assert_eq!(f[3], None);
    }

    /// An index isn't handed out on its own release frame, so the release
    /// edge is never overwritten by a new press.
    #[test]
    fn an_index_is_not_reused_on_its_release_frame() {
        let mut t = FingerTracker::new();
        t.update(&[finger(1, 0.0, 0.0)]);
        let f = t.update(&[finger(2, 5.0, 5.0)]);
        assert_eq!(f[0], lifted(0.0, 0.0));
        assert_eq!(f[1], down(5.0, 5.0, true));
    }

    /// raylib (and the browser) hand the same id to a later finger.
    #[test]
    fn a_reused_raylib_id_is_a_new_press() {
        let mut t = FingerTracker::new();
        t.update(&[finger(0, 1.0, 1.0)]);
        t.update(&[]);
        t.update(&[]);
        let f = t.update(&[finger(0, 4.0, 4.0)]);
        assert_eq!(f[0], down(4.0, 4.0, true));
    }

    #[test]
    fn a_ninth_finger_is_ignored_until_an_index_frees() {
        let mut t = FingerTracker::new();
        let eight: Vec<RawTouch> = (0..8).map(|id| finger(id, 0.0, 0.0)).collect();
        t.update(&eight);
        let mut nine = eight.clone();
        nine.push(finger(8, 7.0, 7.0));
        let f = t.update(&nine);
        assert!(f.iter().all(|p| p.is_some_and(|p| !p.pressed)));
        // Finger 3 (index 4) lifts; the ninth finger still waits a frame.
        nine.retain(|r| r.id != 3);
        let f = t.update(&nine);
        assert_eq!(f[3], lifted(0.0, 0.0));
        let f = t.update(&nine);
        assert_eq!(f[3], down(7.0, 7.0, true));
    }

    /// With nine fingers down and finger 1 lifting, the waiting ninth
    /// finger takes index 1 once it frees, with no change to the raw list
    /// in between (on the web the raw list comes from the browser, so no
    /// further touch event is needed).
    #[test]
    fn a_waiting_ninth_finger_takes_index_1_after_its_release_frame() {
        let mut t = FingerTracker::new();
        let mut nine: Vec<RawTouch> = (0..9).map(|id| finger(100 + id, id as f32, 0.0)).collect();
        let f = t.update(&nine);
        for (i, p) in f.iter().enumerate() {
            assert_eq!(*p, down(i as f32, 0.0, true), "index {}", i + 1);
        }
        nine.remove(0);
        let f = t.update(&nine);
        assert_eq!(f[0], lifted(0.0, 0.0));
        assert!(
            f[1..]
                .iter()
                .all(|p| p.is_some_and(|p| p.held && !p.pressed))
        );
        let f = t.update(&nine);
        assert_eq!(f[0], down(8.0, 0.0, true));
        assert!(f[1..].iter().all(|p| p.is_some_and(|p| !p.pressed)));
    }

    /// Fingers that vanish between frames (touchcancel, several lifting
    /// at once) all report a release.
    #[test]
    fn every_finger_that_disappears_reports_a_release() {
        let mut t = FingerTracker::new();
        t.update(&[finger(1, 1.0, 1.0), finger(2, 2.0, 2.0)]);
        let f = t.update(&[]);
        assert_eq!(f[0], lifted(1.0, 1.0));
        assert_eq!(f[1], lifted(2.0, 2.0));
    }
}
