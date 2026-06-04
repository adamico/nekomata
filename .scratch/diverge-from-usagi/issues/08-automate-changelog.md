# 08 — Automate CHANGELOG.md generation from conventional commits

Status: ready
Blocked-by: 07

## Parent

`.scratch/diverge-from-usagi/PRD.md`

## What to build

Stop hand-maintaining `CHANGELOG.md`. The repo already enforces Conventional
Commits (PRs are renamed to them), so the changelog can be derived from history
rather than written by hand — which is what let it drift to a stale state (see
[[07-sync-version-changelog]]).

Add a `just changelog` recipe that regenerates `CHANGELOG.md` from the
conventional-commit history (e.g. `git-cliff`), grouping by type
(feat/fix/docs/chore...) under each version tag. Preserve the fork-provenance
header ("Divergence history for this private fork... pre-fork history lives in
upstream") via the generator's config, and start the generated range at the fork
point so upstream usagi commits don't flood the log.

Wire a drift check into the `just ok` gate the same way `just licenses` is
guarded: CI fails if the committed `CHANGELOG.md` differs from a fresh
regeneration. Document the recipe in CLAUDE.md alongside the other generated-file
notes (THIRD_PARTY_LICENSES).

## Acceptance criteria

- [ ] `just changelog` regenerates `CHANGELOG.md` from conventional commits.
- [ ] Generated output keeps the fork-provenance header and starts at the fork
      point (no upstream usagi commit spam).
- [ ] `just ok` (or CI) fails on changelog drift, mirroring the licenses check.
- [ ] Generator config committed; tool dependency noted (like `cargo-about`).
- [ ] CLAUDE.md documents the recipe under generated-file conventions.
- [ ] Running the new recipe reproduces the v1.1.0 section from issue 07
      byte-for-byte (or 07's manual section is replaced by generated output).

## Blocked by

- [[07-sync-version-changelog]] — establishes the v1.1.0 section and format the
  generator must reproduce.
