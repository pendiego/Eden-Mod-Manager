# User guide

This guide covers setup, mod installation, supported archive layouts and common problems.

## Contents

- [First start](#first-start)
- [The window](#the-window)
- [Install a mod](#install-a-mod)
- [Supported mod packages](#supported-mod-packages)
- [Manage installed mods](#manage-installed-mods)
- [Smash Ultimate dependencies](#smash-ultimate-dependencies)
- [Settings and data folders](#settings-and-data-folders)
- [NSZ tools](#nsz-tools)
- [Troubleshooting](#troubleshooting)

## First start

On the first launch, a short wizard opens in the app window:

1. Choose the interface language (Portuguese or English). You can change it later in Settings.
2. Pick the emulator you play: Eden, yuzu or Ryujinx. The app looks for each emulator's data folder on this computer and shows how many games it found. If a folder is wrong or missing, click **Change folder** or **Choose folder…**.
3. Continue to a short summary of how to install a mod.

Use **Skip** or Escape to close the wizard. To reopen it, click **Guide** in the left bar and then **Replay setup**.

When the app opens, select a game, choose a mod source and install a mod, then enable it in the emulator under *Configure game → Add-Ons*.

## The window

The bar on the left has these items:

- **The logo** opens Home: the game cards and the available updates of all games.
- **Mods** returns to the Mods screen. Its badge counts the mods that can be updated.
- **Compress** opens the NSZ tools.
- **Update** downloads the latest mod catalog. To update the app itself, use **Check now** in Settings.
- **Guide** and **Settings** open their pages.

Next to it, the emulator selector switches between Eden, yuzu and Ryujinx, and **Change…** in its menu picks another data folder. Below it is the game list, read from the selected emulator.

A game page has **Saves**, **Play** and the **Installed**, **Repository** and **GameBanana** tabs. **Play** starts the game in the emulator.

The app can ask you to select the emulator executable or game file if it cannot find one. It finds `.nsp` and `.xci` files by the title ID in the file name. Only base games are listed (standalone updates and DLCs are excluded). If a game is compressed (`.nsz`/`.xcz`), the app shows an **NSZ** badge and a banner suggesting decompression with a direct shortcut to the NSZ tools. Game updates (`.nsp`) in your game folders are automatically detected and registered in the emulator configuration.

The macOS build is not notarized. Allow it in System Settings on first launch.

## Install a mod

### From the repository

Select a game and open the **Repository** tab. It combines the official database, TheBoy181, the Switch Mods Wiki Archive and the PT-BR translation pack.

Use the search box, the source filters and the **Only compatible** switch to find a mod.

Click **Install**. Choose the variants you want when the installer asks. Then enable the mod under *Configure game → Add-Ons* in the emulator.

### From GameBanana

Open the **GameBanana** tab of a game. Use the search box, the type menu (courses, skins, modpacks, etc.), the sort menu (Most liked, Newest, Most viewed, Most downloaded, Name), the Curated/All menu, **Featured** and **Filter NSFW** (on by default; requires confirmation to show adult content) to browse mods. Select a mod to open its details in a side panel, then click **Install**.

GameBanana mods are uploaded by users. The app does not review these files. Install files only from authors you trust.

The app skips GameBanana uploads whose names end in `_tkcl.zip`. It selects the newest remaining `.zip`, `.7z` or `.rar` upload. The archive must still use a layout that the app recognizes.

### From a local archive

Open the **Installed** tab and click **Install from file**. Select a `.zip`, `.7z` or `.rar` file. The app extracts the archive and looks for a supported mod layout.

The archive extension alone does not show whether the contents are supported. See [Supported mod packages](#supported-mod-packages).

## Supported mod packages

The app prepares mod files for the selected game. The emulator loads those files. The app does not install a separate LayeredFS loader or support every game-specific mod format.

### Standard game mods

The installer recognizes archives with `romfs`, `exefs`, `romfslite`, `romfs_ext` or `cheats` content. It also recognizes `.pchtxt` and `.ips` patch files as ExeFS content.

The archive can include a parent folder around these paths. The installer finds the known content folders inside the archive. It does not guess raw folder layouts for other games.

### Mario Kart 8 Deluxe

Some Mario Kart 8 Deluxe mods contain raw `Audio`, `Course`, `Driver`, `Kart` or `UI` folders. The app places these files under `romfs` for Mario Kart 8 Deluxe.

### Super Smash Bros. Ultimate

The app supports ARCropolis mod packages for Smash Ultimate on Eden and Ryujinx. Yuzu is not supported for ARCropolis.

Other archive layouts can fail with an unrecognized-layout error. Open the mod page and download a package for a supported format. TKMM-only `.tkcl` packages are not supported.

Some games need loaders or other tools that the app does not provide. Check the mod page for its requirements.

## Manage installed mods

- Turn a mod on or off with its switch. The files stay in place.
- Click **Update** to replace the files of a mod with a newer version.
- Open the **…** menu of a mod to remove it.
- Review conflict notices when two mods contain the same game files.

Close the emulator before you enable or disable a mod: the app refuses while the emulator is open, because the emulator would overwrite the change when it closes. Also close it before you update or remove mods. Some emulators do not reload mod files while a game is running.

### Update mods

The app checks the source of each installed mod when it loads your games. A mod with a newer file shows an **Update** button. Home lists the updates of all games, and the game list shows how many mods of each game can be updated.

- Click **Update** to replace the files of one mod. The mod keeps its folder and stays enabled or disabled.
- Click **Update all** on the game page or on Home to update every marked mod.
- If the new package has different variants, the app asks which one replaces the installed mod. **Update all** skips these mods and tells you how many are left.

Mods from local archives have no source to check. Mods from the repositories that were installed before this feature existed are not marked until you install them again. GameBanana mods are compared by upload date.

### Mod profiles

A profile stores which mods of a game are on. On the **Installed** tab, open the **Profile** menu and choose **Manage profiles…**, type a name and click **Save active mods**. Pick a profile to turn its mods on and all other mods of the game off. An existing name replaces that profile.

Close the emulator before you switch profiles.

## Back up and restore saves

Select a game and click **Saves**. A side panel opens.

- **Back up now** copies the current save of the game.
- **Restore** puts a backup back in place. The current save becomes a new backup first, so you can undo it.
- **Open save folder** shows the backups. They stay next to the save, in folders named `<title ID>_backup_<time>`.

Close the emulator first. If another program is using the save folder, the app leaves the save as it was and asks you to close that program.

The app never deletes backups on its own. When a game has more than 10, the panel offers to delete the oldest ones and asks for confirmation.

## Smash Ultimate dependencies

Some Smash Ultimate mods need Skyline and ARCropolis. When something is missing, the **Installed** tab of Smash Ultimate shows what is missing and three steps. The app downloads the latest Skyline and ARCropolis releases. It does not replace files that are already present.

Click **Install Skyline + ARCropolis** to install the missing files. The **Guide** page shows the same steps.

The app checks for these files under the emulated SD root:

```text
atmosphere/contents/01006A800016E000/exefs/subsdk9
atmosphere/contents/01006A800016E000/romfs/skyline/plugins/libarcropolis.nro
```

The app installs ARCropolis mods under `ultimate/mods/<mod>` on the emulated SD card.

Default SD roots are `<emulator data folder>/sdmc` for Eden and `<emulator data folder>/sdcard` for Ryujinx.

Close the game before you change these mods.

If needed, enable a mod in ARCropolis's in-game Mod Manager after its first discovery.

The app does not change the ARCropolis workspace selection.

For other games, the app can install Skyline when a mod includes `romfs/skyline/plugins/*.nro`. It adjusts `main.npdm` to the game's title ID. Check the mod page for other dependencies.

## Settings and data folders

Click **Settings** in the left bar. It has four screens, picked in the column on the left:

- **General**: language, adult content, update checks and, on Windows 11, window transparency. Interface size (also Ctrl + and Ctrl -, Cmd on macOS; not saved) and **Replay setup**.
- **Emulators**: the data folder of each emulator, with **Change**, **Open folder** and **Make active**, and the program that **Play** starts for the active emulator.
- **Catalog and tools**: catalog, cache and the NSZ tool, plus how many games and mods the community repositories list (GameBanana is not counted).
- **About**: links to the repository, releases, this guide and the issue tracker, and the folders where the app stores its settings, data and cache.

The interface supports English and Portuguese. The app checks for updates on launch by default.

When you upgrade from an older version, the interface preferences (language, window transparency, automatic update check, GameBanana filters and the first-run guide state) reset to their defaults once, because they are now stored in the app's configuration file instead of the old interface storage. Emulator folders, installed mods and the cache are kept.

Default data folders:

| Emulator | Windows | Linux | macOS |
|---|---|---|---|
| Eden and yuzu | `%APPDATA%\<name>` | `~/.local/share/<name>` | `~/Library/Application Support/<name>` |
| Ryujinx | `%APPDATA%\Ryujinx` | `~/.config/Ryujinx` | `~/Library/Application Support/Ryujinx` |

### Portable mode on Windows

Place a file named `portable` beside `EdenModManager.exe`. The app then stores its settings, cache and tools in a `data/` folder beside the executable.

## NSZ tools

The optional NSZ tool compresses NSP/XCI files and decompresses NSZ/XCZ files. It shows progress and verifies the result. The app downloads the tool when you first use it.

Configure `prod.keys` in your emulator before you use the tool. The macOS tool supports Apple Silicon only.

## Troubleshooting

### The game does not appear

Check that the selected emulator and data folder are correct. Make sure the game appears in the emulator first.

### The mod installs but does not load

Enable it in the emulator under *Configure game → Add-Ons*. Close the emulator before you change mod settings. For Smash Ultimate, also check the in-game ARCropolis Mod Manager.

### The archive has an unrecognized layout

The app supports known mod layouts, not every archive. Open the mod page and look for a package with `romfs` or `exefs` content. For Mario Kart 8 Deluxe, the supported raw folders are listed above. TKMM-only `.tkcl` packages are not supported.

### A Smash mod needs Skyline or ARCropolis

Open the **Installed** tab of Smash Ultimate and install the missing files. Then check the mod in ARCropolis's in-game Mod Manager.
