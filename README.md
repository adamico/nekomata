# (private)

A 2D pixel-art game engine in Rust + Lua. **Private fork**, diverging from
[usagi](https://github.com/brettchalupa/usagi) (Unlicense). Name, conventions,
and feature set are in flux — see `CHANGELOG.md` for divergence notes.

Proprietary / all rights reserved while private. Not published to crates.io.

## Build & run

```sh
just ok        # full gate: fmt + clippy + test
just run       # run examples/hello_usagi.lua in dev mode (live reload)
just example <name>
just tools
```

See `DEVELOPING.md` and `CLAUDE.md` for engine internals and conventions.
