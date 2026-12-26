<div align="center">

<img src="assets/logo.png" alt="Eden Mod Manager" width="96" />

# Eden Mod Manager

**Browse, install and manage Nintendo Switch mods in Eden, yuzu and Ryujinx.**

Windows, Linux and macOS. Optional NSZ tools.

[![Build](https://github.com/pendiego/Eden-Mod-Manager/actions/workflows/build.yml/badge.svg)](https://github.com/pendiego/Eden-Mod-Manager/actions/workflows/build.yml)
[![Release](https://img.shields.io/github/v/release/pendiego/Eden-Mod-Manager?color=white)](https://github.com/pendiego/Eden-Mod-Manager/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-white.svg)](LICENSE)

[Download](#download) · [Quick start](#quick-start) · [Supported mods](#supported-mods) · [User guide](docs/USER_GUIDE.md)

</div>

## Download

Get the latest build from the [Releases page](https://github.com/pendiego/Eden-Mod-Manager/releases/latest).

| Platform | File | Notes |
|---|---|---|
| Windows | `*-setup.exe` | Installer |
| Windows | `EdenModManager-portable.zip` | No install; stores app data beside the `.exe` |
| Linux | `.deb`, `.AppImage` | Needs a Vulkan or OpenGL driver and X11/XWayland |
| macOS | `.dmg` | Apple Silicon; not notarized |

The Linux window has not yet been verified to render on a real desktop; CI only proves the process starts and stays alive.

## Quick start

1. Select Eden, yuzu or Ryujinx. Use **Change** if the app needs a different data folder.
2. Select a game from the list.
3. Click **Install** on a mod. Choose a variant if the app offers one.
4. Enable the mod in the emulator under *Configure game → Add-Ons*.

Use **+** in the Installed panel to install your own `.zip`, `.7z` or `.rar` archive.

## Supported mods

- Catalog mods from the official database, TheBoy181, the Switch Mods Wiki Archive and the PT-BR translation pack.
- GameBanana mods. These are third-party uploads and are not reviewed by this app. Browse curated or all mods, filter by mod type (courses, skins, modpacks, etc.), sort by likes, date, views, downloads or name, filter featured community creations, and toggle the adult content filter (enabled by default). The downloads sort ranks the game's 200 most downloaded mods first (GameBanana's index does not expose download counts); the rest follow by likes.
- Standard mod archives with recognized `romfs`, `exefs`, `romfslite`, `romfs_ext` or `cheats` content.
- Mario Kart 8 Deluxe archives with raw `Audio`, `Course`, `Driver`, `Kart` or `UI` folders.
- Super Smash Bros. Ultimate ARCropolis mods for Eden and Ryujinx. Yuzu is not supported for ARCropolis.

Archive extensions do not guarantee a supported layout. TKCL containers with a filename ending in `_tkcl.zip` are skipped. Other games can require loaders that the app does not provide.

The app also includes optional tools to compress NSP/XCI files and decompress NSZ/XCZ files. Games stored in compressed format display an NSZ indicator and direct shortcut to decompress them, and game update packages found in your game folders are automatically registered in the emulator.

## User guide

See the [User Guide](docs/USER_GUIDE.md) for setup, mod installation, supported layouts, Smash dependencies and troubleshooting.

## Screenshots

<details>
<summary>Open the screenshot gallery</summary>

<p align="center">
  <img src="docs/screenshots/mods.png" alt="Installed and available repository mods for a game" width="720" />
</p>

<p align="center">
  <img src="docs/screenshots/gamebanana.png" alt="GameBanana tab with third-party content notice and mod cards" width="720" />
</p>

<p align="center">
  <img src="docs/screenshots/dependencies.png" alt="External dependencies guide for Smash Ultimate mods using Skyline and ARCropolis" width="720" />
</p>

<p align="center">
  <img src="docs/screenshots/gamebanana-popup.png" alt="GameBanana mod details popup" width="720" />
</p>

| Your games | NSZ compressor |
|---|---|
| <img src="docs/screenshots/games.png" alt="Game list" /> | <img src="docs/screenshots/nsz.png" alt="NSZ compressor" /> |

| App menu | Settings |
|---|---|
| <img src="docs/screenshots/menu.png" alt="App menu" /> | <img src="docs/screenshots/settings.png" alt="Settings" /> |

<p align="center">
  <img src="docs/screenshots/onboarding.png" alt="First-run onboarding" width="720" />
</p>

</details>

## Build from source

Requirements: stable Rust and a C compiler. No Node.js or system web view is needed. On Debian or Ubuntu:

```sh
sudo apt install build-essential libfontconfig-dev libwayland-dev libxkbcommon-dev \
  libxkbcommon-x11-dev libx11-xcb-dev libssl-dev libzstd-dev libvulkan1 mesa-vulkan-drivers
cargo run
cargo build
cargo test
```

The default profile is `dev-fast` (from `.cargo/config.toml`). On Linux the app needs a Vulkan or OpenGL driver and X11/XWayland.

UI tests and screenshots use the gpui-kit driver: `GPUI_KIT_DRIVER=stdin cargo run --features driver` reads commands from stdin.

## Credits

- Mod catalog data: [Switch-Emulator-Mod-Database](https://github.com/ADEMOLA200/Switch-Emulator-Mod-Database), [TheBoy181](https://github.com/theboy181/switch-ptchtxt-mods) and [Switch Mods Wiki Archive](https://github.com/amakvana/Switch-Mods-Wiki-Archive).
- Community mods: [GameBanana](https://gamebanana.com).
- PT-BR translations: [staticpiratex/Traducoes-SWITCH-PTBR](https://github.com/staticpiratex/Traducoes-SWITCH-PTBR).
- Compression: [nsz](https://github.com/nicoboss/nsz). Cover art: [nlib](https://api.nlib.cc).

Eden Mod Manager is not affiliated with Nintendo or any emulator project. Use it only with games and keys you legally own.

## License

Licensed under the [MIT License](LICENSE).
