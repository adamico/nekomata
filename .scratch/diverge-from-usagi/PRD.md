# Diverge from usagi — private fork

Track the work to fully separate this engine from its upstream origin
(`brettchalupa/usagi`, Unlicense) and reshape it into its own private project.

## Status of the mechanical sever (done in branch `chore/diverge-from-usagi`)

- Hard-severed from upstream; no `upstream` remote kept (upstream repo is being
  removed from GitHub). `origin` is the private fork only.
- Cargo metadata scrubbed: proprietary license, `publish = false`, authorship.
- `UNLICENSE` removed.
- README and CHANGELOG reset to private stubs with a fork-origin note.

## Still open (this tracker)

The cosmetic rename and feature pruning were deliberately deferred so the sever
stayed mechanical and reviewable. Decisions captured 2026-06:

- **Name not yet chosen.** One atomic rename pass when it lands (issue 01).
- **Upstream fetch endpoints** still point at brettchalupa's GitHub releases —
  a live functional dependency (issue 02).
- **Feature/convention pruning** ("edit away stuff I don't adhere with") logged
  per-item as `pruning` issues as they surface (issue 03 is the meta-tracker).
