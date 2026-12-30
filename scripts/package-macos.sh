#!/usr/bin/env bash
set -euo pipefail

arch=${1:?usage: package-macos.sh <x64|arm64>}
case "$arch" in
  x64) target=x86_64-apple-darwin ;;
  arm64) target=aarch64-apple-darwin ;;
  *) echo "Unsupported architecture: $arch" >&2; exit 1 ;;
esac

repo_root=$(cd "$(dirname "$0")/.." && pwd)
cd "$repo_root"
version=$(awk -F'"' '/^version/ {print $2; exit}' Cargo.toml)
staging=$(mktemp -d)
trap 'rm -rf "$staging"' EXIT
output_dir="$repo_root/dist/macos"
mkdir -p "$output_dir"

cargo build --locked --release --target "$target"
for attempt in 1 2 3; do
  rm -rf "${staging:?}"/*
  if cargo packager --release --formats dmg --target "$target" --out-dir "$staging"; then
    break
  fi
  if (( attempt == 3 )); then
    exit 1
  fi
  echo "DMG creation failed (attempt $attempt of 3), retrying" >&2
  sleep 30
done

shopt -s nullglob
dmgs=("$staging"/*.dmg)
shopt -u nullglob
if (( ${#dmgs[@]} != 1 )); then
  echo "Expected one DMG, found ${#dmgs[@]}" >&2
  exit 1
fi

final="$output_dir/Optimage_${version}_macos_${arch}.dmg"
mv "${dmgs[0]}" "$final"
echo "$final"
