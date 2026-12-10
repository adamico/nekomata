#!/usr/bin/env bash
# Symbol audit for the Android library. Usage:
#
#   scripts/android_symbol_audit.sh <libnekomata.so> <abi>
#
# A library that imports a symbol the device doesn't have fails to load,
# and the user sees "app has stopped" with nothing from us in logcat. This
# turns that into a build failure. It checks that:
#
# - every library it needs (DT_NEEDED) is a system library at our API level;
# - every non-weak undefined symbol is exported by one of those libraries'
#   API-level stubs in the NDK (so nothing newer than minSdk sneaks in);
# - it exports `main` and `ANativeActivity_onCreate`, the entry points;
# - no GLFW symbol is defined or imported (raylib's desktop backend has
#   no business in an Android build);
# - every LOAD segment is aligned to at least 16 KB, so the library loads
#   on devices with 16 KB pages.
#
# Exits non-zero, listing every problem, if any check fails.
set -euo pipefail

if [ "$#" -ne 2 ]; then
  echo "usage: $0 <lib.so> <abi>" >&2
  exit 2
fi
lib="$1"
abi="$2"

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=android_env.sh
source "$here/android_env.sh"

nm="$ANDROID_LLVM/bin/llvm-nm"
readelf="$ANDROID_LLVM/bin/llvm-readelf"
stubs="$(android_stub_dir "$abi")"

if [ ! -f "$lib" ]; then
  echo "[nekomata] audit: no such file: $lib" >&2
  exit 2
fi
if [ ! -d "$stubs" ]; then
  echo "[nekomata] audit: no API $ANDROID_API_LEVEL stubs at $stubs" >&2
  exit 2
fi

problems=()

# Libraries the .so needs at load time. Each must be a system library.
mapfile -t needed < <("$readelf" -dW "$lib" | sed -n 's/.*(NEEDED).*\[\(.*\)\].*/\1/p')
available=()
for n in "${needed[@]}"; do
  if [ -f "$stubs/$n" ]; then
    available+=("$stubs/$n")
  else
    problems+=("needs $n, which is not a system library at API $ANDROID_API_LEVEL")
  fi
done

# Everything those libraries export at our API level.
exported="$(mktemp)"
trap 'rm -f "$exported"' EXIT
for stub in "${available[@]}"; do
  "$nm" -D --defined-only -P "$stub" | awk '{ sub(/@.*/, "", $1); print $1 }'
done | sort -u >"$exported"

# Non-weak undefined symbols must resolve against them. Weak ones may be
# absent (the loader leaves them null, and callers check).
while read -r name type _; do
  name="${name%%@*}"
  case "$type" in
    w | v) continue ;;
  esac
  if ! grep -qxF -- "$name" "$exported"; then
    problems+=("undefined symbol $name is not exported by any needed system library at API $ANDROID_API_LEVEL")
  fi
done < <("$nm" -D --undefined-only -P "$lib")

# The entry points: the C `main` raylib's glue calls, and the
# `ANativeActivity_onCreate` the framework looks up after loading us.
for sym in main ANativeActivity_onCreate; do
  if ! "$nm" -D --defined-only -P "$lib" | awk '{ print $1 }' | grep -qxF "$sym"; then
    problems+=("does not export $sym, which Android needs to start the app")
  fi
done

# No GLFW, defined or imported.
while read -r name _; do
  problems+=("GLFW symbol $name (the desktop backend leaked in)")
done < <("$nm" -D -P "$lib" | grep -i '^_*glfw' || true)

# 16 KB page alignment on every LOAD segment.
while read -r align; do
  if [ $((align)) -lt 16384 ]; then
    problems+=("a LOAD segment is aligned to $align, below 16 KB (link with -Wl,-z,max-page-size=16384)")
  fi
done < <("$readelf" -lW "$lib" | awk '$1 == "LOAD" { print $NF }')

if [ "${#problems[@]}" -gt 0 ]; then
  echo "[nekomata] audit FAILED for $lib ($abi, API $ANDROID_API_LEVEL):" >&2
  printf '  - %s\n' "${problems[@]}" >&2
  exit 1
fi
echo "[nekomata] audit ok: $lib ($abi, API $ANDROID_API_LEVEL, needs: ${needed[*]})"
