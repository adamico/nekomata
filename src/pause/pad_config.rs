//! Pad Config capture flow. Mirror of `key_config.rs` for gamepad
//! buttons, covering every action. Sequential, Pico-8 style: one
//! action highlighted at a time, the next bindable gamepad button
//! press is captured (see `pad_map::BINDABLE_BUTTONS`; Start, Guide and
//! the stick clicks are reserved). The left stick keeps firing the
//! directions whatever the player binds.
//!
//! Gestures:
//!   - Captured button advances to next action.
//!   - Backspace or a stick click (L3/R3) undoes the previous capture.
//!     The stick clicks are reserved, so a pad-only player can undo.
//!   - Delete (keyboard) or Start (gamepad) resets every override and
//!     bails out.
//!   - Esc cancels without persisting (handled centrally in `pause.rs`
//!     as the universal "climb one level" gesture).

use super::PauseAction;
use super::PauseMenu;
use super::View;
use super::grid::{CaptureScreen, draw_capture_screen};
use super::inputs::{MenuInputs, PadConfigInputs};
use crate::input::{ACTION_COUNT, ACTION_NAMES, GamepadFamily, button_label};
use crate::pad_map::PadMap;
use crate::palette;
use crate::palette::Pal;
use sola_raylib::prelude::*;

impl PauseMenu {
    pub(super) fn handle_pad_config(
        &mut self,
        _inputs: MenuInputs,
        pc: PadConfigInputs,
    ) -> Option<PauseAction> {
        // DEL: Pico-8-style "reset to defaults" + exit. Single emit so
        // the session writes once. Keyboard-only gesture.
        if pc.delete {
            self.view = View::InputTester;
            self.pad_config = None;
            return Some(PauseAction::SetGamepadMap(PadMap::default()));
        }
        // Undo (BKSP or a stick click): clear the last capture. No-op at
        // action 0.
        if pc.undo {
            if let Some(state) = self.pad_config.as_mut()
                && state.action_index > 0
            {
                state.action_index -= 1;
                state.staging.overrides[state.action_index] = None;
            }
            return None;
        }
        let btn = pc.captured_button?;
        let state = self.pad_config.as_mut()?;
        if state.action_index >= ACTION_COUNT {
            return None;
        }
        // Exclusive bindings: reject if this button is already in
        // another slot. Player stays on the current action until they
        // pick a free button (or undo to revisit the conflicting
        // slot).
        let already_used = state
            .staging
            .overrides
            .iter()
            .enumerate()
            .any(|(i, slot)| i != state.action_index && *slot == Some(btn));
        if already_used {
            return None;
        }
        state.staging.overrides[state.action_index] = Some(btn);
        state.action_index += 1;
        if state.action_index >= ACTION_COUNT {
            // Done. Drop the player on the Tester so they can verify
            // their new bindings live, same as Key Config.
            let staged = state.staging.clone();
            self.view = View::InputTester;
            self.pad_config = None;
            return Some(PauseAction::SetGamepadMap(staged));
        }
        None
    }

    pub(super) fn draw_pad_config<D: RaylibDraw>(
        &self,
        d: &mut D,
        font: &Font,
        family: GamepadFamily,
        y: f32,
        res: crate::config::Resolution,
    ) {
        let Some(state) = self.pad_config.as_ref() else {
            d.draw_text_ex(
                font,
                "(no capture in progress)",
                Vector2::new(32.0, y),
                crate::font::MONOGRAM_SIZE as f32,
                0.0,
                palette::engine_color(Pal::White),
            );
            return;
        };

        let prompt = if state.action_index < ACTION_COUNT {
            format!("Press button for: {}", ACTION_NAMES[state.action_index])
        } else {
            "Capture complete".to_string()
        };
        let rows: Vec<String> = ACTION_NAMES
            .iter()
            .enumerate()
            .map(|(i, name)| {
                let label = match state.staging.overrides.get(i).copied().flatten() {
                    Some(b) => button_label(b, family),
                    None => "--",
                };
                format!("{name}: {label}")
            })
            .collect();
        // Guide is silently refused by the capture; the footer
        // documents the useful gestures rather than the rejected ones.
        // A stick click (L3 or R3) undoes like BKSP, and Start on the
        // gamepad resets (parallels keyboard DEL).
        let screen = CaptureScreen {
            prompt: &prompt,
            rows: &rows,
            focus: state.action_index,
            footer: "ESC CANCEL  -  BKSP/L3 UNDO  -  DEL/START RESET",
            stacked: &["ESC CANCEL", "BKSP/L3 UNDO", "DEL/START RESET"],
        };
        draw_capture_screen(d, font, screen, y, res);
    }
}
