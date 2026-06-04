#!/usr/bin/env bash
# One-shot rename: usagi -> nekomata (crate/brand), usagi-table -> neko,
# .usagi -> .neko (bundle ext). Ordered most-specific-first so the
# table/brand/extension senses don't collide. Idempotent-ish; run once.
set -euo pipefail
cd "$(dirname "$0")/.."

# ---- 1. file renames (git mv keeps history) -------------------------------
git mv meta/usagi.lua            meta/nekomata.lua
git mv runtime/usagi.lua         runtime/nekomata.lua
git mv web/usagi_save.js         web/neko_save.js
git mv web/usagi_fullscreen.js   web/neko_fullscreen.js
git mv examples/hello_usagi.lua  examples/hello_nekomata.lua
git mv examples/loveify/usagi_shim.lua examples/loveify/nekomata_shim.lua
git mv Formula/usagi.rb          Formula/nekomata.rb

# ---- shared perl rule blocks ----------------------------------------------
# Specific tokens + file-path literals (same in every file type).
read -r -d '' SPECIFIC <<'PL' || true
s{_usagi_wrap}{_neko_wrap}g;
s{"=usagi/wrap\.lua"}{"=nekomata/wrap.lua"}g;
s{"usagi/usagi\.lua"}{"nekomata/nekomata.lua"}g;
s{"usagi/util\.lua"}{"nekomata/util.lua"}g;
s{USAGIBND}{NEKOMBND}g;
s{USAGIEXE}{NEKOMEXE}g;
s{com\.usagiengine}{com.nekomata}g;
s{usagi_save_}{neko_save_}g;
s{usagi_fullscreen}{neko_fullscreen}g;
s{meta/usagi\.lua}{meta/nekomata.lua}g;
s{meta\.usagi\b}{meta.nekomata}g;
s{runtime/usagi\.lua}{runtime/nekomata.lua}g;
s{web/usagi_save\.js}{web/neko_save.js}g;
s{web/usagi_fullscreen\.js}{web/neko_fullscreen.js}g;
s{examples/hello_usagi}{examples/hello_nekomata}g;
s{hello_usagi}{hello_nekomata}g;
s{usagi_shim}{nekomata_shim}g;
s{Formula/usagi\.rb}{Formula/nekomata.rb}g;
s{USAGI\.md}{NEKOMATA.md}g;
s{brettchalupa/usagi-web-test}{adamico/nekomata-web-test}g;
PL

# ---- 2. Rust: table sense -> neko, brand -> nekomata ----------------------
find src -name '*.rs' -print0 | xargs -0 perl -i -pe "
$SPECIFIC
s{\\busagi\\.}{neko.}g;                 # Lua table refs: usagi.X -> neko.X
s{\\blet usagi\\b}{let neko}g;
s{\\busagi: LuaTable\\b}{neko: LuaTable}g;
s{get\\(\"usagi\"\\)}{get(\"neko\")}g;
s{set\\(\"usagi\", usagi\\)}{set(\"neko\", neko)}g;
s{the \`usagi\` table}{the \`neko\` table}g;
s{\\busagi\\b}{nekomata}g;              # commands / brand
s{\\bUsagi\\b}{Nekomata}g;
s{\\bUSAGI\\b}{NEKOMATA}g;
"

# ---- 3. Lua: table sense -> neko, brand -> nekomata -----------------------
find runtime meta examples templates -name '*.lua' -print0 | xargs -0 perl -i -pe "
$SPECIFIC
s{\\busagi\\.}{neko.}g;                 # usagi.GAME_W / function usagi.x
s{\\busagi = \\{\\}}{neko = {}}g;        # global table declaration
s{\\busagi\\b}{nekomata}g;              # 'usagi dev' / brand in comments
s{\\bUsagi\\b}{Nekomata}g;
s{\\bUSAGI\\b}{NEKOMATA}g;
"

# ---- 4. Everything else: artifacts, extension, brand ----------------------
# justfile, configs, web js, docs, ruby, hbs, html, sh, luarc
OTHER_FILES=$(git ls-files \
  'justfile' '.cargo/config.toml' '.luarc.json' \
  'web/*.js' 'web/*.html' \
  '*.md' 'scripts/*.sh' 'scripts/*.rb' 'examples/**/*.rb' \
  'Formula/*.rb' 'website/*' 'about.md.hbs' \
  | grep -vE '^(README\.md|FORK\.md|CHANGELOG\.md|THIRD_PARTY_LICENSES\.md)$' \
  | grep -v '^\.scratch/' || true)

# shellcheck disable=SC2086
printf '%s\n' $OTHER_FILES | perl -ne 'chomp; print "$_\0" if -f' | xargs -0 perl -i -pe "
$SPECIFIC
s{usagi\\.wasm}{nekomata.wasm}g;
s{usagi\\.js}{nekomata.js}g;
s{\\.usagi\\b}{.neko}g;                 # bundle extension
s{release/usagi\\b}{release/nekomata}g;
s{bin/usagi\\b}{bin/nekomata}g;
s{\\[usagi\\]}{[nekomata]}g;
s{\\busagi\\.(\\w)}{neko.\$1}g;          # doc refs to the lua table
s{\\busagi\\b}{nekomata}g;
s{\\bUsagi\\b}{Nekomata}g;
s{\\bUSAGI\\b}{NEKOMATA}g;
"

echo "rename pass complete"
