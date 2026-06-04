# 03 — Single source of truth for synth Lua enum constants

Status: done

## What to build

The waveform and envelope-shape constants are restated in four places, synced
only by comments:

1. `synth.rs` — `Waveform::from_i32` match arms (int → variant)
2. `modulator.rs` — `ModShape::from_i32`
3. `api.rs` — `sfx.set("SINE", 0)` … literals (name → int)
4. `meta/usagi.lua` — `@field` annotations + `sfx.X = N` (LSP mirror)

Adding a waveform today means four manual edits, and only one is
compiler-guarded (the exhaustive `sample()` match in `synth.rs`). The dangerous
ones fail **silently**: `from_i32`'s `_ =>` wildcard falls back to `Sine`, and a
missed `api.rs` line leaves `sfx.PULSE` nil — both produce "I added the
waveform, why does it play a sine?" with no error. With more waveforms on the
roadmap (extra drum waveforms, pulse-width modulation), close that gap.

Make each enum own its constants:

- Add `Waveform::LUA_CONSTS: &[(&str, i32, Waveform)]` and the equivalent
  `ModShape::LUA_CONSTS`. This is the single source for the (name, int, variant)
  triple.
- Derive `from_i32` from the slice (`find` by int → variant, keep the existing
  out-of-range fallback: `Sine` / `Ahd`). The `_ =>` silent fallback now lives
  in exactly one place.
- In `api.rs`, register the `sfx` constants by looping the slices instead of
  hand-listing literals.
- Leave the `sample()` waveform match in `synth.rs` as an explicit exhaustive
  match — it stays compiler-forced, which is the property we want.
- Keep `meta/usagi.lua` hand-authored (it is the LSP contract with per-waveform
  `param` documentation; auto-generation would fight the prose). Guard it with a
  parity test instead.
- Add a test that reads `meta/usagi.lua` from `CARGO_MANIFEST_DIR`, scrapes the
  `sfx.<NAME> = <N>` lines, and asserts they match `Waveform::LUA_CONSTS`
  ⊕ `ModShape::LUA_CONSTS` (same names, same ints). No Lua evaluation needed —
  a regex/line scan is enough.

Pure refactor — no behaviour or value change. After it, adding a waveform is:
one `LUA_CONSTS` row + one `sample()` arm (compiler-forced) + one `meta` line
(test-forced); no silent path remains.

## Acceptance criteria

- [ ] `Waveform::LUA_CONSTS` and `ModShape::LUA_CONSTS` exist and are the only
      place each (name, int) literal appears in Rust.
- [ ] `from_i32` is derived from the slice for both enums, preserving the
      out-of-range fallbacks (`Sine`, `Ahd`).
- [ ] `api.rs` registers the `sfx` constants by iterating the slices; no
      hand-listed `sfx.set("NAME", n)` literals remain.
- [ ] A parity test fails if `meta/usagi.lua`'s `sfx.* = n` lines drift from the
      slices (verified by temporarily editing one value).
- [ ] `meta/usagi.lua` is unchanged in content (still hand-authored).
- [ ] `cargo test`, `cargo clippy --all-targets -- -D warnings`, and
      `cargo fmt --check` all pass.

## Blocked by

None - can start immediately
