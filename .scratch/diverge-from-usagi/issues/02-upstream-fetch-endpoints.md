# 02 — Replace upstream fetch endpoints

Status: ready-for-human
Blocked-by: none (but coordinate with 01 rename)

## Parent

`.scratch/diverge-from-usagi/PRD.md`

## What to build

Sever the live runtime dependency on upstream's GitHub releases. `src/update.rs`
and `src/templates.rs` fetch versioned, SHA-256-verified per-platform runtime
templates (and self-update) from `github.com/brettchalupa/usagi` releases. With
upstream gone, these endpoints break export and `usagi update`.

Decide and implement the new source:

- Point at `adamico/ex-usagi` (or the final repo) releases, **or**
- Vendor the runtime templates and drop the network fetch, **or**
- Disable `update` / self-host the template archive.

Also revisit `Formula/usagi.rb`, `scripts/push_itch.rb`,
`scripts/update_homebrew.rb` — all carry upstream URLs/branding.

## Acceptance criteria

- [ ] `usagi update` and `export` no longer reach brettchalupa endpoints.
- [ ] Template SHA-256 verification still enforced against the new source.
- [ ] Homebrew formula + release scripts point at the new home (or removed).
- [ ] `just ok` green.

## Blocked by

None. Independent of the rename, but if 01 changes the repo/release naming,
fold that in.
