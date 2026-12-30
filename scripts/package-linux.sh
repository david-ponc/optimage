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
cargo packager --release --formats deb --target "$target" --out-dir "$staging"
cargo generate-rpm --target "$target" --output "$staging/"

appdir="$staging/AppDir"
dpkg-deb -x "$staging"/*.deb "$appdir"
cp packaging/linux/optimage.desktop "$appdir/optimage.desktop"
cp assets/icons/512x512.png "$appdir/optimage.png"
cat > "$appdir/AppRun" <<'EOF'
#!/bin/sh
HERE=$(dirname "$(readlink -f "$0")")
exec "$HERE/usr/bin/optimage" "$@"
EOF
chmod 755 "$appdir/AppRun"

appimagetool="$staging/appimagetool"
curl -fsSL -o "$appimagetool" \
  https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-x86_64.AppImage
chmod 755 "$appimagetool"
ARCH=x86_64 "$appimagetool" --appimage-extract-and-run "$appdir" "$staging/Optimage-x86_64.AppImage"

collect "$staging/*.deb" "$output_dir/Optimage_${version}_linux_x64.deb"
collect "$staging/Optimage-x86_64.AppImage" "$output_dir/Optimage_${version}_linux_x64.AppImage"
collect "$staging/*.rpm" "$output_dir/Optimage_${version}_linux_x64.rpm"
