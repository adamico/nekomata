# 09 — Prune & correct README_DEV.md (public manual)

Status: ready
Blocked-by:

## Parent

`.scratch/diverge-from-usagi/PRD.md`

## What to build

`README_DEV.md` is the real public manual (the private `README.md` is just a
stub) and is copied verbatim into every project as `NEKOMATA.md` by
`nekomata init`. It still carries upstream-usagi leftovers and at least one
factually wrong section that misleads users following the docs. Sweep it.

Known defects (1845-line file):

- **Dead env vars.** The "Verbose mode" section documents `USAGI_VERBOSE=1` /
  `USAGI_RAYLIB_VERBOSE=1`, but the engine reads `NEKOMATA_VERBOSE` /
  `NEKOMATA_RAYLIB_VERBOSE` (`src/session.rs`, `src/msg.rs`, `src/tools/mod.rs`).
  Copy-pasting from the manual does nothing. Rename the section heading, prose,
  and the example command.
- **Bunny branding.** Logo alt text, the default-icon prose ("embedded Nekomata
  bunny", "defaults to Nekomata bunny"), and the `<img>` alt all describe a
  rabbit. Nekomata is a forked-tail cat yōkai — align the identity (this is the
  same class of leftover swept in [[06-branding-sweep]], which didn't reach this
  file's prose).
- **Upstream author refs.** Example `game_id` strings use
  `com.brettmakesgames.snake`. Replace with a neutral fork-appropriate example.

While in the file, do a broader pass for other stale or contradictory content:
verify section accuracy against the current API surface in `src/api.rs` /
`meta/nekomata.lua`, fix dead links, and prune anything inherited that no longer
applies. Keep deliberate "forked from usagi" provenance lines.

## Acceptance criteria

- [ ] No `USAGI_`-prefixed env var (or any dead identifier) documented; verbose
      section matches the real `NEKOMATA_VERBOSE` / `NEKOMATA_RAYLIB_VERBOSE`.
- [ ] No "bunny"/rabbit branding; default-icon and logo prose describe nekomata.
- [ ] No `brettmakesgames` / `brettchalupa` refs outside intentional provenance.
- [ ] Documented API/flags spot-checked against `src/api.rs` and the CLI;
      no references to removed or renamed surface.
- [ ] If `README_DEV.md` is mirrored into `NEKOMATA.md` / `nekomata init`
      output, the regenerated copy reflects the fixes.

## Blocked by

None — can start immediately.
