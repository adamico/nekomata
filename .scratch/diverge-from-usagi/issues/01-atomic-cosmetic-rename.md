# 01 — Atomic cosmetic rename to `nekomata`

Status: done
Blocked-by: none

## Outcome

Crate/binary → `nekomata`; Lua API global table → `neko`; bundle extension
→ `.neko`; magic bytes `NEKOMBND`/`NEKOMEXE`; `game_id` domain `com.nekomata`;
FFI symbols `neko_save_*`/`neko_fullscreen_*` (Rust↔JS↔`--js-library` flags);
files renamed (`meta/nekomata.lua`, `runtime/nekomata.lua`, `web/neko_*.js`,
`hello_nekomata.lua`, `nekomata_shim.lua`, `Formula/nekomata.rb`, `NEKOMATA.md`).
`just ok` green (492 tests, fmt, clippy). Rename driver kept at
`scripts/rename_to_nekomata.sh`.

NOTE: validated end-to-end in a browser (snake on web): bundle loads from
`/game.neko`, font atlas renders, `neko.save`/`neko.load` round-trips through
`neko_save_*` into `localStorage` under `neko.save.com.nekomata.*`.

LESSON: native `just ok` is necessary but NOT sufficient for a rename — it
doesn't load the bundled font, the web FFI, or a real bundle. Two runtime-only
casualties slipped past 492 green tests and only surfaced on launch: the bundle
extension split `.neko`/`.nekomata` (commit 737ee9d) and the font zTXt keyword
mismatch in the committed atlas (commit 23014a8). Any future rename must be
smoke-tested with an actual engine launch (`nekomata run` or `just serve-web`),
not just the test suite. Distribution/community refs (`usagiengine.com`, `brettchalupa`
release base, `r/UsagiEngine`, Homebrew formula, install scripts) intentionally
left to [[02-upstream-fetch-endpoints]].

## Parent

`.scratch/diverge-from-usagi/PRD.md`

## Name

**`nekomata`** (猫又/猫股 — a forked-tail yōkai cat; the 股 writing literally
encodes "forked", apt for a fork). Collision check (2026-06): crates.io free;
no competing game engine; GitHub org handles `nekomata`/`nekomata-d` taken so
host under `adamico/nekomata`; only same-name trademarks are apparel (class 25),
not software — avoid implying any apparel-brand association. Crate name reserved
on crates.io as a placeholder.

## What to build

A single, atomic search-replace pass that renames every `usagi`-derived
identifier to `nekomata`. Deferred deliberately so the mechanical sever could
land without bikeshedding the name.

Rename blast radius (every site found 2026-06):

- Cargo crate `name = "usagi"` + the produced binary `usagi`.
- `.usagi` bundle extension **and** the fused-mode magic-byte detection in
  `src/main.rs`.
- `game_id` namespacing → save dirs, web localStorage key, macOS
  `CFBundleIdentifier` (changing this orphans existing save data — fine while
  private/early).
- Lua API table `usagi`, `runtime/usagi.lua`, `meta/usagi.lua`.
- `Formula/usagi.rb` (Homebrew), `website/`, README/docs branding.
- Logo asset `website/card-logo.png` and any pixel-art bunny mark.

## Acceptance criteria

- [ ] No occurrence of `usagi` (case-insensitive) outside `THIRD_PARTY_LICENSES`
      and the deliberate "forked from usagi" provenance lines.
- [ ] `just ok` green after rename.
- [ ] Bundle extension + magic bytes consistent between writer and detector.
- [ ] `game_id` change documented in CHANGELOG (save-data break).

## Blocked by

None — name (`nekomata`) chosen, crate reserved.
