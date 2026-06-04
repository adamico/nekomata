# 03 — Bus tag + music-bus routing + per-track sub-mix seam

Status: done
Blocked-by: 02

## Parent

`.scratch/seq-synth-sequencer/PRD.md`

## What to build

Make a synth voice's **bus** explicit so a sequence can ride the music volume
slider, and reserve the signal-path seam for future per-track effects.

- A synth voice carries a **bus tag**: `sfx` or `music`. `sfx.synth` voices
  tag `sfx` (unchanged behavior). A `seq` sequence tags its voices per a
  `bus` opt, defaulting to `music`; a jingle can opt into `sfx`.
- The callback mixer scales each voice by the matching pause-menu slider
  (sfx voices by the sfx level, music voices by the music level). No third
  slider.
- Reserve the per-track effects seam: route voices as
  `voice → [per-track fx chain] → bus → master`. The fx chain is a
  passthrough in this slice, but voices must flow through a per-track sub-mix
  rather than summing straight onto the bus, so per-track fx (delay / reverb /
  chorus) can be inserted later without re-architecting.

## Acceptance criteria

- [ ] A voice can be created on either the sfx or music bus.
- [ ] A music-bus voice responds to the music volume setting and ignores the
      sfx setting (and vice versa).
- [ ] `seq` sequences default to the music bus; passing `bus = "sfx"` routes
      them to the sfx bus.
- [ ] Voices pass through a per-track sub-mix stage (passthrough now) before
      the bus, leaving an insertion point for fx.
- [ ] A test asserts bus → slider routing (music voice scaled by music level,
      sfx voice by sfx level).

## Blocked by

- `02-mono-sequence-playback.md`
