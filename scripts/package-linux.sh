#!/usr/bin/env bash
set -euo pipefail

target=x86_64-unknown-linux-gnu
repo_root=$(cd "$(dirname "$0")/.." && pwd)
cd "$repo_root"
version=$(awk -F'"' '/^version/ {print $2; exit}' Cargo.toml)
staging=$(mktemp -d)
trap 'rm -rf "$staging"' EXIT
output_dir="$repo_root/dist/linux"
mkdir -p "$output_dir"

collect() {
  local pattern=$1 final=$2
  shopt -s nullglob
  local files=($pattern)
  shopt -u nullglob
  if (( ${#files[@]} != 1 )); then
    echo "Expected one package matching $pattern, found ${#files[@]}" >&2
    exit 1
  fi
  mv "${files[0]}" "$final"
  echo "$final"
}

cargo build --locked --release --target "$target"
strip -s "target/$target/release/optimage"
cargo packager --release --formats deb,appimage --target "$target" --out-dir "$staging"
cargo generate-rpm --target "$target" --output "$staging/"

collect "$staging/*.deb" "$output_dir/Optimage_${version}_linux_x64.deb"
collect "$staging/*.AppImage" "$output_dir/Optimage_${version}_linux_x64.AppImage"
collect "$staging/*.rpm" "$output_dir/Optimage_${version}_linux_x64.rpm"
