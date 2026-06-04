# Ideas

Features relevant for a basic 2D game engine (arcade, action, simple RPG, raycaster, racing).

## Rust engine features

Performance-critical or engine-level systems implemented in Rust:

**Scene management:**
- scene transitions (fade, slide — needs frame interpolation + render blending)
- pause/resume (affects update loop, effect timers, audio)
- asset loading/unloading (VFS, texture management)

**UI:**
- immediate-mode widgets (button, slider, checkbox, toggle — native rendering)
- grid layout solver (fixed columns/rows with spacing)
- stack layout solver (vstack/hstack with alignment)

**Sprites:**
- multiple spritesheet loading (asset management, texture atlas)

**Physics:**
- spatial partitioning (quadtree/grid for broad-phase — performance critical)
- 3rd party physics integration layer (FFI to Box2D or similar)

**Particles:**
- particle system (emit from Lua, update/render in Rust)
- high-volume support (thousands of particles, SIMD optimization)

**Tool authoring:**
- schema validation (JSON parsing, strict type checking)
  - animation data (frame sequences, fps, loop)
  - spritesheet metadata (named regions, atlas info)
  - tilemap data (layers, tiles, collision)
  - UI layout (widget positions, constraints)
  - synth patch presets (waveform, envelope params)
  - enemy wave composition (spawn timing, types, counts)
- native plugin system (integrate custom Rust tools into `nekomata tools`)

**Audio:**
- finish sequencer (MML parser, music notation)
- tracker tool with export

---

## Lua API/helpers

Organizational helpers and game-logic utilities implemented in Lua:

**Animation:**
- frame sequencer (frame list + fps + loop + state tracking)

**Entity management:**
- entity pooling (reuse dead entities, reduce allocations)
- lifecycle hooks (on_spawn, on_destroy callbacks)
- parent/child hierarchy helpers (arbitrary depth)
  - transform propagation (position + rotation + scale inheritance)
  - auto-destroy children with parent
  - z-index for global sort, tree order within hierarchy

**Timers:**
- countdown timers with callbacks (dt accumulation + fire once)
- reusable cooldown timers (reset + check expired)

**Tool authoring:**
- Lua-scripted tools (game devs build custom editors using engine API)
- export helpers (validate + write to schema-compliant JSON)

---

## Out of scope for "basic"

Not needed for shipping complete games in target genres:

- Full flexbox layout (grid/stack covers most cases)
- Built-in rigid body physics (use integration hooks instead)
- ECS/archetypes for Lua entities (performance not needed at target scale)
- Animation state machines (hand-coded logic is clearer)
- Per-frame sprite metadata (hitboxes, anchors)
- Runtime texture packing (use build-time tools)
- Pub/sub event system (direct calls clearer for small games)
