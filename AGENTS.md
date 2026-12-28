# AGENTS.md

Eden Mod Manager: desktop app (Rust, GPUI via `gpui-kit` 1.1.0) to browse, install and manage Switch mods for Eden, yuzu and Ryujinx, with an optional NSZ compressor and a self-updater. Repo: `pendiego/Eden-Mod-Manager`. There is no Node.js or web view: the UI is drawn by GPUI in the same binary as the backend.

The old name survives only for compatibility with installed copies: the bundle `identifier` `dev.edenmodhub.app` in `Cargo.toml` (`[package.metadata.packager]`) and the same identifier under `dirs::{config,data,cache}_dir()` in `src/app.rs` (changing it moves the app data folder, so users would lose settings and the installed-mods manifest). Release asset names are the same as v0.4.2 so existing updaters keep working.

## Layout

| Path | What lives there |
|---|---|
| `Cargo.toml` | Version, features (`driver`, `gallery`, `trace`), `gpui-kit`/`gpui-fast`, `[profile.dev-fast]`, packager metadata (`identifier`, icons, NSIS, deb depends) |
| `build.rs` | Windows only: embeds `icons/icon.ico` and ProductName through `winresource`. The manifest comes from `gpui-fast-windows` |
| `.cargo/config.toml` | Default build profile `dev-fast`; `crt-static` on Windows so the exe does not import `VCRUNTIME140.dll` |
| `src/main.rs` | Entry point (`windows_subsystem`), window options, fonts, HTTP client, prefs, background cleanup, first frame |
| `src/app.rs` | `AppHandle`/`Event`, `app_dir`, `Dir`, `Settings` (`settings.json`), emulator commands, catalog, covers, `launch_game` |
| `src/rt.rs` | Shared tokio runtime (4 workers): `spawn`, `spawn_blocking`, `block_on` |
| `src/prefs.rs` | `UiPrefs` in `prefs.json`, storage sizes, clear cache, remove NSZ tools |
| `src/i18n.rs` | `dict!` macro generating `K`, `PT`, `EN`; `t()`, `tr_err`/`ERR_EN`, `Lang`, `initial_lang`, `emu_hint` |
| `src/http.rs` | `reqwest` client for `img()` (same user agent as the backend, no cache layer) |
| `src/ui/mod.rs` | `View` (single UI state entity), rail, game library (emulator selector and list), menus, toasts, event loop, zoom, `back`/`block` helpers |
| `src/ui/model.rs` | Pure UI functions and their tests: formatting, URLs, repo filters, GameBanana, NSZ groups |
| `src/ui/theme.rs` | `Pal` light/dark, design tokens (`font`, `sp`, `radius`, `dim`), Mica, fonts, `u()` rems, `apply`, zoom, contrast test |
| `src/ui/widgets.rs` | `btn`, `btn_lg`, `chip`, `tab`, `switch`, `nav_item`, `setting_row`, `callout`, `seg`, `search_box`, `text_box`, `check`, `radio`, `badge`, `count`, `stat`, `flag`, `panel`, `panel_slice`, `notice`, `progress_track`, `avatar`, `step_number`, Phosphor icons, tooltip helpers |
| `src/ui/images.rs` | `Thumbs`: bounded thumbnail `ImageCache` (128 entries), cleared on game change |
| `src/ui/mods.rs` | Mods screen: catalog, game header, Installed/Repository/GameBanana tabs, virtual list, Smash dependencies, install/enable/remove/update, Play |
| `src/ui/gb.rs` | GameBanana tab: loading per game, filters, categories, ranking, cards |
| `src/ui/dialogs.rs` | Modals (Choose, Save, Remove, Update, Profiles), side drawers (mod details, Saves), shared dialog pieces |
| `src/ui/saves.rs` | Save backups drawer |
| `src/ui/profiles.rs` | Mod profiles: menu on the Installed tab and dialog |
| `src/ui/onboarding.rs` | First-run wizard (Welcome, Emulator, How it works); replayed from the Guide page. Scans all three emulators read-only (`app::count_games`) |
| `src/ui/gallery.rs` | Dev-only component gallery behind `--features gallery`, opened as a second window "Design system" |
| `src/ui/settings.rs` | Settings page and the layout shared with Guide |
| `src/ui/home.rs` | Home: available updates and game cards |
| `src/ui/guide.rs` | Guide page |
| `src/ui/nsz.rs` | NSZ page: game files, compression, verification, log |
| `DESIGN.md` | Design system reference: principles, color table, type, spacing, components, states, accessibility, copy |
| `src/emu.rs` | Emulator detection, data folders, game list |
| `src/catalog.rs` | Mod catalogs (official, TheBoy181, Wiki), cache, covers. Defines `UA` and `HTTP`/`HTTP_JSON` |
| `src/pack.rs` | PT-BR translation pack: one release `.zip` read by HTTP Range (list from the central directory, extract only one TID). GitHub's CDN rejects suffix ranges (`bytes=-N`) with 501 |
| `src/gamebanana.rs` | GameBanana API v11, fetched per game when opened; index pages, request cap, 429 retry, 10 minute cache; mods enter the backend `Catalog` in memory |
| `src/install.rs` | `download` (emits `Event::Download`), install/uninstall, pending install state, manifest, archive peek, mod updates (`check_mod_updates`, `prepare_update`, `update_mods`) |
| `src/saves.rs` | Save backups next to the save (`<TID>_backup_<secs>`): copy to a temporary folder, then rename. `KEEP` only triggers the offer to delete old ones |
| `src/profiles.rs` | Mod profiles per emulator and game in `profiles.json` |
| `src/addons.rs` | Enabled/disabled state written to emulator configs, conflicting files between mods |
| `src/nsz.rs` | NSZ tool download and runs (`Event::Nsz*`) |
| `src/update.rs` | `PUBKEY`/`ENDPOINT`, check, download, minisign `verify`, per-install replace; ignored `verify_release_file` test |
| `src/trace.rs` | Diagnostic marks and stderr logger, only with `--features trace`; `mark()` is a no-op otherwise |
| `assets/` | `logo.png`, `logo-light.png` and Inter fonts (`assets/fonts/`, subset to Latin) |
| `icons/` | App icons for packaging and the Linux window icon |
| `.github/workflows/build.yml` | Test, package, sign, update tests, release on `v*` tags |
| `.github/scripts/update_test.py` | Local signed-manifest update test used by CI |
| `.github/release.yml` | Release note groups by label |
| `docs/screenshots/` | English README screenshots |
| `docs/USER_GUIDE.md` | User guide |

## Commands

```sh
cargo run                                         # dev-fast profile by default (`.cargo/config.toml`)
cargo build
cargo test
cargo build --features trace                      # diagnostic exe (marks, stderr log, update overrides)
cargo test --features driver                      # headless window tests
GPUI_KIT_DRIVER=stdin cargo run --features driver # drive the real window from stdin
cargo run --features gallery                      # opens the app plus the "Design system" gallery window
cargo check --features gallery                    # CI check for the gallery
cargo packager --profile dev-fast -f nsis         # packaging (cargo-packager 0.11.8, as in CI)
```

Run `cargo test` after code changes. Shell is bash on Windows; use `powershell.exe` explicitly for PowerShell. Local builds may set `CARGO_BUILD_JOBS=10` to avoid saturating the CPU.

## Conventions

- **Backend errors are Portuguese strings** returned as `Result<_, String>`. Every user-visible error prefix needs a matching pair in `ERR_EN` in `src/i18n.rs`, or English users see Portuguese. `tr_err` replaces the first match, English only.
- **UI strings go in both Portuguese and English** in the `dict!` block in `src/i18n.rs`. No hardcoded UI text. `t(lang, emu, k, vars)` fills `{name}` placeholders and `{emu}`.
- **`View` is the only UI state entity.** Each `src/ui/*.rs` adds an `impl View`; `src/ui/mod.rs` owns the shared state, rail, game library, toasts and zoom. Backend calls go through `back()` (async future) or `block()` (sync disk work) inside `cx.spawn_in(window, ...)` so disk and network stay off the UI thread.
- **Backend-to-UI events** go through `AppHandle::emit(Event::...)`; one receiver task reads them with `ready_chunks(256)` and notifies once. `GbMore` is accepted only when `request_id == gb_seq`, `tid` matches the open game and `all == prefs.gb_all`.
- **All paths go through `app_dir(app, Dir::...)`** so portable mode works. Never call `dirs::*` directly for app data.
- **HTTP**: send `User-Agent: catalog::UA`. Downloads go through `install::download` so `Event::Download` progress keeps working. `catalog::HTTP` has gzip off on purpose (downloads and Range reads need exact bytes); JSON APIs use `catalog::HTTP_JSON`, which negotiates gzip.
- **Icons** are Phosphor (MIT) SVG bodies inline in `src/ui/widgets.rs` (`Ico`, `ph!`). The logo is `assets/logo.png` via `include_bytes!`.
- **No raw font, radius, spacing or color values in `src/ui`; add a token or a widget and show it in the gallery.** Tokens live in `theme::{font, sp, radius, dim}` and colors in `Pal` (see `DESIGN.md`); measurements use `u(n)` (`Rems`, `n / 14`), so the window zoom (`ctrl-=`, `ctrl--`, `ctrl-0`; `cmd` on macOS) scales everything. `Theme.font_size` is the window `rem`. Text contrast is covered by `ui::theme::tests::text_colors_meet_contrast`; do not lower its limits.
- **Theme**: `Pal` holds the light and dark colors; `pal(dark, mica)` sets the alphas; with Mica the window background is transparent and `window.set_background_appearance` is updated. Mica is available on Windows build >= 22621 (`windows_version::OsVersion`). `tokens.background` stays transparent. `cx.observe_window_appearance` reapplies the theme when the system changes.
- **`Dir::Cache` is not a private folder.** On Windows it is `%LOCALAPPDATA%\dev.edenmodhub.app`; `prefs::cache_items` lists only what the app owns (`catalog.json`, `covers/`) plus the legacy `EBWebView` folder; never `remove_dir_all` the whole directory.
- **UI preferences** (`lang`, `mica`, `autoUpdate`, `guideSeen`, `gbAll`, `hideNsfw`, `fwOkDismissed`) live in `prefs.json` in `Dir::Config`, not in `settings.json`. Defaults: `mica`, `autoUpdate` and `hideNsfw` on; the rest off; `lang: None` follows the system locale (`pt*` -> Portuguese). Missing, invalid or partial files use defaults. Writes use `.tmp` + rename and report `"Falha ao salvar preferências: "` / `"Failed to save preferences: "`. Users upgrading from the old interface lose these once (old values were in browser local storage).
- **Navigation** is the left rail: logo (Home), Mods, Compress, Update (refreshes the catalog), Guide and Settings. Guide and Settings are pages (`Tab`); mod details and Saves are side drawers (`DrawerKind`); Choose, Save, Remove, Update and Profiles are dialogs (`ModalKind`). The Guide page replays the full-window onboarding wizard (`onboarding.rs`, disabled while busy). Escape closes the wizard and marks `guideSeen`; "Skip" does the same. Escape/outside click on Choose/Save cancels the pending install; Escape or an outside click closes a drawer.
- **Thumbnails**: every `img(url)` uses `.image_cache(&self.thumbs)`; the cache keeps at most 128 entries and drops the least recently used with `cx.drop_image`.
- Code comments are in Portuguese; the README and `AGENTS.md` are in English.
- **Screenshots and README follow the UI.** Any change that alters what a screen looks like (layout, new tab or dialog, copy, window size) must refresh the affected `docs/screenshots/*.png` and the README text in the same PR. Capture in English at the default window size (1440x880 on Windows, 1100x720 elsewhere), with the user name masked as `user`, through the gpui-kit driver (`cargo run --features driver` with `GPUI_KIT_DRIVER=stdin`; commands such as `screenshot <path>`, `click`, `key`, `wait`; `GPUI_KIT_DRIVER_SIZE=` can fix a size). Uninstall anything installed for the shot and clear the scratch data afterwards.

## Portable mode (Windows)

A file named `portable` next to the exe makes `portable_dir()` return the exe folder; data then lives in `data/{config,data,cache}`. The portable updater downloads `EdenModManager-portable.zip` + `.sig` from the release, verifies it against `PUBKEY` in `src/update.rs`, renames the running exe to `.exe.old`, writes the new one and relaunches. `update::cleanup_old_exe` removes the leftover. The zip contains `EdenModManager.exe` plus the `portable` marker.

## Updater and releases

- `src/update.rs` has the constants `PUBKEY` (same key as v0.4.2) and `ENDPOINT` (`https://github.com/pendiego/Eden-Mod-Manager/releases/latest/download/latest.json`). The release format and asset names must not change: installed copies read `latest.json`, verify minisign with that key and fetch the same asset names.
- Signing key lives outside the repo: `~/.tauri/eden-modhub.key`, `.key.pub`, `.key.password`. Secrets `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` are set in GitHub. **Losing the key means installed apps can never update again.** Never commit it, never regenerate it.
- No signing key is needed for local builds. Signing happens only in CI (`cargo packager signer sign`), and every `.sig` is checked with `verify_release_file` before publishing.
- A release is created by pushing a tag `v*` whose name matches the `Cargo.toml` version (`v{version}`). `workflow_dispatch` runs the whole build and tests and uploads artifacts, but creates no GitHub release. Pushes to `main` do not release.
- `.github/workflows/build.yml` generates GitHub release notes for each `v*` tag. `.github/release.yml` groups merged PRs by label.
- Apply `breaking-change`, `feature`, `enhancement`, `performance`, `bug`, `fix`, `documentation`, `dependencies`, `maintenance`, or `chore` labels before tagging. Unmatched PRs go under `Other Changes`.
- `skip-changelog` excludes a PR; Dependabot PRs are excluded.
- The updater reads `releases/latest/download/latest.json`, so deleting or breaking the latest release breaks updates for everyone.
- The version lives only in `Cargo.toml` (mirrored by `Cargo.lock`; run `cargo check` or a build to refresh it). There is no other version file to bump.
- Release assets keep the v0.4.2 names: `Eden.Mod.Manager_{v}_x64-setup.exe`, `EdenModManager-portable.zip` (with `portable` marker), `Eden.Mod.Manager_{v}_amd64.AppImage`, `Eden.Mod.Manager_{v}_amd64.deb`, `Eden.Mod.Manager_{v}_aarch64.dmg` and `Eden.Mod.Manager_aarch64.app.tar.gz`. `latest.json` keys: `windows-x86_64`, `windows-x86_64-nsis`, `windows-x86_64-portable`, `linux-x86_64`, `linux-x86_64-appimage`, `linux-x86_64-deb`, `darwin-aarch64`, `darwin-aarch64-app`. Everything except the dmg is signed.

## CI (`.github/workflows/build.yml`)

Jobs run in order: `windows`, `linux`, `macos`, then `release` (`needs` all three). Each platform job runs `cargo test`, builds the `trace` binary into `trace-bin/` (reuses the same `target`), runs `cargo build`, packages with `cargo-packager` 0.11.8 (`--profile dev-fast`), renames the files to the names above, signs them, verifies each signature with `EMM_VERIFY=<file> cargo test verify_release_file -- --ignored`, and runs the update tests using `.github/scripts/update_test.py` (a local HTTP server with a throwaway key, `EMM_UPDATE_ENDPOINT`, `EMM_UPDATE_PUBKEY`, `EMM_UPDATE_NOW=1`, `SPIKE_LOG=1`).

- **windows**: runs `cargo check --features gallery` after `cargo test`; also checks the exe does not import `VCRUNTIME140.dll`; installs v0.4.2 and upgrades it with the new NSIS installer (`/P /R /UPDATE /ARGS`), checking one uninstall entry, the new version, the installed exe and that `settings.json` is preserved; tests the in-app NSIS update path.
- **linux**: checks the deb installs and `ldd` has no `not found`; builds the AppImage (workaround for the AppRun permission bit, as in the CI script); opens the AppImage under Xvfb and requires the process to stay alive; tests the AppImage self-replace preserving the file mode.
- **macos**: opens the `.app` and requires it alive after 20 s, captures a screenshot artifact, and tests the update on a copy of the `.app`.
- **release**: builds `latest.json` from the downloaded `dist-*` artifacts and uploads it; only on a `v*` tag does it create the GitHub release with all `dist/*` files.

**Linux rendering is not proven.** The Linux window captures as a black image (`mean=0`) under both Xvfb and Xorg dummy in CI; CI only proves the process starts and stays alive. Test the Linux build on a real desktop before relying on it.

## Testing notes

- `src/ui/mod.rs` and `src/ui/*.rs` have `#[cfg(all(test, feature = "driver"))]` tests (`cargo test --features driver`) that open an offscreen window with a portable folder beside the test exe. `update::tests::verify_release_file` is `#[ignore]` and reads `EMM_VERIFY=<file>`, checking `<file>.sig` against `PUBKEY`; run with `cargo test verify_release_file -- --ignored`.
- `--features trace` adds `src/trace.rs` diagnostics: `SPIKE_LOG=1` logs info to stderr, `SPIKE_TRACE=<file>` appends startup marks, `EMM_OPEN=gb` selects the first game and opens the GameBanana tab, `EMM_UPDATE_ENDPOINT` / `EMM_UPDATE_PUBKEY` override the updater constants, `EMM_UPDATE_NOW=1` installs an update found at startup. `SPIKE_TRACE` marks also exist in the driver tests. Without the feature, `mark()` is an empty inline function.
- Driver: `cargo run --features driver` with `GPUI_KIT_DRIVER=stdin` (the `driver` feature turns on `gpui-kit/driver-in-release`, so the `dev-fast` profile works). It reads commands one per line from stdin and writes one JSON reply per line; `screenshot <path>` renders the real window. `GPUI_KIT_DRIVER_SIZE=1200x800` fixes the window size. `GPUI_KIT_DRIVER_FOREGROUND=1` lets the window take focus on macOS.
- Windows NSIS installs are per-user: registry under `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall`, files in `%LOCALAPPDATA%\Eden Mod Manager`.
- Linux and macOS builds are only verified through CI and the `latest.json` platform keys. On Windows, keep local tests confined to a portable folder (`portable` file beside the exe) so real app data under `%APPDATA%` is never touched.

## Git workflow (omp guard)

`main` is protected. Land changes via branch + PR:

1. `git checkout -b <branch>` (own call)
2. `git add -A; git commit -m "..."` (subject at most 72 chars, Conventional Commits)
3. `git push -u origin <branch>`
4. `gh pr create --base main ...`, then `gh pr merge <n> --squash --delete-branch`
5. `git checkout main`, `git pull --ff-only`, then tag if releasing

The guard reads the current branch before each command. It blocks `git commit` on `main`, and any command string that contains `git push` together with the bare word `main` (for example `git pull --ff-only origin main; git push origin v1`). Keep each branch-dependent step in its own call, and run `git pull --ff-only` without `origin main`.
