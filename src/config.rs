//! User-visible engine config returned by `_config()`. Loaded once
//! per session at startup (and once per `nekomata export` invocation),
//! and consumed by every other module that cares about
//! project-level settings (window title, save namespace, app icon,
//! pixel-perfect scaling).
//!
//! Two read paths share the same field-extraction logic:
//!
//! - **Runtime:** `Config::read_from_lua` against the live session
//!   Lua VM. Errors flow into `last_error` for the on-screen overlay.
//! - **Export:** `Config::read_for_export` spins up a throwaway VM,
//!   loads `main.lua`, calls `_config()`, and reads the same fields.
//!   Failures are silent so the export path can keep going with
//!   defaults rather than abort over a broken `_config()`.
//!
//! Centralizing here keeps the spin-up-a-VM-just-to-read-one-field
//! sprawl from creeping into `game_id`, `icon`, `macos_app`, etc.
//! `nekomata export` reads the config once and passes the resulting
//! struct down to every consumer.

use mlua::prelude::*;

/// Game render dimensions in pixels. Travels as a unit through every
/// pipeline step (window sizing, RT creation, view transform, capture,
/// pause-menu layout) so call sites can't accidentally swap the two
/// floats.
#[derive(Debug, Clone, Copy)]
pub struct Resolution {
    pub w: f32,
    pub h: f32,
}

impl Resolution {
    /// Engine default. Mirrored into Lua as `neko.GAME_W` /
    /// `neko.GAME_H` when `_config().game_width / game_height` are
    /// not set.
    pub const DEFAULT: Self = Self { w: 320.0, h: 180.0 };
}

impl Default for Resolution {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Default cell size, in pixels, of one tile in `sprites.png` when
/// `_config().sprite_size` isn't set. Mirrored into Lua as
/// `neko.SPRITE_SIZE`. Drives `gfx.spr` indexing, the tile-picker
/// tool's grid, and the window-icon slicer.
pub const DEFAULT_SPRITE_SIZE: i32 = 16;

/// Fully-resolved project config, with defaults filled in for any
/// fields `_config()` didn't set.
#[derive(Debug, Clone)]
pub struct Config {
    /// Display name from `_config().name`. Resolved (with the project
    /// directory as fallback) by `crate::project_name::ProjectName`.
    pub name: Option<String>,
    /// When `true`, the render target upscales at integer multiples
    /// only with letterbox bars filling any leftover window space.
    /// When `false` (default) the game fills the window while
    /// preserving aspect ratio, so bars only show on the axis with
    /// extra room.
    pub pixel_perfect: bool,
    /// Reverse-DNS id like `com.example.snake`. Optional;
    /// `GameId::resolve` falls back to a project-name-derived id
    /// when missing.
    pub game_id: Option<String>,
    /// 1-based tile index into `sprites.png` (same indexing as
    /// `gfx.spr`). `None` means "use the embedded nekomata default
    /// icon".
    pub icon: Option<u32>,
    /// Game render dimensions, defaulting to 320x180. Set via
    /// `_config().game_width` / `game_height`. The internal RT is
    /// sized to this; the window upscales to fit, preserving aspect
    /// ratio. Tested range is roughly 160..640 on either axis;
    /// pause-menu and tools UI may overflow or look sparse outside
    /// that band.
    pub resolution: Resolution,
    /// Side length, in pixels, of one cell in `sprites.png`. Defaults
    /// to 16. Set via `_config().sprite_size`. Drives `gfx.spr`
    /// indexing, the tile-picker tool's grid, and the window-icon
    /// slicer. The bundled `sprites.png` must use a multiple of this
    /// value on both axes; mismatches fall back to the default icon
    /// for the window-icon path.
    pub sprite_size: i32,
    /// When `true` (default) the engine intercepts Esc / P / Enter /
    /// gamepad Start to open its built-in pause menu. When `false` via
    /// `_config().pause_menu = false`, those keys flow through to user
    /// code so games can roll their own menu with the existing
    /// `neko.menu_item`, `neko.toggle_fullscreen`, `neko.quit`, and
    /// `input.key_*` APIs. Disabling also silences the Test / Configure
    /// Keys / Configure Gamepad screens, since they're sub-views of the
    /// same overlay.
    pub pause_menu: bool,
    /// Launch fullscreen on a player's first run. Only the default: once
    /// saved settings exist, the player's choice wins. Set via
    /// `_config().initial_fullscreen`.
    pub initial_fullscreen: bool,
    /// When `true` (default) the session stops calling `_update` while
    /// the game window is unfocused, and resumes when focus returns.
    /// `_draw` keeps running (the last frame stays on screen) and audio
    /// keeps playing. Set via `_config().pause_on_focus_lost = false` for
    /// games that should keep running in the background, e.g. idle games.
    pub pause_on_focus_lost: bool,
    /// Actions the **touch overlay** shows buttons for, as a bitmask in
    /// the same layout as the input snapshot's action bits (bit `i` =
    /// action `i + 1`). Set via `_config().touch_buttons = { input.LEFT,
    /// … }`. Zero (the default) means no overlay.
    pub touch_buttons: u32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            name: None,
            pixel_perfect: false,
            game_id: None,
            icon: None,
            resolution: Resolution::DEFAULT,
            sprite_size: DEFAULT_SPRITE_SIZE,
            pause_menu: true,
            initial_fullscreen: false,
            pause_on_focus_lost: true,
            touch_buttons: 0,
        }
    }
}

impl Config {
    /// Reads `_config()` out of an already-running Lua VM. Missing
    /// `_config()` returns defaults; a `_config()` that raises or
    /// returns a non-table fills `error_sink` (when `Some`) and
    /// also returns defaults. Per-field misses silently keep the
    /// default for that field, matching the runtime overlay's
    /// "broken config doesn't tear the session down" stance.
    pub fn read_from_lua(lua: &Lua, mut error_sink: Option<&mut Option<String>>) -> Self {
        let mut config = Self::default();
        let Ok(config_fn) = lua.globals().get::<LuaFunction>("_config") else {
            return config;
        };
        match config_fn.call::<LuaTable>(()) {
            Ok(tbl) => {
                // Use `Option<T>` so missing fields stay None (and the
                // Default value sticks). Reading a bool field directly
                // would coerce a missing/nil value to `false`, silently
                // overriding the default.
                if let Ok(Some(t)) = tbl.get::<Option<String>>("name") {
                    config.name = Some(t);
                }
                if let Ok(Some(t)) = tbl.get::<Option<bool>>("pixel_perfect") {
                    config.pixel_perfect = t;
                }
                if let Ok(Some(t)) = tbl.get::<Option<String>>("game_id") {
                    config.game_id = Some(t);
                }
                if let Ok(Some(n)) = tbl.get::<Option<u32>>("icon") {
                    config.icon = Some(n);
                }
                if let Ok(Some(w)) = tbl.get::<Option<f32>>("game_width")
                    && w >= 1.0
                {
                    config.resolution.w = w;
                }
                if let Ok(Some(h)) = tbl.get::<Option<f32>>("game_height")
                    && h >= 1.0
                {
                    config.resolution.h = h;
                }
                if let Ok(Some(s)) = tbl.get::<Option<i32>>("sprite_size")
                    && s >= 1
                {
                    config.sprite_size = s;
                }
                if let Ok(Some(b)) = tbl.get::<Option<bool>>("pause_menu") {
                    config.pause_menu = b;
                }
                if let Some(b) = strict_bool(&tbl, "initial_fullscreen", error_sink.as_deref_mut())
                {
                    config.initial_fullscreen = b;
                }
                if let Some(b) = strict_bool(&tbl, "pause_on_focus_lost", error_sink.as_deref_mut())
                {
                    config.pause_on_focus_lost = b;
                }
                config.touch_buttons = touch_buttons(&tbl, error_sink.as_deref_mut());
            }
            Err(e) => {
                let msg = format!("_config: {}", e);
                crate::msg::err!("{}", msg);
                if let Some(sink) = error_sink {
                    *sink = Some(msg);
                }
            }
        }
        config
    }

    /// Reads the project's config off-thread of any running session,
    /// for export-time consumers (`game_id::resolve_for_export`,
    /// `icon::resolve_icns_for_export`, future bundle metadata).
    /// Spins up a throwaway Lua VM, runs `main.lua`, and pulls the
    /// `_config()` table. Any failure (script load error,
    /// `_config()` raising, etc.) returns `Self::default()` so the
    /// export keeps moving rather than aborting over a broken
    /// project file.
    #[cfg(not(target_os = "emscripten"))]
    pub fn read_for_export(script_path: &std::path::Path) -> Self {
        use crate::api::{register_data_api, setup_api};
        use crate::assets::{install_require, load_script};
        use crate::vfs::{FsBacked, VirtualFs};
        use std::rc::Rc;

        let vfs: Rc<dyn VirtualFs> = Rc::new(FsBacked::from_script_path(script_path));
        // Match the runtime: unsafe_new so user `_config()` code can use
        // `debug.*` without crashing the export step. See session.rs.
        let lua = unsafe { Lua::unsafe_new() };
        if setup_api(&lua, false).is_err() {
            return Self::default();
        }
        if install_require(&lua, vfs.clone()).is_err() {
            return Self::default();
        }
        if register_data_api(&lua, vfs.clone()).is_err() {
            return Self::default();
        }
        if load_script(&lua, vfs.as_ref()).is_err() {
            return Self::default();
        }
        Self::read_from_lua(&lua, None)
    }
}

/// Reads `_config().touch_buttons`, a list of action constants, into
/// an action bitmask. An entry that isn't one of the seven actions is
/// reported through `error_sink` and skipped; duplicates are ignored. A
/// missing field reads as no buttons; a field that isn't a list is
/// reported and also reads as no buttons.
fn touch_buttons(tbl: &LuaTable, mut error_sink: Option<&mut Option<String>>) -> u32 {
    let mut report = |msg: String| {
        crate::msg::err!("{}", msg);
        if let Some(sink) = error_sink.as_deref_mut() {
            *sink = Some(msg);
        }
    };
    let list = match tbl.get::<LuaValue>("touch_buttons") {
        Ok(LuaValue::Table(list)) => list,
        Ok(LuaValue::Nil) | Err(_) => return 0,
        Ok(other) => {
            report(format!(
                "_config: touch_buttons must be a list of input actions, got {}",
                other.type_name()
            ));
            return 0;
        }
    };
    let action_count = crate::input::ACTION_NAMES.len() as i64;
    let mut buttons = 0;
    for (i, entry) in list.sequence_values::<LuaValue>().enumerate() {
        let action = match entry {
            Ok(LuaValue::Integer(n)) => Some(n),
            Ok(LuaValue::Number(n)) if n.fract() == 0.0 => Some(n as i64),
            _ => None,
        }
        .filter(|n| (1..=action_count).contains(n));
        match action {
            Some(n) => buttons |= crate::input::action_bit(n as u32),
            None => report(format!(
                "_config: touch_buttons[{}] is not an input action (input.LEFT … input.BTN3), skipped",
                i + 1
            )),
        }
    }
    buttons
}

/// Reads `_config().<key>` as a strict boolean. mlua's `bool` conversion
/// takes any value by truthiness, so a string would silently read as
/// `true`; instead a non-boolean is logged and recorded in `error_sink`,
/// and `None` (keep the default) is returned, as for a missing key.
fn strict_bool(tbl: &LuaTable, key: &str, error_sink: Option<&mut Option<String>>) -> Option<bool> {
    match tbl.get::<LuaValue>(key) {
        Ok(LuaValue::Boolean(b)) => Some(b),
        Ok(LuaValue::Nil) | Err(_) => None,
        Ok(other) => {
            let msg = format!(
                "_config: {key} must be a boolean, got {}",
                other.type_name()
            );
            crate::msg::err!("{}", msg);
            if let Some(sink) = error_sink {
                *sink = Some(msg);
            }
            None
        }
    }
}
