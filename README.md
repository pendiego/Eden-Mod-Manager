<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/logo.png">
  <img src="assets/logo-light.png" alt="Eden Mod Manager logo" width="96">
</picture>

# Eden Mod Manager

**Browse, install and manage Nintendo Switch mods for Eden, yuzu and Ryujinx.**

A native Rust desktop app for Windows, Linux and macOS. No web view, no account.

[![build](https://img.shields.io/github/actions/workflow/status/pendiego/Eden-Mod-Manager/build.yml?style=flat-square&label=build&color=white)](https://github.com/pendiego/Eden-Mod-Manager/actions/workflows/build.yml)
[![release](https://img.shields.io/github/v/release/pendiego/Eden-Mod-Manager?style=flat-square&color=white)](https://github.com/pendiego/Eden-Mod-Manager/releases/latest)
[![license](https://img.shields.io/github/license/pendiego/Eden-Mod-Manager?style=flat-square&color=white)](LICENSE)
[![platform](https://img.shields.io/badge/platform-Windows%20%7C%20Linux%20%7C%20macOS-white?style=flat-square)](#download)

[Download](#download) · [Highlights](#highlights) · [Quick start](#quick-start) · [Screenshots](#screenshots) · [User guide](docs/USER_GUIDE.md) · [Design system](DESIGN.md)

<img src="docs/screenshots/mods.png" alt="Eden Mod Manager showing the installed mods of The Legend of Zelda, with updates and on/off switches" width="840">

</div>

## Highlights

- **Every mod source in one list.** Official database, TheBoy181, Switch Mods Wiki Archive, PT-BR translation pack and GameBanana, with search and source filters.
- **Install and manage without opening a game.** Pick a game, install a mod (choosing a variant when offered), and turn it on, off or remove it from the Installed tab.
- **Keep mods current.** Installed mods with a newer file at the source are marked. Update them one by one or all at once, from the game page or from Home.
- **Mod profiles.** Save which mods are on and switch between sets in one click.
- **Save backups.** Back up and restore the save of any game. The app never deletes a backup without asking.
- **GameBanana built in.** Curated or all mods per game, type filter, featured filter, search, sorting and an adult-content filter on by default. Open a mod to read its details in a side panel.
- **Compression tools included (optional).** Compress NSP/XCI to NSZ and decompress NSZ/XCZ. Compressed games show an NSZ badge with a direct shortcut, and game updates found in your game folders are registered automatically.
- **First-run onboarding.** Finds Eden, yuzu and Ryujinx data folders with their game counts, asks for your language and walks through installing a mod. Replay it from the **Guide** page.
- **Native and fast.** Rust and GPUI, no Node.js and no system web view. Light and dark themes, Mica on Windows 11, monochrome design system.

## Download

Get the latest build from the [Releases page](https://github.com/pendiego/Eden-Mod-Manager/releases/latest).

| Platform | File | Notes |
|---|---|---|
| Windows | `Eden.Mod.Manager_*_x64-setup.exe` | Installer (x64) |
| Windows | `EdenModManager-portable.zip` | No install; stores app data beside the `.exe` |
| Linux | `.deb`, `.AppImage` | Needs a Vulkan or OpenGL driver and X11/XWayland |
| macOS | `Eden.Mod.Manager_*_aarch64.dmg` | Apple Silicon; not notarized |

> [!WARNING]
> The Linux window has not yet been verified to render on a real desktop. CI only proves the process starts and stays alive, and that the packages install and self-update.

> [!NOTE]
> Portable copies from 0.2.2 or older looked for the retired `EdenModHub-portable.zip` and need a one-time manual download. Current portable builds and installers update in the app.

## Quick start

1. **Get set up once.** The app is in Portuguese and English: it starts in Portuguese on a Portuguese system and in English otherwise, you can switch in the first-run wizard or in Settings, and pages keep the same layout in both. On first launch, the wizard looks for Eden, yuzu and Ryujinx data folders, showing how many games each one has. Pick your emulator, or change the folder if it is wrong. Replay the wizard later from the **Guide** page.
2. **Pick a game.** Choose one from the list on the left, or from the cards on Home (the logo). The selector above the list switches emulator or data folder.
3. **Install a mod.** Choose the Repository or GameBanana tab and click **Install** on a mod. Pick a variant if the app offers one. Use **Install from file** on the Installed tab for your own `.zip`, `.7z` or `.rar` archive.
4. **Enable it in the emulator.** Enable the mod under *Configure game → Add-Ons*. Installed mods can be toggled from the app while the emulator is closed.

## Supported mods

**Sources**

- The official database, TheBoy181, the Switch Mods Wiki Archive and the PT-BR translation pack, combined in the Repository tab.
- GameBanana, with third-party uploads that this app does not review. Browse curated or all mods, filter by category, featured flag and adult content, and sort by likes, newest, views, downloads or name. The downloads sort ranks the game's 200 most-downloaded mods first (GameBanana's index does not expose download counts); the rest follow by likes.

**Packages**

- Standard mod archives with `romfs`, `exefs`, `romfslite`, `romfs_ext` or `cheats` content.
- Mario Kart 8 Deluxe archives with raw `Audio`, `Course`, `Driver`, `Kart` or `UI` folders.
- Super Smash Bros. Ultimate ARCropolis mods, on Eden and Ryujinx only; yuzu is not supported for ARCropolis.

The file extension does not guarantee a supported layout. TKCL containers with a filename ending in `_tkcl.zip` are skipped. Other games can require loaders that the app does not provide.

**NSZ tools (optional)**

Compress NSP/XCI files and decompress NSZ/XCZ files. Games stored in a compressed format display an NSZ indicator and a direct shortcut to decompress them. Game update packages found in your game folders are registered in the emulator automatically.

## Screenshots

| | |
|:---:|:---:|
| <img src="docs/screenshots/games.png" alt="Home with available updates and game cards" width="100%"> | <img src="docs/screenshots/repository.png" alt="Repository tab with source filters and install buttons" width="100%"> |
| <sub><b>Home</b> · Available updates and all your games</sub> | <sub><b>Repository</b> · Community databases in one list</sub> |
| <img src="docs/screenshots/gamebanana.png" alt="GameBanana tab with type, sort and adult content filters" width="100%"> | <img src="docs/screenshots/gamebanana-popup.png" alt="GameBanana mod details side panel" width="100%"> |
| <sub><b>GameBanana</b> · Community mods with filters and sorting</sub> | <sub><b>Mod details</b> · Stats, description and install</sub> |
| <img src="docs/screenshots/saves.png" alt="Save backups side panel with restore buttons" width="100%"> | <img src="docs/screenshots/dependencies.png" alt="Skyline and ARCropolis setup steps for Smash Ultimate" width="100%"> |
| <sub><b>Saves</b> · Back up and restore a game's save</sub> | <sub><b>Smash Ultimate dependencies</b> · Skyline and ARCropolis setup</sub> |
| <img src="docs/screenshots/nsz.png" alt="NSZ compression page" width="100%"> | <img src="docs/screenshots/settings.png" alt="General screen of Settings, with the column that switches between its four screens" width="100%"> |
| <sub><b>NSZ compressor</b> · Compress NSP/XCI and decompress NSZ/XCZ</sub> | <sub><b>Settings, General</b> · Language, updates and interface size. Also: Emulators, Catalog and tools, About</sub> |
| <img src="docs/screenshots/guide.png" alt="Guide page with first steps and troubleshooting" width="100%"> | <img src="docs/screenshots/onboarding.png" alt="First-run onboarding showing detected emulator folders" width="100%"> |
| <sub><b>Guide</b> · First steps and troubleshooting</sub> | <sub><b>Onboarding</b> · Detected emulators and game counts</sub> |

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

Developer extras:

- `cargo run --features gallery` opens the design system gallery next to the app. Tokens, components and usage rules are documented in [DESIGN.md](DESIGN.md).
- `GPUI_KIT_DRIVER=stdin cargo run --features driver` drives UI tests and screenshots through the gpui-kit driver.

## Credits

- Mod catalog data: [Switch-Emulator-Mod-Database](https://github.com/ADEMOLA200/Switch-Emulator-Mod-Database), [TheBoy181](https://github.com/theboy181/switch-ptchtxt-mods) and [Switch Mods Wiki Archive](https://github.com/amakvana/Switch-Mods-Wiki-Archive).
- Community mods: [GameBanana](https://gamebanana.com).
- PT-BR translations: [staticpiratex/Traducoes-SWITCH-PTBR](https://github.com/staticpiratex/Traducoes-SWITCH-PTBR).
- Compression: [nsz](https://github.com/nicoboss/nsz). Cover art: [nlib](https://api.nlib.cc).

Eden Mod Manager is not affiliated with Nintendo or any emulator project. Use it only with games and keys you legally own.

## License

Licensed under the [MIT License](LICENSE).
