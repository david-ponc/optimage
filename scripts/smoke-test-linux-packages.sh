#!/usr/bin/env bash
set -euo pipefail

repo_root=$(cd "$(dirname "$0")/.." && pwd)
version=$(awk -F'"' '/^version/ {print $2; exit}' "$repo_root/Cargo.toml")
dir=${1:-$repo_root/dist/linux}
deb="$dir/Optimage_${version}_linux_x64.deb"
rpm="$dir/Optimage_${version}_linux_x64.rpm"
appimage="$dir/Optimage_${version}_linux_x64.AppImage"
max_glibc=2.35
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

fail() {
  echo "Linux package smoke test failed: $*" >&2
  exit 1
}

check_glibc() {
  local highest
  highest=$(objdump -T "$1" | grep -o 'GLIBC_[0-9.]*' | sed 's/^GLIBC_//' | sort -uV | tail -n1 || true)
  if [[ -n $highest ]] && [[ $(printf '%s\n%s\n' "$max_glibc" "$highest" | sort -V | tail -n1) != "$max_glibc" ]]; then
    fail "$1 requires GLIBC_$highest, above the $max_glibc baseline"
  fi
}

check_launch() {
  local status=0 log="$work/launch.log"
  timeout 20 xvfb-run -a "$@" >"$log" 2>&1 || status=$?
  if (( status != 124 )); then
    cat "$log" >&2
    fail "$1 exited early with status $status"
  fi
}

[[ -f $deb ]] || fail "missing $deb"
[[ -f $rpm ]] || fail "missing $rpm"
[[ -f $appimage ]] || fail "missing $appimage"

deb_architecture=$(dpkg-deb --field "$deb" Architecture)
[[ $deb_architecture == amd64 ]] || fail "deb architecture is $deb_architecture, expected amd64"
deb_contents=$(dpkg-deb --contents "$deb")
grep -qE ' (\./|/)?usr/bin/optimage$' <<< "$deb_contents" || fail "deb does not contain /usr/bin/optimage"
dpkg-deb --extract "$deb" "$work/deb"
check_glibc "$work/deb/usr/bin/optimage"
check_launch "$work/deb/usr/bin/optimage"

rpm_architecture=$(rpm -qp --queryformat '%{ARCH}' "$rpm")
[[ $rpm_architecture == x86_64 ]] || fail "rpm architecture is $rpm_architecture, expected x86_64"
rpm_contents=$(rpm -qpl "$rpm")
grep -qx /usr/bin/optimage <<< "$rpm_contents" || fail "rpm does not contain /usr/bin/optimage"
grep -qx /usr/share/applications/optimage.desktop <<< "$rpm_contents" || fail "rpm does not contain the desktop entry"

cp "$appimage" "$work/Optimage.AppImage"
chmod +x "$work/Optimage.AppImage"
(cd "$work" && ./Optimage.AppImage --appimage-extract >/dev/null)
binary="$work/squashfs-root/usr/bin/optimage"
[[ -x $binary ]] || fail "AppImage does not contain an executable optimage"
file -b "$binary" | grep -q 'x86-64' || fail "AppImage executable is not x86_64"
check_glibc "$binary"
check_launch "$work/squashfs-root/AppRun"

echo "Linux package smoke test passed."
