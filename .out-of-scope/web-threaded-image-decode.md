# Decoding web images on pthreads

nekomata's web build decodes images on the main thread. It does not
port rlyrvra/usagi's pthread worker pool for PNG decoding (v2.2.4 to
v2.2.6).

## Why this is out of scope

Threads in WebAssembly need SharedArrayBuffer. That only works when the
host sends `Cross-Origin-Opener-Policy` and
`Cross-Origin-Embedder-Policy` headers. On itch.io it's an opt-in embed
setting, and the itch desktop app may not provide it at all. rlyrvra
v2.2.6 blocks the game behind a "Needs SharedArrayBuffer" overlay when
the headers are missing. nekomata games should run on any static host.

The gain is shorter boot time for games with many named images, not
smoother frames. It also needs `-pthread` on every C object and a build
opt-in in sola-raylib.

Dropping ASYNCIFY, which rlyrvra did in the same releases, is a
separate change and is not rejected. See the batch-6 amendment in
ADR 0007.

Bring this back when a game's web boot time is a measured problem and
the hosting cost is acceptable.

## Prior requests

- #99: "Batch 6: close the remaining gaps with rlyrvra/usagi"
