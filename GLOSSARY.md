# Glossary

Canonical domain language for nekomata. Definitions only — no implementation
details, no specs.

## Session

- **Session** — one running instance of a game: the frame loop that
  drives the **lifecycle callbacks**, polls input, and presents the
  **render target**. Started by `nekomata run` / `nekomata dev`, or
  directly in **fused mode** and on the web.
- **Lifecycle callbacks** — the four global functions a game defines and
  the engine calls: `_config` (once, before the window opens, returning
  project-level settings), `_init` (on start and on every **reset**),
  `_update(dt)` (once per frame, game logic), and `_draw(dt)` (once per
  frame, rendering).
- **Dev mode** — a **session** started with `nekomata dev`, in which
  **live reload** is active. `nekomata run` and shipped games run
  without it.
- **Live reload** — re-applying edited project files to a running
  **session** in **dev mode** without restarting it. Saving a Lua or
  **data file** re-executes the script chunk while keeping game state
  (no `_init`); sprites, palette, sfx, music, and shaders are swapped in
  place. Requires game state to live in a `Capitalized` global
  (canonically `State`) set inside `_init`. Distinct from **reset**.
  _Avoid_: hot restart.
- **Reset** — re-running `_init` to wipe game state without restarting
  the **session**. Triggered by F5 / Ctrl+R / Cmd+R or the **pause
  menu**'s Reset Game, in every mode. Also clears registered **menu
  items** and active **effects**.

## Graphics

- **Game resolution** — the fixed logical size of the game's canvas,
  320×180 by default and overridable from `_config`. Exposed to Lua as
  `neko.GAME_W` / `neko.GAME_H`.
- **Render target** — the off-screen canvas, sized to the **game
  resolution**, that all game drawing lands on before being scaled to
  the window. Post-process shaders apply as it is presented.
- **Game-space pixel** — one pixel of the **render target**; the unit of
  every drawing and mouse coordinate the game sees, regardless of window
  size. _Avoid_: screen pixel (that is a window pixel).
- **Pixel-perfect scaling** — presenting the **render target** at an
  integer multiple only, so every **game-space pixel** maps to an equal
  square of window pixels, with **letterbox** bars filling the rest. Opt
  in via `_config().pixel_perfect`.
- **Aspect-fit scaling** — the default presentation: the **render
  target** fills the window at any scale that preserves its aspect
  ratio, so bars appear only on the axis with extra room.
- **Letterbox** — the bars around the scaled **render target** where the
  window has no game content. Mouse positions over a letterbox fall
  outside the **game resolution**.
- **Palette** — the ordered list of colors a game draws with. Defaults
  to Pico-8's 16 colors; a project-root `palette.png` replaces it for
  that game.
- **Palette slot** — a 1-based index into the **palette** (matching
  `gfx.spr` and Lua arrays), named in Lua as `gfx.COLOR_*`. Slot `0` is
  always true white (`gfx.COLOR_TRUE_WHITE`); out-of-range slots draw an
  obvious magenta.
- **Sprite sheet** — the project-root `sprites.png`, cut into a grid of
  equal square cells addressed by a 1-based **sprite index** (1 is the
  top-left cell). `gfx.spr` draws a cell; `gfx.sspr` draws an arbitrary
  rectangle of the sheet.
- **Tint** — a **palette slot** color multiplied over a sprite or text
  as it is drawn. The identity tint is `gfx.COLOR_TRUE_WHITE`.
- **Alpha** — per-draw opacity in `0..1`, `1` being opaque.
- **Extended variant (`_ex`)** — the naming convention for a drawing (or
  sound) call that takes every optional parameter of its plain
  counterpart, all required: `gfx.spr_ex` adds flip, rotation, **tint**,
  and **alpha** to `gfx.spr`. The plain form stays the terse common
  case.
- **Engine font** — the bundled pixel font the engine uses for its own
  overlays (**pause menu**, **tools window**, error overlay, FPS).
  Never replaced by a game.
- **Custom font** — a project-root `font.png` that replaces the **engine
  font** for the game's own text calls only. Produced from a TTF/OTF by
  `nekomata font bake`, which emits a **baked glyph atlas**.
- **Baked glyph atlas** — a single PNG holding a font's rasterized
  glyphs, with the per-glyph metrics embedded in the image's metadata so
  one file carries the whole font.

## Effects

- **Effect** — an engine-level "juice" primitive triggered from the
  `effect` namespace: **hitstop**, **screen shake**, **flash**, or
  **slow-mo**. Each runs for a duration in real time; overlapping calls
  keep the longer duration and the latest magnitude, so repeated calls
  are safe.
- **Hitstop** — a brief freeze of `_update` (drawing continues) to sell
  an impact.
- **Screen shake** — a random per-frame jolt of the presented
  **render target**, its intensity in **game-space pixels** easing to zero.
- **Flash** — a full-screen overlay of one **palette slot** color that
  fades out over its duration.
- **Slow-mo** — scaling the `dt` passed to `_update` by a factor for a
  duration. Effect durations themselves are not slowed.

## Assets

- **Project** — a game's source: either a directory holding `main.lua`
  plus its assets, or a single `.lua` file. The project root is where
  conventional asset files (`sprites.png`, `palette.png`, `font.png`)
  and folders (`sfx/`, `music/`, `data/`, `shaders/`) are found.
- **Virtual filesystem (VFS)** — the single read boundary through which a
  **session** reaches project files, identical whether they come from
  the **project** on disk (development) or from a **bundle** (shipped
  game). Only a **project** on disk supports **live reload**.
- **Data file** — any file under the **project**'s `data/` folder (for
  example level JSON), read by the game through `neko.read_json` /
  `neko.read_text` with paths relative to `data/`.
- **Safe path** — a relative, forward-slash path with no `.` / `..` or
  empty segments. The only form a **data file** or `require`d module may
  be addressed by, so a game cannot read outside its **project**.
- **Meta file** — a Lua file marked as LSP type stubs (such as
  `meta/nekomata.lua`). Never executed, required, or bundled.

## Persistence

- **Game id** — the stable reverse-DNS string identifying a game
  (`com.example.snake`), set via `_config().game_id` or derived from the
  project name. Namespaces everything a game persists — **save data**,
  **settings**, input remaps — on every **platform**, and doubles as the
  macOS bundle identifier. Changing it orphans existing saves.
- **Save data** — a single Lua table a game persists with `neko.save`
  and reads back with `neko.load` (nil on first run). One slot per
  **game id**, stored as human-readable JSON. Erasable by the player via
  the **pause menu**'s Clear Save.
- **Settings** — the engine-owned per-game preferences (music volume,
  sfx volume, fullscreen) the player changes in the **pause menu**.
  Persisted alongside but separate from **save data**; a game never
  writes them.
- **Save location** — where a game's persisted files live for a
  **platform**: a per-**game id** folder under the OS data directory on
  native targets, and browser local storage keyed by **game id** on the
  web.
- **Atomic write** — the guarantee that a save either fully replaces the
  previous one or leaves it untouched; a crash mid-save never yields a
  half-written file.

## Export

- **Bundle** — a single archive (`.neko`) of everything a **project**
  ships: scripts, assets, and **data files**, minus **meta files**. The
  unit the **VFS** reads a shipped game from.
- **Fused mode** — running a game from an engine binary with a
  **bundle** appended to it. At startup the binary checks itself for an
  appended bundle and, if found, runs that game directly instead of the
  CLI. How native exports ship as one executable.
- **Magic bytes** — the fixed 8-byte markers identifying a **bundle**
  (`NEKOMBND`) and an appended bundle at the end of a fused executable
  (`NEKOMEXE`).
- **Export target** — a distribution format `nekomata export` can
  produce: `linux`, `linux-aarch64`, `macos`, `windows`, `web`, `all`,
  plus `bundle` (the bare `.neko`) and `host` (fuse onto the running
  binary). Native targets yield a fused executable; `web` yields the
  wasm runtime plus a separate `game.neko`.
- **Runtime template** — the prebuilt, game-agnostic engine runtime for
  one **export target**, onto which a **bundle** is fused (or beside
  which it is placed, for web). Fetched per engine version, checksum
  verified, and cached locally.

## Platform

- **Platform** — the build target a game is running on, exposed as
  `neko.PLATFORM`: `"web"`, `"macos"`, `"linux"`, `"windows"`, or
  `"unknown"`. Lets a game gate behavior per target.
- **Web build** — the engine compiled to WebAssembly (emscripten) and run
  in a browser. Has no CLI, **dev mode**, **tools window**, or **fused
  mode**; it loads its **bundle** as `game.neko`.
- **Native-only** — a feature compiled out of the **web build** because
  it needs the filesystem, a CLI, or a native toolchain: export,
  **runtime templates**, the **tools window**, screen capture, font
  baking, and Love2D conversion.

## Pause menu

- **Pause menu** — the built-in overlay every game gets, opened with the
  pause button. Offers Continue, **menu items**, Settings (volume,
  fullscreen, and the input sub-menu for testing and remapping keys and
  gamepad), **reset**, Clear Save, and Quit. Drawn with the **engine
  font**, independent of the game.
- **Menu item** — a game-registered row on the **pause menu**, added with
  `neko.menu_item(label, callback)` and shown between Continue and
  Settings. Capped at a small fixed number per game; cleared on every
  **reset**.

## Tools

- **Tools window** — the in-engine developer workbench opened with
  `nekomata tools`, separate from any running **session**. Hosts the
  tilepicker (browse **sprite sheet** cells and their **sprite
  indices**), jukebox (audition sfx and music), save inspector (view a
  game's **save data**), and color palette (view the **palette**).
  **Native-only**.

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
