# Per-draw palette remap

nekomata has no draw calls that remap palette slots for a single
sprite or image. rlyrvra/usagi v1.5.0 added `gfx.spr_swapped`,
`sspr_swapped`, `img_swapped` and `img_sspr_swapped`, plus `_ex`
variants of each. They take a `{[from_slot] = to_slot}` table:

```lua
gfx.spr_swapped(3, x, y, { [9] = 12, [10] = 13 })
```

In nekomata, "palette swap" means something else: replacing the whole
palette with the project's `palette.png` (see `examples/palette_swap`).
This entry is about the per-draw remap.

## Why this is out of scope

It adds eight drawing calls to document, type and keep in step. In
rlyrvra each remap builds a recolored copy of the sprite on the CPU and
uploads it as its own texture. That needs a cache with eviction and has
to be invalidated whenever the palette reloads. nekomata already covers
the common cases more cheaply:

- A **tint** colors a white or grey sprite at draw time.
- A screen shader (`gfx.shader_set`) recolors everything on the GPU.
- Recolored variants can be drawn into the sprite sheet or saved as
  images.

Bring this back when a game needs per-sprite recoloring that tint,
a shader or pre-drawn variants can't do.

## Prior requests

- #99: "Batch 6: close the remaining gaps with rlyrvra/usagi"
