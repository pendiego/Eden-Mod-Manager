# Design system

Source of truth: `src/ui/theme.rs` (colors and tokens) and `src/ui/widgets.rs` (components). This file describes what is in the code; if they disagree, the code wins.

## Principles

- **Monochrome by default.** Surfaces, text, buttons and focus use the `Pal` grays. Color only marks state: ok, danger, warning, focus ring and the logo tile.
- **Dense, flat, bordered.** Panels are slightly lighter than the window (`pal`), separated by 1 px borders. No gradients. Shadows: `Pal::shadow` on toasts and hovered cards.
- **One face.** Inter in Regular, Medium and SemiBold. No extra font family; the UI is Latin text in Portuguese and English.
- **Everything scales with zoom.** Measures are numbers in px at zoom 1 wrapped in `u(n)` (`Rems`, `n / 14`), so `ctrl-=`/`ctrl--`/`ctrl-0` scales type and spacing together.
- **Add a token, not a number.** See [Adding things](#adding-things).

## Opening the gallery

```sh
cargo run --features gallery   # opens the app and a second window, "Design system"
```

The gallery shows the palette, type scale, spacing, dimensions, radii, icons, buttons, fields, marks and states in the current theme, with a button that switches light/dark for both windows. The feature is development-only; release builds have no gallery code or labels.

## Color

`theme::pal(dark, mica)` returns `Pal`. Alpha colors are composited by GPUI over what is behind; the contrast test assumes `mica = false` (opaque `base`). `theme::apply` mirrors the palette into gpui-kit `Theme` colors for kit components.

| Token | Dark | Light | Use |
|---|---|---|---|
| `base` | `#0c0c0d` (0.5 with Mica) | `#f2f3f6` (0.6 with Mica) | Window background; painted by `View` |
| `fg` | `#f1f1f2` | `#15171c` | Primary text, progress fill, active step bar |
| `fg_soft` | `#d0d0d3` | `#2f333c` | Secondary text, labels |
| `muted` | `#8e8f96` | `#565c69` | Hints, metadata, empty states |
| `panel` | white 2.5% | white 55% | Cards, panels, group boxes (`panel()`) |
| `input` | white 3% | white 90% | Inputs, log boxes, segmented group background |
| `border` | white 8% | black 9% | Panel and control borders, dividers |
| `border_soft` | white 5% | black 5% | Dividers inside panels |
| `primary` | `#f1f1f2` | `#15171c` | Primary buttons, light-theme logo tile |
| `on_primary` | `#0c0c0d` | `#ffffff` | Text/icons on primary |
| `ghost` | white 6% | black 6% | Default button bg, row hover |
| `ghost_hover` | white 11% | black 10% | Hover of default button and cards |
| `accent` | `#f1f1f2` | `#1a56db` | Running-card outline, progress bar in kit |
| `focus` | `#9cc2ff` | `#1a4fd6` | Keyboard focus ring (border), text selection |
| `danger` | `#ef6b63` | `#b3261e` | Destructive text/buttons, errors, failed outline |
| `danger_bg` | `#e5534b` 16% | `#b3261e` 10% | Danger hover, destructive dialog icon tile |
| `ok` | `#4ac26b` | `#1d7a3e` | Success icon and text |
| `ok_bg` | `#4ac26b` 14% | `#1d7a3e` 10% | OK notice background |
| `sel` | white 9% | black 7% | Selected row or segmented button |
| `badge` | white 8% | black 7% | Plain badges, counters, tags, avatar fallback |
| `badge_ok` | `#4ac26b` 22% | `#1d7a3e` 15% | `Tone::Ok` badge background |
| `toast` | `#18191d` | `#ffffff` | Dialog background (`popover`) and toasts |
| `backdrop` | black 45% | black 25% | Overlay behind dialogs |
| `scroll` | white 16% | black 18% | Scrollbar thumb |
| `warn_fg` | `#e09a1a` | `#7a4f00` | Warning icon, text and badge text |
| `warn_bg` | `#f5a623` 12% | `#f5a623` 12% | Warning notice background |
| `warn_border` | `#f5a623` 45% | `#f5a623` 45% | Warning notice border |
| `flag_ok` | `#15803d` | same | Card badge over artwork (installed) |
| `flag_warn` | `#b45309` | same | Card badge over artwork (18+) |
| `flag_danger` | `#b91c1c` | same | Card badge over artwork (failed) |
| `on_flag` | `#ffffff` | same | Text/icon on the three flags |
| `scrim` | black 40% | same | Install progress veil over artwork |

Flag colors and `scrim` sit on artwork and do not follow the theme.

## Typography

`theme::font` — apply as `u(font::NAME)` on a container; text inherits its size.

| Token | px | Use |
|---|---|---|
| `XS` | 11 | Badges, counters, tags, avatar initials |
| `SM` | 12 | Secondary lines, hints, segmented buttons, terminal/log text |
| `MD` | 13 | Panel headers, dialogs' body details, compact labels |
| `BASE` | 14 | Body text, inputs, checkboxes; window `rem` |
| `LG` | 16 | Section and dialog headings |
| `XL` | 20 | Page, game and drawer titles |
| `XXL` | 28 | Onboarding titles |

Weights: `NORMAL` (default), `MEDIUM` (names, panel headers, tags), `SEMIBOLD` (headings, primary buttons, step titles). No Bold. Line height: 1.45 on the window and dialogs, 1.3 for two-line card titles.

## Spacing

`theme::sp` — apply to `gap`, `p`, `px`, `py`, margins and paddings.

| Token | px | Typical use |
|---|---|---|
| `XXS` | 2 | Segment group padding and gap |
| `XS` | 4 | Icon gaps, badge vertical padding |
| `MD` | 8 | Default gap between controls, standard button padding, row vertical padding |
| `LG` | 12 | Button horizontal padding, card padding, list gaps |
| `XL` | 16 | Page margins inside panels, wide gaps |
| `XXL` | 20 | Dialog padding, card padding, list header padding |
| `X3` | 24 | Section gaps, tab spacing |
| `PAGE` | 32 | Horizontal page padding, section spacing |

Controls in the same row share `dim::CONTROL` (32 px) height. `CONTROL` = `SEGMENT` (26) + 2·`XXS` padding + 2 × 1 px borders.

## Radius

`theme::radius` — apply with `u(radius::NAME)`; pills use `.rounded_full()`.

| Token | px | Use |
|---|---|---|
| `SM` | 6 | Badges, flags over artwork, small swatches |
| `MD` | 8 | Buttons, inputs, segment groups (inner button: `MD - XXS`), small covers |
| `LG` | 12 | Dialogs, panels (`panel()`), cards, callouts, toast, large covers |
| `radius::LG - 1` | 11 | Last row inside a bordered panel (`rounded_b`) |
| full | — | Counters, avatars of step circles, progress bar, selection dots |

Kit theme radius: `theme.radius = radius::MD`, `theme.radius_lg = radius::LG`.

## Fixed dimensions

`theme::dim` (px at zoom 1): `SEGMENT` 26, `CONTROL` 32 (buttons, search, chips), `CONTROL_LG` 40 (header and onboarding buttons), `ICON_BTN` 24, `ICON_SM` 12, `ICON_MD` 14, `ICON` 16, `ICON_NAV` 18, `ICON_XL` 20, `ICON_LG` 28, `AVATAR` 40, `COVER` 64, `LOGO` 36, `RAIL` 64, `NAV_W` 56, `NAV_H` 52, `SIDEBAR` 304 (game list, Settings and Guide columns), `SWITCH_W` 32, `SWITCH_H` 18.

Piece-specific sizes stay literal next to the code (game header 104, tabs 44, game row 56, Home card 158x220).

## Components

All in `src/ui/widgets.rs`; colors come from `Pal`, sizes from tokens.

| Component | When to use |
|---|---|
| `btn(id, Kind, p, cx)` | Any action. `Default` secondary, `Primary` single main action per dialog/step, `Outline` bordered, `Warn` update actions, `Ghost` low emphasis and segmented buttons, `Danger` destructive, `Link` inline navigation, `Icon` icon-only (always `.tooltip(..)` + `.accessibility_label(..)`). Add `.icon(icon(..))`; disable with `.off(cond)`. |
| `btn_lg(id, Kind, p, cx)` | 40 px button: Saves, Play, onboarding and Guide actions. |
| `chip(id, label, on, p, cx)` | Pill filter (repository sources). |
| `tab(id, label, n, on, p)` | Underlined tab with a count (Installed, Repository, GameBanana). |
| `switch(id, label, on, p)` | On/off: mods, filters and settings. |
| `nav_item(id, ico, label, on, p)` | Row of the Settings and Guide section column. |
| `setting_row(title, sub, last, p)` | Title, subtitle and controls inside a panel. |
| `callout(ico, text, p)` | Amber strip with an action (updates, missing Skyline). |
| `seg(id, label, p)` + `seg_btn` | Exclusive choice or filter group (1–7 options). `seg_btn(..., on, ...)` marks selection with `.toggled(on)` and `p.sel`. |
| `search_box(&InputState, label, p)` | Filter lists. Full border container `CONTROL` tall, leading search icon. |
| `text_box(&InputState, label, p)` | One-line text input in dialogs (profile name). Same container as `search_box`, no icon. |
| `radio(id, label, on)` | Exclusive choice in dialogs (variant that replaces an installed mod). The caller clears the other options. |
| `check(id, label, on)` | Choice of folders in the Choose dialog. |
| `badge(text, Tone, p)` | Short status/count labels. `Plain`, `Ok` (with check icon), `Warn` (amber, semibold). |
| `count(content, p)` | Rounded counter next to headings or inside tabs; accepts number or spinner. |
| `stat(ico, text)` | Icon + number (views, likes, downloads, updates). |
| `flag(ico, text, bg, p)` | Status badge absolutely positioned over card artwork; pass `p.flag_ok`/`flag_warn`/`flag_danger`. |
| `panel(p)` | Bordered surface for grouped content; add layout via `.flex().flex_col().p(..)` etc. |
| `panel_slice(first, last, p)` | Consecutive virtual-list rows sharing one panel border/radius. |
| `notice(Tone::Ok \| Tone::Warn, text, p)` | Inline banner (compressed game, dependencies ready). |
| `progress_track(id, Option<percent>, p)` | Linear progress; `None` draws the indeterminate looping segment. |
| `avatar(cover, initials, size, p)` | Game cover or initials at the given size. |
| `step_number(n, on, p)` | Numbered circle for ordered instructions (Smash dependencies). |
| `small(text, color)` | Single small secondary line. |
| `icon(Ico)` | Phosphor icons (MIT). Inside buttons the kit sizes it; outside give `.size(u(dim::ICON))` (or `ICON_SM`/`ICON_LG`). |
| `logo()` | `assets/logo.png` via `include_bytes!`. |

Painters in `theme.rs`: `rgba`, `clear`, `apply`, `register_fonts`.

## States

- **Hover**: default/primary buttons switch to `ghost_hover`/`primary*0.9`; ghost buttons to `ghost`; list rows to `ghost`; cards to `ghost_hover` + shadow.
- **Selected**: `p.sel` background plus `p.fg` text; keyboard focus also adds `p.focus` border. Radio row in onboarding: border `p.fg` + check dot.
- **Focus visible**: 1 px `p.focus` border; cards use `border_2` with `-2 px` margin so layout does not shift.
- **Disabled**: `.off(true)` disables the button and sets opacity 0.4. Progress overlay and loading cards use `scrim`/skeleton animation only while busy.
- **Loading**: `spinner(px, cx)` inside buttons/rows and text `…` labels; GameBanana skeleton uses `ghost` blocks pulsing via `opacity` (1200 ms).
- **Empty**: a muted sentence in a panel (`NoInstalled`, `NothingMatches`). With no game selected, Home is shown.
- **Error**: backend string shown in `render_toast(false, ..)` with `p.danger` icon, or inline in panels (e.g. GameBanana network error has `.max_w_full()` so long URLs wrap).

## Accessibility

- Contrast is enforced by `ui::theme::tests::text_colors_meet_contrast`: ≥ 4.5:1 for text tokens on `base`, `panel`, `toast`, `ghost`, `sel`; ≥ 3:1 for `ok` on `ok_bg`; `on_primary`, `on_flag` on their fills. Run `cargo test theme` after touching a color. Do not lower the limits; darken (light theme) or lighten (dark theme) the failing text token instead.
- Every icon-only button has `.tooltip` and `.accessibility_label` (see `Kind::Icon` doc comment). Rows and cards that act as buttons use `.id` + `.role(Role::Button)` + `.aria_label` + `.tab_index(0)` with an `.on_click`.
- Dialogs are `Role::Group` labelled by title; focus starts on the dialog body so Enter right after opening cannot activate the first button. A dialog step marks `aria_toggled` on radio rows (onboarding).
- Side drawers (mod details, Saves) trap focus and return it when closed. Tabs, switches and cards are reachable by Tab.
- `Esc` closes dialogs, drawers and onboarding; `Enter` advances onboarding only when its root has focus.

## Motion

Only functional wait indicators animate: indeterminate `progress_track` (`None`, 2400 ms ease in/out segment), `spinner`, and the GameBanana skeleton opacity pulse. No transitions on screen/step changes, hover or dialogs: state appears immediately. Any layout change that animates must not delay input (do not gate clicks behind animation).

## Copy

- Portuguese and English strings live in `src/i18n.rs` (`dict!` block); never hardcode user-facing text.
- Short sentences, imperative or noun phrases. Prefer the emulator's own menu names (`Configurar jogo → Add-Ons`, `Manage Mods`). Backend errors remain Portuguese; every user-visible error prefix must have a pair in `ERR_EN`.
- Keep `{emu}`, `{n}`, `{path}`, `{total}` placeholders identical between the two languages (tested by `i18n::tests::placeholders_match_between_languages`).
- Layout geometry must not change between languages: size buttons for the longer label and reserve the height of the longer translation for text.

## Adding things

1. New size, space, radius or height → add a constant in the matching module in `src/ui/theme.rs`; do not write `u(13.)` inline unless it is a piece-specific dimension described above.
2. New color role → add a field to `Pal` for both themes (or state that it is theme-independent like `flag_*`), fill it in `pal()`, and add it to `text_colors_meet_contrast` if it carries text.
3. New widget → build from existing widgets/tokens in `src/ui/widgets.rs`, use it in at least one screen, and add it to `src/ui/gallery.rs` so it can be reviewed in both themes.
4. Check the change in the gallery (`cargo run --features gallery`), then `cargo test` and `cargo test --features driver`.
