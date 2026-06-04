# 13 — Explicit envelope shape for patterns (drop sustain inference)

Status: done
Blocked-by: 12

## Parent

`.scratch/seq-synth-sequencer/PRD.md` · `docs/adr/0005-unify-patch-pipeline-explicit-shape.md`

## What to build

Make envelope shape an explicit, first-class field on pattern patches —
matching `synth.*` and the CONTEXT.md glossary (where shape is part of a
Patch) — and remove the `sustain > 0 ? ADSR : AHD` inference left as a
compile fallback by issue 12.

After issue 12 the pattern reader is the shared `read_patch_opts`, which
already reads a `shape` field; this slice makes that the canonical source and
deletes the fallback.

- A pattern track patch may set `shape` to `synth.AHD` / `synth.ADSR` /
  `synth.DRUM`. When omitted, shape defaults to AHD (same default as
  `synth.*`). The percussive DRUM shape becomes reachable from patterns for
  the first time.
- Remove the inference fallback at compile. Shape now comes only from the
  patch table.
- Migrate `examples/jumper.lua`: the sustained pad (`PAD_PATCH`, `sustain
  0.9`) relied on inference and must now set `shape = synth.ADSR` explicitly.
  The bass (AHD one-shot) needs no change.
- Update `meta/usagi.lua` so the LSP surface documents the pattern patch
  `shape` field. Update the CONTEXT.md glossary note if needed and flip
  `docs/adr/0005` Status from Proposed to Accepted.

Note: the pattern patch default envelope now matches `resolve()`'s defaults
(e.g. `release` shifts from the old pattern default of 10 to 30). Explicit
values in jumper are unaffected; this default shift is accepted (ADR 0005).

## Acceptance criteria

- [ ] Pattern track patches accept an explicit `shape` (`synth.AHD` /
      `synth.ADSR` / `synth.DRUM`); omitted shape defaults to AHD.
- [ ] The `sustain > 0` shape inference is removed; shape comes solely from
      the patch.
- [ ] A pattern track with `shape = synth.DRUM` produces a percussive
      one-shot voice (previously impossible).
- [ ] `examples/jumper.lua` pad sets `shape = synth.ADSR` and the example
      sounds the same as before the unification.
- [ ] `meta/usagi.lua` documents the pattern `shape` field; ADR 0005 Status
      is Accepted.
- [ ] `just ok` passes (fmt, clippy, all tests).

## Blocked by

- `.scratch/seq-synth-sequencer/issues/12-unify-patch-pipeline-patchopts-seam.md`
