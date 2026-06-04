# 09 — Worked example + meta annotations + glossary check

Status: done

> All acceptance criteria met. jumper.lua reworked onto seq (local
> split/join, polyphonic pad from PAD_CHORDS as single source of truth);
> meta/usagi.lua documents the full seq API + util.note/midi_to_freq;
> terminology matches CONTEXT.md, no glossary gap. HITL: human confirmed
> the multi-track sequence sounds correct.
Blocked-by: 03, 04, 05, 06, 07

## Parent

`.scratch/seq-synth-sequencer/PRD.md`

## What to build

The end-to-end payoff and the LSP/docs surface. HITL because the result is
judged partly by ear (does the music sound good), not only by automated tests.

- A worked example exercising `seq`: either rewrite the audio of
  `examples/jumper.lua` onto `seq` (replacing its hand-rolled note parser,
  step clock, and bass/pad scheduler) or a dedicated `seq` example with a
  multi-track riff on the music bus plus a jingle on the sfx bus.
- `meta/usagi.lua` annotations for the full `seq` surface (`compile`, `play`,
  `stop`, `stop_all`, `step`) and for `util.note` / `util.midi_to_freq` —
  LSP-only mirrors, not runtime wiring.
- Glossary check: confirm the example and annotations use the `CONTEXT.md`
  vocabulary (sequence, bus, etc.); update `CONTEXT.md` only if a gap surfaces.

## Acceptance criteria

- [x] An example runs and plays a multi-track sequence; a human confirms it
      sounds correct.
- [x] If jumper is rewritten, its audio is materially simpler than the
      hand-rolled version and behaves the same to the player.
- [x] `meta/usagi.lua` documents the `seq` API and the `util` note helpers;
      user code using them does not trip the LSP.
- [x] Terminology matches `CONTEXT.md`.

## Blocked by

- `03-bus-tag-and-music-routing.md`
- `04-multi-track-shared-clock.md`
- `05-stop-and-pollable-step.md`
- `06-pause-and-hot-reload-lifecycle.md`
- `07-token-table-and-step-override-merge.md`
