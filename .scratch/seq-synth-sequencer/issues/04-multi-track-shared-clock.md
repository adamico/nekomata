# 04 — Multi-track, one shared clock

Status: done
Blocked-by: 02

## Parent

`.scratch/seq-synth-sequencer/PRD.md`

## What to build

Let a pattern be several named tracks on a single clock, so a bass and a lead
can never drift apart (the bug the hand-rolled jumper example works hard to
avoid).

- `seq.compile` accepts a map of named tracks (e.g. `{ bass = "...", lead =
  "..." }`), each a step string, all advancing on one shared clock.
- Per-track patches are supplied keyed by the same track names (e.g.
  `patches = { bass = {...}, lead = {...} }`).
- A track with no matching patch — or a patch keyed to a non-existent track —
  is a compile error (catches a typo'd track name at `_init`).
- All tracks share one step index; step N fires across every track together.

## Acceptance criteria

- [x] A multi-track pattern plays all tracks locked to one clock.
- [x] Patches are matched to tracks by name.
- [x] A missing or mismatched patch raises a compile error naming the track.
- [x] Tracks of differing lengths behave per a defined rule (e.g. each loops
      on its own length, or the pattern loops on the longest) — documented and
      tested.
- [x] Test covers track/patch validation and shared-clock alignment.

## Blocked by

- `02-mono-sequence-playback.md`
