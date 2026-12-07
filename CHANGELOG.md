# Changelog

Divergence history for this private fork. Pre-fork history (upstream usagi
releases through 1.1.0-dev) lives in `git log` and the upstream repository.

## UNRELEASED

- Forked from [usagi](https://github.com/brettchalupa/usagi) 1.1.0-dev and
  hard-severed (2026-06). Relicensed proprietary; identity scrubbed. Cosmetic
  rename (crate/binary/bundle/`game_id`) and feature pruning tracked as issues.
- Removed the inherited usagi website (Deno server, layout, `deno.json`/
  `deno.lock`, favicon, OG image), including its upstream Discord redirect.
  Install scripts moved `website/` → `scripts/` (install URLs are now
  `…/raw/main/scripts/install.{sh,ps1}`); README images moved to
  `docs/images/`.
