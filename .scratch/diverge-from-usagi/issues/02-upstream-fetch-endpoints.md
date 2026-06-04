# 02 — Replace upstream fetch endpoints

Status: ready-for-human
Blocked-by: none (but coordinate with 01 rename)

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
