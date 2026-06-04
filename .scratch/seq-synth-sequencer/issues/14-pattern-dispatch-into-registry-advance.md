# 14 — Move pattern→audio dispatch into `pattern_registry::advance`

Status: done
Blocked-by: 12

## Parent

`.scratch/seq-synth-sequencer/PRD.md` · `docs/adr/0005-unify-patch-pipeline-explicit-shape.md` (Candidate 2 from the architecture review)

## What to build

Move the pattern→audio glue out of the session frame loop and into the
pattern registry, so `session.rs` pumps the clock with one call instead of
marshalling audio events. Today `pattern_registry::advance(dt)` returns raw
note-ons and the frame loop allocates voice ids, posts `NoteOn`/`StopOwner`
events, and records track voices — audio-event marshalling living in the
module responsible for the frame lifecycle.

After this slice, `advance` owns the whole pattern↔voice relationship:
resolving each note-on to a `Patch`, allocating its id, posting it to the
engine, recording the track voice, and posting the stop events for ended
patterns. The session frame loop calls `pattern_registry::advance(dt)` and
nothing else for audio dispatch.

This depends on issue 12 (once `NoteOn` carries a `Copy` `PatchOpts`, the
dispatch the registry absorbs is just `resolve(id, bus)` + post — a few
lines, not the old inline builder).

- `advance` posts directly to the engine (via the existing `engine()`
  singleton) and owns id allocation + track-voice bookkeeping internally.
- The session frame loop no longer references `Patch`, `EnvSpec`, or
  `ModShape`.
- Add a test exercising "advance produces the right note-on events" against a
  fake / recording engine, with no frame loop involved.

## Acceptance criteria

- [ ] `pattern_registry::advance(dt)` resolves, ids, posts, and records voices
      for note-ons, and posts stop events for ended patterns — internally.
- [ ] The session frame loop's audio dispatch is a single `advance(dt)` call
      and no longer constructs audio types.
- [ ] A unit test asserts the note-on events `advance` emits, using a
      recording/fake engine seam (no frame loop).
- [ ] Pattern playback, pause, and hot-reload teardown behave as before.
- [ ] `just ok` passes (fmt, clippy, all tests).

## Blocked by

- `.scratch/seq-synth-sequencer/issues/12-unify-patch-pipeline-patchopts-seam.md`
