# 4. Separate `synth` namespace for synthesized sound

Date: 2026-06-03

## Status

Accepted — implemented on branch `feat/seq-synth-sequencer`. Waveform and
envelope constants migrated from `sfx.*` to `synth.*`, and synth trigger
functions moved from `sfx.synth/stop/set_*` to `synth.sfx/music/stop/set_*`.

## Context

ADR 0002 (audio-thread callback mixer) initially placed synthesized sound
under the `sfx` namespace: `sfx.synth(opts)`, `sfx.stop(id)`,
`sfx.set_freq(id, hz)`, with waveform constants `sfx.SINE`, `sfx.SAW`,
etc. and envelope shapes `sfx.AHD`, `sfx.ADSR`, `sfx.DRUM`.

ADR 0003 (sequencer) introduced the `seq` namespace for pattern-based
synth playback and the concept of **bus tagging** — a synth voice can ride
either the sfx bus or the music bus, orthogonal to how it's triggered.
This created pressure on the `sfx` namespace: a voice triggered by
`sfx.synth` could ride the music bus, making the `sfx.` prefix misleading.

Two forces drove reconsideration:

1. **Namespace collision.** `sfx` was overloaded: file-based `.wav`
   playback (`sfx.play`, `sfx.play_ex`) AND synthesized sound (waveforms,
   envelopes, voice control). These are fundamentally different audio
   systems with separate voice pools and different hot-reload behaviors —
   file sfx rebuild on disk change, synth voices are unaffected.

2. **Bus confusion.** A function named `sfx.synth` suggests it rides the
   sfx bus, but the ADR 0003 design allows bus-tagged voices. The name
   lies about the behavior.

## Decision

**Create a separate `synth` namespace for all synthesized sound, distinct
from `sfx` (file-based `.wav` playback).**

- **Constants migrate:** `sfx.SINE/SAW/SQUARE/NOISE/TRIANGLE` →
  `synth.SINE/SAW/SQUARE/NOISE/TRIANGLE`. `sfx.AHD/ADSR/DRUM` →
  `synth.AHD/ADSR/DRUM`.

- **Trigger functions migrate and split by bus:** `sfx.synth(opts) -> id`
  becomes two entry points that choose the bus at the call site:
  - `synth.sfx(opts) -> id` — starts a voice on the **sfx bus** (for sound
    effects: jumps, coins, lasers)
  - `synth.music(opts) -> id` — starts a voice on the **music bus** (for
    synthesized music: bass lines, pads, arps)
  
  Both take identical `opts` (waveform, envelope, frequency, etc.) and
  return a voice id. The only difference is which pause-menu slider
  controls them.

- **Voice control stays bus-agnostic:** `synth.stop(id)`,
  `synth.stop_all()`, `synth.set_freq(id, hz)`, `synth.set_volume(id,
  vol)` operate on any voice by id, regardless of which bus it rides.

- **`sfx` is now file-only:** `sfx.play(name)`, `sfx.play_ex(name, volume,
  pitch, pan)` are the only `sfx.*` functions. The namespace is pinned to
  file-based `.wav` playback exclusively.

- **Sequences hard-coded to music bus:** Originally designed with
  `seq.compile` accepting `opts.bus`, simplified to always use the music
  bus. Sequences are compositional music patterns; for sfx-style event
  sounds, use direct `synth.sfx()` calls.

## Consequences

- **Clear namespace boundaries.** `sfx` = file-based `.wav` playback only.
  `synth` = all synthesized sound (constants, voice triggers, voice
  control). `seq` = pattern sequencing (always music bus). No overlap, no
  confusion.

- **Bus choice is explicit and unambiguous.** `synth.sfx()` and
  `synth.music()` make the bus selection visible at the call site. A
  reader seeing `synth.music({ wave = synth.SAW, ... })` immediately knows
  this voice rides the music slider.

- **Breaking change from ADR 0002.** Any game code using `sfx.synth`,
  `sfx.SINE`, etc. must migrate to `synth.sfx`, `synth.SINE`. The old API
  never shipped in a release, so the breakage is limited to in-tree
  examples and early adopters.

- **Consistent with other dual-bus APIs.** `music.play(name)` rides the
  music bus, `sfx.play(name)` rides the sfx bus — the namespace already
  indicated the bus for file playback. Now `synth.sfx()` and
  `synth.music()` follow the same pattern for synthesized sound.

- **Simpler mental model.** Three trigger namespaces (`sfx`, `synth`,
  `seq`), two volume buses (sfx bus, music bus). File sounds and synth
  voices are clearly different systems. Sequences are always music, no
  knob to turn.

## Validation

- All 491 tests pass after migration
- `examples/jumper.lua` (the primary synth/seq showcase) updated and runs
  correctly with the new API
- `meta/nekomata.lua` (LSP type definitions) reflects the final surface
- CONTEXT.md glossary updated to clarify the separation of file-based and
  synthesized audio systems
