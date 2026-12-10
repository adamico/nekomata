# 9. A library crate with a flat `src/`, for Android

Date: 2026-12-09

## Status

Accepted.

## Context

ADR 0007 deferred the source layout to the Android port (batch 5, #77).
The crate is binary-only. `main.rs` declares about 45 modules, defines
the clap CLI, and chooses between fused mode, the CLI and the web entry.
Android can't run a binary. NativeActivity loads a shared library
(`lib<name>.so`), and raylib's `native_app_glue` calls a C `main` symbol
that the library has to export. So the engine needs a `cdylib`, which
means a `lib.rs`.

rlyrvra/usagi met the same need (`9f23005`) by also restructuring `src/`
into `core/`, `features/`, `session/` and `cli/`, and by re-exporting old
module paths from `lib.rs` as a compatibility facade.

## Decision

- **One package, two targets.** `[lib] name = "nekomata"`,
  `crate-type = ["rlib"]`, plus the existing `nekomata` bin. On the other
  targets the `rlib` is what the bin links. Only Android builds ask for
  the `cdylib`, `libnekomata.so`, with
  `cargo rustc --lib --crate-type cdylib`. (Amended in #79: listing
  `cdylib` in `Cargo.toml` makes cargo link it on every target, which
  fails on the web, where emcc can't link the non-PIC raylib objects
  into a side module, and its output names collide with the bin's on
  the web and Windows, rust-lang/cargo#6313.)
- **`src/` stays flat.** `lib.rs` takes over every `mod` declaration
  from `main.rs`, with the same files at the same paths. No `core/` or
  `features/` folders, and no compatibility re-exports. Modules stay
  private to the crate, and `lib.rs` makes public only the entry points
  below.
- **`main.rs` is a thin shell.** It holds `fn main() -> ExitCode {
  nekomata::main() }` and nothing else. The bin stays the target on
  desktop and on the web, because emcc links the bin into `.js`/`.wasm`.
- **`nekomata::main()` keeps today's dispatch.** It lives in the library
  (in `lib.rs` or a new `entry.rs`) and works exactly as `main.rs` does
  now:
  - On the web, it runs `/game.neko`.
  - On desktop, it runs an appended **bundle** if there is one (**fused
    mode**), otherwise it parses the CLI.

  The clap types (`Cli`, `Command`, `FontCmd`, `TemplatesCmd`) and the
  subcommand dispatch move with it. `cli.rs` keeps resolving paths.
- **Android gets `android.rs`, its only entry.** It exports the C `main`
  and the `ANativeActivity_onCreate` forwarder. It reads the bundle from
  the APK's assets and hands it to the same bundle-run path fused mode
  uses. Android-only FFI (asset manager, data path, logcat, the
  `error.txt` crash log) lives there too, or in submodules under
  `src/android/` if it grows.
- **Gating goes through `cfg` aliases.** A `build.rs` using
  `cfg_aliases` defines:
  - `web`: `target_os = "emscripten"`
  - `android`: `target_os = "android"`
  - `desktop`: `not(any(web, android))`

  Code uses `#[cfg(desktop)]`, `#[cfg(web)]` or `#[cfg(android)]` in
  place of the about 120 raw `target_os = "emscripten"` checks. A cfg
  that names `target_os` directly fails review. The exception is
  `Cargo.toml` target tables, which can't see the aliases.
- **Which modules each platform compiles:**

  | Modules | desktop | web | android |
  |---|---|---|---|
  | the core: session, rendering, input, touch, audio, assets, VFS, bundle, pause, save, settings, keymap, pad map, game id | yes | yes | yes |
  | CLI dispatch, export, templates, init, update, refresh, launcher, macOS app, font bake, capture, tools, the live-reload file watcher | yes | no | no |
  | `android.rs` | no | no | yes |

  Everything in the desktop-only row is gated `#[cfg(desktop)]`. On
  Android the save and settings paths come from the app's data folder,
  not `directories`, and logs go to logcat. Both are `#[cfg(android)]`
  arms inside the modules that already handle the web, not new modules.
- **Export and templates stay desktop-only.** `nekomata export --target
  android` runs on a desktop. It writes an APK from a prebuilt **runtime
  template** that holds `libnekomata.so` per ABI, the same fetch, verify
  and cache path every other target uses. The APK packer (the `apk`
  crate) goes in the desktop-only dependency table next to `ureq`.

## Considered Options

- **Adopt rlyrvra's `core/` / `features/` / `session/` / `cli/` tree**:
  rejected. Android only needs a library root. Moving every file at the
  same time would make the batch-5 diff unreviewable, break `git blame`
  on the whole engine, and add a facade of re-exports kept only for
  compatibility. A tree can still come later, under its own ADR.
- **A Cargo workspace with a separate `nekomata-core` crate**: rejected.
  Splitting the core from the CLI would force every internal type the
  CLI reaches (config reading for export, game id, bundle) to become a
  public API across crates. It buys nothing while one bin and one
  library share a single package.
- **Keep raw `target_os` checks and add `android` to each**: rejected.
  Every web check would grow into `not(any(target_os = "emscripten",
  target_os = "android"))`, and a site that forgets Android only fails
  when the cdylib won't load on a phone.

## Consequences

- The port starts with a mechanical refactor PR: add `lib.rs`, the thin
  `main.rs`, `build.rs` with the aliases, and rewrite the existing web
  gates. It changes no behavior and passes `just ok` and the web build
  before any Android code lands.
- In-module `#[cfg(test)]` tests keep working. Tests now build against
  the library, so `cargo test` covers the library and the bin.
- `pub` inside the crate doesn't change: modules stay private to it.
  Clippy's `dead_code` behaves differently for a library, so code used
  only by a desktop-gated caller may need the same gate.
- The GLOSSARY's **native-only** splits in two:
  - **Desktop-only**: compiled out of the web and Android builds.
  - **Web build** and **Android build**: each names what it lacks.
