#!/usr/bin/env bash
# Package the Android runtime template for a release. Usage:
#
#   scripts/package_android_template.sh <version> <out-dir> [template-dir]
#
# Writes <out-dir>/nekomata-<version>-android.tar.gz and its .sha256
# sidecar (sha256sum format, like every release asset) from template-dir,
# default target/android-template (assembled by scripts/build_android.sh).
# The archive holds lib/<abi>/libnekomata.so for every shipped ABI,
# framework/android.jar and THIRD_PARTY_LICENSES.md at its root, the
# layout `nekomata export --target android` reads from its cache.
#
# Fails unless every shipped ABI and the jar are present: a release
# template missing one would still export, but without that ABI.
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
root="$(cd "$here/.." && pwd)"
# shellcheck source=android_env.sh
source "$here/android_env.sh"

if [ "$#" -lt 2 ] || [ "$#" -gt 3 ]; then
  sed -n '2,14p' "$0" | sed 's/^# \{0,1\}//' >&2
  exit 2
fi
version="$1"
out_dir="$2"
template="${3:-$root/target/android-template}"

fail() {
  echo "[nekomata] $*" >&2
  exit 1
}

[ -n "$version" ] || fail "empty version"
[ -d "$template" ] || fail "no template at $template (run scripts/build_android.sh)"
for abi in "${ANDROID_ABIS[@]}"; do
  lib="$template/lib/$abi/libnekomata.so"
  [ -f "$lib" ] || fail "missing $lib: the release template needs every ABI (${ANDROID_ABIS[*]})"
  [ "$(head -c 4 "$lib" | od -An -tx1 | tr -d ' \n')" = 7f454c46 ] || fail "$lib is not an ELF file"
done
[ -f "$template/framework/android.jar" ] || fail "missing $template/framework/android.jar (the API 34 jar)"

stage="$(mktemp -d)"
trap 'rm -rf "$stage"' EXIT
for abi in "${ANDROID_ABIS[@]}"; do
  mkdir -p "$stage/lib/$abi"
  cp "$template/lib/$abi/libnekomata.so" "$stage/lib/$abi/"
done
mkdir -p "$stage/framework"
cp "$template/framework/android.jar" "$stage/framework/"
cp "$root/THIRD_PARTY_LICENSES.md" "$stage/"

mkdir -p "$out_dir"
archive="nekomata-$version-android.tar.gz"
tar -czf "$out_dir/$archive" -C "$stage" lib framework THIRD_PARTY_LICENSES.md
# Hashed from inside out_dir so the sidecar names the bare file, as the
# other release assets do.
(cd "$out_dir" && sha256sum "$archive" > "$archive.sha256")
echo "[nekomata] wrote $out_dir/$archive and $archive.sha256"
