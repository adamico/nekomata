# PRD — Effective-binding resolver

Status: ready-for-agent

## Problem Statement

As an engine maintainer, the input layer's override-and-suppression logic is
hand-rolled in five separate places (`action_down`, `action_pressed`,
`action_released`, `detect_source`, plus the pause-menu views `mapping_for` and
`binding_columns`). Each site re-derives "what does this action resolve to right
now?" — applying the override-replaces-defaults rule, the suppress-overridden-
defaults rule, the per-pad gamepad family, and the Nintendo south/east swap —
interleaved with a slightly different raylib call.

This means:

- The resolution rules live in 5+ copies that must be kept in lockstep by hand.
  A change to suppression or family handling has to be made identically in each.
- None of the resolution logic is reachable by tests without a live raylib
  handle, because it's fused with `is_key_down` / `is_gamepad_button_pressed` /
  axis polling. The behavior that actually matters — which physical inputs a
  given action maps to — has effectively zero unit coverage.
- `InputState::sample` calls `action_down` / `action_pressed` /
  `action_released` separately for every action, each re-resolving the same
  override/suppress set from scratch — 3× redundant work per action per frame.

## Solution

Extract a single pure resolution step that, given an action and the per-game
override maps (and, for gamepad, a family), returns the **effective binding**:
the exact set of physical inputs that count for that action right now, after
override and suppression are applied. Each of the five sites then becomes a thin
projection over that effective binding:

- the poll sites run their specific raylib predicate (`down` / `pressed` /
  `released`) over the resolved set;
- the pause-menu views read the resolved set's labels (primary, or the full
  list).

Because resolution is pure (no raylib handle), it becomes directly unit-testable
with table tests, and the per-frame poll resolves each action **once** and reuses
the result across down/pressed/released.

This is a pure refactor: **no observable behavior change** for games or players.

## User Stories

1. As an engine maintainer, I want the override-replaces-defaults rule defined in
   exactly one place, so that changing it can't drift across the input sites.
2. As an engine maintainer, I want the suppress-overridden-defaults rule defined
   in exactly one place, so that each physical input provably fires only its
   current owner.
3. As an engine maintainer, I want gamepad family handling (including the
   Nintendo south/east swap and the rule that an override cancels the swap)
   defined once, so that the family logic can't diverge between the poll path and
   the glyph/label path.
4. As an engine maintainer, I want input resolution to be a pure function with no
   raylib dependency, so that I can unit-test it without a window or device.
5. As an engine maintainer, I want table-driven tests covering default bindings,
   overrides, suppression, the Nintendo swap, and directional-non-remappability,
   so that regressions in input mapping are caught in CI.
6. As an engine maintainer, I want a test proving the pause-menu views are
   equivalent to projections of the resolver, so that the five sites can't
   silently disagree about what an action maps to.
7. As an engine maintainer, I want `InputState::sample` to resolve each action
   once per frame and reuse it for down/pressed/released, so that the redundant
   3× resolution is eliminated.
8. As a game developer, I want `input.action_down/pressed/released` to behave
   exactly as before this refactor, so that my game's controls are unaffected.
9. As a game developer, I want `input.mapping_for` to keep returning the same
   primary-binding label as before, so that my on-screen button prompts are
   unchanged.
10. As a player, I want the pause-menu Input views to keep showing the same
    keyboard and gamepad columns, so that remapping looks identical.
11. As a player remapping a key, I want an override to keep replacing that
    action's keyboard defaults and to keep suppressing that key on other actions,
    so that remapping behaves exactly as it does today.
12. As a player on a Switch-style pad, I want the south/east swap to keep
    applying on BTN1/BTN2 unless I've set an explicit override, so that face
    buttons feel native exactly as before.
13. As a player with multiple controllers of different families, I want each pad
    to keep resolving against its own family, so that glyphs and firing stay
    correct per pad.
14. As an engine maintainer, I want the resolver to be total and correct even for
    a hypothetical future action that carries both a gamepad override slot and
    stick axes, so that the "override drops the same side's stick fallback"
    invariant is encoded rather than incidental.

## Implementation Decisions

**Home.** Resolution stays in `input.rs`, alongside the `BINDINGS` static which
is the source of truth. No new module (would force `BINDINGS` public or moved).
No `InputMapping` owning-struct — `Keymap` and `PadMap` remain independently
owned and loaded by the session; the resolver takes them by reference.

**Split resolver, not unified.** Keyboard resolution is family-independent and
evaluated once per frame; gamepad resolution is family-dependent and evaluated
per-pad. So two pure functions rather than one:

- `resolve_keyboard(action, &Keymap) -> EffectiveBinding`'s keyboard half — the
  override key if set, else the action's default keys minus any key claimed as
  another action's override.
- `resolve_gamepad(action, &PadMap, GamepadFamily) -> EffectiveBinding`'s gamepad
  half — the override button if set, else the family-effective face buttons
  (Nintendo swap folded in) minus any button claimed elsewhere, followed by the
  action's stick axes.

Both delegate the shared "override replaces; else defaults minus suppressed"
shape to one private helper so the invariant is written once.

**Return shape — the effective binding (full set).** The resolver returns the
*whole* resolved set, not just a primary:

- keyboard: the resolved keys
- gamepad: the resolved buttons followed by the resolved stick axes

Owned/small collections (simple `Vec` or `SmallVec`); the engine is capped at 60
fps (native `set_target_fps(60)`, web at requestAnimationFrame rate), so a few
small allocations per frame are noise — no micro-optimization. The **primary**
binding is simply the first element of the set.

**Two load-bearing invariants encoded in the resolver:**

1. *Set ordering is buttons-then-axes* on the gamepad side, so "primary = first
   element" reproduces today's `mapping_for` (which returns the first available
   button, else the first axis).
2. *A same-side override drops that side's stick fallback* (gamepad override ⇒ no
   axis in the set). Today this is vacuously true — gamepad overrides only exist
   for BTN1/BTN2/BTN3, which carry no axes, and directionals (which carry axes)
   are not pad-remappable — but encoding it keeps the resolver total if a future
   action ever has both.

**Five call sites collapse to projections:**

- `action_down` — resolve once per action (keyboard once; gamepad per connected
  pad with that pad's family), test `is_key_down` / `is_gamepad_button_down` /
  axis-past-deadzone over the set.
- `action_pressed` / `action_released` — same set, with the `_pressed` /
  `_released` predicate; axis edge-detect against `AxisEdgeTracker` as today.
- `detect_source` — same resolved set, preserving today's ordering (gamepad
  across all pads first so gamepad wins ties, then keyboard) and returning the
  firing pad slot.
- `mapping_for` — label of the set's primary element (`.first()`), single family.
- `binding_columns` — the set rendered as the keyboard column and the
  joined-and-deduped gamepad column, single family.

**`InputState::sample`** resolves each action once and reuses the result across
the down/pressed/released bitmask fills, removing the current 3× redundancy.

**New named type:** `EffectiveBinding` (added to `CONTEXT.md` under Input). No
other public API changes; `Keymap` / `PadMap` are untouched.

## Testing Decisions

A good test here exercises external behavior — "given these overrides, action X
resolves to this set of physical inputs" — not the internal control flow. Tests
must not need a raylib handle; that is the whole point of extracting a pure
resolver. Prior art: the existing `binding_columns_*` tests in `input.rs` and the
`Keymap` / `PadMap` unit tests, which already construct maps directly and assert
on resolved output without raylib.

Modules under test:

1. **`resolve_keyboard` / `resolve_gamepad`** — table tests over: default
   bindings; override-replaces-defaults; suppress-a-default-claimed-as-another's-
   override; the Nintendo BTN1/BTN2 south/east swap; swap-cancelled-when-
   overridden; directionals never overridable on gamepad; buttons-before-axes
   ordering; override-drops-axes.
2. **Projection equivalence** — assert `mapping_for(action, …)` equals the label
   of the resolved set's primary, and `binding_columns` equals the resolved sets
   rendered, so the menu views are provably the same as projections of the
   resolver.
3. **Existing `binding_columns_*` tests stay green** as the characterization net
   guarding against accidental behavior change during the collapse.

## Out of Scope

- Any change to remapping behavior, override/suppress semantics, or family
  detection — this is a behavior-preserving refactor only.
- New remappable actions, remappable directionals on gamepad, or stick-as-
  fallback-under-override as a feature.
- Zero-allocation / hot-path micro-optimization of the resolver.
- The Lua-facing input API surface (`input.*`) — unchanged.
- The other architecture-review candidates (session run-loop decomposition,
  sequencer seam, AssetManager, pause-action persistence, bundle-walk unify).

## Further Notes

- Origin: candidate #1 ("effective-binding resolver", top pick) from the
  `/improve-codebase-architecture` review
  (`/tmp/claude-501/architecture-review-20260604-155339.html`).
- No ADR: every decision here is reversible internal structure. The one
  surprising, load-bearing rule — override *replaces* defaults (Pico-8
  semantics) — predates this work and is already documented in the `keymap.rs`
  and `pad_map.rs` module headers.
- Suggested execution: TDD — write the `resolve_*` table tests red first, then
  collapse the five sites onto the resolver, keeping `just ok` green.
- The Explore agent's separate candidate (render transform duplicated into
  `input.rs`) was verified false — `render::game_view_transform` is already
  shared — and is not part of this work.
