# 01 — Pitch core + step-string parser

Status: done
Blocked-by: none

## Parent

`.scratch/seq-synth-sequencer/PRD.md`

## What to build

The pure, engine-side foundation every later slice builds on: a Rust **pitch
core** that maps a parsed note to a frequency, and a **step-string parser**
that turns authoring text into a list of steps.

- Pitch core: `(letter, accidental, octave) → MIDI → frequency`. Scientific
  pitch (A4 = 440 Hz, the digit is the octave). Pure; no I/O, no engine state.
- Note token: a letter `A..G`, optional accidental (`#` / `b`), an octave
  digit; plus the rest token `-`.
- Step-string parser: a comma-delimited string (`"A2, -, A2, C3"`),
  whitespace-insensitive around each token, producing an ordered list of
  steps (pitch or rest). An empty token (e.g. trailing comma, `,,`) is a hard
  parse error reporting the step index.

No Lua surface and no playback in this slice — it is a library with tests.
This is the shared core; the MML front-end (out of scope, Phase 2) will later
feed the same pitch core.

## Acceptance criteria

- [ ] A note→frequency function exists and is pure (no globals, no I/O).
- [ ] `A4` → 440 Hz; octave up doubles the frequency; `C#4`/`Db4` resolve to
      the same pitch.
- [ ] The step-string parser splits on commas, ignores surrounding
      whitespace, and parses each token to pitch-or-rest.
- [ ] An empty token is rejected with an error naming the offending step
      index; a rest must be explicit (`-`).
- [ ] An invalid note name (bad letter, missing octave, double accidental)
      is rejected with a clear error.
- [ ] Unit tests cover the above (pitch table, rests, whitespace, error
      cases).

## Blocked by

None - can start immediately.
