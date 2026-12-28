//! Aba Mods: emulador, catálogo, jogos, lista do repositório, instalados e fluxos de instalação.
//!
//! Tudo que rola no detalhe é uma lista virtual só: `Row` descreve cada linha e `sync_rows` troca
//! apenas o trecho que mudou, para a rolagem não voltar ao topo.

use std::collections::{HashMap, HashSet};
use std::future::Future;
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

use futures::StreamExt as _;
use gpui_kit::accesskit::Role;
use gpui_kit::component::button::Button;
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::component::menu::DropdownMenu as _;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    Anchor, AnyElement, AppContext as _, AsyncWindowContext, Context, Div, ElementId, Entity, FontWeight, Image,
    InteractiveElement as _, IntoElement, ListAlignment, ListState, ObjectFit, ParentElement as _, SharedString,
    Stateful, StatefulInteractiveElement as _, Styled as _, StyledImage as _, StyledText, Subscription,
    UniformListScrollHandle, WeakEntity, Window, div, img, list, px, uniform_list,
};

use super::dialogs::ModalKind;
use super::gb::GbStatus;
use super::model::{self, RepoFilter, Sort};
use super::theme::{Pal, dim, font, radius, sp, u, zoom};
use super::widgets::{
    BtnExt as _, Ico, Kind, Tone, avatar, badge, btn, count, icon, notice, panel_slice, search_box, seg, seg_btn,
    small, spinner, tip,
};
use super::{MenuItem, Pick, Progress, Tab, View, back, block, confirm, file_dialog, images, menu_items, run};
use crate::addons::Conflict;
use crate::app;
use crate::catalog::{ModEntry, ModKind, Source};
use crate::emu::{Game, Kind as Emu};
use crate::i18n::{self, K, Lang};
use crate::install::{self, Destination, FrameworkStatus, InstalledView, ModUpdate, Prepared, RootInfo};
use crate::profiles;

const SMASH_TID: &str = "01006A800016E000";
/// Pacotes maiores não são lidos só para mostrar as pastas.
const PEEK_MAX: u64 = 30 << 20;
const PEEK_WORKERS: usize = 3;
const GAME_FILE_MISSING: &str = "Arquivo do jogo não encontrado nas pastas de jogos do emulador";

/// Visão do painel direito.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) enum Pane {
    #[default]
    Repo,
    Gb,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Section {
    Available,
    Possible,
    SearchAll,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum GbStatusKind {
    Loading,
    Error,
    NotFound,
    Empty,
}

/// Uma linha da lista virtual do detalhe. Linhas iguais têm a mesma altura.
#[derive(Clone, PartialEq, Debug)]
pub(crate) enum Row {
    /// `Some(registrado)` quando há pacote de update.
    Head { update: Option<bool> },
    NszAlert,
    Installed { items: usize, conflicts: usize, updates: usize, profiles: Option<Vec<(String, bool)>> },
    SectionHead(Section),
    Mod { section: Section, ix: usize, subs: usize, last: bool },
    Empty(Section),
    Truncated,
    GbHead,
    GbNotice,
    GbCats(Vec<String>),
    GbStatus(GbStatusKind),
    GbCards { row: usize, cols: usize },
    /// Fim do painel; `true` = com o botão "Mostrar mais".
    GbMore(bool),
}

pub(crate) struct ModsState {
    pub(crate) games: Vec<Game>,
    /// TID do jogo aberto.
    pub(crate) selected: Option<String>,
    /// Mods instalados por TID, para a biblioteca.
    pub(crate) counts: HashMap<String, usize>,
    pub(crate) pane: Pane,
    pub(crate) installed: Vec<InstalledView>,
    pub(crate) conflicts: Vec<Conflict>,
    /// Pastas dentro dos pacotes já lidos (`peek_archive`), por id do mod.
    pub(crate) contents: HashMap<String, Vec<RootInfo>>,
    /// Capas por TID, em minúsculas (`images::jpeg`). A aba NSZ também lê daqui.
    pub(crate) covers: HashMap<String, Arc<Image>>,
    pub(crate) fw: Option<FrameworkStatus>,
    /// Pacote preparado à espera de `Choose` ou `Save`.
    pub(crate) prepared: Option<Prepared>,
    pub(crate) installing_id: Option<String>,
    pub(crate) failed_id: Option<String>,
    pub(crate) game_search: Entity<InputState>,
    /// Busca de mods, usada pelas duas visões; o texto fica em `gb.filter.search`.
    pub(crate) search: Entity<InputState>,
    pub(crate) list: ListState,

    source: Option<Source>,
    only_match: bool,
    /// Posições em `games` que passam na busca.
    shown_games: Vec<usize>,
    games_scroll: UniformListScrollHandle,
    /// Posições em `catalog.mods`, por seção.
    available: Vec<usize>,
    possible: Vec<usize>,
    hits: Vec<usize>,
    pub(super) updates: Vec<ModUpdate>,
    updates_seq: u64,
    rows: Vec<Row>,
    /// As linhas precisam ser refeitas no próximo desenho.
    pub(super) stale: bool,
    cols: usize,
    /// Capas já procuradas nesta sessão.
    cover_tried: HashSet<String>,
    /// Muda a cada `reload_emu`: respostas do emulador anterior são descartadas.
    emu_gen: u64,
    _subs: [Subscription; 2],
}

impl ModsState {
    pub(crate) fn new(lang: Lang, window: &mut Window, cx: &mut Context<View>) -> Self {
        let mut input = |k| cx.new(|cx| InputState::new(window, cx).placeholder(i18n::t(lang, "", k, &[])));
        let (game_search, search) = (input(K::FilterGames), input(K::FilterMods));
        let _subs = [
            cx.subscribe(&game_search, |v, _, e: &InputEvent, cx| {
                if matches!(e, InputEvent::Change) {
                    v.games_changed(cx);
                }
            }),
            cx.subscribe(&search, |v, input, e: &InputEvent, cx| {
                if matches!(e, InputEvent::Change) {
                    v.gb.filter.search = input.read(cx).value().to_string();
                    v.mods_changed(cx);
                    v.gb_changed(cx);
                }
            }),
        ];
        Self {
            games: Vec::new(),
            selected: None,
            counts: HashMap::new(),
            pane: Pane::default(),
            installed: Vec::new(),
            conflicts: Vec::new(),
            contents: HashMap::new(),
            covers: HashMap::new(),
            fw: None,
            prepared: None,
            installing_id: None,
            failed_id: None,
            game_search,
            search,
            list: ListState::new(0, ListAlignment::Top, px(400.)),
            source: None,
            only_match: false,
            shown_games: Vec::new(),
            games_scroll: UniformListScrollHandle::new(),
            available: Vec::new(),
            possible: Vec::new(),
            hits: Vec::new(),
            updates: Vec::new(),
            updates_seq: 0,
            rows: Vec::new(),
            stale: true,
            cols: 0,
            cover_tried: HashSet::new(),
            emu_gen: 0,
            _subs,
        }
    }
}

/// Trecho de `old` a trocar e quantas linhas entram no lugar, mantendo início e fim iguais.
fn row_splice(old: &[Row], new: &[Row]) -> Option<(Range<usize>, usize)> {
    let start = old.iter().zip(new).take_while(|(a, b)| a == b).count();
    let end = old[start..].iter().rev().zip(new[start..].iter().rev()).take_while(|(a, b)| a == b).count();
    let (range, added) = (start..old.len() - end, new.len() - end - start);
    (!range.is_empty() || added > 0).then_some((range, added))
}

fn card_cols(window_width: f32, zoom: f32) -> usize {
    const MIN_CARD: f32 = 200.;
    const BORDERS: f32 = 2.;
    let fixed = dim::RAIL + dim::SIDEBAR + 2. * sp::PAGE + 2. * sp::XL;
    let usable = window_width - fixed * zoom - BORDERS;
    (((usable + sp::LG * zoom) / ((MIN_CARD + sp::LG) * zoom)).floor() as usize).max(1)
}

fn source_label(s: Source) -> &'static str {
    match s {
        Source::Official => "",
        Source::Theboy181 => "TheBoy181",
        Source::Wiki => "Wiki",
        Source::Ptbr => "PT-BR",
        Source::Gamebanana => "GameBanana",
    }
}

/// Nome cortado com reticências; o texto inteiro aparece na dica.
fn name_line(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Stateful<Div> {
    let text = text.into();
    div().id(id).truncate().font_weight(FontWeight::MEDIUM).child(text.clone()).tooltip(tip(text))
}

fn sub_line(id: impl Into<ElementId>, text: impl Into<SharedString>, p: &Pal) -> Stateful<Div> {
    let text = text.into();
    div().id(id).min_w_0().truncate().text_size(u(font::SM)).text_color(p.muted).child(text.clone()).tooltip(tip(text))
}

/// Título em negrito seguido do texto.
fn strong_text(title: &str, text: &str) -> StyledText {
    StyledText::new(format!("{title}{text}"))
        .with_highlights([(0..title.len(), FontWeight::SEMIBOLD.into())])
}

/// Faixa de aviso com botões, que descem para outra linha quando falta largura.
pub(super) fn action_notice(tone: Tone, text: impl IntoElement, buttons: impl IntoIterator<Item = Button>, p: &Pal) -> Div {
    let body = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(u(sp::MD))
        .child(div().flex_grow(1.).flex_shrink(1.).flex_basis(u(240.)).min_w_0().child(text))
        .children(buttons);
    notice(tone, body, p).items_center()
}

/// Linha dentro de um painel; a última acompanha os cantos arredondados.
fn row_box(last: bool, p: &Pal) -> Div {
    let hover = p.ghost;
    div()
        .w_full()
        .flex()
        .items_center()
        .gap(u(sp::MD))
        .px(u(sp::XL))
        .py(u(sp::MD))
        .when(!last, |d| d.border_b_1().border_color(p.border_soft))
        .when(last, |d| d.rounded_b(u(radius::LG - 1.)))
        .hover(move |s| s.bg(hover))
}

/// Cabeçalho de painel; o título e o resto entram com `.child(..)`.
pub(super) fn panel_head(p: &Pal) -> Div {
    div()
        .flex()
        .items_center()
        .gap(u(sp::MD))
        .px(u(sp::XL))
        .py(u(sp::LG))
        .border_b_1()
        .border_color(p.border)
        .text_size(u(font::MD))
        .font_weight(FontWeight::MEDIUM)
}

pub(super) fn panel_text(text: impl IntoElement, p: &Pal) -> Div {
    div().px(u(sp::XL)).py(u(sp::LG)).text_color(p.muted).child(text)
}

// ---------------------------------------------------------------- fluxos assíncronos

/// Relê emulador e pasta salvos e recarrega tudo que depende deles.
async fn reload(this: &WeakEntity<View>, cx: &mut AsyncWindowContext) -> Option<()> {
    let app = this
        .update(cx, |v, _| {
            v.mods.emu_gen += 1;
            v.app.clone()
        })
        .ok()?;
    let info = run(this, cx, block(move || Ok(app::get_emu(app)))).await;
    let (has_dir, has_catalog, fetch_pending) = this
        .update(cx, |v, cx| {
            (v.emu, v.emu_dir) = info.map_or((Emu::default(), None), |i| (i.kind, i.dir));
            v.emu_ready = true;
            v.mods.selected = None;
            v.mods.installed.clear();
            v.mods.conflicts.clear();
            v.mods.fw = None;
            v.mods.updates.clear();
            v.mods.updates_seq += 1;
            v.mods.counts.clear();
            v.profiles.list.clear();
            if v.emu_dir.is_none() {
                v.mods.games.clear();
            }
            v.nsz_reset(cx);
            if v.tab == Tab::Nsz {
                if v.emu_dir.is_some() { v.load_roms(cx) } else { v.tab = Tab::Mods }
            }
            v.games_changed(cx);
            v.mods_changed(cx);
            (v.emu_dir.is_some(), v.catalog.is_some(), v.loading_catalog)
        })
        .ok()?;
    if !has_dir {
        return Some(());
    }
    if has_catalog {
        load_games(this, cx).await
    } else if fetch_pending {
        Some(())
    } else {
        fetch_catalog(this, false, cx).await
    }
}

async fn fetch_catalog(this: &WeakEntity<View>, force: bool, cx: &mut AsyncWindowContext) -> Option<()> {
    let app = this
        .update(cx, |v, cx| {
            v.busy = true;
            v.loading_catalog = true;
            cx.notify();
            v.app.clone()
        })
        .ok()?;
    let catalog = run(this, cx, back(app::get_catalog(app, force))).await;
    this.update(cx, |v, cx| {
        v.loading_catalog = false;
        v.idle();
        if let Some(c) = catalog {
            v.catalog = Some(Arc::new(c));
        }
        v.mods_changed(cx);
    })
    .ok()?;
    load_games(this, cx).await?;
    this.update_in(cx, |v, window, cx| v.load_gb(force, window, cx)).ok()
}

async fn load_games(this: &WeakEntity<View>, cx: &mut AsyncWindowContext) -> Option<()> {
    let (app, emu_gen) = this.update(cx, |v, _| (v.app.clone(), v.mods.emu_gen)).ok()?;
    // sem `run`: ele apagaria o erro do catálogo antes de o usuário ver
    let games = block(move || app::list_games(app)).await;
    this.update_in(cx, |v, window, cx| {
        if v.mods.emu_gen == emu_gen {
            let games = games.unwrap_or_else(|e| {
                v.error = Some(e);
                Vec::new()
            });
            v.set_games(games, window, cx);
        }
    })
    .ok()
}

/// Capas que o emulador não guardou: uma a uma, cada jogo tentado uma vez por sessão.
async fn load_covers(this: &WeakEntity<View>, cx: &mut AsyncWindowContext) -> Option<()> {
    loop {
        let next = this
            .update(cx, |v, _| {
                let m = &mut v.mods;
                let tid = m.games.iter().map(|g| g.tid.to_lowercase()).find(|t| {
                    !m.covers.contains_key(t) && !m.cover_tried.contains(t)
                })?;
                m.cover_tried.insert(tid.clone());
                Some((v.app.clone(), tid))
            })
            .ok()?;
        let (app, tid) = next?;
        let key = tid.clone();
        // capa é enfeite: falha não vira aviso
        if let Ok(Some(bytes)) = back(async move { Ok(app::game_cover(app, tid).await) }).await {
            this.update(cx, |v, cx| {
                v.mods.covers.insert(key, images::jpeg(bytes));
                cx.notify();
            })
            .ok()?;
        }
    }
}

pub(super) async fn reload_installed(this: &WeakEntity<View>, cx: &mut AsyncWindowContext) -> Option<()> {
    let (app, tid) = this
        .update_in(cx, |v, window, cx| {
            v.refresh_fw(window, cx);
            Some((v.app.clone(), v.mods.selected.clone()?))
        })
        .ok()??;
    let (installed, profiles) = {
        let (app, tid) = (app.clone(), tid.clone());
        block(move || Ok((install::list_installed(app.clone(), tid.clone()), profiles::list_profiles(app, tid)))).await.ok()?
    };
    let several = installed.as_ref().is_ok_and(|i| i.len() > 1);
    // resposta de um jogo que já não é o aberto não vale
    let current = this
        .update(cx, |v, cx| {
            if v.mods.selected.as_deref() != Some(tid.as_str()) {
                return false;
            }
            // sem `run`: ele apagaria o erro da operação que pediu a recarga
            if let Some(e) = installed.as_ref().err().or(profiles.as_ref().err()) {
                v.error = Some(e.clone());
            }
            v.mods.installed = installed.unwrap_or_default();
            v.profiles.list = profiles.unwrap_or_default();
            if !several {
                v.mods.conflicts.clear();
            }
            v.mods_changed(cx);
            true
        })
        .ok()?;
    if current && several {
        let conflicts = back(install::list_conflicts(app, tid.clone())).await.unwrap_or_default();
        this.update(cx, |v, cx| {
            if v.mods.selected.as_deref() == Some(tid.as_str()) {
                v.mods.conflicts = conflicts;
                v.mods_changed(cx);
            }
        })
        .ok()?;
    }
    Some(())
}

async fn load_updates(this: &WeakEntity<View>, cx: &mut AsyncWindowContext) -> Option<()> {
    let (app, seq) = this
        .update(cx, |v, _| {
            v.mods.updates_seq += 1;
            (v.app.clone(), v.mods.updates_seq)
        })
        .ok()?;
    let updates = back(install::check_mod_updates(app)).await.unwrap_or_default();
    this.update(cx, |v, cx| {
        if v.mods.updates_seq == seq {
            v.mods.updates = updates;
            v.mods.stale = true;
            cx.notify();
        }
    })
    .ok()
}

/// Lê as pastas dos pacotes do jogo, menores primeiro, três por vez; para ao trocar de jogo.
async fn peek_all(this: &WeakEntity<View>, cx: &mut AsyncWindowContext) -> Option<()> {
    let (app, tid, mods) = this
        .update(cx, |v, _| {
            let (m, catalog) = (&v.mods, v.catalog.as_ref()?);
            let mut mods: Vec<&ModEntry> = m
                .available
                .iter()
                .chain(&m.possible)
                .map(|&i| &catalog.mods[i])
                .filter(|e| e.kind == ModKind::Archive && e.size <= PEEK_MAX && !m.contents.contains_key(&e.id))
                .collect();
            mods.sort_by_key(|e| e.size);
            let ids: Vec<String> = mods.iter().map(|e| e.id.clone()).collect();
            Some((v.app.clone(), m.selected.clone()?, ids))
        })
        .ok()??;
    let mut jobs = futures::stream::iter(mods)
        .map(|id| {
            let app = app.clone();
            async move { (id.clone(), back(install::peek_archive(app, id)).await) }
        })
        .buffer_unordered(PEEK_WORKERS);
    while let Some((id, roots)) = jobs.next().await {
        let same_game = this
            .update(cx, |v, cx| {
                // pacote ilegível fica só com "Instalar", que mostra o erro real
                if let Ok(roots) = roots {
                    v.mods.contents.insert(id, roots);
                    v.mods.stale = true;
                    cx.notify();
                }
                v.mods.selected.as_deref() == Some(tid.as_str())
            })
            .ok()?;
        if !same_game {
            break;
        }
    }
    this.update(cx, |v, _| {
        if !v.busy {
            v.progress = None;
        }
    })
    .ok()
}

/// Baixa e abre o pacote; instala direto ou abre o diálogo que falta.
async fn stage(
    this: &WeakEntity<View>,
    cx: &mut AsyncWindowContext,
    prepare: impl Future<Output = Result<Prepared, String>> + Send + 'static,
    only: Option<String>,
) -> Option<()> {
    let started = this.update(cx, |v, cx| v.start_busy(cx)).ok()?;
    if !started {
        return None;
    }
    let prepared = run(this, cx, back(prepare)).await;
    let (token, key) = this
        .update_in(cx, |v, window, cx| {
            cx.notify();
            v.progress = None;
            let Some(p) = prepared else {
                v.mods.failed_id = v.mods.installing_id.take();
                v.busy = false;
                return None;
            };
            let key = if p.is_save { None } else { install::pick_root(&p.roots, only.as_deref()) };
            if let Some(key) = key {
                return Some((p.token, key));
            }
            let kind = if p.is_save { ModalKind::Save } else { ModalKind::Choose };
            v.mods.prepared = Some(p);
            v.open_modal(kind, window, cx);
            None
        })
        .ok()??;
    commit(this, cx, token, vec![key]).await
}

async fn commit(
    this: &WeakEntity<View>,
    cx: &mut AsyncWindowContext,
    token: String,
    keys: Vec<String>,
) -> Option<()> {
    let app = this.update(cx, |v, _| v.app.clone()).ok()?;
    let done = run(this, cx, back(install::commit_install(app, token, keys))).await;
    this.update(cx, |v, cx| {
        match done {
            Some(items) => {
                v.mods.updates.retain(|u| !items.iter().any(|i| i.tid == u.tid && i.folder == u.folder));
                let key = if items.iter().any(|i| i.destination == Destination::Save) {
                    K::SaveInstalledNotice
                } else {
                    K::InstalledNotice
                };
                v.notice = Some(v.t(key));
            }
            None => v.mods.failed_id = v.mods.installing_id.take(),
        }
        v.idle();
        cx.notify();
    })
    .ok()?;
    reload_installed(this, cx).await?;
    load_updates(this, cx).await
}

/// Pede o executável ou o arquivo do jogo só quando o app não os acha (ficam salvos).
async fn launch(this: &WeakEntity<View>, cx: &mut AsyncWindowContext) -> Option<()> {
    let (app, tid, name) = this
        .update(cx, |v, cx| {
            let g = v.selected_game().filter(|_| !v.busy)?;
            let found = (v.app.clone(), g.tid.clone(), g.name.clone().unwrap_or_else(|| g.tid.clone()));
            v.notice = None;
            cx.notify();
            Some(found)
        })
        .ok()??;
    let a = app.clone();
    if run(this, cx, block(move || Ok(app::emu_exe(a)))).await.flatten().is_none() {
        let pick = this
            .update_in(cx, |v, window, _| {
                file_dialog(window).set_title(v.tv(K::PickEmuExe, &[])).pick_file()
            })
            .ok()?;
        let path = pick.await?.path().to_string_lossy().into_owned();
        let a = app.clone();
        run(this, cx, block(move || app::set_emu_exe(a, path))).await?;
    }
    let (a, t) = (app.clone(), tid.clone());
    if run(this, cx, block(move || app::launch_game(a, t))).await.is_none() {
        // jogo sem TID no nome do arquivo: o usuário aponta o nsp/xci uma vez
        let pick = this
            .update_in(cx, |v, window, _| {
                (v.error.as_deref() == Some(GAME_FILE_MISSING)).then(|| {
                    file_dialog(window)
                        .set_title(v.tv(K::PickGameFile, &[("name", &name)]))
                        .add_filter(v.t(K::SwitchGames), &["nsp", "xci"])
                        .pick_file()
                })
            })
            .ok()??;
        let Some(file) = pick.await else {
            return this
                .update(cx, |v, cx| {
                    v.error = None;
                    cx.notify();
                })
                .ok();
        };
        let path = file.path().to_string_lossy().into_owned();
        let (a, t) = (app.clone(), tid.clone());
        run(this, cx, block(move || app::set_game_file(a, t, path))).await?;
        run(this, cx, block(move || app::launch_game(app, tid))).await?;
    }
    this.update(cx, |v, cx| {
        v.notice = Some(v.tv(K::Launched, &[("name", &name)]));
        cx.notify();
    })
    .ok()
}

impl View {
    pub(crate) fn selected_game(&self) -> Option<&Game> {
        let tid = self.mods.selected.as_deref()?;
        self.mods.games.iter().find(|g| g.tid == tid)
    }

    pub(crate) fn is_smash(&self) -> bool {
        self.mods.selected.as_deref().is_some_and(|t| t.eq_ignore_ascii_case(SMASH_TID))
    }

    /// O que falta: "Skyline + ARCropolis". Vazio = tudo instalado; `None` = situação desconhecida.
    pub(crate) fn fw_missing(&self) -> Option<String> {
        let fw = self.mods.fw.as_ref()?;
        let list = [(!fw.skyline, "Skyline"), (fw.arcropolis == Some(false), "ARCropolis")];
        Some(list.iter().filter(|(missing, _)| *missing).map(|(_, n)| *n).collect::<Vec<_>>().join(" + "))
    }

    pub(crate) fn is_installed(&self, mod_id: &str) -> bool {
        self.mods.installed.iter().any(|i| i.item.mod_id == mod_id)
    }

    // ------------------------------------------------------------ estado

    /// Fim de uma operação: solta `busy` e o que só vale durante ela.
    pub(super) fn idle(&mut self) {
        self.busy = false;
        self.progress = None;
        self.mods.installing_id = None;
    }

    /// Começo de uma operação com download; `false` se já há outra.
    fn start_busy(&mut self, cx: &mut Context<Self>) -> bool {
        if self.busy {
            return false;
        }
        self.busy = true;
        self.notice = None;
        self.progress = Some(Progress { received: 0, total: None });
        cx.notify();
        true
    }

    /// Refaz a lista de jogos mostrada depois que os jogos ou a busca mudam.
    fn games_changed(&mut self, cx: &mut Context<Self>) {
        let q = self.mods.game_search.read(cx).value().trim().to_lowercase();
        let hit = |g: &Game| {
            q.is_empty() || format!("{} {}", g.name.as_deref().unwrap_or(""), g.tid).to_lowercase().contains(&q)
        };
        self.mods.shown_games =
            self.mods.games.iter().enumerate().filter(|(_, g)| hit(g)).map(|(i, _)| i).collect();
        cx.notify();
    }

    /// Refaz as seções do repositório depois que jogo, catálogo, instalados ou filtros mudam.
    pub(super) fn mods_changed(&mut self, cx: &mut Context<Self>) {
        let (mut available, mut possible, mut hits) = (vec![], vec![], vec![]);
        if let (Some(catalog), Some(game)) = (self.catalog.as_deref(), self.selected_game()) {
            let f = RepoFilter {
                search: self.gb.filter.search.clone(),
                source: self.mods.source,
                only_match: self.mods.only_match,
                game_version: game.version.clone(),
            };
            let a = model::available(catalog, &game.tid, &f);
            let p = model::possible(catalog, game.name.as_deref().unwrap_or(""), &f);
            let h = model::search_hits(catalog, &a, &p, &f);
            let ix = |v: Vec<&ModEntry>| v.into_iter().filter_map(|m| catalog.mods.element_offset(m)).collect();
            (available, possible, hits) = (ix(a), ix(p), ix(h));
        }
        let m = &mut self.mods;
        (m.available, m.possible, m.hits) = (available, possible, hits);
        m.stale = true;
        cx.notify();
    }

    fn set_games(&mut self, mut games: Vec<Game>, window: &mut Window, cx: &mut Context<Self>) {
        for g in &mut games {
            if let Some(bytes) = g.icon.take() {
                self.mods.covers.insert(g.tid.to_lowercase(), images::jpeg(bytes));
            }
        }
        self.mods.games = games;
        if self.selected_game().is_none() {
            self.mods.selected = None;
        }
        let wanted: Vec<_> = self
            .mods
            .games
            .iter()
            .map(|g| app::PrefetchGame { tid: g.tid.clone(), name: g.name.clone() })
            .collect();
        if !wanted.is_empty() {
            app::prefetch_gamebanana(wanted);
        }
        self.games_changed(cx);
        self.mods_changed(cx);
        cx.spawn_in(window, async move |this, cx| load_updates(&this, cx).await).detach();
        cx.spawn_in(window, async move |this, cx| load_covers(&this, cx).await).detach();
    }

    pub(crate) fn select_game(&mut self, tid: String, window: &mut Window, cx: &mut Context<Self>) {
        if self.mods.selected.as_deref() != Some(tid.as_str()) {
            self.thumbs.update(cx, |t, cx| t.clear(window, cx));
            self.mods.rows.clear();
            self.mods.list.reset(0);
        }
        self.mods.selected = Some(tid);
        self.gb.filter.category = "all".into();
        self.notice = None;
        self.mods_changed(cx);
        self.load_gb(false, window, cx);
        cx.spawn_in(window, async move |this, cx| {
            reload_installed(&this, cx).await;
            peek_all(&this, cx).await
        })
        .detach();
    }

    pub(super) fn set_pane(&mut self, pane: Pane, cx: &mut Context<Self>) {
        self.mods.pane = pane;
        self.mods.stale = true;
        // altura estimada do que ainda não foi medido, para a barra de rolagem não pular
        let hint = if pane == Pane::Gb { 255. } else { 62. };
        let _ = self.mods.list.clone().with_uniform_item_height(px(hint * self.zoom));
        self.ensure_ranks(cx);
        cx.notify();
    }

    fn build_rows(&self, cols: usize) -> Vec<Row> {
        let m = &self.mods;
        let Some(game) = self.selected_game() else { return Vec::new() };
        let mut rows = vec![Row::Head { update: game.update_file.is_some().then_some(game.update_registered) }];
        if game.is_compressed {
            rows.push(Row::NszAlert);
        }
        rows.push(Row::Installed {
            items: m.installed.len(),
            conflicts: m.conflicts.len(),
            updates: self.outdated().len(),
            profiles: self.profile_bar(),
        });
        if m.pane == Pane::Gb {
            self.gb_rows(cols, &mut rows);
            return rows;
        }
        let truncated = m.hits.len() > model::SEARCH_MAX;
        for section in [Section::Available, Section::Possible, Section::SearchAll] {
            let items = self.section(section);
            if items.is_empty() {
                if section == Section::Available {
                    rows.extend([Row::SectionHead(section), Row::Empty(section)]);
                }
                continue;
            }
            rows.push(Row::SectionHead(section));
            let more = truncated && section == Section::SearchAll;
            let shown = if more { model::SEARCH_MAX } else { items.len() };
            rows.extend(items[..shown].iter().enumerate().map(|(ix, &i)| {
                let subs = self.subs(i).len();
                Row::Mod { section, ix, subs, last: ix + 1 == shown && !more }
            }));
            if more {
                rows.push(Row::Truncated);
            }
        }
        rows
    }

    fn has_update(&self, folder: &str) -> bool {
        self.mods.updates.iter().any(|u| Some(&u.tid) == self.mods.selected.as_ref() && u.folder == folder)
    }

    fn outdated(&self) -> Vec<String> {
        let folders = self.mods.installed.iter().map(|i| &i.item.folder);
        folders.filter(|f| self.has_update(f)).cloned().collect()
    }

    fn section(&self, s: Section) -> &[usize] {
        match s {
            Section::Available => &self.mods.available,
            Section::Possible => &self.mods.possible,
            Section::SearchAll => &self.mods.hits,
        }
    }

    /// Pastas de um pacote com mais de uma raiz; vazio nos outros mods.
    fn subs(&self, catalog_ix: usize) -> &[RootInfo] {
        self.catalog
            .as_ref()
            .and_then(|c| self.mods.contents.get(&c.mods[catalog_ix].id))
            .filter(|r| r.len() > 1)
            .map_or(&[], Vec::as_slice)
    }

    /// Põe a lista virtual em dia com o estado, sem perder a rolagem.
    fn sync_rows(&mut self, window: &Window) {
        let cols = card_cols(f32::from(window.viewport_size().width), self.zoom);
        if !self.mods.stale && cols == self.mods.cols {
            return;
        }
        let rows = self.build_rows(cols);
        if let Some((range, added)) = row_splice(&self.mods.rows, &rows) {
            self.mods.list.splice(range, added);
        }
        (self.mods.rows, self.mods.cols, self.mods.stale) = (rows, cols, false);
    }

    /// Na abertura e ao trocar emulador ou pasta.
    pub(crate) fn reload_emu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        cx.spawn_in(window, async move |this, cx| {
            reload(&this, cx).await;
            #[cfg(feature = "trace")]
            if std::env::var_os("EMM_OPEN").is_some_and(|v| v == "gb") {
                this.update_in(cx, |v, window, cx| {
                    if let Some(tid) = v.mods.games.first().map(|g| g.tid.clone()) {
                        v.set_pane(Pane::Gb, cx);
                        v.select_game(tid, window, cx);
                    }
                })
                .ok();
            }
        })
        .detach();
    }

    pub(crate) fn switch_emu(&mut self, kind: Emu, window: &mut Window, cx: &mut Context<Self>) {
        let app = self.app.clone();
        cx.spawn_in(window, async move |this, cx| {
            run(&this, cx, block(move || app::set_emulator(app, kind))).await?;
            reload(&this, cx).await
        })
        .detach();
    }

    /// Pede a pasta de dados de `kind`.
    pub(crate) fn change_dir(&mut self, kind: Emu, window: &mut Window, cx: &mut Context<Self>) {
        let app = self.app.clone();
        let title = i18n::t(self.lang, i18n::emu_name(kind), K::EdenDirTitle, &[]);
        let pick = file_dialog(window).set_title(title).pick_folder();
        cx.spawn_in(window, async move |this, cx| {
            let path = pick.await?.path().to_string_lossy().into_owned();
            run(&this, cx, block(move || app::set_emu_dir(app, kind, path))).await?;
            this.update_in(cx, |v, window, cx| v.scan_emus(window, cx)).ok()?;
            if this.update(cx, |v, _| v.emu == kind).ok()? {
                reload(&this, cx).await;
            }
            this.update_in(cx, |v, window, cx| v.refresh_settings(window, cx)).ok()
        })
        .detach();
    }

    pub(crate) fn load_catalog(&mut self, force: bool, window: &mut Window, cx: &mut Context<Self>) {
        cx.spawn_in(window, async move |this, cx| fetch_catalog(&this, force, cx).await).detach();
    }

    /// Situação do Skyline e do ARCropolis. Também roda quando a janela ganha foco.
    pub(crate) fn refresh_fw(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let tid = self.mods.selected.clone().filter(|_| !(self.is_smash() && self.emu == Emu::Yuzu));
        let Some(tid) = tid else {
            self.mods.fw = None;
            return;
        };
        let (app, asked) = (self.app.clone(), tid.clone());
        cx.spawn_in(window, async move |this, cx| {
            let fw = block(move || install::framework_status(app, asked)).await.ok();
            this.update(cx, |v, cx| {
                if v.mods.selected.as_deref() == Some(tid.as_str()) {
                    v.mods.fw = fw;
                    cx.notify();
                }
            })
            .ok()
        })
        .detach();
    }

    pub(crate) fn mods_lang_changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        for (state, k) in [(&self.mods.game_search, K::FilterGames), (&self.mods.search, K::FilterMods)] {
            let text = self.t(k);
            state.update(cx, |s, cx| s.set_placeholder(text, window, cx));
        }
        // os textos mudam de altura
        self.mods.list.remeasure();
    }

    pub(crate) fn mods_zoomed(&mut self) {
        self.mods.list.remeasure();
    }

    // ------------------------------------------------------------ fluxos

    /// Confirma conteúdo adulto e segue para `stage`.
    pub(crate) fn install(
        &mut self,
        entry: ModEntry,
        nsfw: bool,
        only: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let texts = [K::ConfirmNsfwTitle, K::ConfirmNsfwInstall, K::Install, K::Cancel].map(|k| self.t(k));
        cx.spawn_in(window, async move |this, cx| {
            let [title, detail, ok, cancel] = &texts;
            if nsfw && !confirm(cx, title, detail, ok, cancel).await {
                return None;
            }
            let (app, tid) = this
                .update(cx, |v, _| {
                    let tid = v.mods.selected.clone().filter(|_| !v.busy)?;
                    v.mods.installing_id = Some(entry.id.clone());
                    v.mods.failed_id = None;
                    Some((v.app.clone(), tid))
                })
                .ok()??;
            stage(&this, cx, install::prepare_install(app, tid, entry.id), only).await
        })
        .detach();
    }

    /// Instala um pacote já baixado.
    fn install_local(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(tid) = self.mods.selected.clone().filter(|_| !self.busy) else { return };
        let app = self.app.clone();
        let pick = file_dialog(window).add_filter(self.t(K::ModArchive), &["zip", "7z", "rar"]).pick_file();
        cx.spawn_in(window, async move |this, cx| {
            let path = pick.await?.path().to_string_lossy().into_owned();
            stage(&this, cx, install::prepare_local(app, tid, path), None).await
        })
        .detach();
    }

    /// Instala as pastas escolhidas de `mods.prepared`. Quem chama já fechou o diálogo.
    pub(crate) fn commit_prepared(&mut self, keys: Vec<String>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(p) = self.mods.prepared.take() else { return };
        cx.spawn_in(window, async move |this, cx| commit(&this, cx, p.token, keys).await).detach();
    }

    /// Descarta `mods.prepared` no backend e solta `busy`.
    pub(crate) fn cancel_install(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(p) = self.mods.prepared.take() else { return };
        let app = self.app.clone();
        cx.spawn_in(window, async move |this, cx| {
            let discard = block(move || {
                install::cancel_install(app, p.token);
                Ok(())
            });
            run(&this, cx, discard).await;
            this.update(cx, |v, cx| {
                v.idle();
                cx.notify();
            })
            .ok()
        })
        .detach();
    }

    /// Não pergunta: a confirmação é de `ask_remove`.
    pub(crate) fn uninstall(&mut self, tid: String, folder: String, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.busy = true;
        cx.notify();
        let app = self.app.clone();
        cx.spawn_in(window, async move |this, cx| {
            run(&this, cx, block(move || install::uninstall(app, tid, folder))).await;
            this.update(cx, |v, _| v.idle()).ok()?;
            reload_installed(&this, cx).await?;
            load_updates(&this, cx).await
        })
        .detach();
    }

    fn update_mod(&mut self, folder: String, root_key: String, window: &mut Window, cx: &mut Context<Self>) {
        let Some(tid) = self.mods.selected.clone() else { return };
        let job = install::prepare_update(self.app.clone(), tid, folder);
        cx.spawn_in(window, async move |this, cx| stage(&this, cx, job, Some(root_key)).await).detach();
    }

    fn update_all(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(tid), folders) = (self.mods.selected.clone(), self.outdated()) else { return };
        if !self.start_busy(cx) {
            return;
        }
        let job = install::update_mods(self.app.clone(), tid.clone(), folders);
        cx.spawn_in(window, async move |this, cx| {
            let report = run(&this, cx, back(async move { Ok(job.await) })).await?;
            this.update(cx, |v, cx| {
                let failed = report.errors.len();
                let parts = [
                    (report.updated_folders.len(), K::UpdatedMods),
                    (report.needs_choice, K::UpdatedChoose),
                    // uma falha só já aparece inteira no erro
                    (if failed > 1 { failed } else { 0 }, K::UpdatedFailed),
                ];
                let text: Vec<String> = parts
                    .into_iter()
                    .filter(|(n, _)| *n > 0)
                    .map(|(n, k)| v.tv(k, &[("n", &n.to_string())]))
                    .collect();
                v.notice = (!text.is_empty()).then(|| text.join(" "));
                v.error = report.errors.into_iter().next();
                v.mods.updates.retain(|u| u.tid != tid || !report.updated_folders.contains(&u.folder));
                v.idle();
                cx.notify();
            })
            .ok()?;
            reload_installed(&this, cx).await?;
            load_updates(&this, cx).await
        })
        .detach();
    }

    fn toggle_mod(&mut self, folder: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(i) = self.mods.installed.iter().find(|i| i.item.folder == folder).filter(|_| !self.busy) else {
            return;
        };
        let job = install::set_mod_enabled(self.app.clone(), i.item.tid.clone(), i.item.folder.clone(), !i.enabled);
        self.busy = true;
        cx.notify();
        cx.spawn_in(window, async move |this, cx| {
            run(&this, cx, back(job)).await;
            this.update(cx, |v, cx| {
                v.idle();
                cx.notify();
            })
            .ok()?;
            reload_installed(&this, cx).await
        })
        .detach();
    }

    /// Também é o botão do diálogo de dependências.
    pub(crate) fn install_frameworks(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(tid) = self.mods.selected.clone() else { return };
        if !self.start_busy(cx) {
            return;
        }
        let ready = if self.is_smash() { K::DependenciesReady } else { K::SkylineReady };
        let app = self.app.clone();
        cx.spawn_in(window, async move |this, cx| {
            let ok = run(&this, cx, back(install::install_frameworks(app, tid))).await.is_some();
            this.update_in(cx, |v, window, cx| {
                v.idle();
                if ok {
                    v.notice = Some(v.t(ready));
                }
                v.refresh_fw(window, cx);
                cx.notify();
            })
            .ok()
        })
        .detach();
    }

    fn open_folder(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(tid) = self.mods.selected.clone() else { return };
        let app = self.app.clone();
        cx.spawn_in(window, async move |this, cx| {
            let dir = run(&this, cx, block(move || app::open_mod_folder(app, tid))).await?;
            this.update(cx, |_, cx| cx.open_with_system(&dir)).ok()
        })
        .detach();
    }

    // ------------------------------------------------------------ desenho

    /// Lista de jogos, filtros, aviso de frameworks e a lista virtual do detalhe.
    pub(crate) fn render_mods(&mut self, p: &Pal, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        self.sync_rows(window);
        let pane = div().flex().flex_col().flex_1().min_w_0().min_h_0();
        let pane = if self.emu_dir.is_none() {
            pane.child(self.render_no_emu(p, cx))
        } else if self.selected_game().is_none() {
            pane.child(self.render_home(p, cx))
        } else {
            let pal = *p;
            let rows = list(
                self.mods.list.clone(),
                cx.processor(move |v: &mut View, ix: usize, _, cx| v.render_row(ix, &pal, cx)),
            );
            pane.child(self.render_filters(p, cx)).children(self.render_fw_notice(p, cx)).child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(rows.size_full().px(u(sp::PAGE)).pt(u(sp::XXL)).pb(u(sp::PAGE)))
                    .vertical_scrollbar(&self.mods.list),
            )
        };
        div().flex().flex_1().min_h_0().child(self.render_library(p, cx)).child(pane).into_any_element()
    }

    /// Passos para instalar Skyline e ARCropolis.
    pub(crate) fn render_fw_steps(&mut self, _p: &Pal, _cx: &mut Context<Self>) -> Div {
        div()
    }

    fn render_game(&self, ix: usize, p: &Pal, cx: &Context<Self>) -> AnyElement {
        let g = &self.mods.games[self.mods.shown_games[ix]];
        let on = self.mods.selected.as_deref() == Some(g.tid.as_str());
        let name: SharedString = g.name.as_ref().unwrap_or(&g.tid).clone().into();
        let (hover, focus, tid) = (if on { p.sel } else { p.ghost }, p.focus, g.tid.clone());
        let updates = self.mods.updates.iter().filter(|u| u.tid == g.tid).count();
        let mods = self.count_text(self.mods.counts.get(&g.tid).copied().unwrap_or(0), Some(K::Mods0), K::Mods1, K::ModsN);
        let sub = match &g.version {
            Some(v) => format!("v{v} · {mods}"),
            None => mods,
        };
        div()
            .pb(u(sp::XS))
            .child(
                div()
                    .id(("game", ix))
                    .role(Role::Button)
                    .aria_label(name.clone())
                    .aria_selected(on)
                    .tab_index(0)
                    .w_full()
                    .flex()
                    .items_center()
                    .gap(u(sp::LG))
                    .h(u(56.))
                    .px(u(sp::MD))
                    .rounded(u(radius::MD))
                    .border_1()
                    .border_color(super::theme::clear())
                    .cursor_pointer()
                    .when(on, |d| d.bg(p.sel))
                    .hover(|s| s.bg(hover))
                    .focus_visible(|s| s.border_color(focus))
                    .tooltip(tip(g.tid.clone()))
                    .on_click(cx.listener(move |v, _, window, cx| v.select_game(tid.clone(), window, cx)))
                    .child(avatar(
                        self.mods.covers.get(&g.tid.to_lowercase()).cloned(),
                        model::initials(g.name.as_deref().unwrap_or(&g.tid)),
                        dim::AVATAR,
                        p,
                    ))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(u(sp::XS))
                            .child(
                                div()
                                    .truncate()
                                    .text_size(u(font::MD))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(if on { p.fg } else { p.fg_soft })
                                    .child(name),
                            )
                            .child(div().truncate().text_size(u(font::XS)).text_color(p.muted).child(sub)),
                    )
                    .when(g.is_compressed, |d| {
                        d.child(badge("NSZ", Tone::Warn, p).id("nsz").tooltip(tip(self.t(K::NszCompressedTitle))))
                    })
                    .when(updates > 0, |d| {
                        let n = updates.to_string();
                        let hint = self.tv(K::UpdateCount, &[("n", &n)]);
                        d.child(
                            div()
                                .id("updates")
                                .flex()
                                .flex_none()
                                .items_center()
                                .justify_center()
                                .min_w(u(18.))
                                .h(u(18.))
                                .rounded_full()
                                .bg(p.warn_bg)
                                .text_color(p.warn_fg)
                                .text_size(u(font::XS))
                                .font_weight(FontWeight::MEDIUM)
                                .child(n)
                                .tooltip(tip(hint)),
                        )
                    }),
            )
            .into_any_element()
    }

    /// Seletor de emulador, busca e jogos.
    fn render_library(&self, p: &Pal, cx: &mut Context<Self>) -> Div {
        let (n, pal) = (self.mods.shown_games.len(), *p);
        let games: AnyElement = if n == 0 {
            div().p(u(sp::MD)).text_color(p.muted).child(self.t(K::NoGames)).into_any_element()
        } else {
            div()
                .relative()
                .flex_1()
                .min_h_0()
                .child(
                    uniform_list(
                        "games",
                        n,
                        cx.processor(move |v: &mut View, range: Range<usize>, _, cx| {
                            range.map(|ix| v.render_game(ix, &pal, cx)).collect::<Vec<_>>()
                        }),
                    )
                    .track_scroll(&self.mods.games_scroll)
                    .size_full(),
                )
                .vertical_scrollbar(&self.mods.games_scroll)
                .into_any_element()
        };
        div()
            .flex()
            .flex_col()
            .flex_none()
            .w(u(dim::SIDEBAR))
            .min_h_0()
            .gap(u(sp::LG))
            .p(u(sp::LG))
            .border_r_1()
            .border_color(p.border)
            .child(self.render_emu_picker(p, cx))
            .child(search_box(&self.mods.game_search, self.t(K::FilterGames), p))
            .child(games)
    }

    fn render_emu_picker(&self, p: &Pal, cx: &mut Context<Self>) -> AnyElement {
        let name = self.emu_name();
        let sub = match &self.emu_dir {
            None => self.t(K::NotFound),
            Some(_) => {
                let games = self.count_text(self.mods.games.len(), None, K::Games1, K::GamesN);
                match &self.catalog {
                    Some(c) => {
                        let date = model::date(c.fetched_at as i64, self.lang);
                        self.tv(K::PickerSub, &[("games", &games), ("date", &date)])
                    }
                    None => games,
                }
            }
        };
        let hint = self.emu_dir.clone().unwrap_or_else(|| self.t(K::NotFound));
        let emus: Vec<MenuItem> = [Emu::Eden, Emu::Yuzu, Emu::Ryujinx]
            .into_iter()
            .map(|k| {
                let pick: Pick = Rc::new(move |v, window, cx| {
                    if v.emu != k {
                        v.switch_emu(k, window, cx);
                    }
                });
                (i18n::emu_name(k).to_string(), self.emu == k, pick)
            })
            .collect();
        let change: [MenuItem; 1] =
            [(self.t(K::Change), false, Rc::new(|v: &mut View, window: &mut Window, cx: &mut Context<View>| {
                v.change_dir(v.emu, window, cx)
            }))];
        let view = cx.weak_entity();
        btn("emu-picker", Kind::Outline, p, cx)
            .w_full()
            .h(u(48.))
            .bg(p.input)
            .tooltip(hint)
            .accessibility_label(format!("{}: {name}", self.t(K::Emulator)))
            .off(self.busy)
            .child(
                div()
                    .flex()
                    .items_center()
                    // o conteúdo do botão não estica: largura da coluna menos margens
                    .w(u(dim::SIDEBAR - 4. * sp::LG - 2.))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .child(div().text_size(u(font::BASE)).font_weight(FontWeight::MEDIUM).child(name))
                            .child(
                                div()
                                    .truncate()
                                    .text_size(u(font::XS))
                                    .font_weight(FontWeight::NORMAL)
                                    .text_color(p.muted)
                                    .child(sub),
                            ),
                    )
                    .child(icon(Ico::UpDown).size(u(dim::ICON_MD)).text_color(p.muted)),
            )
            .dropdown_menu_with_anchor(Anchor::TopLeft, move |menu, _, cx| {
                let menu = menu_items(menu.min_w(px((dim::SIDEBAR - 2. * sp::LG) * zoom(cx))), &emus, &view);
                menu_items(menu.separator(), &change, &view)
            })
            .into_any_element()
    }

    /// Botão de filtro que liga e desliga, com um visto quando ligado.
    fn check_btn(&self, id: &'static str, label: String, on: bool, p: &Pal, cx: &Context<Self>) -> Button {
        seg_btn(id, label, on, p, cx).when(on, |b| b.icon(icon(Ico::Check)))
    }

    fn render_filters(&self, p: &Pal, cx: &mut Context<Self>) -> Div {
        let pane = self.mods.pane;
        let gb_count = match &self.gb.status {
            GbStatus::Loading => spinner(10., cx).into_any_element(),
            GbStatus::Ok => self.gb.mods.len().to_string().into_any_element(),
            GbStatus::NotFound => "0".into_any_element(),
            GbStatus::Error(_) => "!".into_any_element(),
        };
        let tab = |id, label: String, to: Pane, n: AnyElement| {
            seg_btn(id, label, pane == to, p, cx)
                .text_size(u(font::MD))
                .child(count(n, p))
                .on_click(cx.listener(move |v, _, _, cx| v.set_pane(to, cx)))
        };
        let tabs = seg("view", self.t(K::ViewLabel), p)
            .child(tab("view-repo", self.t(K::ViewRepo), Pane::Repo, self.mods.available.len().to_string().into_any_element()))
            .child(tab("view-gb", "GameBanana".into(), Pane::Gb, gb_count).when_some(
                match &self.gb.status {
                    GbStatus::Error(e) => Some(i18n::tr_err(self.lang, e)),
                    _ => None,
                },
                |b, e| b.tooltip(e),
            ));
        let bar = div()
            .flex()
            .flex_none()
            .flex_wrap()
            .items_center()
            .gap(u(sp::MD))
            .px(u(sp::PAGE))
            .py(u(sp::LG))
            .border_b_1()
            .border_color(p.border)
            .child(tabs)
            .child(
                search_box(&self.mods.search, self.t(K::FilterMods), p)
                    .flex_grow(1.)
                    .flex_shrink(1.)
                    .flex_basis(u(120.))
                    .min_w(u(110.))
                    .max_w(u(240.)),
            );
        if pane == Pane::Gb {
            return self.gb_filters(bar, p, cx);
        }
        let sources =
            [None, Some(Source::Official), Some(Source::Theboy181), Some(Source::Wiki), Some(Source::Ptbr)];
        let sources = sources.into_iter().enumerate().map(|(i, s)| {
            let label = match s {
                None => self.t(K::SrcAll),
                Some(Source::Official) => self.t(K::SrcOfficial),
                Some(s) => source_label(s).into(),
            };
            seg_btn(("source", i), label, self.mods.source == s, p, cx).on_click(cx.listener(move |v, _, _, cx| {
                v.mods.source = s;
                v.mods_changed(cx);
            }))
        });
        let version = self.selected_game().and_then(|g| g.version.as_deref());
        bar.child(seg("sources", self.t(K::SrcAll), p).children(sources)).children(version.map(|ver| {
            let hint = self.tv(K::OnlyMatchTip, &[("v", ver)]);
            seg("versions", hint.clone(), p).child(
                self.check_btn("only-match", self.tv(K::OnlyMatch, &[("v", ver)]), self.mods.only_match, p, cx)
                    .tooltip(hint)
                    .on_click(cx.listener(|v, _, _, cx| {
                        v.mods.only_match = !v.mods.only_match;
                        v.mods_changed(cx);
                    })),
            )
        }))
    }

    fn gb_filters(&self, bar: Div, p: &Pal, cx: &mut Context<Self>) -> Div {
        let sorts = [
            (Sort::Likes, "sort-likes", K::GbSortLikes),
            (Sort::Newest, "sort-newest", K::GbSortNewest),
            (Sort::Views, "sort-views", K::GbSortViews),
            (Sort::Downloads, "sort-downloads", K::GbSortDownloads),
            (Sort::Name, "sort-name", K::GbSortName),
        ];
        let f = &self.gb.filter;
        bar.child(seg("sort", self.t(K::GbMode), p).children(sorts.map(|(sort, id, k)| {
            seg_btn(id, self.t(k), f.sort == sort, p, cx)
                .on_click(cx.listener(move |v, _, _, cx| v.set_gb_sort(sort, cx)))
        })))
        .child(
            seg("featured-group", self.t(K::GbFeaturedOnly), p).child(
                self.check_btn("featured", format!("★ {}", self.t(K::GbFeaturedOnly)), f.featured, p, cx)
                    .tooltip(self.t(K::GbFeaturedOnlyTip))
                    .on_click(cx.listener(|v, _, _, cx| {
                        v.gb.filter.featured = !v.gb.filter.featured;
                        v.gb_changed(cx);
                    })),
            ),
        )
        .child(
            seg("nsfw-group", self.t(K::FilterNsfw), p).child(
                self.check_btn("nsfw", self.t(K::FilterNsfw), self.prefs.hide_nsfw, p, cx)
                    .tooltip(self.t(K::FilterNsfwTip))
                    .on_click(cx.listener(|v, _, window, cx| v.toggle_nsfw(window, cx))),
            ),
        )
    }

    /// Aviso de Skyline/ARCropolis. O de "instalado" some de vez ao fechar; o de "faltando" não fecha.
    fn render_fw_notice(&self, p: &Pal, cx: &mut Context<Self>) -> Option<Div> {
        let (smash, missing) = (self.is_smash(), self.fw_missing());
        let ready = missing.as_deref() == Some("");
        if !(smash || self.mods.fw.as_ref().is_some_and(|f| f.needed)) || (ready && self.prefs.fw_ok_dismissed) {
            return None;
        }
        let text = match &missing {
            None => self.t(K::DependenciesNotice),
            Some(_) if ready => self.t(if smash { K::DependenciesReady } else { K::SkylineReady }),
            Some(list) => {
                self.tv(if smash { K::DependenciesMissing } else { K::SkylineMissing }, &[("list", list)])
            }
        };
        let dependencies = smash.then(|| {
            btn("dependencies", Kind::Default, p, cx)
                .icon(icon(Ico::Help))
                .label(self.t(K::Dependencies))
                .on_click(cx.listener(|v, _, window, cx| v.open_dependencies(window, cx)))
        });
        let install = (missing.is_some() && !ready).then(|| {
            btn("install-frameworks", Kind::Default, p, cx)
                .label(self.t(if smash { K::DependenciesInstallNow } else { K::SkylineInstallNow }))
                .off(self.busy)
                .on_click(cx.listener(|v, _, window, cx| v.install_frameworks(window, cx)))
        });
        let dismiss = ready.then(|| {
            self.icon_btn("dismiss-frameworks", Ico::X, K::Dismiss, p, cx).on_click(cx.listener(|v, _, _, cx| {
                v.prefs.fw_ok_dismissed = true;
                v.save_prefs(cx);
            }))
        });
        let tone = if ready { Tone::Ok } else { Tone::Warn };
        let buttons = [dependencies, install, dismiss].into_iter().flatten();
        Some(action_notice(tone, text, buttons, p).flex_none().mx(u(sp::PAGE)).mt(u(sp::MD)))
    }

    fn icon_btn(&self, id: &'static str, i: Ico, k: K, p: &Pal, cx: &Context<Self>) -> Button {
        btn(id, Kind::Icon, p, cx).icon(icon(i)).tooltip(self.t(k)).accessibility_label(self.t(k))
    }

    fn render_row(&self, ix: usize, p: &Pal, cx: &mut Context<Self>) -> AnyElement {
        let Some(row) = self.mods.rows.get(ix) else { return div().into_any_element() };
        let starts_block =
            matches!(row, Row::NszAlert | Row::Installed { .. } | Row::SectionHead(_) | Row::GbHead);
        let body: AnyElement = match row {
            Row::Head { update } => div().children(self.render_head(*update, p, cx)).into_any_element(),
            Row::NszAlert => self.render_nsz_alert(p, cx).into_any_element(),
            Row::Installed { .. } => self.render_installed(p, cx).into_any_element(),
            Row::SectionHead(s) => {
                let k = match s {
                    Section::Available => K::Available,
                    Section::Possible => K::Possible,
                    Section::SearchAll => K::SearchAll,
                };
                let head = panel_head(p).child(self.t(k)).child(count(self.section(*s).len().to_string(), p));
                panel_slice(true, false, p).child(head).into_any_element()
            }
            Row::Mod { section, ix, last, .. } => match self.section(*section).get(*ix) {
                Some(&i) => panel_slice(false, *last, p).children(self.render_mod(i, *last, p, cx)).into_any_element(),
                None => div().into_any_element(),
            },
            Row::Empty(_) => {
                let filtered = !self.gb.filter.search.trim().is_empty()
                    || self.mods.source.is_some()
                    || self.mods.only_match;
                let text = self.t(if filtered { K::NothingMatches } else { K::NoAvailable });
                panel_slice(false, true, p).child(panel_text(text, p)).into_any_element()
            }
            Row::Truncated => {
                let (shown, total) = (model::SEARCH_MAX.to_string(), self.mods.hits.len().to_string());
                let text = self.tv(K::Showing, &[("shown", &shown), ("total", &total)]);
                panel_slice(false, true, p).child(panel_text(text, p)).into_any_element()
            }
            Row::GbHead => self.render_gb_head(p, cx).into_any_element(),
            Row::GbNotice => {
                let text = strong_text(&self.t(K::GbWarnTitle), &format!(" {}", self.t(K::GbWarn)));
                // `padding`, não margem: a margem do filho vazaria para fora do painel
                panel_slice(false, false, p)
                    .px(u(sp::XL))
                    .pt(u(sp::LG))
                    .child(notice(Tone::Warn, text, p))
                    .into_any_element()
            }
            Row::GbCats(names) => self.render_gb_cats(names, p, cx).into_any_element(),
            Row::GbStatus(kind) => self.render_gb_status(*kind, self.mods.cols, p, cx).into_any_element(),
            Row::GbCards { row, cols } => self.render_gb_cards(*row, *cols, p, cx).into_any_element(),
            Row::GbMore(more) => self.render_gb_more(*more, p, cx).into_any_element(),
        };
        div().id(("row", ix)).w_full().when(starts_block, |d| d.pt(u(sp::XXL))).child(body).into_any_element()
    }

    fn render_head(&self, update: Option<bool>, p: &Pal, cx: &mut Context<Self>) -> Option<Div> {
        let g = self.selected_game()?;
        let cover = self.mods.covers.get(&g.tid.to_lowercase()).cloned();
        let update = update.map(|registered| {
            let (i, k, color) = if registered {
                (Ico::Check, K::UpdatePackageFound, p.ok)
            } else {
                (Ico::Alert, K::UpdatePackageUnregistered, p.warn_fg)
            };
            div()
                .id("update-package")
                .flex()
                .items_center()
                .gap(u(sp::XS))
                .text_size(u(font::SM))
                .text_color(color)
                .child(icon(i).size(u(dim::ICON_SM)))
                .child(self.t(k))
                .when(!registered, |d| d.tooltip(tip(self.t(K::UpdatePackageUnregisteredTip))))
        });
        Some(
            div()
                .flex()
                .items_center()
                .gap(u(sp::LG))
                .children(cover.map(|c| {
                    img(c).flex_none().size(u(56.)).rounded(u(radius::MD)).object_fit(ObjectFit::Cover)
                }))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(u(sp::XS))
                        .child(
                            div()
                                .text_size(u(font::XL))
                                .line_height(gpui_kit::relative(1.15))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(g.name.as_ref().unwrap_or(&g.tid).clone()),
                        )
                        .children(update),
                )
                .child(
                    btn("saves", Kind::Default, p, cx)
                        .icon(icon(Ico::Save))
                        .label(self.t(K::Saves))
                        .on_click(cx.listener(|v, _, window, cx| v.open_saves(window, cx))),
                )
                .child(
                    btn("play", Kind::Primary, p, cx)
                        .icon(icon(Ico::Play))
                        .label(self.t(K::Play))
                        .off(self.busy)
                        .on_click(cx.listener(|_, _, window, cx| {
                            cx.spawn_in(window, async move |this, cx| launch(&this, cx).await).detach();
                        })),
                ),
        )
    }

    fn render_nsz_alert(&self, p: &Pal, cx: &mut Context<Self>) -> Div {
        let text =
            strong_text(&self.t(K::NszCompressedTitle), &format!(" — {}", self.t(K::NszCompressedDesc)));
        let open = btn("open-nsz", Kind::Default, p, cx)
            .icon(icon(Ico::Nsz))
            .label(self.t(K::DecompressInNsz))
            .on_click(cx.listener(|v, _, window, cx| {
                let filter = v.selected_game().map(|g| g.name.as_ref().unwrap_or(&g.tid).clone());
                v.show_nsz(filter, window, cx);
            }));
        action_notice(Tone::Warn, text, [open], p)
    }

    fn render_installed(&self, p: &Pal, cx: &mut Context<Self>) -> Div {
        let (items, conflicts) = (&self.mods.installed, &self.mods.conflicts);
        let total = items.len() + conflicts.len();
        let outdated = self.outdated().len();
        let head = panel_head(p)
            .child(self.t(K::Installed))
            .child(count(items.len().to_string(), p))
            .child(div().flex_1())
            .when(outdated > 1, |d| {
                d.child(
                    btn("update-all", Kind::Default, p, cx)
                        .label(self.tv(K::UpdateAll, &[("n", &outdated.to_string())]))
                        .off(self.busy)
                        .on_click(cx.listener(|v, _, window, cx| v.update_all(window, cx))),
                )
            })
            .child(
                self.icon_btn("add-local", Ico::Plus, K::AddLocal, p, cx)
                    .off(self.busy)
                    .on_click(cx.listener(|v, _, window, cx| v.install_local(window, cx))),
            )
            .child(
                self.icon_btn("open-folder", Ico::Folder, K::OpenModFolder, p, cx)
                    .on_click(cx.listener(|v, _, window, cx| v.open_folder(window, cx))),
            );
        panel_slice(true, true, p)
            .child(head)
            .children(self.profile_bar().map(|profiles| self.render_profile_bar(profiles, p, cx)))
            .when(items.is_empty(), |d| d.child(panel_text(self.t(K::NoInstalled), p)))
            .children(items.iter().enumerate().map(|(n, i)| self.render_installed_row(n, i, n + 1 == total, p, cx)))
            .children(conflicts.iter().enumerate().map(|(n, c)| {
                let files = c.count.to_string();
                let title = self.tv(K::Conflict, &[("folders", &c.folders.join(" × ")), ("n", &files)]);
                row_box(items.len() + n + 1 == total, p).child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(name_line(("conflict", n), title).text_color(p.danger))
                        .child(sub_line(("sample", n), c.sample.clone(), p)),
                )
            }))
    }

    fn render_installed_row(&self, n: usize, i: &InstalledView, last: bool, p: &Pal, cx: &Context<Self>) -> Stateful<Div> {
        let (toggle, remove) = (i.item.folder.clone(), i.item.clone());
        row_box(last, p)
            .id(("installed", n))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .when(!i.enabled, |d| d.opacity(0.5))
                    .child(name_line("folder", i.item.folder.clone()))
                    .child(sub_line("mod-id", i.item.mod_id.clone(), p)),
            )
            .when(self.has_update(&i.item.folder), |d| {
                let (folder, key) = (i.item.folder.clone(), i.item.root_key.clone());
                d.child(badge(self.t(K::UpdateAvailable), Tone::Warn, p).flex_none()).child(
                    btn("update", Kind::Default, p, cx).label(self.t(K::UpdateMod)).off(self.busy).on_click(
                        cx.listener(move |v, _, window, cx| v.update_mod(folder.clone(), key.clone(), window, cx)),
                    ),
                )
            })
            .child(if i.item.destination == Destination::Save {
                badge(self.t(K::SaveBadge), Tone::Plain, p).into_any_element()
            } else {
                btn("toggle", Kind::Ghost, p, cx)
                    .label(self.t(if i.enabled { K::Disable } else { K::Enable }))
                    .tooltip(self.t(K::ToggleHint))
                    .on_click(cx.listener(move |v, _, window, cx| v.toggle_mod(&toggle, window, cx)))
                    .into_any_element()
            })
            .child(
                btn("remove", Kind::Danger, p, cx)
                    .label(self.t(K::Remove))
                    .off(self.busy)
                    .on_click(cx.listener(move |v, _, window, cx| v.ask_remove(remove.clone(), window, cx))),
            )
    }

    /// Mod do repositório e, em pacote com várias pastas, uma sublinha para cada uma.
    fn render_mod(&self, at: usize, last: bool, p: &Pal, cx: &Context<Self>) -> Option<Div> {
        let catalog = self.catalog.as_ref()?;
        let m = &catalog.mods[at];
        let (subs, installed) = (self.subs(at), self.is_installed(&m.id));
        let install = |id: ElementId, only: Option<String>, off: bool| {
            let catalog = catalog.clone();
            btn(id, Kind::Default, p, cx).off(off).on_click(cx.listener(move |v, _, window, cx| {
                v.install(catalog.mods[at].clone(), false, only.clone(), window, cx);
            }))
        };
        let size = |text: String| small(text, p.muted).flex_none().min_w(u(60.)).text_right();
        let version = m.version.clone().map(|ver| {
            let same = self.selected_game().is_some_and(|g| g.version.as_deref() == Some(ver.as_str()));
            badge(ver, if same { Tone::Ok } else { Tone::Plain }, p)
                .id("version")
                .when(same, |d| d.tooltip(tip(self.t(K::VersionMatch))))
        });
        let url = model::github_url(m);
        let tag = Some(source_label(m.source)).filter(|s| !s.is_empty());
        let line = row_box(last && subs.is_empty(), p)
            .child(
                div().flex_1().min_w_0().child(name_line("name", m.name.clone())).child(
                    div()
                        .flex()
                        .items_center()
                        .gap(u(sp::MD))
                        .children(tag.map(|s| {
                            small(s, p.muted)
                                .flex_none()
                                .px(u(sp::MD))
                                .rounded(u(radius::SM))
                                .border_1()
                                .border_color(p.border)
                        }))
                        .child(sub_line("path", model::mod_path(m).to_string(), p)),
                ),
            )
            .children(version)
            .child(size(if m.size > 0 { model::fmt_size(m.size, self.lang) } else { String::new() }))
            .child(
                install("install".into(), None, self.busy || installed)
                    .label(self.t(if installed { K::GbInstalled } else { K::Install })),
            )
            .child(
                btn("view", Kind::Ghost, p, cx)
                    .label(self.t(K::ViewGithub))
                    .on_click(move |_, _, cx| cx.open_url(&url)),
            );
        Some(div().child(line).when(!subs.is_empty(), |d| {
            d.child(
                div()
                    .bg(p.input)
                    .when(!last, |d| d.border_b_1().border_color(p.border_soft))
                    .when(last, |d| d.rounded_b(u(radius::LG - 1.)))
                    .children(subs.iter().enumerate().map(|(n, r)| {
                        row_box(n + 1 == subs.len(), p)
                            .py(u(sp::MD))
                            .pl(u(sp::PAGE))
                            .text_size(u(font::MD))
                            .child(name_line(("root", n), r.name.clone()).flex_1().min_w_0())
                            .child(size(self.tv(K::NFiles, &[("n", &r.file_count.to_string())])))
                            .child(
                                install(("install-root", n).into(), Some(r.key.clone()), self.busy)
                                    .label(self.t(K::Install)),
                            )
                    })),
            )
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn installed(items: usize) -> Row {
        Row::Installed { items, conflicts: 0, updates: 0, profiles: None }
    }

    fn cards(n: usize, more: bool) -> Vec<Row> {
        let mut rows = vec![Row::Head { update: None }, installed(0), Row::GbHead];
        rows.extend((0..n).map(|row| Row::GbCards { row, cols: 4 }));
        rows.push(Row::GbMore(more));
        rows
    }

    #[test]
    fn splice_keeps_prefix_and_suffix() {
        assert_eq!(row_splice(&cards(3, true), &cards(3, true)), None);
        // "Mostrar mais" e páginas novas entram depois dos cartões que já estavam lá
        assert_eq!(row_splice(&cards(3, true), &cards(5, true)), Some((6..6, 2)));
        assert_eq!(row_splice(&cards(3, true), &cards(5, false)), Some((6..7, 3)));
        assert_eq!(row_splice(&cards(5, true), &cards(3, true)), Some((6..8, 0)));
        // instalar um mod só troca a linha dos instalados
        let mut one = cards(3, true);
        one[1] = installed(1);
        assert_eq!(row_splice(&cards(3, true), &one), Some((1..2, 1)));
        assert_eq!(row_splice(&[], &one), Some((0..0, 7)));
        assert_eq!(row_splice(&one, &[]), Some((0..7, 0)));
        // linhas repetidas não podem contar nas duas pontas
        let same = |n| vec![Row::NszAlert; n];
        assert_eq!(row_splice(&same(2), &same(3)), Some((2..2, 1)));
        assert_eq!(row_splice(&same(3), &same(1)), Some((1..3, 0)));
    }

    #[test]
    fn splice_keeps_list_scroll() {
        let list = ListState::new(0, ListAlignment::Top, px(0.));
        let (old, new) = (cards(20, true), cards(33, true));
        list.splice(0..0, old.len());
        list.scroll_to(gpui_kit::ListOffset { item_ix: 15, offset_in_item: px(7.) });
        let (range, added) = row_splice(&old, &new).unwrap();
        list.splice(range, added);
        assert_eq!(list.item_count(), new.len());
        let top = list.logical_scroll_top();
        assert_eq!((top.item_ix, top.offset_in_item), (15, px(7.)));
    }

    #[test]
    fn card_columns_follow_width_and_zoom() {
        assert_eq!(card_cols(1440., 1.), 4);
        assert_eq!(card_cols(900., 1.), 2);
        assert_eq!(card_cols(400., 1.), 1);
        assert_eq!(card_cols(1514., 1.), 5);
        assert_eq!(card_cols(1513., 1.), 4);
        assert_eq!(card_cols(1440., 2.), 1);
    }
}

#[cfg(all(test, feature = "driver"))]
mod window_tests {
    use super::*;
    use crate::catalog::{Catalog, ModFile};
    use crate::gamebanana::GbMod;
    use crate::prefs::UiPrefs;
    use crate::ui::testing;
    use gpui_kit::TestAppContext;
    use gpui_kit::test::TestWindowExt as _;

    fn entry(source: Source, id: usize) -> ModEntry {
        ModEntry {
            id: format!("{}{id}", source.id_prefix()),
            tid: Some(SMASH_TID.into()),
            name: format!("Mod {id:03}"),
            version: Some("13.0.5".into()),
            kind: ModKind::Archive,
            files: vec![ModFile { src: id.to_string(), dest: String::new() }],
            size: 2 << 20,
            group: String::new(),
            source,
            revision: None,
        }
    }

    fn gb_mod(id: usize) -> GbMod {
        GbMod {
            entry: entry(Source::Gamebanana, id),
            thumb: None,
            likes: 1000 - id as u32,
            views: 5000,
            featured: false,
            nsfw: id == 0,
            category: Some(if id % 2 == 0 { "Skins" } else { "UI" }.into()),
        }
    }

    /// Jogo aberto com dados prontos, sem passar pelo backend.
    fn seed(v: &mut View, cx: &mut Context<View>) {
        v.emu_ready = true;
        v.emu_dir = Some("x".into());
        v.catalog = Some(Arc::new(Catalog {
            tree_sha: String::new(),
            fetched_at: 0,
            mods: (0..3).map(|i| entry(Source::Official, i)).collect(),
            names: HashMap::new(),
            schema: 0,
        }));
        v.mods.games = vec![Game {
            tid: SMASH_TID.into(),
            name: Some("Smash".into()),
            version: Some("13.0.5".into()),
            icon: None,
            is_compressed: false,
            update_file: None,
            update_registered: false,
        }];
        v.mods.selected = Some(SMASH_TID.into());
        v.gb.tid = SMASH_TID.into();
        v.gb.status = GbStatus::Ok;
        v.gb.mods = (0..121).map(gb_mod).collect();
        v.games_changed(cx);
        v.mods_changed(cx);
        v.gb_changed(cx);
    }

    impl View {
        pub(crate) fn fill_library(&mut self, n: usize) {
            self.mods.installed = (0..n)
                .map(|i| InstalledView {
                    enabled: i % 2 == 0,
                    item: install::Installed {
                        emu: Emu::Eden,
                        destination: Destination::Emulator,
                        tid: SMASH_TID.into(),
                        folder: format!("Mod {i}"),
                        mod_id: format!("gamebanana:{i}"),
                        root_key: String::new(),
                        name: format!("Mod {i}"),
                        version: None,
                        installed_at: 0,
                        revision: None,
                    },
                })
                .collect();
            self.profiles.list = (0..n)
                .map(|i| profiles::Profile {
                    emu: Emu::Eden,
                    tid: SMASH_TID.into(),
                    name: format!("Profile with a long name {i}"),
                    folders: vec![format!("Mod {i}")],
                })
                .collect();
            self.saves = (0..n as u64)
                .map(|i| crate::saves::SaveBackup { id: i.to_string(), created_at: i, bytes: 1 << 20 })
                .collect();
            self.error = Some("Falha ao restaurar save: ".repeat(8));
        }
    }

    #[gpui_kit::test]
    fn updates_and_profiles_show_only_what_applies(cx: &mut TestAppContext) {
        let prefs = UiPrefs { lang: Some(Lang::En), guide_seen: true, auto_update: false, ..Default::default() };
        let (window, view) = testing::open(prefs, cx);
        cx.update_window(window, |_, window, cx| {
            view.update(cx, seed);
            let update = |i: usize, tid: &str| ModUpdate { tid: tid.into(), folder: format!("Mod {i}") };
            view.update(cx, |v, cx| {
                v.fill_library(3);
                v.error = None;
                v.mods.updates = vec![update(1, SMASH_TID), update(2, "0100000000000001")];
                v.mods_changed(cx);
            });
            window.render_frame(cx);
            assert_eq!(view.read(cx).outdated(), ["Mod 1"]);
            assert!(window.try_find("update-all").is_none());

            view.update(cx, |v, cx| {
                v.mods.updates.push(update(0, SMASH_TID));
                v.mods_changed(cx);
            });
            window.render_frame(cx);
            assert!(window.try_find("update-all").is_some());
            let bar = view.read(cx).profile_bar().unwrap();
            assert_eq!(bar.iter().map(|(_, on)| *on).collect::<Vec<_>>(), [false; 3]);

            view.update(cx, |v, _| {
                v.mods.installed[2].enabled = false;
                assert!(v.profile_bar().unwrap()[0].1);
                for i in &mut v.mods.installed {
                    i.item.destination = Destination::Save;
                }
                assert!(v.profile_bar().is_none());
            });
        })
        .unwrap();
    }

    #[gpui_kit::test]
    fn panes_filters_and_show_more(cx: &mut TestAppContext) {
        let prefs =
            UiPrefs { lang: Some(Lang::En), guide_seen: true, auto_update: false, ..Default::default() };
        let (window, view) = testing::open(prefs, cx);
        // tudo num só passo: as respostas do backend real ficam para depois
        cx.update_window(window, |_, window, cx| {
            view.update(cx, seed);
            view.update(cx, |v, _| v.gb.show_first_page());
            window.render_frame(cx);
            let rows = |cx: &gpui_kit::App| view.read(cx).mods.rows.clone();
            assert!(rows(cx).contains(&Row::Mod { section: Section::Available, ix: 2, subs: 0, last: true }));

            // pacote com duas pastas ganha sublinhas
            view.update(cx, |v, cx| {
                let root = |key: &str| RootInfo {
                    key: key.into(),
                    name: key.into(),
                    file_count: 1,
                };
                v.mods.contents.insert("1".into(), vec![root("a"), root("b")]);
                v.mods_changed(cx);
            });
            window.render_frame(cx);
            assert!(rows(cx).contains(&Row::Mod { section: Section::Available, ix: 1, subs: 2, last: false }));

            window.click("view-gb", cx);
            window.render_frame(cx);
            let cards = |cx: &gpui_kit::App| {
                rows(cx).iter().filter(|r| matches!(r, Row::GbCards { .. })).count()
            };
            let cols = view.read(cx).mods.cols;
            assert_eq!(cards(cx), 50usize.div_ceil(cols));

            // "Mostrar mais" não volta ao topo
            let list = view.read(cx).mods.list.clone();
            list.scroll_to_end();
            window.render_frame(cx);
            window.render_frame(cx);
            let before = list.logical_scroll_top();
            assert!(before.item_ix > 0);
            window.click("gb-more", cx);
            window.render_frame(cx);
            assert_eq!(cards(cx), 100usize.div_ceil(cols));
            assert_eq!(list.logical_scroll_top().item_ix, before.item_ix);

            // 121 mods, um deles 18+, escondido por padrão; a categoria filtra os demais
            view.update(cx, |v, cx| {
                v.gb.filter.category = "UI".into();
                v.gb_changed(cx);
            });
            window.render_frame(cx);
            assert_eq!(view.read(cx).gb.visible_len(), 60);
            assert_eq!(rows(cx).last(), Some(&Row::GbMore(false)));
        })
        .unwrap();
    }
}
