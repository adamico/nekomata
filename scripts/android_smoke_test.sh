#!/usr/bin/env bash
# Install an exported APK on a running emulator or device and wait for
# the engine to reach its frame loop. Usage:
#
#   scripts/android_smoke_test.sh <apk> <package> [timeout-seconds]
#
# Passes when logcat shows "boot: session ready" (src/session.rs) within
# the timeout (default 180) and the app is still running a few seconds
# later. On failure it dumps logcat and the app's error.txt. Used by the
# release workflow's emulator job; needs `adb` and one connected device.
set -euo pipefail

if [ "$#" -lt 2 ] || [ "$#" -gt 3 ]; then
  sed -n '2,10p' "$0" | sed 's/^# \{0,1\}//' >&2
  exit 2
fi
apk="$1"
pkg="$2"
timeout="${3:-180}"
[ -f "$apk" ] || { echo "[nekomata] no APK at $apk" >&2; exit 1; }

dump() {
  echo "----- logcat -----"
  adb logcat -d -s nekomata:V AndroidRuntime:E DEBUG:V libc:V ActivityManager:I || true
  echo "----- error.txt -----"
  adb shell run-as "$pkg" cat files/error.txt 2>/dev/null || echo "(none)"
}

# A freshly booted emulator is still settling: it can turn the screen
# off or put the keyguard up just after launch, sending the activity to
# onPause before its first frame. Off screen the engine waits for the
# window to come back, so the boot never finishes. Keep the screen on and
# unlocked, and bring the activity back to the front if it goes off.
wake() {
  adb shell input keyevent KEYCODE_WAKEUP || true
  adb shell wm dismiss-keyguard || true
}

adb wait-for-device
adb shell svc power stayon true || true
wake
adb logcat -c || true
adb install -r "$apk"
launch="$pkg/android.app.NativeActivity"
adb shell am start -n "$launch"

# The first launch after an emulator boot can relaunch the activity
# (notes for #82), so look for the line rather than count it.
deadline=$((SECONDS + timeout))
pauses=0
until adb logcat -d -s nekomata:V | grep -q 'boot: session ready'; do
  if [ "$SECONDS" -ge "$deadline" ]; then
    echo "[nekomata] no 'boot: session ready' in logcat after ${timeout}s" >&2
    dump
    exit 1
  fi
  seen=$(adb logcat -d -s nekomata:V | grep -c 'lifecycle: background pause' || true)
  if [ "$seen" -gt "$pauses" ]; then
    pauses=$seen
    echo "[nekomata] sent to the background before boot finished; relaunching" >&2
    wake
    adb shell am start -n "$launch"
  fi
  sleep 2
done

# Still alive after a few frames: catches a crash right after boot.
sleep 5
if ! adb shell pidof "$pkg" > /dev/null; then
  echo "[nekomata] $pkg reached the frame loop, then exited" >&2
  dump
  exit 1
fi
adb logcat -d -s nekomata:V
echo "[nekomata] smoke test passed: $pkg is running"
