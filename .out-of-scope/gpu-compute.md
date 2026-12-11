# GPU compute

nekomata does not expose GPU compute: no compute shaders, no shader
storage buffers, no `gfx.gpu_*_draw` calls and no `gfx.gpu_caps`.
rlyrvra/usagi v2.3.0 added all of these for desktop GL 4.3.

## Why this is out of scope

nekomata ships every game to desktop, web and Android from one source.
The web build runs on WebGL2, which has no compute shaders. A game that
relied on compute would break on the web, or every call would need a
CPU fallback that behaves the same.

ADR 0007 (amendment of 2026-12-10) lets a rlyrvra experiment in only
when a real game misses its frame budget, a focused engine feature
fixes its hot loop, and that feature works on desktop, web and Android
alike. GPU compute fails the last test.

Bring this back when compute is available on the web and Android
builds, or when a game needs it and a CPU-side engine feature can't
keep up.

## Prior requests

- #99: "Batch 6: close the remaining gaps with rlyrvra/usagi"
