# Optimage

Optimage is a desktop app to optimize images. It accepts many formats (PNG, JPEG, WebP, AVIF, GIF, BMP, TIFF, and more) and exports them as WebP, AVIF, PNG, JPEG, or in their original format.

## Download

Get the installers for your system from the [latest release](https://github.com/david-ponc/optimage/releases/latest).

| System | File |
| --- | --- |
| Windows x64 | `Optimage_<version>_windows_x64_setup.exe` |
| macOS Apple Silicon | `Optimage_<version>_macos_arm64.dmg` |
| macOS Intel | `Optimage_<version>_macos_x64.dmg` |
| Linux x64 (Debian, Ubuntu) | `Optimage_<version>_linux_x64.deb` |
| Linux x64 (Fedora, RHEL) | `Optimage_<version>_linux_x64.rpm` |
| Linux x64 (any distribution) | `Optimage_<version>_linux_x64.AppImage` |

Every release includes a `SHA256SUMS` file. To verify a download, run `sha256sum --check SHA256SUMS` in the folder where you saved the files.

## Installation

The first releases are not code-signed or notarized, so your system may show a warning the first time you open Optimage.

### Windows

1. Run `Optimage_<version>_windows_x64_setup.exe`.
2. If SmartScreen shows "Windows protected your PC", click **More info**, then **Run anyway**.

### macOS

1. Open the `.dmg` and drag **Optimage** to **Applications**.
2. Open Optimage. If macOS blocks it, go to **System Settings → Privacy & Security** and click **Open Anyway**.
3. Alternatively, run `xattr -dr com.apple.quarantine /Applications/Optimage.app` in Terminal.

### Linux

- **Debian or Ubuntu:** `sudo apt install ./Optimage_<version>_linux_x64.deb`. apt installs the required libraries.
- **Fedora or RHEL:** `sudo dnf install ./Optimage_<version>_linux_x64.rpm`. The package does not declare its runtime libraries, so install the X11, Wayland, and Mesa libraries your desktop uses (for example `libxkbcommon-x11`, `mesa-libGL`, and `fontconfig`).
- **AppImage:** run `chmod +x Optimage_<version>_linux_x64.AppImage`, then start it. If it does not start, install FUSE 2 (`libfuse2` on Debian and Ubuntu) or run it with `--appimage-extract-and-run`.

Linux packages require glibc 2.35 or newer (Ubuntu 22.04, Debian 12, Fedora 36, or later).

## Build from source

Requires a stable Rust toolchain.

```sh
cargo run --release
```

Installers are built by the scripts in [`scripts/`](scripts/) and the workflows in [`.github/workflows/`](.github/workflows/).

## License

MIT. See [`Cargo.toml`](Cargo.toml).
