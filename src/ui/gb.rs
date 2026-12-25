//! Visão GameBanana da aba Mods: carga por jogo, filtros, categorias, ranking e cartões.
//! As linhas entram na lista virtual de `mods.rs`.

use std::collections::{HashMap, HashSet};
use std::time::Duration;

use gpui_kit::accesskit::Role;
use gpui_kit::component::Disableable as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    Animation, AnimationExt as _, AnyElement, BoxShadow, Context, Div, FontWeight, InteractiveElement as _, IntoElement,
    ObjectFit, ParentElement as _, StatefulInteractiveElement as _, Styled as _, StyledImage as _, Window, div, img,
    point, px, relative,
};

use super::model::{self, GbFilter, Sort};
use super::mods::{GbStatusKind, Pane, Row, panel_head, panel_text};
use super::theme::{Pal, rgba, u};
use super::widgets::{
    BtnExt as _, Ico, Kind, btn, count, icon, panel_slice, progress_track, seg, seg_btn, spinner, tip,
};
use super::{View, back, confirm};
use crate::gamebanana::{self, GbMod, GbMore};
use crate::i18n::{self, K};
use crate::{app, install};

/// Cartões mostrados de início e a cada "Mostrar mais".
const PAGE: usize = 50;
const SKELETONS: usize = 12;

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) enum GbStatus {
    #[default]
    Loading,
    Ok,
    NotFound,
    /// Erro cru, em português.
    Error(String),
}

#[derive(Default)]
pub(crate) struct GbState {
    /// Número do pedido mais recente (`request_id` do backend).
    pub(crate) seq: u64,
    /// Jogo a que `mods` pertence.
    pub(crate) tid: String,
    pub(crate) status: GbStatus,
    pub(crate) mods: Vec<GbMod>,
    /// `hide_nsfw` é copiado de `prefs` ao filtrar; a preferência é a fonte.
    pub(crate) filter: GbFilter,
    /// Posição de cada mod no ranking de downloads, por TID.
    pub(crate) ranks: HashMap<String, HashMap<String, usize>>,
    /// Ranking sendo buscado, ou que falhou; clicar de novo em "Mais baixados" tenta outra vez.
    ranks_tried: HashSet<String>,
    /// Lote de "Todos" que chegou antes da resposta do próprio pedido.
    early: Option<Vec<GbMod>>,
    /// Posições em `mods` que passam nos filtros, em ordem.
    visible: Vec<usize>,
    categories: Vec<String>,
    counts: HashMap<String, usize>,
    /// Quantos de `visible` a tela mostra.
    shown: usize,
}

#[cfg(all(test, feature = "driver"))]
impl GbState {
    pub(super) fn show_first_page(&mut self) {
        self.shown = PAGE;
    }
    pub(super) fn visible_len(&self) -> usize {
        self.visible.len()
    }
}

fn first_page() -> usize {
    #[cfg(feature = "trace")]
    if std::env::var_os("SPIKE_ALL").is_some() {
        return usize::MAX;
    }
    PAGE
}

/// Contorno de foco que não ocupa espaço no cartão.
fn ring(p: &Pal) -> BoxShadow {
    BoxShadow {
        color: p.focus,
        offset: point(px(0.), px(0.)),
        blur_radius: px(0.),
        spread_radius: px(2.),
        inset: false,
    }
}

/// Marca o primeiro desenho dos cartões para o medidor.
#[cfg(feature = "trace")]
fn mark_cards() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        crate::trace::mark("cards");
        if let Some(path) = std::env::var_os("SPIKE_TRACE") {
            crate::trace::flush_marks(path.as_ref());
        }
    });
}

impl View {
    /// `loadGb`: busca os mods do jogo aberto; `fresh` ignora o cache.
    pub(super) fn load_gb(&mut self, fresh: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(game) = self.selected_game() else { return };
        let (tid, name) = (game.tid.clone(), game.name.clone().filter(|n| !n.is_empty()));
        let all = self.prefs.gb_all;
        let gb = &mut self.gb;
        gb.seq += 1;
        gb.tid = tid.clone();
        gb.early = None;
        gb.mods = Vec::new();
        gb.shown = first_page();
        gb.status = if name.is_some() { GbStatus::Loading } else { GbStatus::NotFound };
        let seq = gb.seq;
        self.gb_changed(cx);
        self.ensure_ranks(cx);
        let Some(name) = name else { return };
        let job = app::gamebanana_mods(self.app.clone(), tid, name, all, fresh, seq);
        cx.spawn_in(window, async move |this, cx| {
            let answer = back(job).await;
            this.update(cx, |v, cx| {
                if v.gb.seq != seq {
                    return;
                }
                let early = v.gb.early.take();
                match answer {
                    Ok(r) => {
                        v.gb.status = if r.found { GbStatus::Ok } else { GbStatus::NotFound };
                        v.gb.mods = early.unwrap_or(r.mods);
                    }
                    Err(e) => v.gb.status = GbStatus::Error(e),
                }
                v.gb_changed(cx);
            })
            .ok();
        })
        .detach();
    }

    /// Evento `GbMore`: a lista de "Todos" até aqui. Só vale para o pedido, o jogo e o modo atuais.
    pub(crate) fn on_gb_more(&mut self, more: GbMore, _window: &mut Window, cx: &mut Context<Self>) {
        let current = more.request_id == self.gb.seq
            && self.mods.selected.as_deref() == Some(more.tid.as_str())
            && more.all == self.prefs.gb_all;
        if !current {
            return;
        }
        if self.gb.status == GbStatus::Loading {
            self.gb.early = Some(more.mods);
        } else {
            self.gb.mods = more.mods;
            self.gb_changed(cx);
        }
    }

    /// Refaz lista visível, contagens e linhas depois que filtro, preferência ou dados mudam.
    pub(crate) fn gb_changed(&mut self, cx: &mut Context<Self>) {
        let gb = &mut self.gb;
        gb.filter.hide_nsfw = self.prefs.hide_nsfw;
        if gb.status == GbStatus::Ok {
            let none = HashMap::new();
            gb.visible = model::visible(&gb.mods, &gb.filter, gb.ranks.get(&gb.tid).unwrap_or(&none));
            (gb.categories, gb.counts) = model::category_counts(&gb.mods, &gb.filter);
        } else {
            gb.visible.clear();
            gb.categories.clear();
            gb.counts.clear();
        }
        self.mods.stale = true;
        cx.notify();
    }

    pub(super) fn set_gb_sort(&mut self, sort: Sort, cx: &mut Context<Self>) {
        self.gb.filter.sort = sort;
        if sort == Sort::Downloads && !self.gb.ranks.contains_key(&self.gb.tid) {
            self.gb.ranks_tried.remove(&self.gb.tid);
        }
        self.gb_changed(cx);
        self.ensure_ranks(cx);
    }

    /// Busca o ranking de downloads do jogo aberto quando essa ordem está em uso.
    pub(super) fn ensure_ranks(&mut self, cx: &mut Context<Self>) {
        if self.mods.pane != Pane::Gb || self.gb.filter.sort != Sort::Downloads {
            return;
        }
        let Some(game) = self.selected_game() else { return };
        let (tid, Some(name)) = (game.tid.clone(), game.name.clone()) else { return };
        if self.gb.ranks.contains_key(&tid) || !self.gb.ranks_tried.insert(tid.clone()) {
            return;
        }
        cx.spawn(async move |this, cx| {
            let ids = back(async move { gamebanana::top_downloads(&name).await }).await;
            this.update(cx, |v, cx| {
                match ids {
                    // gravado sob o TID do pedido: trocar de jogo no meio não mistura rankings
                    Ok(ids) => {
                        let ranks = ids.iter().enumerate().map(|(i, id)| (id.to_string(), i)).collect();
                        v.gb.ranks.insert(tid, ranks);
                    }
                    Err(e) => v.error = Some(e),
                }
                v.gb_changed(cx);
            })
            .ok();
        })
        .detach();
    }

    fn set_gb_all(&mut self, on: bool, window: &mut Window, cx: &mut Context<Self>) {
        if on == self.prefs.gb_all {
            return;
        }
        self.prefs.gb_all = on;
        self.gb.filter.category = "all".into();
        self.save_prefs(cx);
        self.load_gb(false, window, cx);
    }

    /// Liga ou desliga o filtro NSFW; desligar pede confirmação. Usado no filtro e em Configurações.
    pub(crate) fn toggle_nsfw(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.prefs.hide_nsfw {
            self.set_hide_nsfw(true, cx);
            return;
        }
        let [title, detail, ok, cancel] =
            [K::ConfirmNsfwTitle, K::ConfirmNsfwShow, K::ConfirmNsfwOk, K::Cancel].map(|k| self.t(k));
        cx.spawn_in(window, async move |this, cx| {
            if confirm(cx, &title, &detail, &ok, &cancel).await {
                this.update(cx, |v, cx| v.set_hide_nsfw(false, cx)).ok();
            }
        })
        .detach();
    }

    fn set_hide_nsfw(&mut self, on: bool, cx: &mut Context<Self>) {
        self.prefs.hide_nsfw = on;
        self.save_prefs(cx);
        self.gb_changed(cx);
    }

    // ------------------------------------------------------------ desenho

    /// Linhas do painel do GameBanana.
    pub(super) fn gb_rows(&self, cols: usize, rows: &mut Vec<Row>) {
        let gb = &self.gb;
        rows.extend([Row::GbHead, Row::GbNotice]);
        if gb.categories.len() > 1 || gb.filter.category != "all" {
            rows.push(Row::GbCats(gb.categories.clone()));
        }
        let status = match gb.status {
            GbStatus::Loading => GbStatusKind::Loading,
            GbStatus::Error(_) => GbStatusKind::Error,
            GbStatus::NotFound => GbStatusKind::NotFound,
            GbStatus::Ok if gb.visible.is_empty() => GbStatusKind::Empty,
            GbStatus::Ok => {
                let shown = gb.visible.len().min(gb.shown);
                rows.extend((0..shown.div_ceil(cols)).map(|row| Row::GbCards { row, cols }));
                rows.push(Row::GbMore(gb.visible.len() > shown));
                return;
            }
        };
        rows.push(Row::GbStatus(status));
    }

    pub(super) fn render_gb_head(&self, p: &Pal, cx: &mut Context<Self>) -> Div {
        let mode = |id, k, on: bool| {
            seg_btn(id, self.t(k), self.prefs.gb_all == on, p, cx)
                .px(u(10.))
                .on_click(cx.listener(move |v, _, window, cx| v.set_gb_all(on, window, cx)))
        };
        panel_slice(true, false, p).child(
            panel_head(p)
                .child("GameBanana")
                .when(self.gb.status == GbStatus::Ok, |d| d.child(count(self.gb.visible.len().to_string(), p)))
                .child(div().flex_1())
                .child(
                    seg("gb-mode", self.t(K::GbMode), p)
                        .child(mode("gb-curated", K::GbCurated, false))
                        .child(mode("gb-all", K::GbAll, true)),
                ),
        )
    }

    pub(super) fn render_gb_cats(&self, names: &[String], p: &Pal, cx: &mut Context<Self>) -> Div {
        let current = self.gb.filter.category.as_str();
        let cat = |ix: usize, label: String, key: &str| {
            let n = self.gb.counts.get(key).copied().unwrap_or(0);
            let key = key.to_string();
            seg_btn(("cat", ix), label, current == key, p, cx).child(count(n.to_string(), p).opacity(0.7)).on_click(
                cx.listener(move |v, _, _, cx| {
                    v.gb.filter.category = key.clone();
                    v.gb_changed(cx);
                }),
            )
        };
        panel_slice(false, false, p).child(
            div().flex().px(u(14.)).pt(u(12.)).child(
                seg("gb-cats", self.t(K::GbCategories), p)
                    .flex_shrink(1.)
                    .min_w_0()
                    .flex_wrap()
                    .child(cat(0, self.t(K::CatAll), "all"))
                    .children(names.iter().enumerate().map(|(i, name)| cat(i + 1, name.clone(), name))),
            ),
        )
    }

    pub(super) fn render_gb_status(&self, kind: GbStatusKind, cols: usize, p: &Pal, cx: &mut Context<Self>) -> Div {
        let line = |text: String| panel_text(text, p).flex().flex_wrap().items_center().gap(u(8.));
        let body: AnyElement = match kind {
            GbStatusKind::Loading => {
                let text = self.t(if self.prefs.gb_all { K::GbLoadingAll } else { K::GbLoading });
                let cards = (0..SKELETONS.div_ceil(cols)).map(|row| {
                    let slots = row * cols..(row + 1) * cols;
                    div().flex().gap(u(14.)).children(slots.map(|n| {
                        div()
                            .flex_1()
                            .h(u(238.))
                            .rounded(u(10.))
                            .when(n < SKELETONS, |d| d.bg(p.ghost))
                    }))
                });
                div()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(u(8.))
                            .px(u(16.))
                            .py(u(14.))
                            .text_color(p.muted)
                            .child(spinner(12., cx))
                            .child(text),
                    )
                    .child(
                        div().flex().flex_col().gap(u(14.)).p(u(14.)).children(cards).with_animation(
                            "gb-skeleton",
                            Animation::new(Duration::from_millis(1200)).repeat(),
                            |d, t| d.opacity(1. - 0.55 * (1. - (2. * t - 1.).abs())),
                        ),
                    )
                    .into_any_element()
            }
            GbStatusKind::Error => {
                let text = match &self.gb.status {
                    GbStatus::Error(e) => i18n::tr_err(self.lang, e),
                    _ => String::new(),
                };
                line(text)
                    .child(
                        btn("gb-retry", Kind::Link, p, cx)
                            .label(self.t(K::Retry))
                            .on_click(cx.listener(|v, _, window, cx| v.load_gb(false, window, cx))),
                    )
                    .into_any_element()
            }
            GbStatusKind::NotFound => {
                let name = self.selected_game().and_then(|g| g.name.as_deref()).unwrap_or("");
                let url =
                    format!("https://gamebanana.com/search?_sSearchString={}", install::encode_segment(name));
                line(self.t(K::GbNotFound))
                    .child(
                        btn("gb-search", Kind::Link, p, cx)
                            .label(self.t(K::GbSearchSite))
                            .on_click(move |_, _, cx| cx.open_url(&url)),
                    )
                    .into_any_element()
            }
            GbStatusKind::Empty => {
                let f = &self.gb.filter;
                let k = if !f.search.trim().is_empty() || f.category != "all" {
                    K::NothingMatches
                } else if self.prefs.gb_all {
                    K::GbEmptyAll
                } else {
                    K::GbEmptyCurated
                };
                panel_text(self.t(k), p).into_any_element()
            }
        };
        panel_slice(false, true, p).child(body)
    }

    pub(super) fn render_gb_more(&self, more: bool, p: &Pal, cx: &mut Context<Self>) -> Div {
        let left = self.gb.visible.len().saturating_sub(self.gb.shown).to_string();
        panel_slice(false, true, p).flex().justify_center().pt(u(14.)).when(more, |d| {
            d.pt(u(8.)).pb(u(12.)).child(
                btn("gb-more", Kind::Ghost, p, cx).label(self.tv(K::ShowMore, &[("n", &left)])).on_click(
                    cx.listener(|v, _, _, cx| {
                        v.gb.shown = v.gb.shown.saturating_add(PAGE);
                        v.mods.stale = true;
                        cx.notify();
                    }),
                ),
            )
        })
    }

    pub(super) fn render_gb_cards(&self, row: usize, cols: usize, p: &Pal, cx: &mut Context<Self>) -> Div {
        #[cfg(feature = "trace")]
        mark_cards();
        let shown = &self.gb.visible[..self.gb.visible.len().min(self.gb.shown)];
        panel_slice(false, false, p).flex().gap(u(14.)).px(u(14.)).pt(u(14.)).children((0..cols).map(|col| {
            match shown.get(row * cols + col) {
                Some(&i) => self.render_card(col, &self.gb.mods[i], p, cx),
                None => div().flex_1().min_w_0().into_any_element(),
            }
        }))
    }

    /// Cartão: a parte de cima abre o popup; o botão instala.
    fn render_card(&self, col: usize, m: &GbMod, p: &Pal, cx: &Context<Self>) -> AnyElement {
        let id = m.entry.id.as_str();
        let installed = self.is_installed(id);
        let working = self.busy && self.mods.installing_id.as_deref() == Some(id);
        let failed = !self.busy && self.mods.failed_id.as_deref() == Some(id);

        let flag = |ico: Option<Ico>, text: String, bg: u32, border: u32| {
            div()
                .absolute()
                .top(u(6.))
                .left(u(6.))
                .flex()
                .items_center()
                .gap(u(4.))
                .px(u(8.))
                .py(u(3.))
                .rounded(u(6.))
                .bg(rgba(bg, 1.))
                .border_1()
                .border_color(rgba(border, 1.))
                .text_color(rgba(0xffffff, 1.))
                .text_size(u(11.))
                .font_weight(FontWeight::SEMIBOLD)
                .children(ico.map(|i| icon(i).size(u(12.))))
                .child(text)
        };
        let flag = if failed {
            Some(flag(Some(Ico::Alert), self.t(K::GbFailed), 0xb91c1c, 0xef4444))
        } else if installed {
            Some(flag(Some(Ico::Check), self.t(K::GbInstalled), 0x15803d, 0x22c55e))
        } else {
            m.nsfw.then(|| flag(None, "18+".into(), 0xb45309, 0xf59e0b))
        };
        let picture = div()
            .relative()
            .w_full()
            .aspect_ratio(16. / 9.)
            .overflow_hidden()
            .rounded_t(u(10.))
            .bg(p.badge)
            .children(m.thumb.clone().map(|url| {
                img(url)
                    .image_cache(&self.thumbs)
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .rounded_t(u(10.))
                    .object_fit(ObjectFit::Cover)
            }))
            .children(flag)
            .when(working, |d| {
                let percent = self.progress.and_then(|d| d.percent());
                d.child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .bottom_0()
                        .bg(rgba(0, 0.4))
                        .child(progress_track("bar", percent, p)),
                )
            });

        let stat = |i: Ico, n: u32| {
            div()
                .flex()
                .items_center()
                .gap(u(3.))
                .child(icon(i).size(u(12.)))
                .child(model::compact(n as u64, self.lang))
        };
        let meta = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(u(8.))
            .mx(u(10.))
            .mt(u(4.))
            .mb(u(8.))
            .h(u(18.))
            .text_size(u(12.))
            .text_color(p.muted)
            .child(div().min_w_0().children(m.category.clone().map(|c| {
                div()
                    .max_w(u(95.))
                    .truncate()
                    .px(u(5.))
                    .rounded(u(4.))
                    .bg(p.badge)
                    .text_size(u(11.))
                    .font_weight(FontWeight::MEDIUM)
                    .child(c)
            })))
            .child(
                div()
                    .flex()
                    .flex_none()
                    .gap(u(8.))
                    .child(stat(Ico::Eye, m.views).id("views").tooltip(tip(self.t(K::GbViews))))
                    .child(stat(Ico::Heart, m.likes)),
            );

        let star = if m.featured { "★ " } else { "" };
        let (focus, open_id) = (ring(p), id.to_string());
        let main = div()
            .id("open")
            .role(Role::Button)
            .aria_label(m.entry.name.clone())
            .tab_index(0)
            .cursor_pointer()
            .rounded_t(u(10.))
            .focus_visible(|s| s.shadow(vec![focus]))
            .tooltip(tip(m.entry.name.clone()))
            .on_click(cx.listener(move |v, _, window, cx| {
                if let Some(m) = v.gb.mods.iter().find(|m| m.entry.id == open_id).cloned() {
                    v.open_gb_mod(m, window, cx);
                }
            }))
            .child(picture)
            .child(
                div()
                    .mx(u(10.))
                    .mt(u(8.))
                    .h(u(36.4))
                    .line_height(relative(1.3))
                    .line_clamp(2)
                    .text_ellipsis()
                    .font_weight(FontWeight::MEDIUM)
                    .child(format!("{star}{}", m.entry.name)),
            )
            .child(meta);

        let label = if working {
            K::GbInstalling
        } else if failed {
            K::Retry
        } else if installed {
            K::GbInstalled
        } else {
            K::Install
        };
        let install_id = id.to_string();
        let button = btn("install", Kind::Default, p, cx)
            .label(self.t(label))
            .when(working, |b| b.icon(spinner(12., cx)))
            .when(installed && !working, |b| b.icon(icon(Ico::Check)))
            .map(|b| if installed { b.disabled(true).opacity(0.9).text_color(p.ok) } else { b.off(self.busy) })
            .on_click(cx.listener(move |v, _, window, cx| {
                if let Some(m) = v.gb.mods.iter().find(|m| m.entry.id == install_id) {
                    let (entry, nsfw) = (m.entry.clone(), m.nsfw);
                    v.install(entry, nsfw, None, window, cx);
                }
            }));

        let (hover, shadow) = (p.ghost_hover, p.shadow());
        let outline = if working { Some(p.accent) } else { failed.then_some(p.danger) };
        div()
            .id(("card", col))
            .relative()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .rounded(u(10.))
            .bg(p.ghost)
            .hover(move |s| s.bg(hover).shadow(shadow))
            .child(main)
            .child(div().flex_1())
            .child(div().flex().flex_col().mx(u(10.)).mb(u(10.)).child(button))
            .children(outline.map(|c| {
                div().absolute().top_0().left_0().size_full().rounded(u(10.)).border_2().border_color(c)
            }))
            .into_any_element()
    }
}
