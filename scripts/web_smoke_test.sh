#!/usr/bin/env bash
# Web smoke test: stage the wasm runtime with web/shell.html and the bundle of
# tests/web-smoke/game (a game that plays a sound on its first frame), then
# load it in headless Chromium, Firefox and WebKit with Playwright. Each run
# fails if the wasm aborts, the AudioContext doesn't reach `running`, or no
# audio signal reaches the speakers.
#
# Usage: scripts/web_smoke_test.sh [playwright args...]
#   e.g. scripts/web_smoke_test.sh --project firefox
#
# Environment:
#   WEB_SMOKE_RUNTIME  dir holding nekomata.js + nekomata.wasm
#                      (default: target/wasm32-unknown-emscripten/release)
#   NEKOMATA           host nekomata binary that exports the bundle
#                      (default: `cargo run --release --quiet --`)
#   NEKO_SMOKE_FAULT   "abort" or "silent": inject that failure, to show the
#                      test catches it (the run must then fail)
#
# Needs node. Installs Playwright and its three browsers on first run (the
# browsers' system libraries are separate: `npx playwright install-deps` on
# Ubuntu, which is what CI does).
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
runtime="${WEB_SMOKE_RUNTIME:-$root/target/wasm32-unknown-emscripten/release}"
stage="$root/target/web-smoke"
smoke="$root/tests/web-smoke"

for f in nekomata.js nekomata.wasm; do
  if [ ! -f "$runtime/$f" ]; then
    echo "[web-smoke] $runtime/$f is missing; run \`just build-web-release\` first" >&2
    exit 1
  fi
done

rm -rf "$stage"
mkdir -p "$stage"
cp "$root/web/shell.html" "$stage/index.html"
cp "$runtime/nekomata.js" "$runtime/nekomata.wasm" "$stage/"

if [ -n "${NEKOMATA:-}" ]; then
  "$NEKOMATA" export "$smoke/game" --target bundle -o "$stage/game.neko"
else
  (cd "$root" && cargo run --release --quiet -- export "$smoke/game" --target bundle -o "$stage/game.neko")
fi

cd "$smoke"
if [ ! -d node_modules ]; then
  npm ci --ignore-scripts
fi
npx playwright install chromium firefox webkit
WEB_SMOKE_DIR="$stage" npx playwright test "$@"
