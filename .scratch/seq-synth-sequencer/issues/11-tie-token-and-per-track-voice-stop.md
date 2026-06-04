# 11 — tie token `&` for sustained notes + per-track voice stop

Status: done

## What to build

Add a tie step token `&` to the seq step string parser and wire per-track
voice lifetime through the engine.

Step semantics:
- `A3` (pitch) — stop the previous voice for this track, fire a new note-on
- `-` (rest) — stop the previous voice for this track, silence
- `&` (tie) — do nothing; the previous voice rings on untouched

The engine must track the last active voice ID per track so it can stop it on
the next pitch or rest. A tie leaves that tracked ID in place.

This lets a sustained pad patch hold across rest steps without re-attacking,
and ensures chord changes cut the old note cleanly.

Prototype-derived semantics (decision-rich part):

```
"A3 & & & & & & & & & & & & & & & E3 & & & & & & & & & & & & & & &"
 ^--- A3 held 16 steps ---^  ^--- E3 held 16 steps, A3 cut cleanly ---^
```

## Acceptance criteria

- [ ] `&` parses as a new `Step::Tie` variant without error.
- [ ] `"A3 & & & E3 & & &"` sustains A3 for 4 steps then E3 for 4; no overlap,
      no re-attack on the tie steps.
- [ ] `"A3 - - - E3"` — A3 stops at the first rest, silence for 3 steps, E3
      fires cleanly.
- [ ] Per-track stop does not affect other tracks in the same pattern.
- [ ] Existing seq tests pass (rest semantics unchanged).
- [ ] jumper pad sustains for full 2-bar chord duration with no overlap on
      chord change.

## Blocked by

None - can start immediately
