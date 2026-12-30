#!/usr/bin/env bash
set -euo pipefail

dmg=${1:?usage: smoke-test-macos-dmg.sh <dmg> <x64|arm64>}
arch=${2:?usage: smoke-test-macos-dmg.sh <dmg> <x64|arm64>}
case "$arch" in
  x64) expected_arch=x86_64 ;;
  arm64) expected_arch=arm64 ;;
  *) echo "Unsupported architecture: $arch" >&2; exit 1 ;;
esac

fail() {
  echo "macOS DMG smoke test failed: $*" >&2
  exit 1
}

mount_point=$(mktemp -d)
cleanup() {
  hdiutil detach "$mount_point" -quiet 2>/dev/null || true
  rmdir "$mount_point" 2>/dev/null || true
}
trap cleanup EXIT

hdiutil attach "$dmg" -nobrowse -readonly -mountpoint "$mount_point" -quiet

app="$mount_point/Optimage.app"
[[ -d $app ]] || fail "Optimage.app was not found inside the DMG"

binary="$app/Contents/MacOS/optimage"
[[ -x $binary ]] || fail "executable was not found at $binary"

archs=$(lipo -archs "$binary")
[[ $archs == "$expected_arch" ]] || fail "expected $expected_arch, found $archs"

bundle_id=$(/usr/libexec/PlistBuddy -c 'Print :CFBundleIdentifier' "$app/Contents/Info.plist")
[[ $bundle_id == com.davidponc.optimage ]] || fail "unexpected bundle identifier $bundle_id"

echo "macOS DMG smoke test passed ($arch)."
