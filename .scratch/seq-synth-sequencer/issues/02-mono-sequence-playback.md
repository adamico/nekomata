# 02 — Mono sequence playback (compile/play on a clock)

Status: done
Blocked-by: none

## Parent

`.scratch/seq-synth-sequencer/PRD.md`

## What to build

The tracer bullet: a single-track sequence you can hear. Introduces the `seq`
namespace and its two-phase API, driven by a game-thread clock.

- `seq.compile(step_string, opts) -> handle` parses + bakes a pattern at call
  time. `opts` carries the synth `patch` (the `sfx.synth`-style options for
  the voice), `bpm`, and `steps_per_beat` (grid resolution). Parse errors
  surface here (so calling it in `_init` fails on the developer's machine, not
  in a shipped game).
- `seq.play(handle)` starts playback; cheap, cannot fail on parse. A raw
  string convenience form (`seq.play("C4, E4, G4")` with default opts) is
  acceptable but the compile/play split is the point.
- The clock runs on the game thread, ticked once per `frame()` (mirroring how
  music updates each frame), advancing one step per grid unit derived from
  `bpm` × `steps_per_beat`. Each non-rest step fires a synth voice using the
  track patch. Looping is an opt flag.
- For this slice the voices ride the existing sfx bus (bus tagging arrives in
  slice 03).

## Acceptance criteria

- [ ] `seq.compile` returns a handle and raises on a malformed pattern.
- [ ] `seq.play(handle)` audibly plays the steps in order at the configured
      tempo; rests are silent.
- [ ] Tempo is expressed as `bpm` + `steps_per_beat`; changing them changes
      step duration.
- [ ] A looping sequence repeats; a non-looping one stops at the end.
- [ ] Tests cover step timing (steps advanced for a given elapsed time) and
      that compile rejects bad input.

## Blocked by

- `01-pitch-core-and-step-string-parser.md`
