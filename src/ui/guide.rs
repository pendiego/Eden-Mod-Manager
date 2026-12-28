use gpui_kit::TestSupportExt as _;
use gpui_kit::{
    AnyElement, Context, Div, FontWeight, IntoElement as _, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, Window, div, relative,
};

use super::settings::{page, section_title};
use super::theme::{Pal, dim, font, sp, u};
use super::widgets::{BtnExt as _, Ico, Kind, btn, btn_lg, icon, nav_item, panel, setting_row};
use super::{Tab, View};
use crate::emu::Kind as Emu;
use crate::i18n::K;

impl View {
    pub(crate) fn open_guide(&mut self, cx: &mut Context<Self>) {
        self.tab = Tab::Guide;
        cx.notify();
    }

    pub(crate) fn render_guide(&mut self, p: &Pal, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let compact = self.compact_page(window);
        let nav = [
            ("guide-nav-start", Ico::Flag, K::GuideStart),
            ("guide-nav-trouble", Ico::Wrench, K::GuideTrouble),
            ("guide-nav-smash", Ico::Puzzle, K::GuideSmash),
            ("guide-nav-nsz", Ico::Nsz, K::NszTitle),
        ];
        let nav = nav.into_iter().enumerate().map(|(ix, (id, i, k))| {
            nav_item(id, i, self.t(k), self.guide_section == ix, p)
                .on_click(cx.listener(move |v, _, _, cx| {
                    v.guide_section = ix;
                    v.guide_scroll.scroll_to_top_of_item(ix + usize::from(compact));
                    cx.notify();
                }))
                .test_support()
                .into_any_element()
        });
        let nav: Vec<_> = nav.collect();

        let smash = section(self.t(K::GuideSmash))
            .child(div().text_color(p.muted).child(self.paired(K::DependenciesIntro)))
            .child(self.render_fw_steps(p, cx));
        let intro = if self.emu == Emu::Eden { K::NszIntro } else { K::NszIntroOther };
        let nsz = section(self.t(K::NszTitle)).child(div().text_color(p.muted).child(self.paired(intro)));
        let legal = div().flex_none().text_size(u(font::SM)).text_color(p.muted).child(self.paired(K::SetLegal));

        let sections = vec![
            self.guide_start(p, cx).into_any_element(),
            self.guide_trouble(p, cx).into_any_element(),
            smash.into_any_element(),
            nsz.into_any_element(),
            legal.into_any_element(),
        ];
        page(self.t(K::GuideOpen), nav, "guide-body", &self.guide_scroll, sp::PAGE, sections, compact, p)
    }

    fn guide_start(&self, p: &Pal, cx: &mut Context<Self>) -> Div {
        let steps = [
            (Ico::Gamepad, K::Ob1t, K::G1b),
            (Ico::Update, K::Ob2t, K::Ob2b),
            (Ico::Toggle, K::G3t, K::G3b),
            (Ico::Save, K::G4t, K::G4b),
        ];
        let steps = steps.into_iter().enumerate().map(|(ix, (i, title, body))| {
            panel(p)
                .flex_grow(1.)
                .flex_basis(relative(0.4))
                .min_w(u(240.))
                .flex()
                .flex_col()
                .gap(u(sp::MD))
                .p(u(sp::XL - 1.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(u(sp::LG))
                        .child(icon(i).size(u(dim::ICON_XL)))
                        .child(section_title(format!("{}. {}", ix + 1, self.t(title)))),
                )
                .child(div().text_size(u(font::MD)).line_height(u(20.)).text_color(p.muted).child(self.paired(body)))
        });
        let heading = div()
            .flex()
            .flex_col()
            .flex_grow(1.)
            .flex_basis(u(240.))
            .min_w_0()
            .gap(u(sp::MD))
            .child(div().text_size(u(font::XL)).line_height(u(24.)).font_weight(FontWeight::SEMIBOLD).child(self.paired(K::ObReadyTitle)))
            .child(div().line_height(u(17.)).text_color(p.muted).child(self.paired(K::GuideSub)));
        div()
            .flex()
            .flex_col()
            .flex_none()
            .gap(u(sp::PAGE))
            .child(
                div().flex().flex_wrap().items_center().gap(u(sp::XL)).child(heading).child(
                    btn_lg("guide-replay", Kind::Default, p, cx)
                        .w(u(204.))
                        .label(self.t(K::GuideReplay))
                        .off(self.busy)
                        .on_click(cx.listener(|v, _, window, cx| v.open_onboarding(window, cx))),
                ),
            )
            .child(div().flex().flex_wrap().gap(u(sp::LG)).children(steps))
    }

    fn guide_trouble(&self, p: &Pal, cx: &mut Context<Self>) -> Div {
        let row = |title: K, body: K, last: bool| {
            setting_row(div().w_full().child(self.paired(title)), Some(self.paired(body)), last, p)
                .min_h(u(72.))
                .line_height(relative(1.2))
        };
        let folder = btn("guide-folder", Kind::Default, p, cx)
            .w(u(140.))
            .label(self.t(K::ChooseFolder))
            .off(self.busy)
            .on_click(cx.listener(|v, _, window, cx| v.change_dir(v.emu, window, cx)));
        let catalog = btn("guide-catalog", Kind::Default, p, cx)
            .w(u(140.))
            .label(self.t(K::RefreshCatalog))
            .off(self.busy || self.emu_dir.is_none())
            .on_click(cx.listener(|v, _, window, cx| v.load_catalog(true, window, cx)));
        section(self.t(K::GuideTrouble)).child(
            panel(p)
                .flex()
                .flex_col()
                .child(row(K::T1t, K::T1b, false))
                .child(row(K::T2t, K::T2b, false).child(folder))
                .child(row(K::T3t, K::T3b, false))
                .child(row(K::T4t, K::T4b, true).child(catalog)),
        )
    }
}

fn section(title: String) -> Div {
    div().flex().flex_col().flex_none().gap(u(sp::LG)).child(section_title(title))
}
