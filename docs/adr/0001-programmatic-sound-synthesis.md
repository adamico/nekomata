# 1. Programmatic sound synthesis via in-memory WAV

Date: 2026-05-30

## Status

Proposed

## Context

Issue #297 asks for generating tones (sine/saw/square/noise) at runtime
without shipping `.wav` files. nekomata already loads file sfx through
raylib: bytes → `RaylibAudio::new_wave_from_memory(".wav", bytes)` →
`Sound` → `VoicePool` (`assets.rs`).

sola-raylib (6.1) exposes **no constructor that builds a `Wave` from raw
samples** — only `new_wave` (from a path) and `new_wave_from_memory`
(from encoded file bytes). Building a `Wave` from a sample buffer would
mean reaching into `ffi::Wave` directly with unsafe pointer setup and
matching raylib's `UnloadWave` expectations.

Two further forces:

- Synth sounds have no source file, so the existing hot-reload path
  (`SfxLibrary::reload_if_changed` does `*self = Self::load(vfs)`)
  would wipe them whenever any real `.wav` changes.
- The fire-and-forget `sfx.oscillator` invites continuously-varying
  params (pitch sweeps), which would mint an unbounded number of cached
  sounds.

## Decision

**Synthesize to a mono 16-bit PCM WAV byte buffer in pure Rust, then
feed it through the existing `new_wave_from_memory(".wav", ..)` path.**
(`src/synth.rs`.) We reuse the entire `Wave`/`Sound`/`VoicePool`
machinery and avoid `unsafe` FFI Wave construction.

Supporting decisions:

- **Layered API.** `sfx.synth(opts)` builds and caches a sound, returning
  a `"synth:<params>"` handle string; `sfx.play`/`sfx.play_ex` accept it
  unchanged (it's just a name). `sfx.oscillator(...)` is a thin wrapper:
  `synth` then `play_with`.
- **Separate `synth_pools`** map on `SfxLibrary`, NOT rebuilt by
  `reload_if_changed`, so synth sounds survive sfx-file hot reloads.
- **Volume is not part of the spec.** Tones synthesize at full amplitude;
  volume is applied at playback (like file sfx), so one cached Wave serves
  every volume and the cache key is wave/freq/duration/param only. This
  overrides the issue's "percent" wording — volume is `0..1`, a playback
  arg, never baked.
- **FIFO cap (64)** on anonymous `oscillator` handles only; named `synth`
  handles are game-owned and never evicted. Chosen over true LRU: hot
  tones a game wants kept are built with `synth` and held, so recency
  tracking on the play hot path buys little for its O(n)/play cost.
- **Voice counts split by path.** Named `synth` pools get 8 voices (arp /
  drum / rapid-fire polyphony via `play_ex` pitch); anonymous
  `oscillator` pools get 3 (baked-frequency one-shots spread overlap
  across separate pools, so the 8-voice alloc on the sweep path is waste).
- **Integer waveform constants** `sfx.SINE/SAW/SQUARE/NOISE`, matching
  the engine's enum idiom (`gfx.COLOR_*`, `input.BTN1`).
- Pure f32 math + in-memory WAV, so it works on **web (emscripten)**
  with no platform gating.

## Consequences

- One synthesis engine serves both API forms; no `unsafe`.
- A tiny per-tone encode cost (kilobytes, sub-millisecond) on first
  synthesis of a given param set; cached thereafter.
- `synth_pools` adds a second lookup in `play`/`play_with` and a second
  place to apply library volume.
- WAV round-trip wastes ~44 bytes of header per tone vs. a direct sample
  buffer — negligible, and reversible later if sola-raylib ever exposes a
  raw-sample `Wave` constructor.
- The reserved `synth:` handle prefix is now unavailable as a file stem
  (file stems never contain `:`, so no real collision).
