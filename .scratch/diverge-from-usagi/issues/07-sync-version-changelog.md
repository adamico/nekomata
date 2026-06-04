# 07 — Sync stale version & release references to v1.1.0

Status: ready
Blocked-by:

## Parent

`.scratch/diverge-from-usagi/PRD.md`

## What to build

Bring the version/release references in sync with reality. `Cargo.toml` is at
`1.1.0` and tag `v1.1.0` exists, but the docs lag:

- `CHANGELOG.md` has only an `UNRELEASED` divergence note, no versioned section.
- `README_DEV.md` says "Latest release: **v1.0.0**" (stale).

**Decision (already made):** `v1.1.0` is the fork's first release. The fork
inherits the upstream usagi numbering rather than resetting. Promote the current
`UNRELEASED` content into a `## 1.1.0` section dated for the release, keeping the
fork-provenance and divergence notes (atomic rename, branding sweep, feature
pruning, `game_id`/save-data break).

Verify no other stale hardcoded version strings remain. Install scripts
(`website/install.sh`, `website/install.ps1`) resolve the version dynamically
from the GitHub "latest" redirect, so they need no change (the `v0.7.0` in the
ps1 header is only an illustrative env-var example). Check `Formula/nekomata.rb`
for a pinned version/sha that would also need to read v1.1.0.

## Acceptance criteria

- [ ] `CHANGELOG.md` has a `## 1.1.0` section (with date) capturing the fork's
      first release; `UNRELEASED` either emptied or removed.
- [ ] `README_DEV.md` "Latest release" line reads `v1.1.0`.
- [ ] No other doc/config claims a release version other than `v1.1.0`
      (Formula checked; install scripts confirmed dynamic).
- [ ] `just ok` green.

## Blocked by

None — can start immediately.
