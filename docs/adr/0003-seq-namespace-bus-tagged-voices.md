# 3. Synth patterns as a `pattern` namespace with bus-tagged voices

Date: 2026-06-01  
Updated: 2026-06-03 (renamed from `seq` to `pattern` for clarity before initial release)

## Status

Accepted — implemented on branch `feat/seq-synth-sequencer`. Patterns
always ride the music bus (simpler than originally proposed). Builds on
the callback mixer (ADR 0002). Phase 1 = the `pattern` API + pure-Lua
theory helpers; Phase 2 = MML notation (design postponed).

## Context

`examples/jumper.lua` shows the callback synth (ADR 0002) used as game
music, and it is tedious: the game hand-rolls `midi_to_freq`, a note-name
parser, a `dt`-accumulating step clock, a steps-per-bar grid, and a manual
"one master clock drives bass and pad so they don't drift" scheduler —
plus a separate sustained-and-retuned pad. We want this to be a few lines
of authoring, not ~100 lines of bookkeeping per game.

Two cross-cutting questions had to be answered before building helpers:

1. **Where does a synth-composed song belong?** The synth currently rides
   the **sfx** pause-menu slider. A song should duck/mute on the **music**
   slider. But `music` is, by glossary and API, *streamed file playback
   only* — overloading it to also mean "synth pattern" muddies the term.
2. **What is the authoring surface?** A table of note-name strings is
   verbose; full MML is a lot of grammar. There is room in between.

## Decision

**Introduce a `pattern` trigger namespace for clocked synth patterns,
distinct from `music` (streamed files) and `sfx` (one-shots), and make a
synth voice's volume *bus* an explicit, orthogonal tag.**

- **Namespace vs bus are orthogonal.** Namespace = how a voice is
  *triggered* (`music`/`sfx`/`pattern`); bus = which *volume slider* governs
  it (sfx bus / music bus). Synth voices carry a **bus tag**. Direct
  synth calls choose their bus at the call site: `synth.sfx(opts)` tags
  sfx bus, `synth.music(opts)` tags music bus. Patterns always tag music
  bus (the prototypical pattern is a background riff; for sfx-style event
  sounds, use direct `synth.sfx()` calls instead). This keeps the two
  existing pause-menu sliders — no third slider.

- **Game-thread clock.** The step clock runs in Rust `frame()` (like
  `music.update()` already does), not in the game's Lua `_update`. Timing
  is frame-quantized; a sample-accurate audio-thread clock is an internal
  swap later that does not change the Lua API. The clock pauses with the
  pause menu (any bus) and is torn down on hot reload.

- **Multi-track, one shared clock.** A pattern is N named parallel tracks
  on one clock — this structurally removes jumper's bass/pad drift.
  Sustained/tied notes are deferred to MML (Phase 2).

- **Three authoring tiers over one pitch core.** A shared Rust **pitch
  core** maps `(letter, accidental, octave) → MIDI → freq`. Front-ends
  feed it: (1) a token **table**, (2) a comma-delimited **step string**
  (`"C4, -, E4"`, whitespace-insensitive, empty token = error) that is
  **pitch-only, one-token-one-step** by design, and (3) MML (Phase 2),
  which adds duration, stateful octave, and ties. The step string is
  deliberately *not* allowed to grow duration/effect syntax — that is
  MML's job; keeping the boundary hard keeps the step-string tokenizer
  tiny and the tiers legible. `util.note` / `util.midi_to_freq` ship as
  pure-Lua mirrors of the pitch core, parity-tested against Rust.

- **Two-phase compile/play for production safety.** `pattern.compile(pattern,
  opts) -> handle` parses and bakes at `_init`; `pattern.play(handle)` is
  cheap and cannot fail on a parse error. Because `_init` runs the moment
  the game starts, a malformed pattern throws on the developer's machine
  (caught by the dev hot-reload error overlay) rather than crashing a
  shipped game when a rarely-hit `pattern.play("...")` first runs. A
  raw-string `pattern.play` is allowed as a convenience for the trivial
  always-on case. Beat-synced visuals read a pollable `pattern.step(id)` — no
  Rust→Lua callback. Tempo is `bpm` + `steps_per_beat`; patches are keyed
  by track name (missing patch = compile error).

- **Track-default ⊕ step-override, with a per-track fx seam.** Both
  tracker schools coexist: a track owns `{ patch, fx }` defaults, and a
  step (in the table/MML tiers only — never the step string) may override
  params, merged at compile into per-step *resolved* params in the baked
  pattern. The mixer signal path is reserved as
  `voice → [per-track fx chain] → bus → master`: Phase 1 ships the fx
  chain as passthrough but routes voices through a per-track sub-mix, so
  per-track effects (delay / reverb / chorus) are a later *insert*, not a
  re-architecture.

## Consequences

- **Glossary shift.** `music` is pinned to "streamed file playback only";
  the new terms **bus**, **pattern** are added. A reader must learn
  that namespace and bus are different axes.
- **Patterns are music-bus-only.** Originally designed with per-pattern
  bus selection (`opts.bus`), simplified during implementation to always
  use the music bus. Reduces API surface and cognitive load; sfx-style
  event sounds use direct `synth.sfx()` calls. See ADR 0004 for the full
  namespace separation rationale.
- **New persistent engine state.** Pattern clocks live across frames and
  must be paused with the menu and torn down on reload — behaviors that
  were free when the clock lived in the game's `_update`.
- **One pitch core, two grammars.** Note-name (digit = octave) and MML
  (digit = duration) are different grammars; only the pitch core is
  shared. A parity test guards the Lua mirror against the Rust core.
- **Forward-compatible by construction.** Bus tag, per-step resolved
  params, and the per-track fx sub-mix are all reserved in Phase 1 so the
  tracked future work (per-track delay/reverb/chorus, per-step effects,
  MML, modulators) lands additively.
- **Frame-quantized timing.** Acceptable for the chiptune target;
  upgradable to an audio-thread clock without touching the Lua API.
