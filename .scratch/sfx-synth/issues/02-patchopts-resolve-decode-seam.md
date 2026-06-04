# 02 — Wrap the synth decode in a `PatchOpts` struct (cleanup)

Status: done

## What to build

Issue 01 already landed the pure, tested decode: `Patch::from_opts` lives in
`audio_engine.rs`, owns every default and the `slide_ms` ⇐ `decay_ms` rule, has
no mlua dependency, and is covered by unit tests. The testability goal of C3 is
met. This issue is the remaining cleanup — two small smells from the 01 shape:

1. `Patch::from_opts` takes **13 positional arguments** and carries
   `#[allow(clippy::too_many_arguments)]`. The lint allow is the signal: the
   interface is the wrong shape. Replace the argument list with a plain
   `PatchOpts` struct of `Option<…>` fields (`wave/freq/volume/param/shape/
   attack/hold/decay/sustain/release/slide/slide_ms`), and turn `from_opts`
   into `PatchOpts::resolve(self, id: u32) -> Patch`. Drop the allow.
2. The **shape default leaks** into the Lua closure: `session.rs` does
   `ModShape::from_i32(opts.get(..).unwrap_or(0))` before calling the decode,
   so the AHD-default policy lives in the closure while every other default
   lives in the resolver. Carry `shape` as `Option<i32>` on `PatchOpts` and let
   `resolve` apply the `0 → AHD` default, so the closure holds zero policy.

The `session.rs` closure becomes: read table into `PatchOpts` →
`.resolve(engine().next_id())` → `post(NoteOn)`.

Pure cleanup — no behaviour change. Keep `from_opts` in `audio_engine.rs`
(mlua-free); the table reader stays in `session.rs`.

## Acceptance criteria

- [ ] A `PatchOpts` struct replaces the positional argument list; the
      `#[allow(clippy::too_many_arguments)]` on the decode is gone.
- [ ] `PatchOpts::resolve` applies the `shape` default (`0 → AHD`); the
      `session.rs` closure contains no default values at all — only table reads,
      the `resolve` call, and the post.
- [ ] Existing `from_opts` default/override/slide tests are carried over (renamed
      to `resolve`) and still pass.
- [ ] `audio_engine.rs` gains no `mlua` dependency.
- [ ] `cargo test`, `cargo clippy --all-targets -- -D warnings`, and
      `cargo fmt --check` all pass.

## Blocked by

- `01-patch-from-opts-decode-and-envspec.md` (done — this builds on its
  `from_opts` + `EnvSpec`)
