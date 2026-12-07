# Changelog

Divergence history for this private fork. Pre-fork history (upstream usagi
releases through 1.1.0-dev) lives in `git log` and the upstream repository.

## UNRELEASED

- Forked from [usagi](https://github.com/brettchalupa/usagi) 1.1.0-dev and
  hard-severed (2026-06). Relicensed proprietary; identity scrubbed. Cosmetic
  rename (crate/binary/bundle/`game_id`) and feature pruning tracked as issues.
- Security: bumped `zip` 8 → 9 (path traversal and symlink escape in
  `ZipArchive::extract`, used for export templates) and patched `rustls`,
  `rustls-webpki`, `webpki-roots`, `serde_json` and `libz-sys` for RustSec
  advisories. `cargo audit` is clean.
