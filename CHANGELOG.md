# Changelog

Divergence history for this private fork. Pre-fork history (upstream usagi
releases through 1.1.0-dev) lives in `git log` and the upstream repository.

## UNRELEASED

- Forked from [usagi](https://github.com/brettchalupa/usagi) 1.1.0-dev and
  hard-severed (2026-06). Relicensed proprietary; identity scrubbed. Cosmetic
  rename (crate/binary/bundle/`game_id`) and feature pruning tracked as issues.
- Programmatic sound synthesis in the `synth` namespace: tones generated on the
  audio thread, no `.wav` files needed. `synth.sfx(opts)` starts a voice on the
  sfx volume bus and `synth.music(opts)` on the music bus, both returning a
  voice `id`. Waveforms `synth.SINE`/`SAW`/`SQUARE`/`NOISE`/`TRIANGLE`; envelope
  shapes `synth.AHD`/`DRUM` (fire-and-forget one-shots) and `synth.ADSR`
  (sustains until `synth.stop(id)`; `synth.stop_all()` releases every voice). A
  per-sample pitch `slide` (semitones over `slide_ms`) for arcade jump/coin/laser
  sounds. Live voice control: `synth.set_freq(id, hz)` glides pitch click-free,
  `synth.set_volume(id, vol)` swells or fades. Up to 16 voices; a 17th steals
  the quietest. The `sfx` namespace stays file-based `.wav` playback only (ADR
  0004). Contributed upstream before the fork
  ([usagi#297](https://github.com/brettchalupa/usagi/issues/297)); see
  `examples/synth.lua`.
- Synth step sequencer in the `pattern` namespace (fork-only). `pattern.compile(tracks, opts)`
  turns multi-track step strings into a handle; `pattern.play`/`stop`/
  `stop_all` control playback and `pattern.step(handle)` returns the current
  step for syncing visuals to the beat. Steps are scientific-pitch notes
  (`"A3"`, `"C#4"`), rests `"-"` and ties `"&"`, either as comma-separated
  strings or token arrays with per-step overrides (`volume`, `slide`, …).
  Tracks share one clock (`bpm`, `steps_per_beat`, `loop`), each wrapping on its
  own length, with a required synth patch per track whose envelope `shape` is
  explicit (ADR 0005). Sequences always ride the music bus, pause and resume with
  the game, and survive hot reload (call `pattern.stop_all()` in `_init`). See
  `examples/jumper.lua`.
- `util.note(name)` and `util.midi_to_freq(midi)` helpers for converting note
  names and MIDI numbers to Hz.
- Removed the inherited usagi website (Deno server, layout, `deno.json`/
  `deno.lock`, favicon, OG image), including its upstream Discord redirect.
  Install scripts moved `website/` → `scripts/` (install URLs are now
  `…/raw/main/scripts/install.{sh,ps1}`); README images moved to
  `docs/images/`.
- Security: bumped `zip` 8 → 9 (path traversal and symlink escape in
  `ZipArchive::extract`, used for export templates) and patched `rustls`,
  `rustls-webpki`, `webpki-roots`, `serde_json` and `libz-sys` for RustSec
  advisories. `cargo audit` is clean.
