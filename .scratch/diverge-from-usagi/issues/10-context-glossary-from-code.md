# 10 — Extend CONTEXT.md glossary to cover the rest of the engine

Status: ready
Blocked-by:

## Parent

`.scratch/diverge-from-usagi/PRD.md`

## What to build

`CONTEXT.md` is the canonical domain glossary but only covers two domains
(**Input**, **Audio**). Large parts of the engine have no entries, so agents and
docs lack shared vocabulary for them. Mine the codebase and add definition-only
entries for the missing domains, matching the existing style.

Domains present in code but absent from the glossary (non-exhaustive — confirm
against `src/`):

- **Graphics / rendering** — render target, game-space pixels, the 320×180
  surface, pixel-perfect vs. aspect-fit scaling, letterbox, palette slot,
  tint/alpha, `_ex` variant convention. (`src/api.rs`, `gfx`)
- **Persistence** — save data, `game_id` namespacing, atomic write, the
  per-target save locations. (`src/save.rs`, `src/game_id.rs`, `src/settings.rs`)
- **Assets / VFS** — the virtual filesystem boundary, on-disk dev assets vs.
  bundled archive, the `data/` tree, path sandboxing. (`src/vfs.rs`,
  `src/assets.rs`)
- **Export / distribution** — `.neko` bundle, fused mode, magic bytes,
  per-platform runtime templates, the appended-bundle startup detection.
  (`src/export.rs`, `src/bundle.rs`, `src/templates.rs`, `src/main.rs`)
- **Session / live reload** — the run loop, the `_config`/`_init`/`_update`/
  `_draw` lifecycle, reset (F5), hot reload of script/sprites/palette/font.
  (`src/session.rs`)
- **Pause menu & menu items** — the built-in overlay, custom `neko.menu_item`
  registrations, input-config/remap sub-views. (`pause/`, `src/menu_items.rs`)
- **Tools** — the in-engine dev tools surface (tilepicker, jukebox, save
  inspector, palette), native-only gating. (`src/tools/`)
- **Effects / juice** — hitstop, screen shake, flash, slow-mo. (`effect.*`)
- **Font / palette** — baked glyph atlas (zTXt metadata), custom `font.png` /
  `palette.png` override scope. (`src/font_bake.rs`)
- **Platform** — the `neko.PLATFORM` targets, web/emscripten gating.

## Acceptance criteria

- [ ] New domain sections added with definition-only entries (no implementation
      detail, no specs) matching the existing Input/Audio entry style.
- [ ] Terminology is mined from the code's actual names, not invented; respects
      existing ADRs in each area.
- [ ] Cross-references stay consistent (e.g. fused mode ↔ bundle, save ↔
      game_id).
- [ ] No duplication of, or contradiction with, the existing Input/Audio
      entries.

## Blocked by

None — can start immediately.
