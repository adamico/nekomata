# 06 — Branding sweep (drop upstream identity)

Status: needs-triage
Blocked-by: none

## Parent

`.scratch/diverge-from-usagi/PRD.md`

## What to build

Issues 01 and 02 repointed everything *functional* (repo owner, release URLs,
binary name, artifact names) to `adamico/nekomata`. Cosmetic / community-identity
references to the upstream project were deliberately left behind because there's
no chosen domain or community home yet. Sweep them once that decision is made.

Known leftover upstream references:

- `website/install.sh` — `usagiengine.com` URLs and/or `brettchalupa` paths.
- `website/layout.html` — `usagiengine.com` URLs.
- `README_DEV.md` — `brettchalupa/nekomata` GitHub + `brettchalupa.itch.io`
  manual-download links; any `r/UsagiEngine` reference.
- `DEVELOPING.md` — `r/UsagiEngine` / `usagiengine.com` references.
- `scripts/push_itch.rb`, `examples/notetris/push.rb` — itch.io channel under
  the correct account (currently `adamico/nekomata`; confirm the itch account).
- Grep the tree for `usagi`, `usagiengine`, `brettchalupa`, `UsagiEngine` and
  triage each hit (engine API/identifier `usagi` refs should already be gone
  after 01 — this is for branding/community/URL strings only).

## Prerequisite decision

Pick a domain + community home (or decide "GitHub only, no domain"). Until then
this stays `needs-triage`.

## Acceptance criteria

- [ ] No `usagiengine.com` / `brettchalupa` / `r/UsagiEngine` strings remain
      except where intentionally crediting upstream lineage.
- [ ] Install/download instructions point at the chosen home.
- [ ] `just ok` green.

## Blocked by

None, but needs the domain/community decision first.
