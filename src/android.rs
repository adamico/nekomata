//! The Android entry (ADR 0009). Android loads the engine as
//! `libnekomata.so` from a NativeActivity. raylib's `native_app_glue`
//! runs `android_main` on the app thread, which sets the window up and
//! then calls the C `main` exported here.
//!
//! This module is the only Android entry and holds the Android-only FFI.
//! `main` reads the game's bundle from the APK's `assets/game.neko` and
//! runs it through the same path fused mode uses.

use crate::bundle::Bundle;
use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::path::PathBuf;

/// Where export puts the bundle in the APK: `assets/game.neko`. The
/// asset manager names it without the `assets/` prefix.
const BUNDLE_ASSET: &str = "game.neko";

/// `AASSET_MODE_STREAMING` from `android/asset_manager.h`.
const AASSET_MODE_STREAMING: c_int = 2;

/// Logcat tag for every engine message.
const LOG_TAG: &str = "nekomata";

/// Logcat priorities, as `android/log.h` numbers them.
#[derive(Clone, Copy, Debug)]
#[repr(i32)]
pub enum LogPriority {
    Debug = 3,
    Info = 4,
    Warn = 5,
    Error = 6,
}

unsafe extern "C" {
    // liblog and libandroid, which sola-raylib links on Android.
    fn __android_log_write(prio: c_int, tag: *const c_char, text: *const c_char) -> c_int;
    fn AAssetManager_open(mgr: *mut c_void, filename: *const c_char, mode: c_int) -> *mut c_void;
    fn AAsset_getLength64(asset: *mut c_void) -> i64;
    fn AAsset_read(asset: *mut c_void, buf: *mut c_void, count: usize) -> c_int;
    fn AAsset_close(asset: *mut c_void);
}

/// Writes one message to logcat under the `nekomata` tag. A message
/// with an interior NUL is cut at it rather than dropped.
pub fn log(priority: LogPriority, message: &str) {
    let text = CString::new(message).unwrap_or_else(|e| {
        let end = e.nul_position();
        CString::new(&message[..end]).expect("cut before the first NUL")
    });
    let tag = CString::new(LOG_TAG).expect("tag has no NUL");
    // SAFETY: both pointers are valid NUL-terminated strings for the call.
    unsafe {
        __android_log_write(priority as c_int, tag.as_ptr(), text.as_ptr());
    }
}

/// The C `main` raylib's `android_main` calls once the native window
/// exists. Returning ends the app. The glue's `argc` / `argv` carry
/// nothing and are ignored.
#[unsafe(no_mangle)]
pub extern "C" fn main(_argc: c_int, _argv: *mut *mut c_char) -> c_int {
    // The first breadcrumb: if it's missing from logcat, the library
    // never loaded (see the symbol audit in DEVELOPING.md).
    crate::msg::info!("boot: nekomata {} android", env!("CARGO_PKG_VERSION"));
    let result = load_bundle().and_then(|bundle| {
        crate::msg::info!(
            "bundle: {} file(s), {} bytes (from APK assets)",
            bundle.file_count(),
            bundle.total_bytes()
        );
        crate::run_bundled(bundle, false)
    });
    match result {
        Ok(()) => 0,
        Err(e) => {
            crate::msg::err!("{e}");
            1
        }
    }
}

/// Reads and parses the bundle export packed into the APK.
fn load_bundle() -> crate::Result<Bundle> {
    let bytes = read_asset(BUNDLE_ASSET)
        .map_err(|e| crate::Error::Cli(format!("reading APK asset {BUNDLE_ASSET}: {e}")))?;
    Bundle::deserialize(&mut std::io::Cursor::new(bytes))
        .map_err(|e| crate::Error::Cli(format!("loading bundle {BUNDLE_ASSET}: {e}")))
}

/// Reads a whole file from the APK's `assets/` folder.
fn read_asset(name: &str) -> std::io::Result<Vec<u8>> {
    // SAFETY: plain call; null until `android_main` has run, which is
    // always before `main`.
    let mgr = unsafe { sola_raylib::ffi::android::sola_android_asset_manager() };
    if mgr.is_null() {
        return Err(std::io::Error::other("no asset manager"));
    }
    let c_name = CString::new(name).map_err(|_| std::io::Error::other("NUL in asset name"))?;
    // SAFETY: `mgr` is the activity's live asset manager, `c_name` is a
    // valid C string, and the asset is closed on every path below.
    unsafe {
        let asset = AAssetManager_open(mgr, c_name.as_ptr(), AASSET_MODE_STREAMING);
        if asset.is_null() {
            return Err(std::io::Error::from(std::io::ErrorKind::NotFound));
        }
        let mut bytes = Vec::with_capacity(AAsset_getLength64(asset).max(0) as usize);
        let mut chunk = [0u8; 16 * 1024];
        let result = loop {
            let n = AAsset_read(asset, chunk.as_mut_ptr().cast(), chunk.len());
            match n {
                0 => break Ok(bytes),
                n if n < 0 => break Err(std::io::Error::other("read failed")),
                n => bytes.extend_from_slice(&chunk[..n as usize]),
            }
        };
        AAsset_close(asset);
        result
    }
}

/// The app's private data folder (`/data/user/0/<package>/files`), which
/// holds save data, settings and remaps. `None` before `android_main`
/// has run or if the platform gave no folder.
pub fn data_path() -> Option<PathBuf> {
    // SAFETY: plain call; returns null or the activity's
    // `internalDataPath`, a NUL-terminated string the activity owns for
    // its lifetime. It's copied out before returning.
    let ptr = unsafe { sola_raylib::ffi::android::sola_android_data_path() };
    if ptr.is_null() {
        return None;
    }
    // SAFETY: non-null, NUL-terminated (see above).
    let path = unsafe { CStr::from_ptr(ptr) }.to_str().ok()?;
    (!path.is_empty()).then(|| PathBuf::from(path))
}

/// The framework's entry into the app, which it looks up after loading
/// the library. The NDK glue defines it inside raylib's static archive,
/// where the cdylib's version script would hide it, so sola-raylib
/// compiles the glue's copy under another name and this exports the
/// real one.
///
/// # Safety
///
/// Called only by the Android framework, with its own activity and
/// saved-state pointers, which are passed through unchanged.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ANativeActivity_onCreate(
    activity: *mut c_void,
    saved_state: *mut c_void,
    saved_state_size: usize,
) {
    // SAFETY: forwards the framework's arguments to the glue unchanged.
    unsafe {
        sola_raylib::ffi::android::__sola_anative_activity_on_create(
            activity,
            saved_state,
            saved_state_size,
        );
        // Runs on the UI thread, the one place the system bars can be
        // hidden from.
        crate::android_immersive::install(activity);
    }
}
