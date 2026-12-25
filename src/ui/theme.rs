//! Paleta clara e escura (blocos `:root` do CSS antigo), tema do kit, fontes e zoom.

use std::borrow::Cow;

use gpui_kit::component::{ActiveTheme as _, Theme, ThemeMode};
use gpui_kit::{App, BoxShadow, Hsla, Rems, Window, WindowAppearance, WindowBackgroundAppearance, point, px, rems, rgb};

/// Corpo de texto em pixels com zoom 1; é também o `rem` da janela.
const BASE: f32 = 14.;

/// Medida em pixels do CSS que acompanha o zoom. Usar em toda medida e fonte.
pub(crate) fn u(n: f32) -> Rems {
    rems(n / BASE)
}

/// Zoom atual, para as poucas APIs do kit que só aceitam `Pixels`.
pub(crate) fn zoom(cx: &App) -> f32 {
    f32::from(cx.theme().font_size) / BASE
}

#[derive(Clone, Copy)]
pub(crate) struct Pal {
    pub(crate) dark: bool,
    pub(crate) base: Hsla,
    pub(crate) fg: Hsla,
    pub(crate) fg_soft: Hsla,
    pub(crate) muted: Hsla,
    pub(crate) panel: Hsla,
    pub(crate) card: Hsla,
    pub(crate) card_hover: Hsla,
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
    let warn = (hx(0xe09a1a), rgba(0xf5a623, 0.12), rgba(0xf5a623, 0.45));
    if dark {
        let w = |a| rgba(0xffffff, a);
        Pal {
            dark,
            base: rgba(0x0c0c0d, if mica { 0.5 } else { 1. }),
            fg: hx(0xf1f1f2),
            fg_soft: hx(0xd0d0d3),
            muted: hx(0x8e8f96),
            panel: w(0.025),
            card: w(0.03),
            card_hover: w(0.05),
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
            warn_fg: warn.0,
            warn_bg: warn.1,
            warn_border: warn.2,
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
            card: w(0.85),
            card_hover: w(1.),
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
            warn_fg: warn.0,
            warn_bg: warn.1,
            warn_border: warn.2,
        }
    }
}

impl Pal {
    /// `--shadow` do CSS.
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
        theme.font_family = "Geist".into();
        theme.font_size = px(BASE * zoom);
        theme.mono_font_size = px(12. * zoom);
        theme.radius = px(8. * zoom);
        theme.radius_lg = px(16. * zoom);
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
            Cow::Borrowed(include_bytes!("../../assets/fonts/Geist-Regular.ttf").as_slice()),
            Cow::Borrowed(include_bytes!("../../assets/fonts/Geist-Medium.ttf").as_slice()),
            Cow::Borrowed(include_bytes!("../../assets/fonts/Geist-SemiBold.ttf").as_slice()),
            Cow::Borrowed(include_bytes!("../../assets/fonts/Geist-Bold.ttf").as_slice()),
        ])
        .expect("Geist fonts");
}
