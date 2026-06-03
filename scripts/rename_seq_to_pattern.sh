#!/bin/bash
set -e

echo "Renaming seq → pattern across the codebase..."

# Rename Rust module files
git mv src/seq.rs src/pattern.rs
git mv src/seq_engine.rs src/pattern_registry.rs

# Rust: Update module declarations and use statements
sed -i '' 's/mod seq_engine;/mod pattern_registry;/g' src/main.rs
sed -i '' 's/mod seq;/mod pattern;/g' src/main.rs

# Rust: Rename types and functions
find src -name "*.rs" -type f -exec sed -i '' \
  -e 's/SeqRegistry/PatternRegistry/g' \
  -e 's/SeqClock/PatternClock/g' \
  -e 's/SeqHandle/PatternHandle/g' \
  -e 's/seq_engine::/pattern_registry::/g' \
  -e 's/crate::seq::/crate::pattern::/g' \
  -e 's/use crate::seq;/use crate::pattern;/g' \
  {} +

# Rust: Rename variables and function names
find src -name "*.rs" -type f -exec sed -i '' \
  -e 's/seq_id/pattern_id/g' \
  -e 's/ended_seq_ids/ended_pattern_ids/g' \
  -e 's/seq_tbl/pattern_tbl/g' \
  -e 's/register_seq_api/register_pattern_api/g' \
  -e 's/SEQ_REGISTRY/PATTERN_REGISTRY/g' \
  {} +

# Rust: Update error messages and doc comments
find src -name "*.rs" -type f -exec sed -i '' \
  -e 's/"seq\.compile/"pattern.compile/g' \
  -e 's/`seq`/`pattern`/g' \
  -e 's/the `seq` namespace/the `pattern` namespace/g' \
  -e 's/Installs the `seq`/Installs the `pattern`/g' \
  -e 's/sequence id/pattern id/g' \
  -e 's/Owning sequence/Owning pattern/g' \
  -e 's/registering seq API/registering pattern API/g' \
  {} +

# Rust: Update test names
find src -name "*.rs" -type f -exec sed -i '' \
  -e 's/seq_clock/pattern_clock/g' \
  {} +

# Lua examples: seq. → pattern.
find examples -name "*.lua" -type f -exec sed -i '' \
  -e 's/seq\./pattern./g' \
  {} +

# Lua meta: update type annotations
sed -i '' \
  -e 's/seq\./pattern./g' \
  -e 's/---@field seq /---@field pattern /g' \
  meta/usagi.lua

echo "✓ File renames complete"
echo "✓ Rust code updated"
echo "✓ Lua examples updated"
echo "✓ Meta annotations updated"
echo ""
echo "Next steps:"
echo "1. Run: cargo test"
echo "2. Run: cargo clippy"
echo "3. Review git diff"
