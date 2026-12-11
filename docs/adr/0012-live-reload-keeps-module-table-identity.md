# 12. Live reload keeps the identity of module tables

Date: 2026-12-12

## Status

Accepted.

## Context

On every save in dev mode, **live reload** clears the user **modules**
from `package.loaded` and re-runs the main script, so each `require`
runs its module again. `State` survives, and `_init` does not run.

A module that returns a table used to return a _new_ table on each
reload. The usual Lua class style breaks on this: an object built with
`setmetatable(e, Enemy)` before the save still points at the old `Enemy`,
so an edited method never reaches the enemies already in `State`. The
developer has to press F5 and lose their progress, and the class style
that most Lua code uses is the one that doesn't reload.

## Decision

When a module returned a table on its previous load and returns a table
again during a live reload, the engine keeps the old table:

- it copies the new table's top-level fields into the old table;
- it removes the keys the new table no longer has;
- it gives the old table the new table's metatable;
- the old table stays the cached result of `require`, so every file that
  requires the module gets the same table.

The merge is shallow: a nested table is replaced, not merged. A module
that returns a non-table, or that switches from a table to something
else, is replaced as before. Built-in libraries and `package.preload`
modules never go through the project searcher, so they are never
touched. A **reset** builds a new Lua state and starts from scratch.

The engine remembers the last table each module returned in the Lua
registry. It wraps the module's loader in a small Lua function that does
the merge. The loader stays pure Lua, so errors never unwind through Rust
frames (see `install_require` in `src/assets.rs`).

### Rejected alternatives

- **Convention only.** Ask developers to look methods up through a
  global on every call, or to press F5 after editing a class. This
  doesn't help the common `setmetatable(o, Class)` style, and it fails
  silently: the edit looks saved but doesn't run.
- **A recursive merge.** Merging nested tables too would keep more
  references alive, but there's no good rule for it. A nested table can
  be data meant to be replaced, it can be shared with `State`, or it can
  be cyclic. A shallow merge is predictable, and a class's methods live
  at the top level anyway.
- **Patching functions and upvalues in place.** Swapping the prototypes
  of existing closures and carrying upvalues over, as some hot-swap
  systems do, would also refresh closures already stored in `State`. It
  needs fragile matching of old functions to new ones through the debug
  library, and when the matching guesses wrong the bugs are hard to
  explain. Re-running the whole module graph is simple, and these games
  are small.

## Consequences

- Objects whose metatable is a module, or whose `__index` leads to one,
  pick up edited methods on the next frame. A field removed from a
  module really disappears.
- Identity is kept only for tables a module returns. Tables defined in
  the main script, or built inside a module but not returned, are new on
  each reload. The manual's rule is "classes live in their own module".
- Closures stored in `State` still go stale; the manual's "store a key"
  rule still applies.
- Exported games have no live reload, so nothing changes for them.
