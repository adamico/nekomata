#!/usr/bin/env bash
# Build libnekomata.so for Android and audit it. Usage:
#
#   scripts/build_android.sh [--debug] [--crash-test] [abi...]
#
# ABIs default to every shipped one (arm64-v8a x86_64). Release unless
# --debug. --crash-test adds the debug.nekomata.crash trigger (the
# android-crash-test feature); never ship such a library. Each library
# lands in target/android/<abi>/libnekomata.so, is checked by
# scripts/android_symbol_audit.sh, and goes into the export template
# target/android-template/. See DEVELOPING.md "Android Build Notes".
#
# The library is built as a cdylib with `cargo rustc`, because Cargo.toml
# lists only `rlib` (ADR 0009). The linker and C compilers are the NDK's
# per-API clang wrappers, passed through environment variables so no
# machine-specific path has to live in a config file.
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
root="$(cd "$here/.." && pwd)"
# shellcheck source=android_env.sh
source "$here/android_env.sh"

profile=release
features=()
abis=()
for arg in "$@"; do
  case "$arg" in
    --debug) profile=debug ;;
    --crash-test) features=(--features android-crash-test) ;;
    -h | --help)
      sed -n '2,16p' "$0" | sed 's/^# \{0,1\}//'
      exit 0
      ;;
    *) abis+=("$arg") ;;
  esac
done
[ "${#abis[@]}" -gt 0 ] || abis=("${ANDROID_ABIS[@]}")

cd "$root"
for abi in "${abis[@]}"; do
  target="$(android_rust_target "$abi")"
  clang="$(android_clang "$abi")"
  if [ ! -x "$clang" ]; then
    echo "[nekomata] missing NDK clang wrapper: $clang" >&2
    exit 1
  fi
  if ! rustup target list --installed 2>/dev/null | grep -qx "$target"; then
    echo "[nekomata] Rust target $target is not installed: rustup target add $target" >&2
    exit 1
  fi

  upper="$(echo "$target" | tr 'a-z-' 'A-Z_')"
  lower="${target//-/_}"
  echo "[nekomata] building libnekomata.so for $abi ($target, API $ANDROID_API_LEVEL, $profile)"
  # The link flags (16 KB pages, static libc++) are in .cargo/config.toml.
  # A RUSTFLAGS in the environment would replace them; the audit's page
  # alignment check catches that.
  release=()
  [ "$profile" = release ] && release=(--release)
  env \
    "CARGO_TARGET_${upper}_LINKER=$clang" \
    "CC_${lower}=$clang" \
    "CXX_${lower}=${clang}++" \
    "AR_${lower}=$ANDROID_LLVM/bin/llvm-ar" \
    cargo rustc --lib --crate-type cdylib --target "$target" "${release[@]}" "${features[@]}"

  out="target/android/$abi"
  mkdir -p "$out"
  cp "target/$target/$profile/libnekomata.so" "$out/libnekomata.so"
  "$here/android_symbol_audit.sh" "$out/libnekomata.so" "$abi"
done
echo "[nekomata] Android libraries in target/android/"

# A local runtime template for `nekomata export --target android
# --template-path target/android-template`: this run's libraries plus the
# API 34 framework jar the APK's manifest is compiled against. The `apk`
# crate can't parse the API 35+ jars, so it has to be 34.
template="target/android-template"
rm -rf "$template"
for abi in "${abis[@]}"; do
  mkdir -p "$template/lib/$abi"
  cp "target/android/$abi/libnekomata.so" "$template/lib/$abi/"
done
# Export refuses a template missing an ABI, unless the template says it
# was built for fewer on purpose (src/android/apk_layout.rs,
# PARTIAL_ABIS_FILE). Release packaging never copies this note.
if [ "${abis[*]}" != "${ANDROID_ABIS[*]}" ]; then
  printf '%s\n' "${abis[@]}" > "$template/partial-abis.txt"
  echo "[nekomata] $template/ holds only: ${abis[*]} (noted in partial-abis.txt)"
fi
jar=""
for sdk in "${ANDROID_HOME:-}" "${ANDROID_SDK_ROOT:-}"; do
  if [ -n "$sdk" ] && [ -f "$sdk/platforms/android-34/android.jar" ]; then
    jar="$sdk/platforms/android-34/android.jar"
    break
  fi
done
if [ -n "$jar" ]; then
  mkdir -p "$template/framework"
  cp "$jar" "$template/framework/android.jar"
  echo "[nekomata] Android runtime template in $template/"
else
  echo "[nekomata] no API 34 android.jar under \$ANDROID_HOME/platforms/android-34;" \
    "$template/ has no framework/android.jar, so exports from it fail." \
    "Install it with: sdkmanager 'platforms;android-34'" >&2
fi
