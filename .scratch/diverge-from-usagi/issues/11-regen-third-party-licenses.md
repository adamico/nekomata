# 11 — Regenerate THIRD_PARTY_LICENSES.md and fix the docs on its CI check

Status: ready-for-human
Blocked-by:

## Parent

`.scratch/diverge-from-usagi/PRD.md`

## What to build

The security bump (zip 8 → 9 plus patched rustls, rustls-webpki, webpki-roots,
serde_json, libz-sys, anyhow, rustix, pin-project-lite) and the website removal
changed the dependency set, but `THIRD_PARTY_LICENSES.md` wasn't regenerated.
It still lists `zip 8.6.0` and the old versions of the other bumped crates, and
doesn't list the new `nix` / `cfg_aliases` dependencies that zip 9 pulls in.

It was left out of the dep-bump PR on purpose: the cargo-about available in
the cloud session (0.9.3) reorders the whole file (~8.5k changed lines), because
cargo-about picks one "representative" LICENSE per SPDX group and the pick
varies by environment and version (see `DEVELOPING.md` → Third-party licenses).
Regenerate it on the maintainer's machine so the diff stays reviewable.

Also fix the docs, which contradict each other about CI:

- `justfile` (`licenses` recipe doc) says "CI fails if this output drifts from
  what's committed".
- `CLAUDE.md` says "CI fails if it drifts".
- `DEVELOPING.md` says it is regenerated at release prep, **not** checked in CI
  (flaky diffs), and `.github/workflows/ci.yml` has no such step.

`DEVELOPING.md` matches reality; bring the `justfile` doc and `CLAUDE.md` in line
with it.

## Acceptance criteria

- [ ] `just licenses` run locally; `THIRD_PARTY_LICENSES.md` lists `zip 9.x`,
      `nix`, `cfg_aliases` and the bumped rustls / serde_json / libz-sys
      versions, and no longer lists `zip 8.6.0`.
- [ ] Diff reviewed: no new license outside `about.toml`'s accepted list.
- [ ] `justfile` `licenses` doc and `CLAUDE.md` no longer claim CI checks drift.
- [ ] `just ok` green.

## Blocked by

None — can start immediately. Human-run because the output depends on the
local cargo-about version.
