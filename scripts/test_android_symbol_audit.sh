#!/usr/bin/env bash
# Tests for scripts/android_symbol_audit.sh. Builds tiny shared libraries
# with the NDK's clang and checks the audit's verdict on each: a clean one
# passes, and each kind of breakage it guards against fails it.
#
# Needs the NDK (see scripts/android_env.sh). Runs in a few seconds; no
# Rust build involved. Usage: scripts/test_android_symbol_audit.sh
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=android_env.sh
source "$here/android_env.sh"

audit="$here/android_symbol_audit.sh"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

abi=arm64-v8a
cc="$(android_clang "$abi")"
failures=0

# The two symbols every real build exports: the C `main` raylib's glue
# calls and the framework's `ANativeActivity_onCreate`.
ENTRY='
int main(int argc, char** argv) { (void)argc; (void)argv; return 0; }
void ANativeActivity_onCreate(void* a, void* s, unsigned long n) { (void)a; (void)s; (void)n; }'

# build <name> <C source> [extra clang args...]: a 16 KB-aligned .so in
# $work, exporting the entry symbols.
build() {
  local name="$1" src="$2"
  shift 2
  printf '%s\n%s\n' "$src" "$ENTRY" >"$work/$name.c"
  "$cc" -shared -fPIC -Wl,-z,max-page-size=16384 "$@" \
    -o "$work/$name.so" "$work/$name.c"
}

# expect <pass|fail> <name> <why>
expect() {
  local want="$1" name="$2" why="$3" got
  if "$audit" "$work/$name.so" "$abi" >"$work/$name.log" 2>&1; then
    got=pass
  else
    got=fail
  fi
  if [ "$got" = "$want" ]; then
    echo "ok    $name: $why"
  else
    echo "FAIL  $name: $why (audit said $got, wanted $want)"
    sed 's/^/      /' "$work/$name.log"
    failures=$((failures + 1))
  fi
}

build clean '
#include <android/log.h>
#include <stdlib.h>
void* f(void) { __android_log_write(4, "t", "hi"); return malloc(4); }' -llog
expect pass clean "only API 28 symbols from system libraries"

build unresolved '
extern void nekomata_symbol_that_does_not_exist(void);
void f(void) { nekomata_symbol_that_does_not_exist(); }'
expect fail unresolved "an undefined symbol no system library exports"

# getrandom is in bionic from API 28 but this one is API 29+, so it is in
# the API 29 stub and not in the API 28 one.
build too_new '
#include <stddef.h>
extern int pthread_mutex_clocklock(void*, int, const void*);
int f(void) { return pthread_mutex_clocklock(NULL, 0, NULL); }'
expect fail too_new "a libc symbol newer than API 28"

build weak_missing '
extern void nekomata_optional_hook(void) __attribute__((weak));
void f(void) { if (nekomata_optional_hook) nekomata_optional_hook(); }'
expect pass weak_missing "a weak undefined symbol may be absent"

build glfw_defined '
void glfwInit(void) {}'
expect fail glfw_defined "a GLFW symbol leaked into the library"

build glfw_undefined '
extern int glfwGetJoystickName(int);
int f(void) { return glfwGetJoystickName(0); }'
expect fail glfw_undefined "a GLFW symbol is imported"

build shared_libcxx '
#include <stdlib.h>
void* f(void) { return malloc(1); }' -lc++_shared
expect fail shared_libcxx "it needs libc++_shared.so, which isn't on the device"

printf '%s\n' 'int f(void) { return 1; }' >"$work/no_entry.c"
"$cc" -shared -fPIC -Wl,-z,max-page-size=16384 -o "$work/no_entry.so" "$work/no_entry.c"
expect fail no_entry "it exports neither main nor ANativeActivity_onCreate"

build_4k() {
  printf '%s\n%s\n' 'int f(void) { return 1; }' "$ENTRY" >"$work/small_pages.c"
  "$cc" -shared -fPIC -Wl,-z,max-page-size=4096 \
    -o "$work/small_pages.so" "$work/small_pages.c"
}
build_4k
expect fail small_pages "LOAD segments aligned to 4 KB, not 16 KB"

if [ "$failures" -gt 0 ]; then
  echo "$failures audit test(s) failed" >&2
  exit 1
fi
echo "all audit tests passed"
