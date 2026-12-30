# OpenCanopy Theme Studio

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Built with Tauri v2 + Rust](https://img.shields.io/badge/Tauri%20v2-Rust-orange.svg)](https://v2.tauri.app/)
[![Platform](https://img.shields.io/badge/Platform-macOS%20%7C%20Windows-4A8FE5.svg)](#)

A **universal, cross-platform (macOS & Windows)** **OpenCore (OpenCanopy) boot theme manager and wallpaper theme studio** built with **Rust + Tauri v2** — works on any Hackintosh desktop, laptop, or OpenCore USB stick.

[中文文档](README.md)

---

## Screenshots

### Theme Gallery & Multi-EFI Target Switcher
<p align="center">
  <img src="docs/screenshots/main-gallery.jpg" width="840" alt="OpenCanopy Theme Studio Main Gallery" />
</p>

### Wallpaper → Theme Studio & Custom Folder Import Guide
<table>
  <tr>
    <td align="center" width="50%">
      <img src="docs/screenshots/wallpaper-maker.jpg" alt="Wallpaper to OpenCore Theme Studio" /><br/>
      <sub><b>✨ Build 1x + 2x HiDPI Background.icns From Any Image</b></sub>
    </td>
    <td align="center" width="50%">
      <img src="docs/screenshots/import-guide.jpg" alt="Import OpenCanopy Theme Folder Wizard" /><br/>
      <sub><b>+ Import Existing OpenCanopy Theme Folder (3-Step Guide)</b></sub>
    </td>
  </tr>
</table>

---

## Features

- **Cross-Platform Multi-EFI Support (macOS & Windows)**:
  - **macOS**: Auto-discovers all internal and USB EFI partitions (`diskutil`), mounts/unmounts on demand, and applies changes safely with `plutil -lint` validation.
  - **Windows**: Auto-discovers all GPT EFI System Partitions (ESP) via PowerShell (`CREATE_NO_WINDOW`) with standard UAC elevation for mounting/installing, plus direct **Pick Folder…** support for offline EFI directories on both OSes.
- **2 Built-in Themes Out of the Box**:
  - **`GoldenGate` (Stock Acidanthera Dark Theme)**: Restore stock OpenCore appearance in one click.
  - **`Tachibana Sherry` (2560×1600 16:10 HiDPI Anime Theme)**: Bundled with all 29 `.icns` assets & 16:10 preview (standalone GPL-3.0 repo: [Tachibana-Sherry-OpenCore-Theme](https://github.com/Yangcheng811/Tachibana-Sherry-OpenCore-Theme)).
- **✨ Wallpaper → OpenCore Theme Studio**:
  - Pick any `PNG / JPG / WebP` image to build a native `ic07` (1x) + `ic13` (2x) HiDPI `Background.icns` (`2560×1600`, `2560×1440`, `1920×1080`, `3840×2160`, or original resolution) with zero-stretch center-crop (`cover`) or edge-padded (`contain`) modes and optional 28-icon pack pairing.
- **Import Any OpenCanopy Theme Folder + Built-in 3-Step Guide**:
  - Import community OpenCanopy theme folders (e.g. `OcBinaryData`, `chris1111/My-Simple-OC-Theme`) with instant `Background.icns` preview decoding.
- **Automatic Light / Dark Label Contrast**:
  - Samples wallpaper luminance to sync both `4D1EDE05-...:DefaultBackgroundColor` and OpenCore's higher-priority `4D1FDA02-...:background-color` (in `NVRAM → Add` and `Delete`), preventing stale black NVRAM defaults from forcing white labels on light themes, with manual override anytime.
- **Strict Safety & One-Click Backup Restore**:
  - Every change creates a timestamped `config.plist` backup in `Documents/OpenCanopy Theme Studio Backups/` with in-app one-click restore.
  - Strictly copies only `.icns` and license/credit text files — **automatically rejects `.efi`, `.kext`, and `.aml` binaries**.
  - Never touches SMBIOS, ACPI, Kexts, or UEFI Secure Boot signatures.

---

## Downloads

Grab prebuilt macOS (`.dmg`) and Windows (`.exe` / `.msi`) installers from [**GitHub Releases**](https://github.com/Yangcheng811/OpenCanopy-Theme-Studio/releases) (automatically compiled by GitHub Actions).

---

## Build from Source

Only requires [Rust](https://rustup.rs/) (zero-build vanilla HTML/CSS/JS frontend, no `npm install` needed):

```bash
cd src-tauri
cargo test          # Run all Rust unit tests
cargo tauri build   # Build native installer (install CLI once: cargo install tauri-cli --version "^2")
```

---

## Licenses & Credits

- **Application Source**: [MIT License](LICENSE)
- **Bundled Theme (`TachibanaSherry`)**: Distributed as an independent resource bundle under **GNU GPL-3.0** (`LICENSE` & `CREDITS.md` preserved inside `src-tauri/resources/themes/TachibanaSherry/`). Upstream GRUB theme by `ylhcq` ([GNOME-Look #2369430](https://www.gnome-look.org/p/2369430)); character Tachibana Sherry © Acacia.
