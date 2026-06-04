# 10 — seq-fired notes honour sustain/release (ADSR shape)

Status: done

## What to build

`SynthPatch` currently has `sustain` and `release` fields but seq always fires
notes with `ModShape::Ahd`, so those fields are silently ignored. A pad patch
with `sustain = 0.9, release = 600` cuts at the end of its decay instead of
holding through rests.

Fix the pipeline end-to-end:

- Add a `shape` discriminant to `SynthPatch` (AHD vs ADSR), or auto-select
  ADSR when `sustain > 0` during `parse_patch` in `session.rs`.
- Pass `note_on.patch.shape` (or the derived shape) instead of the hardcoded
  `ModShape::Ahd` when posting `Event::NoteOn` in `session.rs`.

No Lua API change required — callers already pass `sustain` and `release` in
the patch table; the engine just needs to honour them.

## Acceptance criteria

- [ ] A `seq.compile` patch with `sustain > 0` produces a voice that rings
      through subsequent rest steps (ADSR envelope).
- [ ] A `seq.compile` patch with `sustain = 0` (or `sustain` omitted) still
      uses the AHD envelope — no regression.
- [ ] The jumper example pad sustains for its full 2-bar chord duration without
      cutting at the first rest.
- [ ] Existing seq tests pass.

## Blocked by

None - can start immediately
