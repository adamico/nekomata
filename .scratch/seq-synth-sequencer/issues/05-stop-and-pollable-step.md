# 05 — seq.stop / stop_all + pollable seq.step

Status: done
Blocked-by: 02

## Parent

`.scratch/seq-synth-sequencer/PRD.md`

## What to build

The control + introspection surface for a playing sequence, without any
Rust→Lua callback machinery.

- `seq.stop(id)` stops a single playing sequence; `seq.stop_all()` stops every
  sequence.
- `seq.step(id) -> n` returns the current step index of a playing sequence,
  polled by the game in `_update` so it can sync visuals to the beat (flash,
  spawn, meter UI). No callback into Lua from the clock.
- Stopping a sequence releases its voices.

## Acceptance criteria

- [x] `seq.stop(id)` halts one sequence and silences its voices; other
      sequences keep playing.
- [x] `seq.stop_all()` halts every sequence.
- [x] `seq.step(id)` returns the current step index and advances as the
      sequence plays; it is safe to poll every frame.
- [x] Calling stop/step on an ended or unknown id is a no-op / sane default,
      not an error.
- [x] Test covers step reporting over simulated frames.

## Blocked by

- `02-mono-sequence-playback.md`
