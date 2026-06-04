# PRD: `seq` synth sequencer + music-theory helpers

Status: draft (not filed as an issue). Design captured in ADR 0003. Phase 1
only; Phase 2 (MML) design postponed.

## Problem Statement

Using the callback synth (ADR 0002) as game music is tedious. In
`examples/jumper.lua` the game hand-rolls `midi_to_freq`, a note-name
parser, a `dt`-accumulating step clock, a steps-per-bar grid, a "one master
clock so bass and pad don't drift" scheduler, and a separately-managed
sustained-and-retuned pad — roughly a hundred lines of audio bookkeeping
before any song plays. A game dev who wants a background riff and a few
jingles should not have to reinvent a sequencer each time.

## Solution

A `seq` namespace for clocked synth patterns, sitting alongside `sfx`
(one-shots) and `music` (streamed files). You write a riff as a
comma-delimited step string of note names, give each track a synth patch,
pick a tempo in BPM, and play it:

```lua
function _init()
  Song = seq.compile({
    bass = "A2, -, A2, -, C3, D3, E3, -",
    lead = "E4, -, G4, -, -, D4, C4, -",
  }, {
    bpm = 133, steps_per_beat = 2, loop = true, bus = "music",
    patches = {
      bass = { wave = sfx.SQUARE, attack = 4, hold = 40, decay = 120, volume = 0.25 },
      lead = { wave = sfx.SAW, decay = 90, volume = 0.2 },
    },
  })
  seq.play(Song)
end
```

A jingle is the same API with `bus = "sfx"`. Pure-Lua `util.note` /
`util.midi_to_freq` cover the hand-rolled one-shots that aren't sequenced.

## User Stories

1. As a game dev, I want to write a bass riff as `"A2, -, A2, -"`, so that I
   don't hand-roll a note-name parser and a `dt` clock.
2. As a game dev, I want multiple tracks (bass, lead, pad) on one shared
   clock, so that they never drift out of sync.
3. As a game dev, I want a sequence to ride the music volume slider by
   default, so that the player's music setting controls my song.
4. As a game dev, I want a jingle (pickup/fanfare) to ride the sfx slider,
   so that it ducks with sound effects, not music.
5. As a game dev, I want to compile a song once in `_init`, so that a
   malformed pattern fails on my machine (dev hot-reload overlay) instead of
   crashing a shipped game.
6. As a game dev, I want `seq.play(handle)` to be cheap and unable to fail on
   parse, so that triggering a song mid-game is safe.
7. As a game dev, I want a one-line `seq.play("C4, E4, G4")` for the trivial
   always-on case, so that small things stay small.
8. As a game dev, I want to poll `seq.step(id)`, so that I can flash UI or
   spawn on the beat without a callback.
9. As a game dev, I want tempo in `bpm` + `steps_per_beat`, so that I think
   musically, not in seconds-per-step.
10. As a game dev, I want a misnamed track or empty step token to be a
    compile error, so that typos surface immediately.
11. As a game dev, I want sequences to pause with the pause menu, so that a
    paused game is silent.
12. As a game dev, I want sequences torn down on hot reload, so that editing
    code doesn't stack a second song over the first.
13. As a game dev, I want `util.note("C#4")` / `util.midi_to_freq`, so that I
    can build one-shot `sfx.synth` blips without copying pitch math.
14. As a game dev, I want the Lua note helpers to match the engine's note
    syntax exactly, so that a name that works in `seq` also works in `util`.
15. As a game dev, I want to generate a pattern from code (a table of
    tokens), so that procedural music is possible.
16. As a game dev, I want a worked example, so that I can copy a known-good
    starting point.

## Implementation Decisions

- **`seq` is a new trigger namespace**, distinct from `music` (streamed
  files only) and `sfx` (one-shots). See ADR 0003.
- **Bus is an orthogonal tag.** Synth voices carry a bus tag (sfx | music).
  `seq` defaults to the music bus; per-sequence override. Two pause-menu
  sliders unchanged — no third slider.
- **Pitch core (Rust, deep module):** `(letter, accidental, octave) → MIDI →
  freq`. Pure. Shared by all note-name parsing now and MML later.
- **Note-name front-end (Rust):** parses scientific-pitch tokens (`"C#4"`,
  rest `-`) and comma-split, whitespace-insensitive step strings. Empty
  token = error.
- **Pattern compiler (Rust, deep module):** ingests a multi-track map (step
  strings or token tables) + opts (`bpm`, `steps_per_beat`, `loop`, `bus`,
  per-track `patches`, reserved per-track `fx`) → a baked, immutable
  pattern. Validates that every track has a patch. Merges track-default ⊕
  per-step override into per-step *resolved* params.
- **Seq clock/scheduler (Rust):** game-thread, ticked in `frame()` like
  `music.update()`. Advances steps, posts bus-tagged note-on events, exposes
  a pollable step index. Pauses with the pause menu; torn down on hot
  reload.
- **Bus tag + per-track sub-mix seam (Rust, modifies `synth.rs` /
  `audio_engine.rs`):** signal path reserved as
  `voice → [per-track fx chain] → bus → master`. Phase 1 fx chain is
  passthrough but voices route through a per-track sub-mix, so per-track fx
  is a later insert.
- **`seq` Lua API:** `seq.compile(pattern, opts) -> handle`, `seq.play(handle
  | string)`, `seq.stop(id)`, `seq.stop_all()`, `seq.step(id) -> n`. Two
  phases: compile (parse + bake, at `_init`) vs play (cheap). No Rust→Lua
  step callback — polling only.
- **`util.note` / `util.midi_to_freq` (pure Lua, `runtime/util.lua`):**
  mirrors of the pitch core for non-sequenced `sfx.synth` use.
- **Authoring tiers:** (1) token table (programmatic, per-step overrides
  allowed), (2) comma step string (pitch-only, one-token-one-step — hard
  boundary), (3) MML (Phase 2).
- **Wiring:** runtime behavior in `api.rs` / `session.rs`; `meta/usagi.lua`
  gets LSP-only annotations (mirrors, not implementation).

## Testing Decisions

Good tests assert external behavior, not internals: feed inputs, check
freqs / step timing / routing — not private struct fields.

- **Pitch core:** table of names → expected freqs (A4=440, octave doubling,
  sharps/flats, enharmonics).
- **Note-name front-end:** step-string splitting, whitespace insensitivity,
  rest handling, empty-token error.
- **Pattern compiler:** track/patch validation (missing patch errors),
  bpm/steps_per_beat → step duration, track-default ⊕ step-override merge.
- **Seq clock:** step advancement and loop wrap over simulated frames;
  correct step count at a given elapsed time.
- **Bus routing:** a voice tagged music vs sfx is scaled by the right
  slider.
- **Lua↔Rust parity:** a shared name table run through `util.note` and the
  Rust pitch core must agree (guards the mirror against drift).

Prior art: existing `sfx.synth` / `SynthSpec` unit tests in `synth.rs`, and
the Lua-API assertion tests embedded in `api.rs`.

## Out of Scope

- **MML notation (Phase 2)** — design postponed; lands as a parallel `seq`
  front-end over the same pitch core, adding duration / stateful octave /
  ties.
- **Per-track fx implementation** (delay / reverb / chorus) — only the
  routing seam is reserved.
- **Audio-thread (sample-accurate) clock** — Phase 1 is frame-quantized;
  upgradable later without changing the Lua API.
- **Rich per-step effects** — Phase 1 implements at most `volume`/`slide`
  step overrides to prove the merge path.
- **Sustained/tied notes across steps** — deferred to MML.

## Further Notes

- Design rationale and trade-offs live in ADR 0003.
- The jumper example is the motivating before/after; the new example may
  rewrite jumper's audio onto `seq` or stand alone.
- Future work this reserves space for: per-track fx, per-step effects, MML,
  LFO, filter+resonance, pitch/filter modulators (see synth future-work
  notes).
