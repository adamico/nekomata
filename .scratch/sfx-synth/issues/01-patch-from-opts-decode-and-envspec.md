# 01 — Extract a testable `Patch::from_opts` decode and group envelope params

Status: done

## What to build

The `sfx.synth(opts)` decode currently lives entirely inside the Lua closure in
`register_synth_api` (session.rs): it reads ~12 opts fields, fills in every
default, and builds a `Patch`. None of that is reachable from tests — the only
way in is through mlua from a live session — so the synth's player-facing
policy (default waveform, default envelope times, the `slide_ms` ⇐ `decay_ms`
rule) has zero coverage and silently drifts.

Pull the decode out into a pure function on the engine side —
`Patch::from_opts` (or a free fn in `audio_engine`) that takes the already-read
option values (or the table) and returns a fully-defaulted `Patch`. The Lua
closure shrinks to: read table → decode → `post(NoteOn)`.

While there, kill the triple-spelling of the five envelope fields
(`attack/hold/decay/sustain/release`), which today appear in the closure, again
as flat `Patch` fields, and a third time in the `Envelope::new(...)` call inside
`Voice::from_patch`. Introduce an `EnvSpec` value that `Patch` carries whole and
hands to `Envelope::new`, so the five params travel as one thing.

Behaviour must not change — this is a locality + testability refactor. The
existing audio_engine and modulator tests stay green, and the jumper/synth
examples sound identical.

## Acceptance criteria

- [ ] Default decode is unit-tested: an empty/minimal opts set yields the
      documented defaults (sine waveform, AHD shape, decay 120ms, `slide_ms`
      defaulting to `decay_ms`, etc.).
- [ ] Explicit opts override the defaults (a spot-check test per field group).
- [ ] The five envelope params travel as a single `EnvSpec` value from the
      decode through `Patch` into `Envelope::new` — no field is spelled in more
      than one place.
- [ ] The Lua `sfx.synth` closure contains no default values or derived-param
      logic — only table reads, the decode call, and the post.
- [ ] `cargo test`, `cargo clippy --all-targets -- -D warnings`, and
      `cargo fmt --check` all pass; existing synth tests unchanged.

## Blocked by

None - can start immediately
