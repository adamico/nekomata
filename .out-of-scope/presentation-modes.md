# Presentation modes

nekomata presents the render target one way: as large as fits while
keeping its aspect ratio, with letterbox bars, either at any scale or
at integer scales only (`pixel_perfect`). It does not add rlyrvra's
`screen_fit = "letterbox" | "stretch" | "cover"` or
`pixel_perfect = "auto"`.

## Why this is out of scope

- **Letterbox** is what nekomata already does.
- **Stretch** distorts pixel art, which works against the engine's
  purpose. **Cover** crops part of the game off screen. Both would also
  need separate x and y scales carried through the mouse and touch
  coordinate mapping, for modes few pixel-art games want.
- **`pixel_perfect = "auto"`** only snaps to an integer scale when that
  wastes less than 15% of the screen. It automates a choice that
  `pixel_perfect` on or off already offers. nekomata has no high-DPI
  presentation bug that it would fix.

Bring this back when a game needs a fit nekomata can't offer, such as
filling a phone screen edge to edge.

## Prior requests

- #99: "Batch 6: close the remaining gaps with rlyrvra/usagi"
