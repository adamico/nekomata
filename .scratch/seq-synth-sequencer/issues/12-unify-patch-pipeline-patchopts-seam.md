# 12 — Unify patch pipeline on `PatchOpts`/`resolve()` (no behavior change)

Status: done
Blocked-by: none

## Parent

`.scratch/seq-synth-sequencer/PRD.md` · `docs/adr/0005-unify-patch-pipeline-explicit-shape.md`

## What to build

Collapse the two synth-voice patch paths onto a single param type and a
single resolution seam, **without changing any audible behavior**. Today the
direct path (`synth.sfx`/`synth.music`) reads a Lua table into `PatchOpts`
and calls `PatchOpts::resolve(id, bus) -> Patch`, while the pattern path uses
a parallel `SynthPatch` type, a second Lua-table reader, and a hand-rolled
`Patch` builder inline in the session frame loop.

After this slice there is one path: `read_patch_opts → PatchOpts →
resolve(id, bus) → post`, used by both `synth.*` and patterns.

- Delete `SynthPatch`. Track patches and per-step overrides become
  `PatchOpts`.
- Pattern track / `patches` tables are read by the same reader the direct
  path uses. Delete the pattern-specific reader.
- Merge track-default ⊕ step-override **at compile** (per ADR 0003), baking a
  fully-merged `PatchOpts` into each pitched step. Fold the pitch-core
  frequency into that baked `PatchOpts.freq_hz`.
- `NoteOn` carries one `Copy` `PatchOpts`. The frame-loop dispatch reduces to
  `resolve(id, bus)` then post — no envelope/spec/shape construction in the
  hot path. Delete the inline builder.
- **Preserve current sound.** Patterns have no explicit shape field yet, so
  at compile set the patch's shape via the existing rule **as a fallback when
  shape is unset**: `sustain > 0 ? ADSR : AHD`. This produces a `Patch`
  identical to today's inline builder.

This is an internal refactor. No Lua API change, no example change, no
glossary change. The explicit-shape switch and inference removal are issue 13.

## Acceptance criteria

- [ ] `SynthPatch` and the pattern-specific Lua-table reader are deleted;
      only one reader and one param type (`PatchOpts`) remain.
- [ ] Track / step patches are `PatchOpts`; the track ⊕ step merge happens
      once at `pattern.compile`, baking a per-step `PatchOpts` (with
      `freq_hz` set from the pitch core).
- [ ] `NoteOn` carries a single `Copy` `PatchOpts`; the inline `Patch`
      builder in the frame loop is replaced by `resolve(id, bus)` + post.
- [ ] Shape is still chosen by the `sustain > 0 ? ADSR : AHD` fallback for
      patterns, so output is unchanged.
- [ ] `examples/jumper.lua` is byte-for-byte unchanged and sounds identical.
- [ ] `just ok` passes (fmt, clippy, all tests).

## Blocked by

- None — can start immediately.
