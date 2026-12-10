# Nekomata

A 2D game engine for making pixel-art games in **Lua 5.5**, written in Rust.
Live reload, single-command cross-platform export, and a built-in pause menu
with input remapping. Games export to Linux, macOS, Windows, the web and
Android.

Forked from [usagi](https://github.com/brettchalupa/usagi) (Unlicense).

- **Manual:** [`README_DEV.md`](README_DEV.md) (install, Lua API, export, tools)
- **Changes:** [`CHANGELOG.md`](CHANGELOG.md)
- **Releases:** [GitHub Releases](https://github.com/nekomata-engine/nekomata/releases/latest)

## Build & run

```sh
just ok        # full gate: changelog drift check + fmt + clippy + test
just run       # run examples/hello_nekomata.lua in dev mode (live reload)
just example <name>
just tools
```

See `DEVELOPING.md` and `CLAUDE.md` for engine internals and conventions.

## License

Licensed under either of [MIT](LICENSE-MIT) or
[Apache-2.0](LICENSE-APACHE) at your option. Third-party dependency notices are
in [`THIRD_PARTY_LICENSES.md`](THIRD_PARTY_LICENSES.md).
