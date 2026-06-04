# 02 — Replace upstream fetch endpoints

Status: ready-for-human
Blocked-by: none (but coordinate with 01 rename)

## Decision (2026-06-04)

- **Source**: publish release artifacts under `adamico/nekomata`. `update.rs` and
  `templates.rs` already point there; the live dependency stays, sourced from our
  own releases.
- **Homebrew**: removed entirely. `Formula/nekomata.rb` + `scripts/update_homebrew.rb`
  deleted, and the Homebrew install block / "Update Homebrew" sections pulled from
  `README_DEV.md` and `DEVELOPING.md`. Distribution is GitHub Releases +
  `website/install.sh` only.
- **Branding**: deferred to a separate issue. Leftover cosmetic refs
  (`usagiengine.com`, `r/UsagiEngine`, brettchalupa links in README/install.sh)
  NOT swept here.

### Done

- Fixed `.github/workflows/release.yml` + `ci.yml`: they still staged/packaged the
  old `usagi` binary name, so published archives would not match the `nekomata-*`
  / `nekomata` names `templates.rs`/`update.rs` expect. Now produce
  `nekomata-<ver>-<target>.{tar.gz,zip}` containing `nekomata[.exe]` and the wasm
  trio `nekomata.js`/`nekomata.wasm`/`shell.html`. This was the actual blocker to
  publishing usable releases.
- SHA-256 sidecars unchanged (`*.sha256` generated per archive) — verification in
  `download_with_verify` stays enforced.

### Remaining for closure

- Cut a real tag under `adamico/nekomata` so a `releases/latest` exists (manual,
  needs repo push access).
- File the deferred branding sweep as its own issue.

## Parent

`.scratch/diverge-from-usagi/PRD.md`

## What to build

Sever the live runtime dependency on upstream's GitHub releases. `src/update.rs`
and `src/templates.rs` fetch versioned, SHA-256-verified per-platform runtime
templates (and self-update) from GitHub releases. The rename (issue 01) repointed
the release owner to `adamico/nekomata`, but no such release artifacts exist yet,
so export and `nekomata update` will fail until this is resolved.

Decide and implement the new source:

- Publish release artifacts under `adamico/nekomata`, **or**
- Vendor the runtime templates and drop the network fetch, **or**
- Disable `update` / self-host the template archive.

Also still carrying upstream URLs/community/branding (left out of the rename on
purpose — no domain yet): `Formula/nekomata.rb` (`usagiengine.com` homepage),
`website/install.sh`, `website/layout.html` (`usagiengine.com` URLs), the
`r/UsagiEngine` + `usagiengine.com` links in `README_DEV.md`/`DEVELOPING.md`,
and `scripts/push_itch.rb` / `scripts/update_homebrew.rb` / `examples/notetris/push.rb`.
Pick a domain/community home, then sweep these.

## Acceptance criteria

- [ ] `usagi update` and `export` no longer reach brettchalupa endpoints.
- [ ] Template SHA-256 verification still enforced against the new source.
- [ ] Homebrew formula + release scripts point at the new home (or removed).
- [ ] `just ok` green.

## Blocked by

None. Independent of the rename, but if 01 changes the repo/release naming,
fold that in.
