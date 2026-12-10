//! Where things live in an Android runtime template and in the APK made
//! from it. Export (desktop) writes these paths and the runtime (Android)
//! reads them, so this is the one place they're spelled.

// The runtime reads only the bundle; the rest is the template and APK
// shape export writes.
#![cfg_attr(android, allow(dead_code))]

/// The library the NativeActivity loads: `lib/<abi>/libnekomata.so`.
pub const LIB_NAME: &str = "nekomata";

/// The APK folder the asset manager reads from.
pub const ASSETS_DIR: &str = "assets";

/// The game's bundle in the APK, as the asset manager names it (without
/// the [`ASSETS_DIR`] prefix).
pub const BUNDLE_ASSET: &str = "game.neko";

/// Where the template keeps the API 34 framework jar the APK's manifest
/// is compiled against.
pub const FRAMEWORK_JAR: &str = "framework/android.jar";

/// In a template built for fewer than every ABI (`just build-android
/// x86_64`), the ABIs it was built for, one per line. A template without
/// it must hold every ABI. Release templates never carry it.
pub const PARTIAL_ABIS_FILE: &str = "partial-abis.txt";

/// An ABI's library inside the template, and inside the APK.
pub fn lib_path(abi: &str) -> String {
    format!("lib/{abi}/lib{LIB_NAME}.so")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn libraries_sit_in_per_abi_folders() {
        assert_eq!(lib_path("x86_64"), "lib/x86_64/libnekomata.so");
    }
}
