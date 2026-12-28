//! Galeria de desenvolvimento (`--features gallery`), fora da versão publicada.

use gpui_kit::component::input::InputState;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{ActiveTheme as _, Theme};
use gpui_kit::{
    App, AppContext as _, Context, Div, Entity, FontWeight, Hsla, IntoElement, ParentElement as _, Render, Styled as _,
    Subscription, Window, div, img,
};

use super::theme::{self, Pal, dim, font, radius, sp, u};
use super::widgets::{
    BtnExt as _, Ico, Kind, Tone, avatar, badge, btn, btn_lg, callout, check, chip, count, empty_state, flag, icon, logo,
    nav_item, notice, panel, panel_slice, progress_track, radio, search_box, seg, seg_btn, setting_row, small, spinner,
    stat, step_number, switch, tab, tag, text_box,
};

const ICONS: [Ico; 36] = [
    Ico::Mods,
    Ico::Nsz,
    Ico::Search,
    Ico::Refresh,
    Ico::Folder,
    Ico::Plus,
    Ico::Chev,
    Ico::Play,
    Ico::Check,
    Ico::X,
    Ico::Alert,
    Ico::Settings,
    Ico::Eye,
    Ico::Heart,
    Ico::Help,
    Ico::Update,
    Ico::Trash,
    Ico::Save,
    Ico::Down,
    Ico::UpDown,
    Ico::More,
    Ico::External,
    Ico::ArrowUp,
    Ico::ArrowLeft,
    Ico::ArrowRight,
    Ico::Info,
    Ico::Star,
    Ico::Gamepad,
    Ico::Toggle,
    Ico::Sliders,
    Ico::Package,
    Ico::Flag,
    Ico::Wrench,
    Ico::Puzzle,
    Ico::Zip,
    Ico::Picture,
];

pub(crate) struct Gallery {
    search: Entity<InputState>,
    _sub: Subscription,
}

impl Gallery {
    pub(crate) fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| InputState::new(window, cx).placeholder("Filter…"));
        let _sub = cx.observe_global_in::<Theme>(window, |_, _, cx| cx.notify());
        Self { search, _sub }
    }

    fn colors(&self, p: &Pal) -> Div {
        let tokens: [(&'static str, Hsla); 32] = [
            ("base", p.base),
            ("fg", p.fg),
            ("fg_soft", p.fg_soft),
            ("muted", p.muted),
            ("panel", p.panel),
            ("input", p.input),
            ("border", p.border),
            ("border_soft", p.border_soft),
            ("primary", p.primary),
            ("on_primary", p.on_primary),
            ("ghost", p.ghost),
            ("ghost_hover", p.ghost_hover),
            ("accent", p.accent),
            ("focus", p.focus),
            ("danger", p.danger),
            ("danger_bg", p.danger_bg),
            ("ok", p.ok),
            ("ok_bg", p.ok_bg),
            ("sel", p.sel),
            ("badge", p.badge),
            ("badge_ok", p.badge_ok),
            ("toast", p.toast),
            ("backdrop", p.backdrop),
            ("scroll", p.scroll),
            ("warn_fg", p.warn_fg),
            ("warn_bg", p.warn_bg),
            ("warn_border", p.warn_border),
            ("flag_ok", p.flag_ok),
            ("flag_warn", p.flag_warn),
            ("flag_danger", p.flag_danger),
            ("on_flag", p.on_flag),
            ("scrim", p.scrim),
        ];
        div().flex().flex_wrap().gap(u(sp::MD)).children(tokens.into_iter().map(|(name, c)| {
            div()
                .flex()
                .items_center()
                .gap(u(sp::MD))
                .w(u(210.))
                .child(
                    div()
                        .flex_none()
                        .size(u(24.))
                        .rounded(u(radius::SM))
                        .bg(c)
                        .border_1()
                        .border_color(p.border),
                )
                .child(div().text_size(u(font::MD)).child(name))
        }))
    }

    fn fonts(&self, p: &Pal) -> Div {
        let sizes = [
            ("font::XS", font::XS),
            ("font::SM", font::SM),
            ("font::MD", font::MD),
            ("font::BASE", font::BASE),
            ("font::LG", font::LG),
            ("font::XL", font::XL),
            ("font::XXL", font::XXL),
        ];
        let weights = [("Normal", FontWeight::NORMAL), ("Medium", FontWeight::MEDIUM), ("Semibold", FontWeight::SEMIBOLD)];
        div()
            .flex()
            .flex_col()
            .gap(u(sp::MD))
            .children(sizes.into_iter().map(|(name, size)| {
                div()
                    .flex()
                    .items_baseline()
                    .gap(u(sp::LG))
                    .child(div().flex_none().w(u(110.)).text_size(u(font::SM)).text_color(p.muted).child(name))
                    .child(div().text_size(u(size)).child("The quick brown fox"))
            }))
            .children(weights.into_iter().map(|(name, weight)| {
                div()
                    .flex()
                    .items_baseline()
                    .gap(u(sp::LG))
                    .child(div().flex_none().w(u(110.)).text_size(u(font::SM)).text_color(p.muted).child(name))
                    .child(div().text_size(u(font::BASE)).font_weight(weight).child("The quick brown fox"))
            }))
    }

    fn spacing(&self, p: &Pal) -> Div {
        let steps = [
            ("sp::XXS", sp::XXS),
            ("sp::XS", sp::XS),
            ("sp::MD", sp::MD),
            ("sp::LG", sp::LG),
            ("sp::XL", sp::XL),
            ("sp::XXL", sp::XXL),
            ("sp::X3", sp::X3),
            ("sp::PAGE", sp::PAGE),
        ];
        div().flex().flex_col().gap(u(sp::MD)).children(steps.into_iter().map(|(name, v)| {
            div()
                .flex()
                .items_center()
                .gap(u(sp::LG))
                .child(div().flex_none().w(u(110.)).text_size(u(font::SM)).text_color(p.muted).child(name))
                .child(div().w(u(v)).h(u(sp::MD)).rounded_full().bg(p.fg))
                .child(div().text_size(u(font::SM)).text_color(p.muted).child(format!("{v:.0} px")))
        }))
    }

    fn dimensions(&self, p: &Pal) -> Div {
        let dims = [
            ("dim::SEGMENT", dim::SEGMENT),
            ("dim::CONTROL", dim::CONTROL),
            ("dim::CONTROL_LG", dim::CONTROL_LG),
            ("dim::ICON_BTN", dim::ICON_BTN),
            ("dim::ICON_SM", dim::ICON_SM),
            ("dim::ICON_MD", dim::ICON_MD),
            ("dim::ICON", dim::ICON),
            ("dim::ICON_NAV", dim::ICON_NAV),
            ("dim::ICON_XL", dim::ICON_XL),
            ("dim::ICON_LG", dim::ICON_LG),
            ("dim::AVATAR", dim::AVATAR),
            ("dim::COVER", dim::COVER),
            ("dim::LOGO", dim::LOGO),
            ("dim::RAIL", dim::RAIL),
            ("dim::NAV_W", dim::NAV_W),
            ("dim::NAV_H", dim::NAV_H),
            ("dim::SIDEBAR", dim::SIDEBAR),
            ("dim::SWITCH_W", dim::SWITCH_W),
            ("dim::SWITCH_H", dim::SWITCH_H),
        ];
        div().flex().flex_col().gap(u(sp::MD)).children(dims.into_iter().map(|(name, v)| {
            div()
                .flex()
                .items_center()
                .gap(u(sp::LG))
                .child(div().flex_none().w(u(140.)).text_size(u(font::SM)).text_color(p.muted).child(name))
                .child(format!("{v:.0} px"))
        }))
    }

    fn radii(&self, p: &Pal) -> Div {
        let steps = [("radius::SM", radius::SM), ("radius::MD", radius::MD), ("radius::LG", radius::LG)];
        div()
            .flex()
            .flex_wrap()
            .items_end()
            .gap(u(sp::XL))
            .children(steps.into_iter().map(|(name, r)| {
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(u(sp::MD))
                    .child(div().size(u(56.)).rounded(u(r)).bg(p.badge).border_1().border_color(p.border))
                    .child(div().text_size(u(font::SM)).text_color(p.muted).child(name))
            }))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(u(sp::MD))
                    .child(div().size(u(56.)).rounded_full().bg(p.badge).border_1().border_color(p.border))
                    .child(div().text_size(u(font::SM)).text_color(p.muted).child("rounded_full")),
            )
    }

    fn icons(&self, p: &Pal) -> Div {
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(u(sp::XL))
            .child(img(logo()).size(u(32.)))
            .children(ICONS.into_iter().map(|i| div().text_color(p.fg).child(icon(i).size(u(dim::ICON)))))
    }

    fn buttons(&self, p: &Pal, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(u(sp::MD))
            .child(btn("gallery-default", Kind::Default, p, cx).label("Default"))
            .child(btn("gallery-default-icon", Kind::Default, p, cx).icon(icon(Ico::Plus)).label("With icon"))
            .child(btn("gallery-default-off", Kind::Default, p, cx).label("Disabled").off(true))
            .child(btn("gallery-primary", Kind::Primary, p, cx).label("Primary"))
            .child(btn("gallery-primary-off", Kind::Primary, p, cx).label("Disabled").off(true))
            .child(btn("gallery-outline", Kind::Outline, p, cx).lead(Ico::Plus).label("Outline"))
            .child(btn("gallery-warn", Kind::Warn, p, cx).label("Warn"))
            .child(btn_lg("gallery-lg-primary", Kind::Primary, p, cx).icon(icon(Ico::Play)).label("Large"))
            .child(btn_lg("gallery-lg-outline", Kind::Outline, p, cx).icon(icon(Ico::Save)).label("Large outline"))
            .child(chip("gallery-chip-on", "Chip on", true, p, cx))
            .child(chip("gallery-chip-off", "Chip off", false, p, cx))
            .child(btn("gallery-ghost", Kind::Ghost, p, cx).label("Ghost"))
            .child(btn("gallery-danger", Kind::Danger, p, cx).icon(icon(Ico::Trash)).label("Danger"))
            .child(btn("gallery-link", Kind::Link, p, cx).label("Link"))
            .child(
                btn("gallery-icon", Kind::Icon, p, cx)
                    .icon(icon(Ico::Settings))
                    .tooltip("Icon button")
                    .accessibility_label("Icon button"),
            )
    }

    fn fields(&self, p: &Pal, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(u(sp::XL))
            .child(search_box(&self.search, "Filter…", p).w(u(240.)))
            .child(text_box(&self.search, "Text", p).w(u(240.)))
            .child(
                seg("gallery-seg", "Segment", p)
                    .child(seg_btn("gallery-seg-one", "One", true, p, cx))
                    .child(seg_btn("gallery-seg-two", "Two", false, p, cx)),
            )
            .child(check("gallery-check-on", "Checked", true))
            .child(check("gallery-check-off", "Unchecked", false))
            .child(radio("gallery-radio-on", "Selected", true))
            .child(radio("gallery-radio-off", "Not selected", false))
    }

    fn marks(&self, p: &Pal, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(u(sp::XL))
            .child(badge("Plain", Tone::Plain, p))
            .child(badge("OK", Tone::Ok, p))
            .child(badge("Warn", Tone::Warn, p))
            .child(count("12", p))
            .child(tag("Category", 95., p))
            .child(div().text_color(p.muted).child(stat(Ico::Eye, "1.2k")))
            .child(avatar(None, "EM".into(), dim::AVATAR, p))
            .child(avatar(None, "EM".into(), dim::COVER, p))
            .child(step_number(1, true, p))
            .child(step_number(2, false, p))
            .child(small("Small secondary line", p.muted))
            .child(spinner(16., cx))
    }

    fn pieces(&self, p: &Pal, cx: &App) -> Div {
        div()
            .flex()
            .flex_col()
            .gap(u(sp::LG))
            .w(u(560.))
            .child(
                div()
                    .flex()
                    .gap(u(sp::X3))
                    .child(tab("gallery-tab-on", "Installed", "3", true, p))
                    .child(tab("gallery-tab-off", "Repository", spinner(10., cx), false, p)),
            )
            .child(
                div()
                    .flex()
                    .gap(u(sp::XL))
                    .child(switch("gallery-switch-on", "On", true, p))
                    .child(switch("gallery-switch-off", "Off", false, p))
                    .child(switch("gallery-switch-disabled", "Disabled", false, p).opacity(0.4)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .w(u(dim::SIDEBAR))
                    .child(nav_item("gallery-nav-on", Ico::Sliders, "Selected", true, p))
                    .child(nav_item("gallery-nav-off", Ico::Info, "Not selected", false, p)),
            )
            .child(
                panel(p)
                    .child(
                        setting_row("Setting", Some("Subtitle".into()), false, p)
                            .child(switch("gallery-setting-switch", "Setting", true, p)),
                    )
                    .child(setting_row("Last row", None, true, p)),
            )
            .child(
                callout(Ico::ArrowUp, "2 mods have a newer version", p)
                    .child(btn("gallery-callout", Kind::Primary, p, cx).label("Update all")),
            )
    }

    fn states(&self, p: &Pal) -> Div {
        let picture = |badge: Div| {
            div()
                .relative()
                .flex_none()
                .w(u(140.))
                .h(u(64.))
                .rounded(u(radius::MD))
                .bg(p.badge)
                .child(badge)
        };
        div()
            .flex()
            .flex_col()
            .gap(u(sp::LG))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(u(sp::XL))
                    .child(picture(flag(Some(Ico::Check), "Installed", p.flag_ok, p)))
                    .child(picture(flag(None, "18+", p.flag_warn, p)))
                    .child(picture(flag(Some(Ico::Alert), "Failed", p.flag_danger, p))),
            )
            .child(div().w(u(420.)).child(notice(Tone::Warn, "Warning notice", p)))
            .child(div().w(u(420.)).child(notice(Tone::Ok, "Success notice", p)))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(u(sp::XL))
                    .child(div().w(u(240.)).child(progress_track("gallery-progress-30", Some(30.), p)))
                    .child(div().w(u(240.)).child(progress_track("gallery-progress-indeterminate", None, p))),
            )
            .child(panel(p).px(u(sp::LG)).py(u(sp::MD)).child("Panel body"))
            .child(
                panel_slice(true, true, p)
                    .w(u(420.))
                    .px(u(sp::LG))
                    .py(u(sp::MD))
                    .child("panel_slice"),
            )
            .child(empty_state(Ico::Mods, "Nothing here", p).w(u(260.)).h(u(120.)))
    }
}

fn section(title: &'static str, content: impl IntoElement) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(u(sp::MD))
        .child(div().text_size(u(font::LG)).font_weight(FontWeight::SEMIBOLD).child(title))
        .child(content)
}

impl Render for Gallery {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = cx.theme().mode.is_dark();
        let p = theme::pal(dark, false);
        let toggle = btn("gallery-theme", Kind::Default, &p, cx)
            .label(if dark { "Light theme" } else { "Dark theme" })
            .on_click(cx.listener(|_, _, _, cx| {
                let dark = cx.theme().mode.is_dark();
                let zoom = theme::zoom(cx);
                theme::apply(&theme::pal(!dark, false), zoom, cx);
            }));
        let head = div()
            .flex()
            .flex_none()
            .items_center()
            .justify_between()
            .h(u(52.))
            .px(u(sp::PAGE))
            .border_b_1()
            .border_color(p.border)
            .child(div().text_size(u(font::LG)).font_weight(FontWeight::SEMIBOLD).child("Design system"))
            .child(toggle);
        let body = div()
            .flex()
            .flex_col()
            .gap(u(sp::XXL))
            .px(u(sp::PAGE))
            .py(u(sp::XXL))
            .child(section("Colors", self.colors(&p)))
            .child(section("Fonts", self.fonts(&p)))
            .child(section("Spacing", self.spacing(&p)))
            .child(section("Dimensions", self.dimensions(&p)))
            .child(section("Radii", self.radii(&p)))
            .child(section("Icons", self.icons(&p)))
            .child(section("Buttons", self.buttons(&p, cx)))
            .child(section("Fields", self.fields(&p, cx)))
            .child(section("Marks", self.marks(&p, cx)))
            .child(section("Pieces", self.pieces(&p, cx)))
            .child(section("States", self.states(&p)));
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(p.base)
            .text_color(p.fg)
            .text_size(u(font::BASE))
            .line_height(gpui_kit::relative(1.45))
            .child(head)
            .child(div().flex_1().min_h_0().child(div().size_full().overflow_y_scrollbar().id("gallery-body").child(body)))
    }
}
