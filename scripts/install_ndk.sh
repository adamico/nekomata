#!/usr/bin/env bash
# Download and unpack the pinned Android NDK for Linux, checking the zip
# against Google's published SHA-1 first. Usage:
#
#   scripts/install_ndk.sh <dest-dir>
#
# Unpacks to <dest-dir>/android-ndk-<version> and prints that path. On
# GitHub Actions it also exports ANDROID_NDK_HOME through $GITHUB_ENV.
# CI and the release use this rather than the runner image's NDK, so every
# build links with the NDK DEVELOPING.md documents.
#
# The checksum is the one Google lists for the zip on the NDK's
# "Unsupported Downloads" page
# (https://github.com/android/ndk/wiki/Unsupported-Downloads). Change
# NDK_VERSION and NDK_SHA1 together.
set -euo pipefail

NDK_VERSION=r27d
NDK_SHA1=22105e410cf29afcf163760cc95522b9fb981121

if [ "$#" -ne 1 ]; then
  sed -n '2,15p' "$0" | sed 's/^# \{0,1\}//' >&2
  exit 2
fi
dest="$1"
zip="$dest/android-ndk-$NDK_VERSION-linux.zip"

mkdir -p "$dest"
curl -fsSL -o "$zip" "https://dl.google.com/android/repository/android-ndk-$NDK_VERSION-linux.zip"
if ! echo "$NDK_SHA1  $zip" | sha1sum -c --quiet -; then
  echo "[nekomata] $zip doesn't match the pinned SHA-1 $NDK_SHA1" >&2
  exit 1
fi
unzip -q "$zip" -d "$dest"
rm "$zip"

ndk="$dest/android-ndk-$NDK_VERSION"
if [ -n "${GITHUB_ENV:-}" ]; then
  echo "ANDROID_NDK_HOME=$ndk" >> "$GITHUB_ENV"
fi
echo "$ndk"
