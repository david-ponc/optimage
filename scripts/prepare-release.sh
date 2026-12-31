#!/usr/bin/env bash
set -euo pipefail

dir=${1:?usage: prepare-release.sh <directory>}
repo_root=$(cd "$(dirname "$0")/.." && pwd)
version=$(awk -F'"' '/^version/ {print $2; exit}' "$repo_root/Cargo.toml")

fail() {
  echo "Release preparation failed: $*" >&2
  exit 1
}

expected=(
  "Optimage_${version}_windows_x64_setup.exe"
  "Optimage_${version}_macos_x64.dmg"
  "Optimage_${version}_macos_arm64.dmg"
  "Optimage_${version}_linux_x64.deb"
  "Optimage_${version}_linux_x64.AppImage"
  "Optimage_${version}_linux_x64.rpm"
)

for name in "${expected[@]}"; do
  [[ -f "$dir/$name" ]] || fail "missing $name"
done

count=$(find "$dir" -maxdepth 1 -type f ! -name SHA256SUMS | wc -l)
(( count == ${#expected[@]} )) || fail "expected ${#expected[@]} installers, found $count"

cd "$dir"
sha256sum "${expected[@]}" > SHA256SUMS
sha256sum --check SHA256SUMS
echo "Release ${version} prepared with checksums for ${#expected[@]} installers."
