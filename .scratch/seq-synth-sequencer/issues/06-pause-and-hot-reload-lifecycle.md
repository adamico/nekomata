# 06 — Pause + hot-reload lifecycle

Status: done
Blocked-by: 02

## Parent

`.scratch/seq-synth-sequencer/PRD.md`

## What to build

Because the `seq` clock lives engine-side (not in the game's `_update`), the
engine must own the two behaviors that came for free when the clock was Lua-
driven: pausing with the menu and tearing down on reload.

- When the pause menu opens, every `seq` clock pauses and its voices hold/stop
  (matching how streamed music pauses); on close, playback resumes. This
  applies regardless of bus (an sfx-bus jingle must not keep ticking under a
  paused game).
- On hot reload (file save / F5), all `seq` clocks are torn down (like
  releasing held synth voices today). Because patterns are compiled in
  `_init`, the freshly re-executed chunk rebuilds and replays cleanly with no
  doubled audio.

## Acceptance criteria

- [x] Opening the pause menu stops `seq` playback advancing; closing resumes
      it.
- [x] Pause applies to sequences on both the music and sfx buses.
- [x] A hot reload leaves no orphaned `seq` clock playing from the previous
      chunk; only the freshly compiled sequences sound.
- [x] No audible doubling after a reload.

## Blocked by

- `02-mono-sequence-playback.md`
