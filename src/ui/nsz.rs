//! Aba NSZ: arquivos de jogo agrupados, compressão, verificação e log.
//! As funções puras (`kind_of`, `base_key`, nomes e grupos) ficam em `model.rs`.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, AppContext as _, Context, Entity, FontWeight, Hsla, Image, InteractiveElement as _, IntoElement,
    ListAlignment, ListState, ParentElement as _, Role, ScrollHandle, SharedString,
    StatefulInteractiveElement as _, Styled as _, Subscription, Task, TestSupportExt as _, Window, div,
    list, percentage, px, relative,
};

use super::theme::{Pal, clear, dim, font, radius, sp, u};
use super::widgets::{
    BtnExt as _, Ico, Kind, Tone, avatar, badge, btn, count, icon, panel, progress_track, search_box, seg, seg_btn,
    small, spinner, switch, tip,
};
use super::{Tab, View, back, block, file_dialog, model};
use crate::emu::{Kind as Emu, RomFile};
use crate::i18n::{self, K, Lang};
use crate::nsz::NszResult;
use crate::{app, nsz, rt};

/// Quanto do log fica na tela, em caracteres.
const LOG_MAX: usize = 6000;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Op {
    Compress,
    Decompress,
    Verify,
    Info,
}

impl Op {
    /// Nome da operação no backend.
    fn name(self) -> &'static str {
        match self {
            Op::Compress => "compress",
            Op::Decompress => "decompress",
            Op::Verify => "verify",
            Op::Info => "info",
        }
    }

    fn verb(self) -> K {
        match self {
            Op::Compress => K::RunCompress,
            Op::Decompress => K::RunDecompress,
            Op::Verify => K::RunVerify,
            Op::Info => K::RunInfo,
        }
    }
}

struct Running {
    path: String,
    name: String,
    op: Op,
    stage: &'static str,
    /// Porcentagem e etapa informadas pelo nsz.
    step: Option<(Option<f64>, String)>,
    start: Instant,
    /// Redesenha o tempo a cada segundo; parar a operação para o relógio.
    _tick: Task<()>,
}

/// Resultado mostrado na linha do arquivo.
struct Outcome {
    ok: bool,
    /// Falha do backend fica crua, em português; é traduzida ao desenhar.
    text: String,
}

struct Item {
    rom: RomFile,
    name: String,
    kind: Option<model::RomKind>,
}

struct Group {
    key: String,
    name: String,
    size: u64,
    items: Vec<Item>,
}

pub(crate) struct NszState {
    roms: Vec<RomFile>,
    picked: Vec<RomFile>,
    /// Linhas prontas: refeitas por `rebuild`, não a cada quadro.
    groups: Vec<Group>,
    /// Arquivos depois e antes do filtro.
    shown: usize,
    total: usize,
    filtering: bool,
    /// Grupos fora do estado inicial (fechado sem filtro, aberto com filtro).
    toggled: HashSet<String>,
    list: ListState,
    /// Zoom com que a lista foi medida.
    zoom: f32,
    delete_source: bool,
    what_open: bool,
    can_verify: bool,
    log: String,
    log_scroll: ScrollHandle,
    cur: Option<Running>,
    results: HashMap<String, Outcome>,
    /// Capas dos grupos que não estão na lista de jogos, buscadas uma vez por sessão.
    covers: HashMap<String, Arc<Image>>,
    cover_tried: HashSet<String>,
    search: Entity<InputState>,
    /// Leitura das pastas; uma nova cancela a anterior.
    loading: Task<()>,
    _search_sub: Subscription,
}

impl NszState {
    pub(crate) fn new(lang: Lang, window: &mut Window, cx: &mut Context<View>) -> Self {
        let search =
            cx.new(|cx| InputState::new(window, cx).placeholder(i18n::t(lang, "", K::FilterRoms, &[])));
        let _search_sub = cx.subscribe(&search, |v, _, e: &InputEvent, cx| {
            if matches!(e, InputEvent::Change) {
                v.nsz.rebuild(cx);
                cx.notify();
            }
        });
        Self {
            roms: Vec::new(),
            picked: Vec::new(),
            groups: Vec::new(),
            shown: 0,
            total: 0,
            filtering: false,
            toggled: HashSet::new(),
            list: ListState::new(2, ListAlignment::Top, px(400.)),
            zoom: 1.,
            delete_source: false,
            what_open: false,
            can_verify: true,
            log: String::new(),
            log_scroll: ScrollHandle::new(),
            cur: None,
            results: HashMap::new(),
            covers: HashMap::new(),
            cover_tried: HashSet::new(),
            search,
            loading: Task::ready(()),
            _search_sub,
        }
    }

    /// Refaz os grupos depois de mudar arquivos ou filtro, sem perder a rolagem.
    fn rebuild(&mut self, cx: &App) {
        let filter = self.search.read(cx).value();
        if self.filtering == filter.is_empty() {
            self.filtering = !filter.is_empty();
            self.toggled.clear();
        }
        let all = model::rom_list(&self.picked, &self.roms);
        let shown = model::filter_roms(&all, &filter);
        (self.total, self.shown) = (all.len(), shown.len());
        self.groups = model::rom_groups(shown)
            .into_iter()
            .map(|g| Group {
                items: g
                    .items
                    .iter()
                    .map(|r| Item {
                        rom: (*r).clone(),
                        name: model::item_name(&r.name, &g.name),
                        kind: model::kind_of(&r.name),
                    })
                    .collect(),
                key: g.key,
                name: g.name,
                size: g.size,
            })
            .collect();
        let top = self.list.logical_scroll_top();
        // cabeçalho + grupos (ou o painel vazio)
        self.list.reset(1 + self.groups.len().max(1));
        self.list.scroll_to(top);
    }

    fn is_open(&self, key: &str) -> bool {
        self.filtering != self.toggled.contains(key)
    }

    fn set_log(&mut self, log: String) {
        self.log = log;
        keep_tail(&mut self.log);
        self.log_scroll.scroll_to_bottom();
    }
}

/// Descarta o começo do log, em fronteira de `char`.
fn keep_tail(log: &mut String) {
    if log.len() > LOG_MAX {
        if let Some((i, _)) = log.char_indices().rev().nth(LOG_MAX - 1) {
            log.drain(..i);
        }
    }
}

fn file_name(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

impl View {
    /// Abre a aba, com a busca preenchida quando vem do aviso de jogo compactado.
    pub(crate) fn show_nsz(&mut self, filter: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        self.tab = Tab::Nsz;
        self.error = None;
        if let Some(f) = filter {
            self.nsz.search.update(cx, |s, cx| s.set_value(f, window, cx));
            self.nsz.rebuild(cx);
        }
        self.load_roms(cx);
        cx.notify();
    }

    /// Chamado por `reload_emu`: outro emulador, outros arquivos.
    pub(crate) fn nsz_reset(&mut self, cx: &mut Context<Self>) {
        self.nsz.loading = Task::ready(());
        self.nsz.roms.clear();
        self.nsz.picked.clear();
        self.nsz.log.clear();
        self.nsz.rebuild(cx);
        cx.notify();
    }

    /// Configurações desativa "Remover ferramentas" enquanto isto for verdadeiro.
    pub(crate) fn nsz_running(&self) -> bool {
        self.nsz.cur.is_some()
    }

    pub(crate) fn nsz_lang_changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.t(K::FilterRoms);
        self.nsz.search.update(cx, |s, cx| s.set_placeholder(text, window, cx));
    }

    // ------------------------------------------------------------ eventos

    // `mod.rs` chama `cx.notify()` uma vez por lote. O resultado da operação chega por outra tarefa:
    // evento que sobrar depois dele não vale mais.

    pub(crate) fn on_nsz_stage(&mut self, stage: &'static str) {
        if let Some(cur) = &mut self.nsz.cur {
            cur.stage = stage;
            if stage == "fallback" {
                self.nsz.log.clear();
            }
        }
    }

    pub(crate) fn on_nsz_progress(&mut self, percent: Option<f64>, step: String) {
        if let Some(cur) = &mut self.nsz.cur {
            cur.step = Some((percent, step));
        }
    }

    pub(crate) fn on_nsz_log(&mut self, line: String) {
        if self.nsz.cur.is_some() {
            self.nsz.log.push_str(&line);
            self.nsz.log.push('\n');
            keep_tail(&mut self.nsz.log);
            self.nsz.log_scroll.scroll_to_bottom();
        }
    }

    // ------------------------------------------------------------ arquivos

    /// Não limpa `error`: também roda no fim de uma operação, que pode ter falhado.
    pub(crate) fn load_roms(&mut self, cx: &mut Context<Self>) {
        let app = self.app.clone();
        self.nsz.loading = cx.spawn(async move |this, cx| {
            let read = block(move || Ok((nsz::nsz_can_verify(app.clone()), nsz::list_roms(app)))).await;
            this.update(cx, |v, cx| {
                let roms = read.and_then(|(can_verify, roms)| {
                    v.nsz.can_verify = can_verify;
                    roms
                });
                v.nsz.roms = roms.unwrap_or_else(|e| {
                    v.error = Some(e);
                    Vec::new()
                });
                v.nsz.rebuild(cx);
                v.load_rom_covers(cx);
                cx.notify();
            })
            .ok();
        });
    }

    fn rom_cover(&self, key: &str) -> Option<&Arc<Image>> {
        self.mods.covers.get(key).or_else(|| self.nsz.covers.get(key))
    }

    /// Busca, uma por vez, as capas que faltam. Falha é silenciosa: ficam as iniciais.
    fn load_rom_covers(&mut self, cx: &mut Context<Self>) {
        let mut keys = Vec::new();
        for g in &self.nsz.groups {
            let is_tid = g.key.len() == 16 && g.key.bytes().all(|b| b.is_ascii_hexdigit());
            if is_tid && self.rom_cover(&g.key).is_none() && !self.nsz.cover_tried.contains(&g.key) {
                keys.push(g.key.clone());
            }
        }
        if keys.is_empty() {
            return;
        }
        self.nsz.cover_tried.extend(keys.iter().cloned());
        let app = self.app.clone();
        cx.spawn(async move |this, cx| {
            for key in keys {
                let Ok(Some(bytes)) = rt::spawn(app::game_cover(app.clone(), key.clone())).await else { continue };
                let alive = this.update(cx, |v, cx| {
                    v.nsz.covers.insert(key, super::images::jpeg(bytes));
                    cx.notify();
                });
                if alive.is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    fn pick_rom(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let dialog =
            file_dialog(window).add_filter(self.t(K::SwitchGames), &["nsp", "xci", "nsz", "xcz"]).pick_file();
        cx.spawn(async move |this, cx| {
            let Some(file) = dialog.await else { return };
            let path = file.path().to_string_lossy().into_owned();
            this.update(cx, |v, cx| v.add_picked(path, cx)).ok();
        })
        .detach();
    }

    fn add_picked(&mut self, path: String, cx: &mut Context<Self>) {
        if self.nsz.picked.iter().any(|r| r.path == path) {
            return;
        }
        let name = file_name(&path).to_string();
        let ext = name.rsplit('.').next().unwrap_or_default().to_lowercase();
        self.nsz.picked.push(RomFile { path, name, ext, size: 0 });
        self.nsz.rebuild(cx);
        self.load_rom_covers(cx);
        cx.notify();
    }

    // ------------------------------------------------------------ operações

    fn run_nsz(&mut self, op: Op, rom: RomFile, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.begin_nsz(op, &rom, cx);
        let delete = self.nsz.delete_source && matches!(op, Op::Compress | Op::Decompress);
        let run = back(nsz::nsz_run(self.app.clone(), op.name().into(), rom.path.clone(), delete));
        cx.spawn(async move |this, cx| {
            let res = run.await;
            this.update(cx, |v, cx| {
                v.finish_nsz(op, rom, delete, res, cx);
                v.load_roms(cx);
            })
            .ok();
        })
        .detach();
    }

    fn begin_nsz(&mut self, op: Op, rom: &RomFile, cx: &mut Context<Self>) {
        self.busy = true;
        self.notice = None;
        self.error = None;
        self.progress = None;
        self.nsz.log.clear();
        self.nsz.results.remove(&rom.path);
        self.nsz.cur = Some(Running {
            path: rom.path.clone(),
            name: model::clean_name(&rom.name),
            op,
            stage: "run",
            step: None,
            start: Instant::now(),
            _tick: cx.spawn(async move |this, cx| {
                loop {
                    cx.background_executor().timer(Duration::from_secs(1)).await;
                    if this.update(cx, |_, cx| cx.notify()).is_err() {
                        break;
                    }
                }
            }),
        });
        cx.notify();
    }

    fn finish_nsz(
        &mut self,
        op: Op,
        rom: RomFile,
        deleted: bool,
        res: Result<NszResult, String>,
        cx: &mut Context<Self>,
    ) {
        let took = self.nsz_elapsed();
        self.nsz.cur = None;
        self.progress = None;
        self.busy = false;
        cx.notify();
        let res = match res {
            Ok(res) => res,
            Err(e) => {
                self.nsz.results.insert(rom.path, Outcome { ok: false, text: e.clone() });
                self.error = Some(e);
                return;
            }
        };
        self.nsz.set_log(res.log);
        let text = if !res.ok {
            self.error = Some(self.t(K::NszFailed));
            self.t(K::FailedShort)
        } else {
            let (notice, text) = match op {
                Op::Verify => (self.t(K::VerifyOk), self.t(K::VerifyOk)),
                Op::Info => (self.t(K::InfoBelow), self.t(K::InfoBelow)),
                Op::Compress | Op::Decompress => {
                    let file = res.output.as_deref().map_or(rom.name.as_str(), file_name);
                    let text = match res.output_size {
                        Some(size) if size > 0 && rom.size > 0 => format!(
                            "{} → {} · {took}",
                            model::fmt_size(rom.size, self.lang),
                            model::fmt_size(size, self.lang)
                        ),
                        _ => took,
                    };
                    (self.tv(K::Done, &[("file", file)]), text)
                }
            };
            self.notice = Some(notice);
            if deleted {
                self.nsz.picked.retain(|p| p.path != rom.path);
                self.nsz.rebuild(cx);
            }
            text
        };
        if let Some(output) = res.output {
            self.nsz.results.insert(output, Outcome { ok: res.ok, text: text.clone() });
        }
        self.nsz.results.insert(rom.path, Outcome { ok: res.ok, text });
    }

    fn nsz_elapsed(&self) -> String {
        model::fmt_duration(self.nsz.cur.as_ref().map_or(0, |c| c.start.elapsed().as_millis() as u64))
    }

    /// Texto da etapa atual: preparo da ferramenta ou "etapa 42%".
    fn nsz_stage_text(&self, cur: &Running) -> String {
        match (cur.stage, &cur.step) {
            ("tool", _) => self.t(K::StageTool),
            ("legacy", _) => self.t(K::StageLegacy),
            (_, Some((Some(percent), step))) => format!("{step} {percent:.0}%").trim_start().to_string(),
            (_, Some((None, step))) => step.clone(),
            (_, None) => String::new(),
        }
    }

    // ------------------------------------------------------------ desenho

    pub(crate) fn render_nsz(&mut self, _: &Pal, cx: &mut Context<Self>) -> AnyElement {
        if self.nsz.zoom != self.zoom {
            self.nsz.zoom = self.zoom;
            self.nsz.list.remeasure();
        }
        div()
            .relative()
            .flex_1()
            .min_h_0()
            .child(
                list(self.nsz.list.clone(), cx.processor(|v: &mut Self, ix, _, cx| v.render_nsz_item(ix, cx)))
                    .size_full(),
            )
            .vertical_scrollbar(&self.nsz.list)
            .into_any_element()
    }

    /// Item 0 é o cabeçalho; depois vêm os grupos, ou o painel vazio.
    fn render_nsz_item(&self, ix: usize, cx: &mut Context<Self>) -> AnyElement {
        let p = &self.pal();
        let groups = self.nsz.groups.len();
        let (content, gap) = match ix {
            0 => (self.render_nsz_head(p, cx), sp::MD),
            _ if groups == 0 => (self.render_no_roms(p), sp::XXL),
            _ => (self.render_rom_group(ix - 1, cx), if ix < groups { sp::LG } else { sp::XXL }),
        };
        div()
            .w_full()
            .flex()
            .justify_center()
            .px(u(sp::PAGE))
            .pb(u(gap))
            .when(ix == 0, |d| d.pt(u(40.)))
            .child(div().w_full().min_w_0().max_w(u(880.)).child(content))
            .into_any_element()
    }

    fn render_no_roms(&self, p: &Pal) -> AnyElement {
        div()
            .flex()
            .items_center()
            .justify_center()
            .min_h(u(120.))
            .px(u(sp::XL))
            .rounded(u(radius::LG))
            .border_1()
            .border_color(p.border)
            .text_size(u(font::MD))
            .text_color(p.muted)
            .child(self.t(K::NoRoms))
            .into_any_element()
    }

    /// Título, escolha de arquivo, opção de apagar, andamento, log e o título das ROMs com a busca.
    fn render_nsz_head(&self, p: &Pal, cx: &mut Context<Self>) -> AnyElement {
        let open = self.nsz.what_open;
        let intro = if self.emu == Emu::Eden { K::NszIntro } else { K::NszIntroOther };
        let what = self.t(K::NszWhat);
        let pick = self.t(K::PickFile);
        let delete = self.nsz.delete_source;
        let emus = [Emu::Eden, Emu::Yuzu, Emu::Ryujinx].map(|kind| {
            let name = i18n::emu_name(kind);
            seg_btn(name, name, self.emu == kind, p, cx).off(self.busy).on_click(cx.listener(move |v, _, window, cx| {
                if v.emu != kind {
                    v.switch_emu(kind, window, cx);
                }
            }))
        });
        let heading = div()
            .flex()
            .flex_col()
            .gap(u(sp::MD))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(u(sp::MD))
                    .min_h(u(dim::CONTROL))
                    .child(div().text_size(u(font::XL)).font_weight(FontWeight::SEMIBOLD).child(self.t(K::NszTitle)))
                    .child(seg("nsz-emu", self.t(K::Emulator), p).children(emus)),
            )
            .child(div().line_height(relative(1.5)).text_color(p.muted).child(self.t(K::NszSub)))
            .child(
                div().flex().child(
                    div()
                        .id("nsz-what")
                        .test_support()
                        .role(Role::Button)
                        .aria_label(what.clone())
                        .aria_expanded(open)
                        .tab_index(0)
                        .flex()
                        .items_center()
                        .gap(u(sp::MD))
                        .rounded(u(radius::SM))
                        .border_1()
                        .border_color(clear())
                        .focus_visible(|s| s.border_color(p.focus))
                        .cursor_pointer()
                        .text_size(u(font::MD))
                        .line_height(u(14.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.fg_soft)
                        .child(chevron(open, dim::ICON_MD, p.fg_soft))
                        .child(what)
                        .on_click(cx.listener(|v, _, _, cx| {
                            v.nsz.what_open = !v.nsz.what_open;
                            cx.notify();
                        })),
                ),
            )
            .when(open, |d| d.child(div().text_size(u(font::MD)).text_color(p.muted).child(self.t(intro))));
        let drop = panel(p)
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(u(sp::LG))
            .h(u(180.))
            .child(icon(Ico::Zip).size(u(32.)).text_color(p.muted))
            .child(
                btn("pick-rom", Kind::Primary, p, cx)
                    .h(u(36.))
                    .px(u(sp::XL))
                    .icon(icon(Ico::Plus).size(u(dim::ICON)).mr(u(sp::XS)))
                    .accessibility_label(pick.clone())
                    .child(div().text_size(u(font::MD)).child(pick))
                    .off(self.busy)
                    .on_click(cx.listener(|v, _, window, cx| v.pick_rom(window, cx))),
            );
        let option = panel(p)
            .flex()
            .items_center()
            .justify_between()
            .gap(u(sp::XL))
            .min_h(u(56.))
            .px(u(sp::XL))
            .py(u(sp::MD))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(u(sp::XS))
                    .min_w_0()
                    .line_height(relative(1.2))
                    .child(div().font_weight(FontWeight::MEDIUM).child(self.t(K::DeleteOriginal)))
                    .child(small(self.t(if delete { K::QuickVerifyHint } else { K::DeleteOriginalSub }), p.muted)),
            )
            .child(
                switch("delete-source", self.t(K::DeleteOriginal), delete, p)
                    .on_click(cx.listener(|v, _, _, cx| {
                        v.nsz.delete_source = !v.nsz.delete_source;
                        cx.notify();
                    }))
                    .test_support(),
            );
        let log = (!self.nsz.log.is_empty()).then(|| {
            div()
                .relative()
                .rounded(u(radius::MD))
                .bg(p.input)
                .child(
                    div()
                        .id("nsz-log")
                        .test_support()
                        .max_h(u(120.))
                        .p(u(sp::LG))
                        .overflow_y_scroll()
                        .track_scroll(&self.nsz.log_scroll)
                        .font_family(cx.theme().mono_font_family.clone())
                        .text_size(u(font::SM))
                        .child(self.nsz.log.trim_end().to_string()),
                )
                .vertical_scrollbar(&self.nsz.log_scroll)
        });
        let roms = div()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(u(sp::MD))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(u(sp::MD))
                    .child(div().font_weight(FontWeight::SEMIBOLD).child(self.t(K::RomsTitle)))
                    .when(self.nsz.filtering, |d| {
                        let (shown, total) = (self.nsz.shown.to_string(), self.nsz.total.to_string());
                        d.child(small(self.tv(K::RomCount, &[("shown", &shown), ("total", &total)]), p.muted))
                    }),
            )
            .child(search_box(&self.nsz.search, self.t(K::FilterRoms), p).w(u(260.)));
        div()
            .flex()
            .flex_col()
            .gap(u(sp::XXL))
            .child(heading)
            .child(drop)
            .child(option)
            .children(self.nsz.cur.as_ref().map(|cur| self.render_running(cur, p)))
            .children(log)
            .child(roms)
            .into_any_element()
    }

    fn render_running(&self, cur: &Running, p: &Pal) -> AnyElement {
        let verb = self.t(cur.op.verb());
        let percent = cur.step.as_ref().and_then(|(percent, _)| *percent);
        div()
            .id("nsz-running")
            .test_support()
            .role(Role::ProgressIndicator)
            .aria_label(self.t(K::NszProgress))
            .aria_value(format!("{verb} {}", cur.name))
            .aria_min_numeric_value(0.)
            .aria_max_numeric_value(100.)
            .when_some(percent, |d, v| d.aria_numeric_value(v.round()))
            .px(u(sp::LG))
            .py(u(sp::MD))
            .rounded(u(radius::MD))
            .bg(p.input)
            .border_1()
            .border_color(p.border)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(u(sp::MD))
                    .mb(u(sp::MD))
                    .child(div().flex_none().font_weight(FontWeight::SEMIBOLD).child(verb))
                    .child(div().min_w_0().truncate().child(cur.name.clone()))
                    .child(div().flex_none().text_color(p.muted).child(self.nsz_stage_text(cur)))
                    .child(div().flex_1())
                    .child(div().flex_none().text_color(p.muted).child(self.nsz_elapsed())),
            )
            .child(progress_track("nsz-bar", percent.map(|v| v as f32), p))
            .into_any_element()
    }

    fn render_rom_group(&self, ix: usize, cx: &mut Context<Self>) -> AnyElement {
        let p = &self.pal();
        let g = &self.nsz.groups[ix];
        let open = self.nsz.is_open(&g.key);
        let avatar = avatar(self.rom_cover(&g.key).cloned(), model::initials(&g.name), dim::AVATAR, p);
        let head = div()
            .id("head")
            .test_support()
            .role(Role::Button)
            .aria_label(g.name.clone())
            .aria_expanded(open)
            .tab_index(0)
            .flex()
            .items_center()
            .gap(u(sp::MD))
            .px(u(sp::XL - 1.))
            .py(u(sp::LG - 1.))
            .rounded(u(radius::LG - 1.))
            .border_1()
            .border_color(clear())
            .focus_visible(|s| s.border_color(p.focus))
            .cursor_pointer()
            .text_size(u(font::MD))
            .font_weight(FontWeight::MEDIUM)
            .child(chevron(open, dim::ICON, p.muted))
            .child(avatar)
            .child(div().min_w_0().truncate().child(g.name.clone()))
            .child(count(g.items.len().to_string(), p))
            .child(small(model::fmt_size(g.size, self.lang), p.muted).flex_none())
            .on_click(cx.listener(move |v, _, _, cx| {
                let Some(g) = v.nsz.groups.get(ix) else { return };
                if !v.nsz.toggled.remove(&g.key) {
                    v.nsz.toggled.insert(g.key.clone());
                }
                v.nsz.list.remeasure_items(ix + 1..ix + 2);
                cx.notify();
            }));
        let last = g.items.len() - 1;
        div()
            .id(SharedString::from(g.key.clone()))
            .w_full()
            .when(ix + 1 < self.nsz.groups.len(), |d| d.pb(u(sp::LG)))
            .child(
                panel(p).child(head).when(open, |d| {
                    d.child(
                        div()
                            .border_t_1()
                            .border_color(p.border)
                            .children(g.items.iter().enumerate().map(|(i, item)| {
                                self.render_rom(item, i == last, p, cx)
                            })),
                    )
                }),
            )
            .into_any_element()
    }

    fn render_rom(&self, item: &Item, last: bool, p: &Pal, cx: &mut Context<Self>) -> AnyElement {
        let r = &item.rom;
        let sub = div().flex().items_center().gap(u(sp::XS)).text_size(u(font::SM)).text_color(p.muted);
        let line = |text: String| div().min_w_0().truncate().child(text);
        let running = self.nsz.cur.as_ref().filter(|c| c.path == r.path);
        let sub = if let Some(cur) = running {
            sub.child(spinner(12., cx).icon(icon(Ico::Refresh)))
                .child(line(format!("{}… {}", self.t(cur.op.verb()), self.nsz_elapsed())))
        } else if let Some(res) = self.nsz.results.get(&r.path) {
            let (ico, text) = if res.ok {
                (Ico::Check, res.text.clone())
            } else {
                (Ico::X, i18n::tr_err(self.lang, &res.text))
            };
            sub.when(!res.ok, |d| d.text_color(p.danger)).child(icon(ico).size(u(dim::ICON_SM)).flex_none()).child(line(text))
        } else if r.size > 0 {
            sub.child(line(format!("{} · {}", r.ext.to_uppercase(), model::fmt_size(r.size, self.lang))))
        } else {
            sub.child(line(r.ext.to_uppercase()))
        };
        let action = |op: Op, k: K, cx: &mut Context<Self>| {
            let rom = r.clone();
            btn(op.name(), Kind::Ghost, p, cx)
                .label(self.t(k))
                .off(self.busy)
                .on_click(cx.listener(move |v, _, _, cx| v.run_nsz(op, rom.clone(), cx)))
        };
        let convert = match r.ext.as_str() {
            "nsp" | "xci" => Some((Op::Compress, K::Compress)),
            "nsz" | "xcz" => Some((Op::Decompress, K::Decompress)),
            _ => None,
        };
        div()
            .id(SharedString::from(r.path.clone()))
            .test_support()
            .tooltip(tip(r.path.clone()))
            .flex()
            .items_center()
            .gap(u(sp::MD))
            .px(u(sp::XL))
            .py(u(sp::MD))
            .map(|d| if last { d.rounded_b(u(radius::LG - 1.)) } else { d.border_b_1().border_color(p.border_soft) })
            .hover(|s| s.bg(p.ghost))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(u(sp::MD))
                            .font_weight(FontWeight::MEDIUM)
                            .children(item.kind.map(|k| badge(self.t(k.key()), Tone::Plain, p).text_size(u(font::XS))))
                            .child(line(item.name.clone())),
                    )
                    .child(sub),
            )
            .when(self.nsz.can_verify, |d| d.child(action(Op::Verify, K::Verify, cx)))
            .child(action(Op::Info, K::Info, cx))
            .children(convert.map(|(op, k)| {
                action(op, k, cx).min_w(u(108.)).text_color(p.fg).border_1().border_color(p.border)
            }))
            .into_any_element()
    }
}

/// Seta que aponta para baixo quando a seção está aberta.
fn chevron(open: bool, size: f32, color: Hsla) -> impl IntoElement {
    icon(Ico::Chev).size(u(size)).flex_none().text_color(color).when(open, |i| i.rotate(percentage(0.25)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn log_keeps_last_chars_on_char_boundary() {
        let mut log = "é".repeat(LOG_MAX) + "fim\n";
        keep_tail(&mut log);
        assert_eq!(log.chars().count(), LOG_MAX);
        assert!(log.ends_with("éfim\n"));
        // muitos bytes, mas dentro do limite de caracteres
        let mut short = "é".repeat(LOG_MAX - 1);
        keep_tail(&mut short);
        assert_eq!(short.chars().count(), LOG_MAX - 1);
    }

    #[test]
    fn file_name_accepts_both_separators() {
        assert_eq!(file_name(r"C:\jogos\a.nsp"), "a.nsp");
        assert_eq!(file_name("/jogos/a.nsp"), "a.nsp");
        assert_eq!(file_name("a.nsp"), "a.nsp");
    }
}

#[cfg(all(test, feature = "driver"))]
mod window_tests {
    use super::*;
    use crate::prefs::UiPrefs;
    use crate::ui::testing;
    use gpui_kit::TestAppContext;
    use gpui_kit::test::TestWindowExt as _;

    const BASE: &str = "/roms/Jogo [0100000000010000][v0].nsp";
    const UPDATE: &str = "/roms/Jogo [0100000000010800][v65536].nsz";
    const KEY: &str = "0100000000010000";

    fn rom(path: &str, size: u64) -> RomFile {
        let name = file_name(path).to_string();
        let ext = name.rsplit('.').next().unwrap().to_string();
        RomFile { path: path.into(), name, ext, size }
    }

    fn setup(v: &mut View, cx: &mut Context<View>) {
        v.emu_ready = true;
        v.emu_dir = Some("/emu".into());
        v.tab = Tab::Nsz;
        v.nsz.cover_tried.insert(KEY.into()); // sem rede
        v.nsz.roms = vec![rom(BASE, 3 << 30), rom(UPDATE, 5 << 20)];
        v.nsz.rebuild(cx);
        cx.notify();
    }

    #[gpui_kit::test]
    fn groups_open_by_click_key_and_filter(cx: &mut TestAppContext) {
        let prefs = UiPrefs { lang: Some(Lang::En), guide_seen: true, ..Default::default() };
        let (window, view) = testing::open(prefs, cx);
        cx.update_window(window, |_, window, cx| {
            view.update(cx, setup);
            window.render_frame(cx);
            assert_eq!(view.read(cx).nsz.groups.len(), 1, "update cai no grupo do jogo");
            assert!(window.try_find(BASE).is_none());

            window.click("head", cx);
            window.render_frame(cx);
            assert!(window.try_find(BASE).is_some() && window.try_find(UPDATE).is_some());
            window.press("enter", cx);
            window.render_frame(cx);
            assert!(window.try_find(BASE).is_none());

            view.update(cx, |v, cx| {
                v.nsz.search.update(cx, |s, cx| s.set_value("65536", window, cx));
                v.nsz.rebuild(cx);
                cx.notify();
            });
            window.render_frame(cx);
            let n = &view.read(cx).nsz;
            assert_eq!((n.shown, n.total), (1, 2));
            assert!(window.try_find(UPDATE).is_some(), "com filtro o grupo já nasce aberto");
        })
        .unwrap();
    }

    #[gpui_kit::test]
    fn operation_reports_progress_and_result(cx: &mut TestAppContext) {
        let prefs = UiPrefs { lang: Some(Lang::En), guide_seen: true, ..Default::default() };
        let (window, view) = testing::open(prefs, cx);
        cx.update_window(window, |_, window, cx| {
            view.update(cx, |v, cx| {
                setup(v, cx);
                v.begin_nsz(Op::Compress, &rom(BASE, 3 << 30), cx);
                v.on_nsz_log("nsz 5 quebrado".into());
                v.on_nsz_stage("fallback");
                assert!(v.nsz.log.is_empty());
                v.on_nsz_stage("legacy");
                assert_eq!(v.nsz_stage_text(v.nsz.cur.as_ref().unwrap()), v.t(K::StageLegacy));
                v.on_nsz_stage("run");
                v.on_nsz_progress(Some(41.6), "Compress".into());
                assert_eq!(v.nsz_stage_text(v.nsz.cur.as_ref().unwrap()), "Compress 42%");
                v.on_nsz_log("linha".into());
            });
            window.render_frame(cx);
            assert!(window.try_find("nsz-running").is_some() && window.try_find("nsz-log").is_some());

            view.update(cx, |v, cx| {
                let out = "/roms/Jogo [0100000000010000][v0].nsz";
                let res =
                    NszResult { ok: true, log: "ok".into(), output: Some(out.into()), output_size: Some(1 << 30) };
                v.finish_nsz(Op::Compress, rom(BASE, 3 << 30), false, Ok(res), cx);
                assert!(!v.busy && !v.nsz_running());
                assert_eq!(v.nsz.results[BASE].text, "3.0 GB → 1.0 GB · 0:00");
                assert_eq!(v.nsz.results[out].text, v.nsz.results[BASE].text);
                assert_eq!(v.notice.as_deref(), Some("Done: Jogo [0100000000010000][v0].nsz"));
                v.on_nsz_log("atrasada".into());
                assert_eq!(v.nsz.log, "ok");

                v.begin_nsz(Op::Verify, &rom(BASE, 1), cx);
                v.finish_nsz(Op::Verify, rom(BASE, 1), false, Err("Arquivo não encontrado".into()), cx);
                assert!(!v.nsz.results[BASE].ok && !v.busy);
                assert_eq!(v.error.as_deref(), Some("Arquivo não encontrado"));
            });
            window.render_frame(cx);
        })
        .unwrap();
    }
}
