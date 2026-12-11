# 11. Classic controller layout: 13 actions, analog sticks and triggers

Date: 2026-12-11

## Status

Accepted.

## Context

nekomata had seven actions in the Pico-8 style: four directions and
`BTN1`–`BTN3`. To fill a modern pad with seven actions, several buttons
shared one: south and LB both fired `BTN1`, east and RB fired `BTN2`,
and north and west both fired `BTN3`. The engine read no analog values.
rlyrvra/usagi added `BTN4`–`BTN6`, and after discussing it with zeafy we
concluded that nekomata needs the classic layout: two sticks, four face
buttons, L1/L2, R1/R2, Start and Select. This replaces the seven-action
model that ADR 0007's batch-4 amendment assumed. Start stays as that
amendment left it, belonging to the engine.

## Decision

- **Thirteen actions:** `LEFT` `RIGHT` `UP` `DOWN`, `BTN1`–`BTN4`, `L1`
  `L2` `R1` `R2`, and `SELECT`.
- **Face buttons keep semantic names**, not printed labels. `BTN1`
  confirms and `BTN2` cancels on every controller family, so on Switch
  they still swap south and east. `BTN3` is north and `BTN4` is west on
  every family, with no swap. A label name such as `A` or `Y` would
  point at different places on Xbox and Switch pads.
- **Start isn't an action.** It opens the pause menu and games can't
  read it. Games that want their own options add pause menu rows
  through `neko.menu_item`.
- **One button fires one action.** LB and RB stop firing `BTN1` and
  `BTN2`, and west stops firing `BTN3`. This is a `feat!`, and the
  changelog carries a migration note.
- **Analog input:**
  - `input.stick(n)` returns `x, y` in `-1..1` for stick 1 or 2, after
    a radial deadzone.
  - `input.trigger(n)` returns `0..1` for L2 or R2. The `L2`/`R2`
    actions fire past 0.5.
  - The left stick also keeps firing the direction actions.
  - On keyboard and touch, stick 1 reads the direction actions as ±1
    (diagonals normalised), and a trigger reads 1 while its action is
    held. Stick 2 reads the arrow keys the same way, so twin-stick games
    move with WASD and aim with the arrows; touch has no arrows, so
    there it reads `0, 0`. The arrows fire no action and aren't
    remappable, a held arrow switches the source to the keyboard, and an
    arrow the player binds to an action stops feeding stick 2. The
    arrows also move through the pause menu.
  - There is no on-screen virtual stick.
- **Keyboard defaults: one key per action**, for the same reason one
  button fires one action. The directions are WASD, `BTN1`–`BTN4` are
  J, K, L and `;`, `L1` U, `L2` 7, `R1` O, `R2` 9 and `SELECT` Tab:
  the right hand's home row is the face buttons and the keys above it
  the shoulders. The arrows, Z/X/C/V, Q/E, I and 1/3 fire nothing.
- **Remapping covers every action.** The gamepad buttons players can
  bind now include west, LB, RB, LT, RT and Select. Start, Guide and
  the stick clicks stay reserved; a stick click undoes the last Pad
  Config capture, since Select is no longer free for it.
- **Touch overlay:** the new actions are valid `touch_buttons` entries.
  `BTN1`–`BTN4` form a face diamond, `L1`/`R1` sit in the top corners
  with `L2`/`R2` just inside them, and `SELECT` sits next to the pause
  button. The default list doesn't change.

## Considered Options

- **Positional names** (`SOUTH` `EAST` `WEST` `NORTH`): rejected. They
  are unambiguous, but they drop the idea of a confirm button that
  works on every controller family.
- **Letting games read Start**, either always or through a `_config()`
  opt-in: rejected. The pause menu is reachable the same way in every
  game, and `neko.menu_item` already covers game-specific options.
- **Digital triggers only**: rejected. Reading the trigger's analog
  value costs one function, and it gives throttle and charge mechanics.
  Pads with digital triggers read exactly 0 or 1.
