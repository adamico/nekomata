# 01 — Atomic cosmetic rename (once name is chosen)

Status: needs-info
Blocked-by: final project name (undecided)

## Parent

`.scratch/diverge-from-usagi/PRD.md`

## What to build

A single, atomic search-replace pass that renames every `usagi`-derived
identifier once the new project name is decided. Deferred deliberately so the
mechanical sever could land without bikeshedding the name.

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

Final name undecided — that is the only blocker.
