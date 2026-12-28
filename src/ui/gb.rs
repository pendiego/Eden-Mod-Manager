//! Visão GameBanana da aba Mods: carga por jogo, filtros, categorias, ranking e cartões.
//! As linhas entram na lista virtual de `mods.rs`.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::accesskit::Role;
use gpui_kit::component::Disableable as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    Animation, AnimationExt as _, AnyElement, ClickEvent, Context, Div, FontWeight, InteractiveElement as _,
    IntoElement, ObjectFit, ParentElement as _, StatefulInteractiveElement as _, Styled as _, StyledImage as _,
    TestSupportExt as _, Window, div, img, px,
};

use super::model::{self, GbFilter, Sort};
use super::mods::{GbStatusKind, Pane, Row, panel_text};
use super::theme::{Pal, dim, font, radius, sp, u};
use super::widgets::{
    BtnExt as _, Ico, Kind, btn, flag, icon, panel, progress_track, search_box, spinner, stat, switch, tip,
};
use super::{MenuItem, Pick, View, back, confirm};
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
    /// Busca os mods do jogo aberto; `fresh` ignora o cache.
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
    pub(crate) fn on_gb_more(&mut self, more: GbMore, cx: &mut Context<Self>) {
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

    pub(super) fn gb_rows(&self, cols: usize, rows: &mut Vec<Row>) {
        let gb = &self.gb;
        rows.push(Row::GbNotice);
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

    pub(super) fn render_gb_notice(&self, p: &Pal) -> Div {
        div()
            .flex()
            .items_center()
            .gap(u(sp::MD))
            .child(icon(Ico::Alert).size(u(dim::ICON_MD)).text_color(p.warn_fg))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_size(u(font::SM))
                    .line_height(u(14.))
                    .text_color(p.muted)
                    .child(self.paired(K::GbWarnLine)),
            )
    }

    pub(super) fn gb_toolbar(&self, bar: Div, p: &Pal, cx: &mut Context<Self>) -> Div {
        let f = &self.gb.filter;
        let cats: Vec<MenuItem> = std::iter::once((self.t(K::CatAll), "all".to_string()))
            .chain(self.gb.categories.iter().map(|c| (c.clone(), c.clone())))
            .map(|(name, key)| {
                let label = match self.gb.counts.get(&key) {
                    Some(n) => format!("{name} ({n})"),
                    None => name,
                };
                let on = f.category == key;
                let pick: Pick = Rc::new(move |v, _, cx| {
                    v.gb.filter.category = key.clone();
                    v.gb_changed(cx);
                });
                (label, on, pick)
            })
            .collect();
        let cat = if f.category == "all" { self.t(K::CatAll) } else { f.category.clone() };

        let sorts = [
            (Sort::Likes, K::GbSortLikes),
            (Sort::Newest, K::GbSortNewest),
            (Sort::Views, K::GbSortViews),
            (Sort::Downloads, K::GbSortDownloads),
            (Sort::Name, K::GbSortName),
        ];
        let sort_label = sorts.iter().find(|(s, _)| *s == f.sort).map_or(K::GbSortLikes, |(_, k)| *k);
        let sorts: Vec<MenuItem> = sorts
            .into_iter()
            .map(|(sort, k)| {
                let pick: Pick = Rc::new(move |v, _, cx| v.set_gb_sort(sort, cx));
                (self.t(k), f.sort == sort, pick)
            })
            .collect();

        let modes: Vec<MenuItem> = [(false, K::GbCurated), (true, K::GbAll)]
            .into_iter()
            .map(|(all, k)| {
                let pick: Pick = Rc::new(move |v, window, cx| v.set_gb_all(all, window, cx));
                (self.t(k), self.prefs.gb_all == all, pick)
            })
            .collect();
        let mode = self.t(if self.prefs.gb_all { K::GbAll } else { K::GbCurated });

        let featured_on = f.featured;
        let featured = self.t(K::GbFeaturedOnly);
        let nsfw = self.t(K::FilterNsfw);
        let sort_width = match f.sort {
            Sort::Views | Sort::Downloads => 164.,
            _ => 124.,
        };
        bar.child(search_box(&self.mods.search, self.t(K::FilterMods), p).flex_none().w(u(300.)))
            .child(self.select("gb-cats", cat, cats, 144., p, cx))
            .child(self.select("sort", self.t(sort_label), sorts, sort_width, p, cx))
            .child(self.select("gb-mode", mode, modes, 94., p, cx))
            .child(
                btn("featured", Kind::Outline, p, cx)
                    .w(u(104.))
                    .px(u(sp::MD))
                    .lead(Ico::Star)
                    .accessibility_label(featured.clone())
                    .child(div().text_size(u(font::MD)).child(featured))
                    .toggled(featured_on)
                    .when(featured_on, |b| b.bg(p.sel))
                    .tooltip(self.t(K::GbFeaturedOnlyTip))
                    .on_click(cx.listener(|v, _, _, cx| {
                        v.gb.filter.featured = !v.gb.filter.featured;
                        v.gb_changed(cx);
                    })),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(u(sp::MD))
                    .w(u(120.))
                    .child(
                        switch("nsfw", nsfw.clone(), self.prefs.hide_nsfw, p)
                            .tooltip(tip(self.t(K::FilterNsfwTip)))
                            .on_click(cx.listener(|v, _, window, cx| v.toggle_nsfw(window, cx)))
                            .test_support(),
                    )
                    .child(div().text_size(u(font::MD)).text_color(p.fg_soft).child(nsfw)),
            )
    }

    pub(super) fn render_gb_status(&self, kind: GbStatusKind, cols: usize, p: &Pal, cx: &mut Context<Self>) -> Div {
        // `max_w_full`: o endereço no erro de rede não tem espaços e passaria do painel
        let line = |text: Div| panel_text(div().max_w_full().child(text), p).flex().flex_wrap().items_center().gap(u(sp::MD));
        let body: AnyElement = match kind {
            GbStatusKind::Loading => {
                let text = self.paired(if self.prefs.gb_all { K::GbLoadingAll } else { K::GbLoading });
                let cards = (0..SKELETONS.div_ceil(cols)).map(|row| {
                    let slots = row * cols..(row + 1) * cols;
                    div().flex().gap(u(sp::XL)).children(slots.map(|n| {
                        div()
                            .flex_1()
                            .h(u(260.))
                            .rounded(u(radius::LG))
                            .when(n < SKELETONS, |d| d.bg(p.ghost))
                    }))
                });
                div()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(u(sp::MD))
                            .px(u(sp::XL))
                            .py(u(sp::LG))
                            .text_color(p.muted)
                            .child(spinner(12., cx))
                            .child(text),
                    )
                    .child(
                        div().flex().flex_col().gap(u(sp::LG)).p(u(sp::XL)).children(cards).with_animation(
                            "gb-skeleton",
                            Animation::new(Duration::from_millis(1200)).repeat(),
                            |d, t| d.opacity(1. - 0.55 * (1. - (2. * t - 1.).abs())),
                        ),
                    )
                    .into_any_element()
            }
            GbStatusKind::Error => {
                let text = self.bilingual(|lang| match &self.gb.status {
                    GbStatus::Error(e) => i18n::tr_err(lang, e),
                    _ => String::new(),
                });
                line(text)
                    .child(
                        btn("gb-retry", Kind::Link, p, cx)
                            .w(u(88.))
                            .label(self.t(K::Retry))
                            .on_click(cx.listener(|v, _, window, cx| v.load_gb(false, window, cx))),
                    )
                    .into_any_element()
            }
            GbStatusKind::NotFound => {
                let name = self.selected_game().and_then(|g| g.name.as_deref()).unwrap_or("");
                let url =
                    format!("https://gamebanana.com/search?_sSearchString={}", install::encode_segment(name));
                line(self.paired(K::GbNotFound))
                    .child(
                        btn("gb-search", Kind::Link, p, cx)
                            .w(u(100.))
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
                panel_text(self.paired(k), p).into_any_element()
            }
        };
        panel(p).child(body)
    }

    pub(super) fn render_gb_more(&self, more: bool, p: &Pal, cx: &mut Context<Self>) -> Div {
        let left = self.gb.visible.len().saturating_sub(self.gb.shown).to_string();
        div().flex().justify_center().when(more, |d| {
            d.child(btn("gb-more", Kind::Ghost, p, cx).label(self.tv(K::ShowMore, &[("n", &left)])).on_click(
                cx.listener(|v, _, _, cx| {
                    v.gb.shown = v.gb.shown.saturating_add(PAGE);
                    v.mods.stale = true;
                    cx.notify();
                }),
            ))
        })
    }

    pub(super) fn render_gb_cards(&self, row: usize, cols: usize, p: &Pal, cx: &mut Context<Self>) -> Div {
        #[cfg(feature = "trace")]
        mark_cards();
        let shown = &self.gb.visible[..self.gb.visible.len().min(self.gb.shown)];
        div().flex().gap(u(sp::XL)).children((0..cols).map(|col| {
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

        let flag_badge = if failed {
            Some(flag(Some(Ico::Alert), self.t(K::GbFailed), p.flag_danger, p).w(u(74.)).justify_center())
        } else if installed {
            Some(flag(Some(Ico::Check), self.t(K::GbInstalled), p.flag_ok, p).w(u(88.)).justify_center())
        } else {
            m.nsfw.then(|| flag(None, "18+", p.flag_warn, p))
        };
        let picture = div()
            .relative()
            .w_full()
            .aspect_ratio(16. / 9.)
            .overflow_hidden()
            .rounded_t(u(radius::LG))
            .bg(p.badge)
            .children(m.thumb.clone().map(|url| {
                img(url)
                    .image_cache(&self.thumbs)
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .rounded_t(u(radius::LG))
                    .object_fit(ObjectFit::Cover)
            }))
            .children(flag_badge)
            .when(working, |d| {
                let percent = self.progress.and_then(|d| d.percent());
                d.child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .bottom_0()
                        .bg(p.scrim)
                        .child(progress_track("bar", percent, p)),
                )
            });

        let open_id = id.to_string();
        let open = Rc::new(cx.listener(move |v, _: &ClickEvent, window, cx| {
            if let Some(m) = v.gb.mods.iter().find(|m| m.entry.id == open_id).cloned() {
                v.open_gb_mod(m, window, cx);
            }
        }));

        let meta = div()
            .flex()
            .items_center()
            .gap(u(sp::MD))
            .min_w_0()
            .text_size(u(font::SM))
            .text_color(p.muted)
            .children(m.category.clone().map(|c| div().min_w_0().truncate().child(c)))
            .child(stat(Ico::Heart, model::compact(m.likes as u64, self.lang)).flex_none())
            .child(
                stat(Ico::Eye, model::compact(m.views as u64, self.lang))
                    .flex_none()
                    .id("views")
                    .tooltip(tip(self.t(K::GbViews))),
            );

        let star = if m.featured { "★ " } else { "" };
        let focus = p.focus;
        let click = open.clone();
        let main = div()
            .id("open")
            .role(Role::Button)
            .aria_label(m.entry.name.clone())
            .tab_index(0)
            .cursor_pointer()
            .rounded_t(u(radius::LG))
            .focus_visible(|s| s.border_2().m(px(-2.)).border_color(focus)) // a margem devolve o espaço da borda
            .tooltip(tip(m.entry.name.clone()))
            .on_click(move |e, window, cx| click(e, window, cx))
            .child(picture)
            .test_support();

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
            .w(u(if working { 124. } else if installed || failed { 112. } else { 72. }))
            .when(working, |b| b.icon(spinner(12., cx)))
            .when(installed && !working, |b| b.lead(Ico::Check))
            .map(|b| if installed { b.disabled(true).opacity(0.9).text_color(p.ok) } else { b.off(self.busy) })
            .on_click(cx.listener(move |v, _, window, cx| {
                if let Some(m) = v.gb.mods.iter().find(|m| m.entry.id == install_id) {
                    let (entry, nsfw) = (m.entry.clone(), m.nsfw);
                    v.install(entry, nsfw, None, window, cx);
                }
            }));

        let footer = div()
            .flex()
            .items_center()
            .gap(u(sp::LG))
            .h(u(80.))
            .px(u(sp::LG))
            .child(
                div()
                    .id("info")
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(u(sp::MD))
                    .cursor_pointer()
                    .on_click(move |e, window, cx| open(e, window, cx))
                    .child(div().truncate().font_weight(FontWeight::MEDIUM).child(format!("{star}{}", m.entry.name)))
                    .child(meta),
            )
            .child(div().flex_none().child(button));

        let (hover, shadow) = (p.ghost, p.shadow());
        let outline = if working { Some(p.accent) } else { failed.then_some(p.danger) };
        div()
            .id(("card", col))
            .relative()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .rounded(u(radius::LG))
            .bg(p.panel)
            .border_1()
            .border_color(p.border)
            .hover(move |s| s.bg(hover).shadow(shadow))
            .child(main)
            .child(footer)
            .children(outline.map(|c| {
                div().absolute().top_0().left_0().size_full().rounded(u(radius::LG)).border_2().border_color(c)
            }))
            .into_any_element()
    }
}
