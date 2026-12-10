# Shared Android toolchain lookup, sourced by the Android build scripts.
# See DEVELOPING.md "Android Build Notes".
#
# Finds the NDK the same way sola-raylib's build script does:
# ANDROID_NDK_HOME, then ANDROID_NDK_ROOT, then the newest `ndk/<version>`
# under ANDROID_HOME or ANDROID_SDK_ROOT. Exports ANDROID_NDK_HOME so the
# Cargo build scripts agree with us.

# With no SDK variable set, use Android Studio's default SDK folder, so a
# standard install builds without any exports. CI sets ANDROID_HOME itself.
if [ -z "${ANDROID_HOME:-}" ] && [ -z "${ANDROID_SDK_ROOT:-}" ]; then
  case "$(uname -s)" in
    Darwin) android_default_sdk="$HOME/Library/Android/sdk" ;;
    *) android_default_sdk="$HOME/Android/Sdk" ;;
  esac
  if [ -d "$android_default_sdk" ]; then
    ANDROID_HOME="$android_default_sdk"
    export ANDROID_HOME
  fi
fi

# minSdk. Rust's std calls bionic functions that only exist from API 28,
# so a lower level gives a library that fails to load.
ANDROID_API_LEVEL="${ANDROID_API_LEVEL:-28}"
export ANDROID_API_LEVEL

# The ABIs we ship. arm64-v8a is phones; x86_64 is the emulator.
ANDROID_ABIS=(arm64-v8a x86_64)

android_find_ndk() {
  local cand
  for cand in "${ANDROID_NDK_HOME:-}" "${ANDROID_NDK_ROOT:-}"; do
    if [ -n "$cand" ] && [ -d "$cand/toolchains/llvm" ]; then
      echo "$cand"
      return 0
    fi
  done
  local sdk
  for sdk in "${ANDROID_HOME:-}" "${ANDROID_SDK_ROOT:-}"; do
    if [ -n "$sdk" ] && [ -d "$sdk/ndk" ]; then
      cand="$(find "$sdk/ndk" -mindepth 1 -maxdepth 1 -type d | sort -V | tail -1)"
      if [ -n "$cand" ] && [ -d "$cand/toolchains/llvm" ]; then
        echo "$cand"
        return 0
      fi
    fi
  done
  return 1
}

if ! ANDROID_NDK_HOME="$(android_find_ndk)"; then
  echo "[nekomata] Android NDK not found. Set ANDROID_NDK_HOME (NDK r27d), or ANDROID_HOME with the NDK under ndk/. See DEVELOPING.md." >&2
  exit 1
fi
export ANDROID_NDK_HOME

case "$(uname -s)" in
  Linux) android_host=linux-x86_64 ;;
  Darwin) android_host=darwin-x86_64 ;;
  *)
    echo "[nekomata] Android builds need a Linux or macOS host." >&2
    exit 1
    ;;
esac
ANDROID_LLVM="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/$android_host"

# The Rust target triple for an NDK ABI.
android_rust_target() {
  case "$1" in
    arm64-v8a) echo aarch64-linux-android ;;
    x86_64) echo x86_64-linux-android ;;
    *)
      echo "[nekomata] unsupported Android ABI: $1 (want: ${ANDROID_ABIS[*]})" >&2
      return 1
      ;;
  esac
}

# The NDK's per-API clang wrapper for an ABI, e.g. aarch64-linux-android28-clang.
android_clang() {
  local triple
  triple="$(android_rust_target "$1")" || return 1
  echo "$ANDROID_LLVM/bin/${triple}${ANDROID_API_LEVEL}-clang"
}

# The NDK's API-level stub libraries for an ABI: what the device exports.
android_stub_dir() {
  local triple
  triple="$(android_rust_target "$1")" || return 1
  echo "$ANDROID_LLVM/sysroot/usr/lib/$triple/$ANDROID_API_LEVEL"
}
