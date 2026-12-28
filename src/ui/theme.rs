//! Paleta clara e escura, tokens de medida, tema do kit, fontes e zoom.

use std::borrow::Cow;

use gpui_kit::component::{ActiveTheme as _, Theme, ThemeMode};
use gpui_kit::{App, BoxShadow, Hsla, Rems, Window, WindowAppearance, WindowBackgroundAppearance, point, px, rems, rgb};

/// Tamanhos de fonte em pixels com zoom 1. Usar como `u(font::MD)`.
pub(crate) mod font {
    pub(crate) const XS: f32 = 11.;
    pub(crate) const SM: f32 = 12.;
    pub(crate) const MD: f32 = 13.;
    /// Corpo de texto; é também o `rem` da janela.
    pub(crate) const BASE: f32 = 14.;
    pub(crate) const LG: f32 = 16.;
    pub(crate) const XL: f32 = 20.;
    pub(crate) const XXL: f32 = 28.;
}

/// Espaços em pixels com zoom 1. Usar como `u(sp::MD)`.
pub(crate) mod sp {
    pub(crate) const XXS: f32 = 2.;
    pub(crate) const XS: f32 = 4.;
    pub(crate) const MD: f32 = 8.;
    pub(crate) const LG: f32 = 12.;
    pub(crate) const XL: f32 = 16.;
    pub(crate) const XXL: f32 = 20.;
    pub(crate) const X3: f32 = 24.;
    pub(crate) const PAGE: f32 = 32.;
}

/// Raios de canto em pixels com zoom 1. Pílula = `.rounded_full()`.
pub(crate) mod radius {
    pub(crate) const SM: f32 = 6.;
    pub(crate) const MD: f32 = 8.;
    pub(crate) const LG: f32 = 12.;
}

/// Medidas fixas de peças em pixels com zoom 1.
pub(crate) mod dim {
    pub(crate) const SEGMENT: f32 = 26.;
    /// Altura de botão, busca e segmento.
    pub(crate) const CONTROL: f32 = 32.;
    /// Botão principal do cabeçalho e do assistente.
    pub(crate) const CONTROL_LG: f32 = 40.;
    pub(crate) const ICON_BTN: f32 = 24.;
    pub(crate) const ICON_SM: f32 = 12.;
    pub(crate) const ICON_MD: f32 = 14.;
    pub(crate) const ICON: f32 = 16.;
    pub(crate) const ICON_NAV: f32 = 18.;
    pub(crate) const ICON_XL: f32 = 20.;
    pub(crate) const ICON_LG: f32 = 28.;
    pub(crate) const AVATAR: f32 = 40.;
    pub(crate) const COVER: f32 = 64.;
    pub(crate) const LOGO: f32 = 36.;
    pub(crate) const RAIL: f32 = 64.;
    pub(crate) const NAV_W: f32 = 56.;
    pub(crate) const NAV_H: f32 = 52.;
    pub(crate) const SIDEBAR: f32 = 304.;
    pub(crate) const SWITCH_W: f32 = 32.;
    pub(crate) const SWITCH_H: f32 = 18.;
}

/// Medida em pixels que acompanha o zoom. Usar em toda medida e fonte.
pub(crate) fn u(n: f32) -> Rems {
    rems(n / font::BASE)
}

/// Zoom atual, para as poucas APIs do kit que só aceitam `Pixels`.
pub(crate) fn zoom(cx: &App) -> f32 {
    f32::from(cx.theme().font_size) / font::BASE
}

#[derive(Clone, Copy)]
pub(crate) struct Pal {
    pub(crate) dark: bool,
    pub(crate) base: Hsla,
    pub(crate) fg: Hsla,
    pub(crate) fg_soft: Hsla,
    pub(crate) muted: Hsla,
    pub(crate) panel: Hsla,
    pub(crate) input: Hsla,
    pub(crate) border: Hsla,
    pub(crate) border_soft: Hsla,
    pub(crate) primary: Hsla,
    pub(crate) on_primary: Hsla,
    pub(crate) ghost: Hsla,
    pub(crate) ghost_hover: Hsla,
    pub(crate) accent: Hsla,
    pub(crate) focus: Hsla,
    pub(crate) danger: Hsla,
    pub(crate) danger_bg: Hsla,
    pub(crate) ok: Hsla,
    pub(crate) ok_bg: Hsla,
    pub(crate) sel: Hsla,
    pub(crate) badge: Hsla,
    pub(crate) badge_ok: Hsla,
    /// Opaco: o GPUI não borra o que fica atrás.
    pub(crate) toast: Hsla,
    pub(crate) backdrop: Hsla,
    pub(crate) scroll: Hsla,
    pub(crate) warn_fg: Hsla,
    pub(crate) warn_bg: Hsla,
    pub(crate) warn_border: Hsla,
    /// Selos sobre imagens: não dependem do tema.
    pub(crate) flag_ok: Hsla,
    pub(crate) flag_warn: Hsla,
    pub(crate) flag_danger: Hsla,
    pub(crate) on_flag: Hsla,
    /// Véu sobre imagens (progresso do cartão); não depende do tema.
    pub(crate) scrim: Hsla,
}

/// Cor `0xRRGGBB` com alfa.
pub(crate) fn rgba(hex: u32, a: f32) -> Hsla {
    let mut c: Hsla = rgb(hex).into();
    c.a = a;
    c
}

pub(crate) fn clear() -> Hsla {
    rgba(0, 0.)
}

pub(crate) fn pal(dark: bool, mica: bool) -> Pal {
    let hx = |h| rgba(h, 1.);
    let warn_bg = rgba(0xf5a623, 0.12);
    let warn_border = rgba(0xf5a623, 0.45);
    let flag_ok = hx(0x15803d);
    let flag_warn = hx(0xb45309);
    let flag_danger = hx(0xb91c1c);
    let on_flag = hx(0xffffff);
    let scrim = rgba(0, 0.4);
    if dark {
        let w = |a| rgba(0xffffff, a);
        Pal {
            dark,
            base: rgba(0x0c0c0d, if mica { 0.5 } else { 1. }),
            fg: hx(0xf1f1f2),
            fg_soft: hx(0xd0d0d3),
            muted: hx(0x8e8f96),
            panel: w(0.025),
            input: w(0.03),
            border: w(0.08),
            border_soft: w(0.05),
            primary: hx(0xf1f1f2),
            on_primary: hx(0x0c0c0d),
            ghost: w(0.06),
            ghost_hover: w(0.11),
            accent: hx(0xf1f1f2),
            focus: hx(0x9cc2ff),
            danger: hx(0xef6b63),
            danger_bg: rgba(0xe5534b, 0.16),
            ok: hx(0x4ac26b),
            ok_bg: rgba(0x4ac26b, 0.14),
            sel: w(0.09),
            badge: w(0.08),
            badge_ok: rgba(0x4ac26b, 0.22),
            toast: hx(0x18191d),
            backdrop: rgba(0, 0.45),
            scroll: w(0.16),
            warn_fg: hx(0xe09a1a),
            warn_bg,
            warn_border,
            flag_ok,
            flag_warn,
            flag_danger,
            on_flag,
            scrim,
        }
    } else {
        let w = |a| rgba(0xffffff, a);
        let k = |a| rgba(0, a);
        Pal {
            dark,
            base: rgba(0xf2f3f6, if mica { 0.6 } else { 1. }),
            fg: hx(0x15171c),
            fg_soft: hx(0x2f333c),
            muted: hx(0x565c69),
            panel: w(0.55),
            input: w(0.9),
            border: k(0.09),
            border_soft: k(0.05),
            primary: hx(0x15171c),
            on_primary: hx(0xffffff),
            ghost: k(0.06),
            ghost_hover: k(0.1),
            accent: hx(0x1a56db),
            focus: hx(0x1a4fd6),
            danger: hx(0xb3261e),
            danger_bg: rgba(0xb3261e, 0.1),
            ok: hx(0x1d7a3e),
            ok_bg: rgba(0x1d7a3e, 0.1),
            sel: k(0.07),
            badge: k(0.07),
            badge_ok: rgba(0x1d7a3e, 0.15),
            toast: hx(0xffffff),
            backdrop: k(0.25),
            scroll: k(0.18),
            warn_fg: hx(0x7a4f00),
            warn_bg,
            warn_border,
            flag_ok,
            flag_warn,
            flag_danger,
            on_flag,
            scrim,
        }
    }
}

impl Pal {
    pub(crate) fn shadow(&self) -> Vec<BoxShadow> {
        vec![BoxShadow {
            color: if self.dark { rgba(0x050814, 0.45) } else { rgba(0x283c6e, 0.14) },
            offset: point(px(0.), px(12.)),
            blur_radius: px(32.),
            spread_radius: px(0.),
            inset: false,
        }]
    }
}

pub(crate) fn is_dark(a: WindowAppearance) -> bool {
    matches!(a, WindowAppearance::Dark | WindowAppearance::VibrantDark)
}

/// Mica existe a partir do Windows 11 22H2.
pub(crate) fn mica_available() -> bool {
    #[cfg(windows)]
    return windows_version::OsVersion::current().build >= 22621;
    #[cfg(not(windows))]
    false
}

pub(crate) fn window_background(mica: bool) -> WindowBackgroundAppearance {
    if mica { WindowBackgroundAppearance::MicaBackdrop } else { WindowBackgroundAppearance::Opaque }
}

/// Grava a paleta e o zoom no tema do kit.
pub(crate) fn apply(p: &Pal, zoom: f32, cx: &mut App) {
    Theme::change(if p.dark { ThemeMode::Dark } else { ThemeMode::Light }, None::<&mut Window>, cx);
    Theme::update(cx, |theme| {
        theme.font_family = "Inter".into();
        theme.font_size = px(font::BASE * zoom);
        theme.mono_font_size = px(font::SM * zoom);
        theme.radius = px(radius::MD * zoom);
        theme.radius_lg = px(radius::LG * zoom);
        let c = &mut theme.colors;
        c.foreground = p.fg;
        c.muted = p.ghost;
        c.muted_foreground = p.muted;
        c.border = p.border;
        c.input = p.border;
        c.ring = p.focus;
        c.popover = p.toast;
        c.popover_foreground = p.fg;
        c.accent = p.ghost_hover;
        c.accent_foreground = p.fg;
        c.secondary = p.ghost;
        c.secondary_hover = p.ghost_hover;
        c.secondary_active = p.ghost_hover;
        c.secondary_foreground = p.fg;
        c.primary = p.primary;
        c.primary_hover = p.primary.opacity(0.9);
        c.primary_active = p.primary.opacity(0.9);
        c.primary_foreground = p.on_primary;
        c.danger = p.danger;
        c.danger_hover = p.danger;
        c.danger_active = p.danger;
        c.progress_bar = p.accent;
        c.scrollbar = clear();
        c.scrollbar_thumb = p.scroll;
        c.scrollbar_thumb_hover = p.scroll.alpha(p.scroll.a * 1.6);
        c.overlay = p.backdrop;
        c.skeleton = p.ghost;
        c.selection = p.focus.opacity(0.35);
        c.caret = p.fg;
        // a base da janela é pintada pela `View`; opaco aqui esconderia o Mica
        theme.tokens.background = clear().into();
    });
}

pub(crate) fn register_fonts(cx: &mut App) {
    cx.text_system()
        .add_fonts(vec![
            Cow::Borrowed(include_bytes!("../../assets/fonts/Inter-Regular.ttf").as_slice()),
            Cow::Borrowed(include_bytes!("../../assets/fonts/Inter-Medium.ttf").as_slice()),
            Cow::Borrowed(include_bytes!("../../assets/fonts/Inter-SemiBold.ttf").as_slice()),
        ])
        .expect("Inter fonts");
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::Rgba;

    /// Compõe `fg` (com alfa) sobre um fundo opaco.
    fn over(fg: Hsla, bg: Rgba) -> Rgba {
        let c = fg.to_rgb();
        let a = c.a;
        Rgba { r: c.r * a + bg.r * (1. - a), g: c.g * a + bg.g * (1. - a), b: c.b * a + bg.b * (1. - a), a: 1. }
    }

    fn lin(c: f32) -> f32 {
        if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    }

    fn lum(c: Rgba) -> f32 {
        0.2126 * lin(c.r) + 0.7152 * lin(c.g) + 0.0722 * lin(c.b)
    }

    fn contrast(a: Rgba, b: Rgba) -> f32 {
        let (x, y) = (lum(a), lum(b));
        let (hi, lo) = if x > y { (x, y) } else { (y, x) };
        (hi + 0.05) / (lo + 0.05)
    }

    #[test]
    fn text_colors_meet_contrast() {
        const TEXT: f32 = 4.5;
        const GRAPHIC: f32 = 3.;
        for dark in [true, false] {
            let p = pal(dark, false);
            let base = p.base.to_rgb();
            assert_eq!(base.a, 1., "base tem de ser opaco sem Mica");
            let panel = over(p.panel, base);
            let toast = over(p.toast, base);
            let ghost = over(p.ghost, panel);
            let sel = over(p.sel, base);
            let warn_bg = over(p.warn_bg, base);
            let warn_bg_toast = over(p.warn_bg, toast);
            let warn_badge = over(p.warn_fg.opacity(0.18), panel);
            let ok_bg = over(p.ok_bg, base);
            let ok_bg_toast = over(p.ok_bg, toast);

            let check = |what: &str, fg: Hsla, bg: Rgba, min: f32| {
                let c = contrast(over(fg, bg), bg);
                assert!(c >= min, "{what}: {c:.2} < {min} (dark={dark})");
            };
            for (n, s) in [("base", base), ("panel", panel), ("toast", toast), ("ghost", ghost), ("sel", sel)] {
                for (f, c) in [("fg", p.fg), ("fg_soft", p.fg_soft), ("muted", p.muted), ("danger", p.danger)] {
                    check(&format!("{f} on {n}"), c, s, TEXT);
                }
            }
            for (n, s) in [("base", base), ("panel", panel), ("toast", toast)] {
                check(&format!("ok on {n}"), p.ok, s, TEXT);
                check(&format!("warn_fg on {n}"), p.warn_fg, s, TEXT);
            }
            check("warn_fg on warn_bg", p.warn_fg, warn_bg, TEXT);
            check("warn_fg on warn_bg/toast", p.warn_fg, warn_bg_toast, TEXT);
            check("warn_fg on warn badge", p.warn_fg, warn_badge, TEXT);
            check("on_primary on primary", p.on_primary, over(p.primary, base), TEXT);
            check("on_primary on warn_fg", p.on_primary, over(p.warn_fg, base), TEXT);
            for (n, s) in [("base", base), ("panel", panel)] {
                check(&format!("warn_fg on badge/{n}"), p.warn_fg, over(p.badge, s), TEXT);
            }
            for (n, f) in [("ok", p.flag_ok), ("warn", p.flag_warn), ("danger", p.flag_danger)] {
                check(&format!("on_flag on flag_{n}"), p.on_flag, over(f, base), TEXT);
            }
            check("ok on ok_bg", p.ok, ok_bg, GRAPHIC);
            check("ok on ok_bg/toast", p.ok, ok_bg_toast, GRAPHIC);
        }
    }
}
