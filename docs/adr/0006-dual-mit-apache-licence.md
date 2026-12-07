# 6. Dual MIT / Apache-2.0 licence, repo stays public

Date: 2026-12-07

## Status

Accepted. Settles issue #16.

## Context

Issue #16 asked whether nekomata should stay public and open source or go
proprietary/private. The licence matters more than usual for a game engine
because of fused mode: every shipped game *is* the engine binary with a
`.neko` bundle appended. Whatever licence covers the engine therefore
travels inside every game a user exports.

## Decision

The repository stays public and open source, licensed **`MIT OR
Apache-2.0`** (`LICENSE-MIT`, `LICENSE-APACHE`, `license` in `Cargo.toml`).

- A permissive licence lets games built with nekomata be closed-source and
  sold, even though they embed the engine binary.
- Apache-2.0 adds an explicit patent grant; MIT keeps the short, familiar
  option. Users pick either.
- Dual MIT/Apache is the Rust-ecosystem convention, so contributors and
  dependants already know its terms.

## Considered Options

- **Proprietary / private repo** (#16 options 2–3): rejected; the engine
  stays a public open-source project.
- **MIT only**: no patent grant.
- **zlib**: attractive because it needs no attribution in binary
  distributions, but it is uncommon in the Rust ecosystem.
- **MPL-2.0**: would keep engine forks open, but file-level copyleft adds
  friction for game authors who modify the engine.

## Consequences

- **Games must ship licence notices.** Both MIT and Apache-2.0 require the
  notice to accompany binary distributions, and a fused game is one.
  Bundling the notices at export time is tracked separately.
- **Relicensing later needs contributor consent**, so this is hard to
  reverse once outside contributions land.
- **`publish = false` is kept.** Distribution is via GitHub releases, not
  crates.io; the licence choice does not imply publishing the crate.
