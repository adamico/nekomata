# 07 — Token-table form + track-default ⊕ step-override merge

Status: done
Blocked-by: 04

## Parent

`.scratch/seq-synth-sequencer/PRD.md`

## What to build

Add the programmatic authoring tier and the per-step override mechanism, while
keeping the comma step string strictly pitch-only.

- A track may be given as a **token table** instead of a step string: each
  entry is either a pitch/rest token (a string) or a table carrying a pitch
  plus per-step parameter overrides.
- Per-step overrides merge over the track patch at compile time:
  **track-default ⊕ step-override → per-step resolved params**, baked into the
  pattern. Implement at least `volume` and `slide` overrides to prove the
  merge path.
- The baked pattern stores per-step *resolved* params (so future per-step fx
  is additive, not a reshape). Reserve, but do not implement, richer per-step
  effects.
- The comma step string remains pitch-only, one-token-one-step — overrides are
  only expressible in the table form (and, later, MML). Do not add override
  syntax to the step string.

## Acceptance criteria

- [ ] A track can be authored as a token table mixing plain tokens and
      per-step tables.
- [ ] A per-step `volume`/`slide` override changes only that step; unspecified
      params fall back to the track patch.
- [ ] The comma step string still rejects anything beyond pitch/rest tokens.
- [ ] Tests cover the merge (override wins, default fills) and that the step
      string remains pitch-only.

## Blocked by

- `04-multi-track-shared-clock.md`
