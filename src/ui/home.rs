//! Início: a tela sem jogo aberto. Atualizações pendentes e a grade dos jogos.

use gpui_kit::accesskit::Role;
use gpui_kit::{
    AnyElement, Context, Div, FontWeight, InteractiveElement as _, IntoElement as _, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, div,
};

use super::View;
use super::model;
use super::theme::{Pal, dim, font, radius, sp, u};
use super::widgets::{BtnExt as _, Ico, Kind, avatar, btn, icon, panel, tip};
use crate::emu::Game;
use crate::i18n::K;

impl View {
    pub(crate) fn render_home(&self, p: &Pal, cx: &mut Context<Self>) -> AnyElement {
        let games = &self.mods.games;
        if games.is_empty() {
            return div().p(u(sp::PAGE)).text_color(p.muted).child(self.t(K::NoGames)).into_any_element();
        }
        let installed = games.iter().filter_map(|g| self.mods.counts.get(&g.tid)).sum();
        let sub = self.tv(
            K::HomeSub,
            &[
                ("games", &self.count_text(games.len(), None, K::Games1, K::GamesN)),
                (
                    "mods",
                    &self.count_text(installed, Some(K::ModsInstalled0), K::ModsInstalled1, K::ModsInstalledN),
                ),
            ],
        );
        let cards: Vec<AnyElement> = games.iter().enumerate().map(|(ix, g)| self.home_card(ix, g, p, cx)).collect();
        div()
            .id("home")
            .size_full()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(u(sp::X3))
            .p(u(sp::PAGE))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_none()
                    .gap(u(sp::MD))
                    .line_height(gpui_kit::relative(1.2))
                    .child(div().text_size(u(font::XL)).font_weight(FontWeight::SEMIBOLD).child(self.t(K::Home)))
                    .child(div().text_size(u(font::MD)).text_color(p.muted).child(sub)),
            )
            .children(self.home_updates(p, cx))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_none()
                    .gap(u(sp::LG))
                    .child(div().line_height(u(17.)).font_weight(FontWeight::SEMIBOLD).child(self.t(K::YourGames)))
                    .child(div().flex().flex_wrap().gap(u(sp::LG)).children(cards)),
            )
            .into_any_element()
    }

    /// Painel das atualizações de todos os jogos; some quando não há nenhuma.
    fn home_updates(&self, p: &Pal, cx: &mut Context<Self>) -> Option<Div> {
        if self.mods.updates.is_empty() {
            return None;
        }
        let head = div()
            .flex()
            .items_center()
            .gap(u(sp::MD))
            .min_h(u(56.))
            .px(u(sp::XL))
            .child(icon(Ico::ArrowUp).size(u(dim::ICON_NAV)).text_color(p.warn_fg))
            .child(div().flex_1().min_w_0().font_weight(FontWeight::SEMIBOLD).child(self.t(K::AvailableUpdates)))
            .child(
                btn("home-update-all", Kind::Primary, p, cx)
                    .label(self.t(K::UpdateAll))
                    .off(self.busy)
                    .on_click(cx.listener(|v, _, window, cx| {
                        let mut jobs: Vec<(String, Vec<String>)> = Vec::new();
                        for u in &v.mods.updates {
                            match jobs.iter_mut().find(|(tid, _)| *tid == u.tid) {
                                Some((_, folders)) => folders.push(u.folder.clone()),
                                None => jobs.push((u.tid.clone(), vec![u.folder.clone()])),
                            }
                        }
                        v.run_updates(jobs, window, cx);
                    })),
            );
        let rows = self.mods.updates.iter().enumerate().map(|(n, update)| {
            let game = self.mods.games.iter().find(|g| g.tid == update.tid);
            let game = game.and_then(|g| g.name.as_ref()).unwrap_or(&update.tid).clone();
            let (tid, folder, key) = (update.tid.clone(), update.folder.clone(), update.root_key.clone());
            div()
                .flex()
                .items_center()
                .gap(u(sp::LG))
                .h(u(56.))
                .px(u(sp::XL))
                .border_t_1()
                .border_color(p.border_soft)
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(u(sp::XS))
                        .child(div().truncate().font_weight(FontWeight::MEDIUM).child(update.folder.clone()))
                        .child(div().truncate().text_size(u(font::SM)).text_color(p.muted).child(game)),
                )
                .child(
                    btn(("home-update", n), Kind::Warn, p, cx).label(self.t(K::UpdateMod)).off(self.busy).on_click(
                        cx.listener(move |v, _, window, cx| {
                            v.update_mod(tid.clone(), folder.clone(), key.clone(), window, cx)
                        }),
                    ),
                )
        });
        Some(panel(p).flex().flex_col().flex_none().child(head).children(rows))
    }

    fn home_card(&self, ix: usize, g: &Game, p: &Pal, cx: &mut Context<Self>) -> AnyElement {
        let name = g.name.as_ref().unwrap_or(&g.tid).clone();
        let mods = self.count_text(self.mods.counts.get(&g.tid).copied().unwrap_or(0), Some(K::Mods0), K::Mods1, K::ModsN);
        let updates = self.mods.updates.iter().filter(|u| u.tid == g.tid).count();
        let sub = if updates > 0 {
            format!("{mods} · {}", self.count_text(updates, None, K::Updates1, K::UpdatesN))
        } else {
            mods
        };
        let (hover, focus, tid) = (p.ghost, p.focus, g.tid.clone());
        div()
            .id(("home-game", ix))
            .role(Role::Button)
            .aria_label(name.clone())
            .tab_index(0)
            .flex()
            .flex_col()
            .flex_none()
            .gap(u(sp::MD))
            .w(u(158.))
            .h(u(220.))
            .p(u(sp::LG - 1.))
            .rounded(u(radius::LG))
            .bg(p.panel)
            .border_1()
            .border_color(p.border)
            .cursor_pointer()
            .hover(move |s| s.bg(hover))
            .focus_visible(move |s| s.border_color(focus))
            .tooltip(tip(name.clone()))
            .on_click(cx.listener(move |v, _, window, cx| v.select_game(tid.clone(), window, cx)))
            .child(avatar(
                self.mods.covers.get(&g.tid.to_lowercase()).cloned(),
                model::initials(&name),
                // largura do cartão menos margens e bordas
                134.,
                p,
            ))
            .child(
                div()
                    .text_size(u(font::MD))
                    .line_height(u(17.))
                    .font_weight(FontWeight::MEDIUM)
                    .line_clamp(2)
                    .text_ellipsis()
                    .child(name),
            )
            .child(
                div()
                    .truncate()
                    .text_size(u(font::XS))
                    .text_color(if updates > 0 { p.warn_fg } else { p.muted })
                    .child(sub),
            )
            .test_support()
            .into_any_element()
    }
}
