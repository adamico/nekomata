# 05 — Resolve Dependabot alert: tar PAX desync

Status: ready-for-agent
Blocked-by: none

## Parent

`.scratch/diverge-from-usagi/PRD.md`

## What to do

GitHub Dependabot flags one moderate alert on `adamico/nekomata` default branch.

- **Crate:** `tar` (transitive, via `Cargo.lock`)
- **Advisory:** GHSA-3pv8-6f4r-ffg2 — "tar has a PAX header desynchronization issue"
- **Severity:** medium
- **Vulnerable:** `<= 0.4.45` — **Patched:** `0.4.46`
- **Where used:** `tar` is a direct, non-emscripten (export-only) dependency in
  `Cargo.toml` (`src/templates.rs` extracts release tarballs). The attack surface
  is malformed release-template archives during `nekomata export`/template fetch —
  low real-world exposure but worth clearing.

Fix: bump to `>= 0.4.46`.

```
cargo update -p tar --precise 0.4.46   # or `cargo update -p tar`
just ok                                # confirm green
```

If `Cargo.toml` pins `tar = "0.4"`, the range already allows 0.4.46; just refresh
`Cargo.lock`. Verify the alert clears after the lockfile change lands on `main`.

## Acceptance criteria

- [ ] `Cargo.lock` has `tar >= 0.4.46`.
- [ ] `just ok` green.
- [ ] Dependabot alert GHSA-3pv8-6f4r-ffg2 auto-closes once pushed to default branch.

## Blocked by

None.
