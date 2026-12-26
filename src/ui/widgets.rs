//! Peças comuns a todas as telas. Cores vêm de `Pal`; medidas, dos tokens de `theme`.

use std::sync::{Arc, LazyLock};
use std::time::Duration;

use gpui_kit::accesskit::Role;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonCustomVariant, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::radio::Radio;
use gpui_kit::component::spinner::Spinner;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{Disableable as _, Icon, Sizable as _, Size};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    Animation, AnimationExt as _, AnyElement, AnyView, App, Div, ElementId, Entity, FontWeight, Hsla, Image,
    ImageFormat, InteractiveElement as _, IntoElement, ObjectFit, ParentElement as _, SharedString,
    Stateful, StatefulInteractiveElement as _, Styled as _, StyledImage as _, Window,
    div, ease_in_out, img, px, relative,
};

use super::theme::{Pal, clear, dim, font, radius, sp, u, zoom};

// ---------------------------------------------------------------- ícones

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Ico {
    Mods,
    Nsz,
    Search,
    Refresh,
    Folder,
    Plus,
    Chev,
    Play,
    Check,
    X,
    Alert,
    Settings,
    Eye,
    Heart,
    Help,
    Update,
    Trash,
    Save,
}

/// Para os ícones que não vêm no pacote padrão do kit.
macro_rules! stroke {
    ($d:literal) => {
        LazyLock::new(|| {
            Icon::default().data(
                concat!(
                    r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d=""#,
                    $d,
                    r#""/></svg>"#
                )
                .as_bytes(),
            )
        })
    };
}

// `Icon` guarda os bytes num `Arc`: clonar não copia o SVG.
static HELP: LazyLock<Icon> = stroke!("M12 3a9 9 0 1 0 0 18a9 9 0 1 0 0-18z M9.6 9.5a2.5 2.5 0 1 1 3.5 2.3c-.7.4-1.1.9-1.1 1.7 M12 17h.01");
static UPDATE: LazyLock<Icon> = stroke!("M12 4v11 M7 10l5 5 5-5 M5 20h14");
static SAVE: LazyLock<Icon> = stroke!("M4 4h13l3 3v13H4z M8 4v5h8V4 M8 20v-6h8v6");
static TRASH: LazyLock<Icon> = stroke!("M3 6h18 M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6 M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2 M10 11v6 M14 11v6");

/// Ícone com a cor do texto. Fora de botão, dar o tamanho com `.size(u(16.))`; dentro, o botão decide.
pub(crate) fn icon(i: Ico) -> Icon {
    Icon::new(match i {
        Ico::Help => return HELP.clone(),
        Ico::Update => return UPDATE.clone(),
        Ico::Trash => return TRASH.clone(),
        Ico::Save => return SAVE.clone(),
        Ico::Mods => IconName::LayoutDashboard,
        Ico::Nsz => IconName::GalleryVerticalEnd,
        Ico::Search => IconName::Search,
        Ico::Refresh => IconName::RefreshCw,
        Ico::Folder => IconName::Folder,
        Ico::Plus => IconName::Plus,
        Ico::Chev => IconName::ChevronRight,
        Ico::Play => IconName::Play,
        Ico::Check => IconName::Check,
        Ico::X => IconName::Close,
        Ico::Alert => IconName::TriangleAlert,
        Ico::Settings => IconName::Settings,
        Ico::Eye => IconName::Eye,
        Ico::Heart => IconName::Heart,
    })
}

/// Logotipo embutido no exe, para `img(logo())`.
pub(crate) fn logo() -> Arc<Image> {
    static LOGO: LazyLock<Arc<Image>> =
        LazyLock::new(|| Arc::new(Image::from_bytes(ImageFormat::Png, include_bytes!("../../assets/logo.png").to_vec())));
    LOGO.clone()
}

/// Indicador de espera; `size` acompanha o zoom.
pub(crate) fn spinner(size: f32, cx: &App) -> Spinner {
    Spinner::new().with_size(Size::Size(px(size * zoom(cx))))
}

// ---------------------------------------------------------------- botões

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Kind {
    Default,
    Primary,
    Ghost,
    Danger,
    Link,
    /// Só ícone: sempre com `.tooltip(..)` e `.accessibility_label(..)`.
    Icon,
}

/// Botão do app. O rótulo vai em `.label(..)`, o ícone em `.icon(icon(..))`; para desativar, `.off(cond)`.
pub(crate) fn btn(id: impl Into<ElementId>, kind: Kind, p: &Pal, cx: &App) -> Button {
    let (bg, fg, hover, hover_fg) = match kind {
        Kind::Default => (p.ghost, p.fg, p.ghost_hover, p.fg),
        Kind::Primary => (p.primary, p.on_primary, p.primary.opacity(0.9), p.on_primary),
        Kind::Ghost | Kind::Icon => (clear(), p.muted, p.ghost, p.fg),
        Kind::Danger => (clear(), p.danger, p.danger_bg, p.danger),
        Kind::Link => (clear(), p.fg_soft, clear(), p.fg),
    };
    let z = zoom(cx);
    let variant = ButtonCustomVariant::new(cx).foreground(fg).hover(hover).hover_foreground(hover_fg).active(hover);
    // `Size::Size(n)` dá texto de 1rem e ícone de 0,75n: aqui, 14px e 16px.
    let b = Button::new(id)
        .custom(variant)
        .with_size(Size::Size(px(16. / 0.75 * z)))
        .rounded(px(radius::MD * z))
        .bg(bg)
        .text_color(fg);
    match kind {
        Kind::Default | Kind::Ghost | Kind::Danger => b.h(u(dim::CONTROL)).px(u(sp::LG)),
        Kind::Primary => b.h(u(dim::CONTROL)).px(u(sp::XL)).font_weight(FontWeight::SEMIBOLD),
        Kind::Icon => b.size(u(dim::ICON_BTN)),
        Kind::Link => b.small().h(u(18.)).px(px(0.)).underline(),
    }
}

pub(crate) trait BtnExt {
    /// Desativa também com opacidade (o kit só trocaria a cor do texto).
    fn off(self, disabled: bool) -> Self;
}

impl BtnExt for Button {
    fn off(self, disabled: bool) -> Self {
        self.disabled(disabled).when(disabled, |b| b.opacity(0.4))
    }
}

/// Grupo de escolhas; os filhos são `seg_btn`.
pub(crate) fn seg(id: impl Into<ElementId>, label: impl Into<SharedString>, p: &Pal) -> Stateful<Div> {
    div()
        .id(id)
        .role(Role::Group)
        .aria_label(label)
        .flex()
        .flex_none()
        .gap(u(sp::XXS))
        .p(u(sp::XXS))
        .rounded(u(radius::MD))
        .bg(p.input)
        .border_1()
        .border_color(p.border)
}

/// Escolha dentro de `seg`.
pub(crate) fn seg_btn(id: impl Into<ElementId>, label: impl Into<SharedString>, on: bool, p: &Pal, cx: &App) -> Button {
    let fg = if on { p.fg } else { p.muted };
    btn(id, Kind::Ghost, p, cx)
        .small()
        .label(label)
        .toggled(on)
        .rounded(px((radius::MD - sp::XXS) * zoom(cx)))
        .h(u(dim::SEGMENT))
        .px(u(sp::LG))
        .text_size(u(font::SM))
        .font_weight(FontWeight::MEDIUM)
        .text_color(fg)
        .when(on, |b| b.bg(p.sel))
}

// ---------------------------------------------------------------- campos e selos

fn field(p: &Pal) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(u(sp::MD))
        .h(u(dim::CONTROL))
        .px(u(sp::LG))
        .rounded(u(radius::MD))
        .bg(p.input)
        .border_1()
        .border_color(p.border)
        .text_color(p.muted)
}

fn field_input(state: &Entity<InputState>, label: impl Into<SharedString>, p: &Pal) -> Div {
    div().flex_1().min_w_0().text_color(p.fg).child(
        Input::new(state)
            .appearance(false)
            .cleanable(true)
            .aria_label(label)
            .px(px(0.))
            .text_size(u(font::BASE)),
    )
}

/// Campo de busca com lupa e botão de limpar. A largura é de quem chama.
pub(crate) fn search_box(state: &Entity<InputState>, label: impl Into<SharedString>, p: &Pal) -> Div {
    field(p).child(icon(Ico::Search).size(u(dim::ICON))).child(field_input(state, label, p))
}

pub(crate) fn text_box(state: &Entity<InputState>, label: impl Into<SharedString>, p: &Pal) -> Div {
    field(p).child(field_input(state, label, p))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Tone {
    Plain,
    Ok,
    Warn,
}

pub(crate) fn badge(text: impl Into<SharedString>, tone: Tone, p: &Pal) -> Div {
    let (bg, fg) = match tone {
        Tone::Plain => (p.badge, p.fg_soft),
        Tone::Ok => (p.badge_ok, p.fg),
        Tone::Warn => (p.warn_fg.opacity(0.18), p.warn_fg),
    };
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(u(sp::XS))
        .px(u(sp::SM))
        .py(u(sp::XXS))
        .rounded(u(radius::SM))
        .bg(bg)
        .text_color(fg)
        .text_size(u(font::SM))
        .when(tone == Tone::Ok, |d| d.child(icon(Ico::Check).size(u(dim::ICON_SM))))
        .when(tone == Tone::Warn, |d| d.font_weight(FontWeight::SEMIBOLD))
        .child(text.into())
}

/// Contador redondo ao lado dos títulos. Aceita número ou um `spinner`.
pub(crate) fn count(content: impl IntoElement, p: &Pal) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .min_w(u(18.))
        .h(u(18.))
        .px(u(sp::SM))
        .rounded_full()
        .bg(p.badge)
        .text_color(p.fg_soft)
        .text_size(u(font::XS))
        .font_weight(FontWeight::SEMIBOLD)
        .child(content)
}

/// Selo de estado sobre uma imagem.
pub(crate) fn flag(i: Option<Ico>, text: impl Into<SharedString>, bg: Hsla, p: &Pal) -> Div {
    div()
        .absolute()
        .top(u(sp::SM))
        .left(u(sp::SM))
        .flex()
        .items_center()
        .gap(u(sp::XS))
        .px(u(sp::MD))
        .py(u(sp::XS))
        .rounded(u(radius::SM))
        .bg(bg)
        .text_color(p.on_flag)
        .text_size(u(font::XS))
        .font_weight(FontWeight::SEMIBOLD)
        .children(i.map(|i| icon(i).size(u(dim::ICON_SM))))
        .child(text.into())
}

pub(crate) fn tag(text: impl Into<SharedString>, max_w: f32, p: &Pal) -> Div {
    div()
        .max_w(u(max_w))
        .truncate()
        .px(u(sp::SM))
        .rounded(u(radius::SM))
        .bg(p.badge)
        .text_size(u(font::XS))
        .font_weight(FontWeight::MEDIUM)
        .child(text.into())
}

pub(crate) fn stat(i: Ico, text: impl Into<SharedString>) -> Div {
    div()
        .flex()
        .items_center()
        .gap(u(sp::XS))
        .child(icon(i).size(u(dim::ICON_SM)))
        .child(text.into())
}

/// Pedaço de painel: linhas seguidas de uma lista virtual desenham juntas a mesma caixa.
pub(crate) fn panel_slice(first: bool, last: bool, p: &Pal) -> Div {
    div()
        .w_full()
        .bg(p.panel)
        .border_color(p.border)
        .border_l_1()
        .border_r_1()
        .when(first, |d| d.border_t_1().rounded_t(u(radius::LG)))
        .when(last, |d| d.border_b_1().rounded_b(u(radius::LG)))
}

pub(crate) fn panel(p: &Pal) -> Div {
    div().bg(p.panel).border_1().border_color(p.border).rounded(u(radius::LG))
}

/// Faixa de aviso: ícone e texto; botões entram com `.child(..)`. `Tone::Plain` não tem uso aqui.
pub(crate) fn notice(tone: Tone, text: impl IntoElement, p: &Pal) -> Div {
    let ok = tone == Tone::Ok;
    let (bg, border, fg, ico) =
        if ok { (p.ok_bg, p.ok, p.ok, Ico::Check) } else { (p.warn_bg, p.warn_border, p.warn_fg, Ico::Alert) };
    div()
        .flex()
        .items_start()
        .gap(u(sp::MD))
        .px(u(sp::LG))
        .py(u(sp::MD))
        .rounded(u(radius::MD))
        .bg(bg)
        .border_1()
        .border_color(border)
        .text_size(u(font::MD))
        .line_height(relative(1.45))
        .child(icon(ico).size(u(dim::ICON)).mt(u(sp::XXS)).text_color(fg))
        .child(div().flex_1().min_w_0().child(text))
}

/// Barra de progresso; `None` = duração desconhecida (trecho que vai e volta).
pub(crate) fn progress_track(id: impl Into<ElementId>, percent: Option<f32>, p: &Pal) -> Div {
    let fill = div().h_full().bg(p.fg);
    let fill: AnyElement = match percent {
        Some(v) => fill.w(relative((v / 100.).clamp(0., 1.))).into_any_element(),
        None => fill
            .w(relative(0.35))
            .with_animation(id, Animation::new(Duration::from_millis(2400)).repeat(), |d, t| {
                d.ml(relative(0.65 * ease_in_out(1. - (2. * t - 1.).abs())))
            })
            .into_any_element(),
    };
    div().w_full().h(u(sp::XS)).rounded_full().overflow_hidden().bg(p.border).child(fill)
}

pub(crate) fn avatar(cover: Option<Arc<Image>>, initials: String, p: &Pal) -> Div {
    let base = div().flex_none().size(u(dim::AVATAR)).rounded(u(radius::MD));
    match cover {
        Some(cover) => base.child(img(cover).size_full().rounded(u(radius::MD)).object_fit(ObjectFit::Cover)),
        None => base
            .flex()
            .items_center()
            .justify_center()
            .bg(p.badge)
            .text_color(p.fg_soft)
            .text_size(u(font::XS))
            .font_weight(FontWeight::SEMIBOLD)
            .child(initials),
    }
}

/// Quem chama dá o tamanho (`.size_full()`, `.flex_1()`).
pub(crate) fn empty_state(i: Ico, text: impl Into<SharedString>, p: &Pal) -> Div {
    div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(u(sp::MD))
        .text_color(p.muted)
        .child(icon(i).size(u(dim::ICON_LG)).opacity(0.6))
        .child(text.into())
}

pub(crate) fn step_number(n: usize, p: &Pal) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(u(dim::ICON_BTN))
        .rounded_full()
        .bg(p.badge)
        .text_color(p.fg_soft)
        .text_size(u(font::SM))
        .font_weight(FontWeight::SEMIBOLD)
        .child(n.to_string())
}

pub(crate) fn check(id: impl Into<ElementId>, label: impl Into<SharedString>, on: bool) -> Checkbox {
    Checkbox::new(id).large().label(label.into()).checked(on)
}

/// Escolha única; quem chama desmarca as demais.
pub(crate) fn radio(id: impl Into<ElementId>, label: impl Into<SharedString>, on: bool) -> Radio {
    Radio::new(id).large().label(label.into()).checked(on)
}

/// Dica de elemento que não é botão: `.tooltip(tip(texto))` (o elemento precisa de `.id(..)`).
pub(crate) fn tip(text: impl Into<SharedString>) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let text = text.into();
    move |window, cx| Tooltip::new(text.clone()).build(window, cx)
}

pub(crate) fn small(text: impl Into<SharedString>, color: Hsla) -> Div {
    div().text_size(u(font::SM)).text_color(color).child(text.into())
}
