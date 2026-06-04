# Context glossary

Canonical domain language for nekomata. Definitions only — no implementation
details, no specs.

## Input

- **Action** — an abstract input intent (`LEFT`, `RIGHT`, `UP`, `DOWN`,
  `BTN1`, `BTN2`, `BTN3`) that user Lua references by name. Decoupled
  from any physical key, button, or stick direction; a single action is
  satisfied by a union of those across keyboard and gamepad.
- **Binding** — the set of physical inputs (keyboard keys, gamepad face
  buttons/triggers, analog-stick directions) that count as an action
  being active by default.
- **Override** — a per-game remap of one action to one physical input,
  saved per game. An override **replaces** that action's defaults on its
  own side (keyboard or gamepad), independently — Pico-8 "replace"
  semantics. Keyboard and gamepad override the action separately.
- **Suppression** — the rule that a default key/button claimed as some
  other action's override no longer fires its original action, so each
  physical input fires only its current owner.
- **Effective binding** — what an action actually resolves to *right now*
  for a given input source and gamepad family, after applying override
  and suppression. The single resolved truth the per-frame poll and the
  pause-menu glyph/label views both read; its first element is the
  **primary** binding (gamepad ordering is buttons before stick axes).
  Gamepad override of an action drops that action's stick fallback.

## Audio

- **Sound effect (sfx)** — a short, fire-and-forget audio cue, either
  file-based or synthesized. Triggered by `sfx.play` and friends. Rides
  the **sfx bus**. Overlapping file plays are served by a **voice pool**.
- **Bus** — the volume role a sounding voice belongs to, governed by one
  pause-menu slider: the **sfx bus** or the **music bus**. Orthogonal to
  the trigger namespace (`sfx` / `music` / `pattern`) — a voice declares its
  bus independently of how it was triggered. Direct synth calls
  (`synth.sfx` / `synth.music`) choose their bus at the call site;
  patterns always ride the music bus.
- **Pattern** — a synth pattern played on a clock: multi-track note/step
  sequences fired as synth voices over time. Authored as declarative data
  (note strings / tables) rather than imperative scheduling code.
  Compiled once at init (`pattern.compile`), then played/stopped by
  handle. Its own trigger namespace (`pattern`), distinct from one-shot
  `sfx` and streamed `music`. Always rides the **music bus** (the
  pause-menu Music slider). Tracks share one clock so they stay
  synchronized (no drift). Parse errors fail at compile time (dev hot
  reload), not when first triggered in a shipped game. The current step
  is pollable for syncing visuals to beats. Hot reload re-compiles
  automatically; old patterns are torn down so notes don't orphan.
  Extensible to per-track effects (delay/reverb) and MML notation without
  breaking existing game code. May gain file-based steps later.
- **Pattern handle** — an opaque integer identifier returned by
  `pattern.compile`, used to play/stop/query a compiled pattern. Stable
  across the pattern's lifetime; invalid after hot reload.
- **Pattern clock** — the shared timing source advancing all tracks
  within one pattern in lockstep at the authored BPM. Frame-quantized
  (updated once per frame); reserved to upgrade to sample-accurate
  (audio-thread) timing without API change.
- **Track** — a single named sequence of note/rest/tie steps within a
  pattern, each assigned a synth patch. All tracks in a pattern share one
  clock; differing-length tracks wrap independently (loop mode) or fall
  silent past their end (one-shot). Distinct from the "music track"
  (streamed file) concept.
- **Step** — one slot in a track's sequence: a **pitch** (note name like
  `"C4"`), a **rest** (`"-"`, releases the voice), or a **tie** (`"&"`,
  holds the previous note). Steps fire at BPM-derived intervals.
- **Step string** — a compact pattern authoring format: comma-delimited
  note tokens (`"A3, -, C4, &"`), one token per step, whitespace
  optional. Pitch-only by design (no duration/effect syntax); richer
  notation is deferred to future MML support.
- **MML (Music Macro Language)** — a compact text notation for music
  authoring (planned future extension): `"ceg4"` encodes pitch, duration,
  and octave in fewer characters than step strings. Digits mean duration
  (not octave, unlike step strings' scientific pitch). Stateful: octave
  and default duration carry forward. When implemented, will compile
  through the same `pattern.compile` entry point as step strings.
- **Voice pool** — the fixed set of simultaneously-playable copies of one
  sound. When all are busy, the oldest is stolen for the next play.
- **File-stem sound** — an sfx whose identity is the filename (without
  extension) of a `.wav` under `sfx/`. Rebuilt from disk on hot reload.
- **Music** — streamed file playback only (ogg/mp3/wav/flac under
  `music/`), one track at a time, on the **music bus**. The trigger
  namespace `music` is file-streaming exclusively; synth-composed songs
  live under `pattern`, not `music`.
- **Synthesized sound (synth sound)** — audio generated at runtime from a
  waveform + envelope rather than loaded from a file. Synthesized and
  mixed entirely on the audio thread by the **callback mixer**; has no
  source file and is unaffected by sfx-file hot reload. File-based sfx
  (`sfx.play`) and synthesized voices (`synth.*`) use separate voice
  pools and run through different audio paths: file sounds live on raylib
  `Sound` objects with per-file 8-voice pools; synth voices live in the
  callback mixer with a shared 16-voice pool. They don't interact.
- **Callback mixer** — the audio-thread engine (`src/audio_engine.rs`) for
  synth sound. A single `'static` processor attached via raylib's
  `AttachAudioMixedProcessor` synthesizes + sums all synth voices into the
  master mix every device buffer. The game thread never touches a voice;
  it only posts events. Keeps synth low-latency and immune to frame
  stalls (ADR 0002). Distinct from file `.wav` sfx, which stay on raylib
  `Sound` / voice pools.
- **Event ring** — the lock-free single-producer/single-consumer queue
  carrying note-on / note-off / stop-all events from the game thread to
  the callback mixer. Full ring drops events rather than blocking the
  audio thread.
- **Waveform** — the shape of a synthesized tone: SINE, SAW, SQUARE, or
  NOISE.
- **Shape parameter** — the single per-waveform control (`0..1`) over a
  synthesized tone's character: pulse width (square), peak skew (saw),
  softness (noise), phase offset (sine).
- **Patch** — the full description of a voice posted on note-on: waveform
  + shape parameter + frequency + volume + an envelope. Built by
  `synth.sfx(opts)` or `synth.music(opts)`, which return an integer
  **voice id**.
- **Voice** — one sounding instance of a patch, owned by the audio thread.
  A **one-shot** voice self-terminates (an AHD / DRUM envelope runs to
  zero on its own); a **sustained** voice (ADSR) holds until the game
  calls `synth.stop(id)`. Up to 16 voices play at once; a new note past
  the cap **steals** the quietest voice.
- **Voice id** — the integer returned by `synth.sfx` or `synth.music`,
  used to address a later `synth.stop`. Unique per call (never reused).
- **Note-on / note-off** — the start and end triggers of a voice's
  envelope. Note-on carries a patch; note-off (gate drop) sends the
  envelope into its release. One-shots need no explicit note-off.
- **Parameter change** — a live update to a sounding voice addressed by
  its id, posted as an event like note-on/off. Frequency
  (`synth.set_freq`, a click-free glide) and volume (`synth.set_volume`)
  only; the envelope and waveform stay baked from note-on.
- **Modulator** — a time-varying control applied to a voice, evaluated
  per sample in the callback. Realized as an **envelope** per target: an
  amplitude envelope scales gain (multiplicative), a pitch envelope (a
  ramp-and-hold) scales a semitone **slide** depth (additive). Meant to
  extend to further targets (shape, filter) and contours (LFO) later.
- **Envelope shape** — the named contour of a modulator: **AHD**
  (attack–hold–decay, self-terminating one-shot), **ADSR**
  (attack–decay–sustain–release, sustains while held), **DRUM** (a
  percussive one-shot: fast attack, curved decay to zero).
