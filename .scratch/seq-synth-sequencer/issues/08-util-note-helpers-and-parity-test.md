# 08 — util.note / util.midi_to_freq + Rust↔Lua parity test

Status: done
Blocked-by: 01

## Parent

`.scratch/seq-synth-sequencer/PRD.md`

## What to build

Pure-Lua note helpers for the non-sequenced case — hand-rolled `sfx.synth`
one-shots (jump/coin/laser blips) that aren't part of a `seq` pattern — kept in
parity with the engine's canonical pitch core.

- `util.note(name) -> freq` parses a scientific-pitch note name (`"C#4"`,
  rest `-` → 0) to a frequency, in `runtime/util.lua`.
- `util.midi_to_freq(midi) -> freq` for callers working in MIDI numbers.
- These mirror the Rust pitch core (slice 01); they are pure Lua, no engine
  state, consistent with the rest of `util`.
- A parity test feeds a shared table of note names through both `util.note`
  and the Rust pitch core and asserts they agree, guarding against the two
  implementations drifting.

## Acceptance criteria

- [ ] `util.note("A4")` returns 440; rest/`-`/nil returns 0; bad names error
      consistently with the engine parser.
- [ ] `util.midi_to_freq` agrees with `util.note` on equivalent inputs.
- [ ] A parity test asserts `util.note` and the Rust pitch core produce the
      same frequencies across a representative name table.
- [ ] Helpers follow the existing `util.lua` conventions (pure, documented).

## Blocked by

- `01-pitch-core-and-step-string-parser.md`
