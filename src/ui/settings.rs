use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::button::Button;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::TestSupportExt as _;
use gpui_kit::{
    AnyElement, Context, Div, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    ScrollHandle, Stateful, StatefulInteractiveElement as _, Styled as _, Window, div,
};

use super::theme::{Pal, dim, font, sp, u};
use super::widgets::{BtnExt as _, Ico, Kind, Tone, badge, btn, icon, nav_item, panel, seg, seg_btn, setting_row, switch};
use super::mods::pick_exe;
use super::{Tab, View, block, model, run};
use crate::app::{self, AppHandle, Dir, EmuDir};
use crate::catalog::{Catalog, Source};
use crate::emu::Kind as Emu;
use crate::i18n::{self, K, Lang};
use crate::prefs::{self, StorageInfo};

const REPO: &str = "https://github.com/pendiego/Eden-Mod-Manager";
const RELEASES: &str = "https://github.com/pendiego/Eden-Mod-Manager/releases/latest";
const GUIDE: &str = "https://github.com/pendiego/Eden-Mod-Manager/blob/main/docs/USER_GUIDE.md";
const ISSUES: &str = "https://github.com/pendiego/Eden-Mod-Manager/issues";

const LABEL_W: f32 = 256.;
const CARD_BASIS: f32 = 900. - LABEL_W - sp::PAGE;

#[derive(Default)]
pub(crate) struct SettingsState {
    pub(crate) section: usize,
    scroll: ScrollHandle,
    emu_dirs: Vec<(EmuDir, usize)>,
    storage: Option<StorageInfo>,
    exe: Option<(Emu, Option<String>)>,
    /// Configurações, dados e cache.
    folders: Vec<std::path::PathBuf>,
    portable: bool,
    pub(crate) stats: Option<CatalogStats>,
}

#[derive(Debug, PartialEq)]
pub(crate) struct CatalogStats {
    games: usize,
    mods: usize,
    /// Oficial, TheBoy181, Wiki e PT-BR.
    sources: [usize; 4],
}

impl CatalogStats {
    pub(crate) fn of(c: &Catalog) -> Self {
        let mut games = std::collections::HashSet::new();
        let mut sources = [0; 4];
        for m in &c.mods {
            let ix = match m.source {
                Source::Official => 0,
                Source::Theboy181 => 1,
                Source::Wiki => 2,
                Source::Ptbr => 3,
                Source::Gamebanana => continue,
            };
            sources[ix] += 1;
            games.extend(m.tid.as_deref());
        }
        Self { games: games.len(), mods: sources.iter().sum(), sources }
    }
}

impl View {
    /// Limpa erro e aviso, abre e relê pastas e tamanhos.
    pub(crate) fn open_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.error = None;
        self.notice = None;
        self.tab = Tab::Settings;
        cx.notify();
        self.refresh_settings(window, cx);
    }

    pub(crate) fn refresh_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.tab != Tab::Settings {
            return;
        }
        let app = self.app.clone();
        cx.spawn_in(window, async move |this, cx| {
            let a = app.clone();
            let read = run(
                &this,
                cx,
                block(move || {
                    let dirs = app::get_emu_dirs(a.clone())
                        .into_iter()
                        .map(|d| {
                            let games = if d.dir.is_some() { app::count_games(a.clone(), d.kind) } else { 0 };
                            (d, games)
                        })
                        .collect::<Vec<_>>();
                    let exe = (app::get_emu(a.clone()).kind, app::emu_exe(a.clone()));
                    let folders = [Dir::Config, Dir::Data, Dir::Cache]
                        .into_iter()
                        .map(|kind| app::app_dir(&a, kind))
                        .collect::<Result<Vec<_>, _>>()?;
                    Ok((dirs, exe, folders, app::portable_dir().is_some()))
                }),
            )
            .await;
            if let Some((dirs, exe, folders, portable)) = read {
                this.update(cx, |v, cx| {
                    v.settings.emu_dirs = dirs;
                    v.settings.exe = Some(exe);
                    v.settings.folders = folders;
                    v.settings.portable = portable;
                    cx.notify();
                })
                .ok();
            }
            let storage = run(&this, cx, block(move || prefs::storage_info(app))).await;
            this.update(cx, |v, cx| {
                v.settings.storage = storage;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn choose_exe(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let app = self.app.clone();
        cx.spawn_in(window, async move |this, cx| {
            pick_exe(&this, cx, app).await?;
            this.update_in(cx, |v, window, cx| v.refresh_settings(window, cx)).ok()
        })
        .detach();
    }

    fn open_app_folder(&mut self, dir: std::path::PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        cx.spawn_in(window, async move |this, cx| {
            let make = dir.clone();
            run(&this, cx, block(move || std::fs::create_dir_all(make).map_err(|e| e.to_string()))).await?;
            this.update(cx, |_, cx| cx.open_with_system(&dir)).ok()
        })
        .detach();
    }

    /// Limpa o cache ou remove as ferramentas; no fim avisa e relê os tamanhos.
    fn clean(
        &mut self,
        action: fn(AppHandle) -> Result<(), String>,
        done: K,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let app = self.app.clone();
        cx.spawn_in(window, async move |this, cx| {
            if run(&this, cx, block(move || action(app))).await.is_none() {
                return;
            }
            this.update_in(cx, |v, window, cx| {
                v.notice = Some(v.t(done));
                cx.notify();
                v.refresh_settings(window, cx);
            })
            .ok();
        })
        .detach();
    }

    pub(crate) fn render_settings(&self, p: &Pal, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let compact = self.compact_page(window);
        let nav = [
            ("set-nav-general", Ico::Sliders, K::SetGeneral),
            ("set-nav-emus", Ico::Gamepad, K::SetEmus),
            ("set-nav-catalog", Ico::Package, K::SetCatalog),
            ("set-nav-about", Ico::Info, K::SetAbout),
        ];
        let nav = nav.into_iter().enumerate().map(|(ix, (id, i, k))| {
            nav_item(id, i, self.t(k), self.settings.section == ix, p)
                .on_click(cx.listener(move |v, _, _, cx| {
                    v.settings.section = ix;
                    v.settings.scroll.set_offset(Default::default());
                    cx.notify();
                }))
                .test_support()
                .into_any_element()
        });
        let nav: Vec<_> = nav.collect();

        let sections = match self.settings.section {
            0 => vec![
                self.settings_section(K::SetGeneral, self.paired(K::SetGeneralSub), self.general_card(p, cx), p, compact),
                self.settings_section(K::SetInterface, self.paired(K::SetInterfaceSub), self.interface_card(p, cx), p, compact),
            ],
            1 => vec![
                self.settings_section(K::SetFolders, self.paired(K::SetFoldersSub), self.folders_card(p, cx), p, compact),
                self.settings_section(K::SetProgram, self.paired(K::SetProgramSub), self.program_card(p, cx), p, compact),
            ],
            2 => vec![
                self.settings_section(K::SetCatalog, self.paired(K::SetCatalogSub), self.catalog_card(p, cx), p, compact),
                self.settings_section(K::SetStats, self.paired(K::SetStatsSub), self.stats_card(p), p, compact),
            ],
            _ => {
                let files = div().flex().flex_col().items_start().gap(u(sp::MD)).child(self.paired(K::SetFilesSub)).when(
                    self.settings.portable,
                    |d| d.child(badge(self.t(K::SetPortable), Tone::Plain, p).w(u(104.)).justify_center()),
                );
                let version = div().child(format!("Eden Mod Manager {}", env!("CARGO_PKG_VERSION")));
                vec![
                    self.settings_section(K::SetAbout, version, self.about_card(p, cx), p, compact),
                    self.settings_section(K::SetFiles, files, self.files_card(p, cx), p, compact),
                ]
            }
        };

        page(self.t(K::NavSettings), nav, "settings-body", &self.settings.scroll, sp::X3, sections, compact, p)
    }

    fn settings_section(&self, head: K, sub: Div, card: Div, p: &Pal, compact: bool) -> AnyElement {
        div()
            .flex()
            .flex_none()
            .flex_wrap()
            .items_start()
            .gap(u(if compact { sp::LG } else { sp::PAGE }))
            .child(
                div()
                    .flex_none()
                    .w(u(LABEL_W))
                    .flex()
                    .flex_col()
                    .gap(u(sp::MD))
                    .pt(u(sp::LG))
                    .child(section_title(self.t(head)))
                    .child(div().text_size(u(font::SM)).line_height(u(18.)).text_color(p.muted).child(sub)),
            )
            .child(card.flex_grow(1.).flex_basis(u(CARD_BASIS)).min_w_0().max_w_full())
            .into_any_element()
    }

    pub(super) fn compact_page(&self, window: &Window) -> bool {
        f32::from(window.viewport_size().width) / self.zoom < dim::RAIL + dim::SIDEBAR + 2. * sp::PAGE + 360.
    }

    fn general_card(&self, p: &Pal, cx: &mut Context<Self>) -> Div {
        let langs = [(Lang::Pt, "Português"), (Lang::En, "English")].map(|(lang, name)| {
            seg_btn(name, name, self.lang == lang, p, cx)
                .w(u(96.))
                .on_click(cx.listener(move |v, _, window, cx| v.set_lang(lang, window, cx)))
        });
        let language = self.t(K::Language);
        let mica = self.mica_ok.then(|| {
            let title = self.t(K::SetMica);
            let toggle = switch("set-mica", title.clone(), self.prefs.mica, p)
                .on_click(cx.listener(|v, _, window, cx| v.set_mica(!v.prefs.mica, window, cx)))
                .test_support();
            setting_row(title, Some(self.t(K::SetMicaSub)), false, p).child(toggle)
        });
        let nsfw = self.t(K::SetNsfw);
        let auto = self.t(K::SetAutoCheck);
        panel(p)
            .flex()
            .flex_col()
            .child(
                setting_row(language.clone(), Some(self.t(K::LanguageSub)), false, p)
                    .child(seg("set-lang", language, p).children(langs)),
            )
            .children(mica)
            .child(
                setting_row(nsfw.clone(), Some(self.t(K::SetNsfwSub)), false, p).child(
                    switch("set-nsfw", nsfw, self.prefs.hide_nsfw, p)
                        .on_click(cx.listener(|v, _, window, cx| v.toggle_nsfw(window, cx)))
                        .test_support(),
                ),
            )
            .child(
                setting_row(
                    div().w_full().child(self.paired(K::SetAutoCheck)),
                    Some(self.tv(K::SetVersion, &[("v", env!("CARGO_PKG_VERSION"))])),
                    true,
                    p,
                )
                    .child(
                        btn("set-check", Kind::Default, p, cx)
                            .w(u(116.))
                            .label(self.t(K::SetCheckNow))
                            .off(self.busy)
                            .on_click(cx.listener(|v, _, window, cx| v.check_update(window, cx))),
                    )
                    .child(
                        switch("set-auto", auto, self.prefs.auto_update, p)
                            .on_click(cx.listener(|v, _, _, cx| {
                                v.prefs.auto_update = !v.prefs.auto_update;
                                v.save_prefs(cx);
                            }))
                            .test_support(),
                    ),
            )
    }

    fn interface_card(&self, p: &Pal, cx: &mut Context<Self>) -> Div {
        let step = |id: &'static str, i: Ico, label: K, delta: f32, off: bool, cx: &mut Context<Self>| {
            btn(id, Kind::Default, p, cx)
                .w(u(dim::CONTROL))
                .px(u(0.))
                .icon(icon(i))
                .accessibility_label(self.t(label))
                .off(off)
                .on_click(cx.listener(move |v, _, _, cx| v.set_zoom(v.zoom + delta, cx)))
        };
        let out = step("set-zoom-out", Ico::Minus, K::SetZoomOut, -0.1, self.zoom <= 0.5, cx);
        let in_ = step("set-zoom-in", Ico::Plus, K::SetZoomIn, 0.1, self.zoom >= 2., cx);
        let key = if cfg!(target_os = "macos") { "Cmd" } else { "Ctrl" };
        let hint = self.bilingual(|lang| i18n::t(lang, self.emu_name(), K::SetZoomSub, &[("key", key)]));
        let percent = div().w(u(48.)).flex().justify_center().child(format!("{:.0}%", self.zoom * 100.));
        panel(p)
            .flex()
            .flex_col()
            .child(
                setting_row(self.t(K::SetZoom), Some(hint), false, p)
                    .child(out)
                    .child(percent)
                    .child(in_),
            )
            .child(
                setting_row(self.t(K::SetSetup), Some(self.paired(K::SetSetupSub)), true, p).child(
                    btn("set-replay", Kind::Default, p, cx)
                        .w(u(160.))
                        .label(self.t(K::GuideReplay))
                        .off(self.busy)
                        .on_click(cx.listener(|v, _, window, cx| v.open_onboarding(window, cx))),
                ),
            )
    }

    fn folders_card(&self, p: &Pal, cx: &mut Context<Self>) -> Div {
        let n = self.settings.emu_dirs.len();
        let rows = self.settings.emu_dirs.iter().enumerate().map(|(ix, (d, games))| {
            let kind = d.kind;
            let name = i18n::emu_name(kind);
            let title = div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(u(sp::MD))
                .child(name)
                .when(kind == self.emu, |t| t.child(badge(self.t(K::SetActive), Tone::Plain, p).w(u(52.)).justify_center()))
                .when(d.dir.is_some(), |t| {
                    t.child(badge(self.count_text(*games, None, K::Games1, K::GamesN), Tone::Plain, p).min_w(u(64.)).justify_center())
                });
            let path = d.dir.clone().unwrap_or_else(|| self.t(K::NotFound));
            let change = btn(("set-dir", kind as usize), Kind::Default, p, cx)
                .w(u(84.))
                .label(self.t(K::Change))
                .accessibility_label(format!("{name}: {}", self.t(K::Change)))
                .off(self.busy)
                .on_click(cx.listener(move |v, _, window, cx| v.change_dir(kind, window, cx)));
            let open = d.dir.clone().map(|dir| {
                btn(("set-open-dir", kind as usize), Kind::Default, p, cx)
                    .w(u(108.))
                    .label(self.t(K::SetOpenFolder))
                    .accessibility_label(format!("{name}: {}", self.t(K::SetOpenFolder)))
                    .on_click(move |_, _, cx| cx.open_with_system(std::path::Path::new(&dir)))
            });
            let activate = (d.dir.is_some() && kind != self.emu).then(|| {
                btn(("set-use", kind as usize), Kind::Outline, p, cx)
                    .w(u(116.))
                    .label(self.t(K::SetUse))
                    .accessibility_label(format!("{name}: {}", self.t(K::SetUse)))
                    .off(self.busy)
                    .on_click(cx.listener(move |v, _, window, cx| v.switch_emu(kind, window, cx)))
            });
            div()
                .flex()
                .flex_col()
                .when(ix + 1 != n, |d| d.border_b_1().border_color(p.border_soft))
                .child(setting_row(title, Some(path), true, p))
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(u(sp::MD))
                        .px(u(sp::XL))
                        .pb(u(sp::LG))
                        .child(change)
                        .children(open)
                        .children(activate),
                )
        });
        panel(p).flex().flex_col().children(rows)
    }

    fn program_card(&self, p: &Pal, cx: &mut Context<Self>) -> Div {
        let path = self.settings.exe.as_ref().filter(|(kind, _)| *kind == self.emu).map(|(_, path)| {
            match path {
                Some(path) => div().child(path.clone()),
                None => self.paired(K::SetExeNone),
            }
        });
        panel(p).child(
            setting_row(self.t(K::SetExe), path, true, p).child(
                btn("set-exe", Kind::Default, p, cx)
                    .w(u(92.))
                    .label(self.t(K::SetExeChoose))
                    .off(self.busy || self.emu_dir.is_none())
                    .on_click(cx.listener(|v, _, window, cx| v.choose_exe(window, cx))),
            ),
        )
    }

    fn stats_card(&self, p: &Pal) -> Div {
        let Some(stats) = &self.settings.stats else {
            return panel(p)
                .p(u(sp::XL))
                .text_size(u(font::SM))
                .text_color(p.muted)
                .child(self.paired(K::SetStatsEmpty));
        };
        let number = |n: usize| div().font_weight(FontWeight::SEMIBOLD).child(n.to_string());
        let names = [self.t(K::SrcOfficial), "TheBoy181".into(), "Wiki".into(), "PT-BR".into()];
        let sources = names.into_iter().zip(stats.sources).map(|(name, n)| {
            div()
                .w(u(96.))
                .flex()
                .flex_col()
                .gap(u(sp::XS))
                .child(div().text_size(u(font::SM)).text_color(p.muted).child(name))
                .child(number(n))
        });
        panel(p)
            .flex()
            .flex_col()
            .child(setting_row(self.t(K::SetStatsGames), None::<Div>, false, p).child(number(stats.games)))
            .child(setting_row(self.t(K::SetStatsMods), None::<Div>, false, p).child(number(stats.mods)))
            .child(div().flex().flex_wrap().gap(u(sp::LG)).px(u(sp::XL)).py(u(sp::LG)).children(sources))
    }

    fn catalog_card(&self, p: &Pal, cx: &mut Context<Self>) -> Div {
        let size = |n: u64| model::fmt_size(n, self.lang);
        let (cache, tools) = self.settings.storage.as_ref().map_or((0, 0), |s| (s.cache_bytes, s.tools_bytes));
        let info = self.bilingual(|lang| {
            let size = if cache > 0 { model::fmt_size(cache, lang) } else { "0 KB".into() };
            let date = self.catalog.as_ref().map(|c| model::date(c.fetched_at as i64, lang));
            let key = if date.is_some() { K::SetCatalogInfo } else { K::SetCache };
            i18n::t(lang, self.emu_name(), key, &[("date", date.as_deref().unwrap_or_default()), ("size", &size)])
        });
        let nsz = if tools > 0 {
            setting_row(self.t(K::SetNsz), Some(self.tv(K::SetNszInfo, &[("size", &size(tools))])), true, p).child(
                btn("set-tools", Kind::Default, p, cx)
                    .w(u(80.))
                    .label(self.t(K::Remove))
                    .off(self.busy || self.nsz_running())
                    .on_click(cx.listener(|v, _, window, cx| {
                        v.clean(prefs::remove_tools, K::SetNszRemoved, window, cx)
                    })),
            )
        } else {
            setting_row(self.t(K::SetNsz), Some(self.t(K::SetNszHint)), true, p)
                .child(badge(self.t(K::SetNszNone), Tone::Plain, p).w(u(112.)).justify_center())
        };
        panel(p)
            .flex()
            .flex_col()
            .child(
                setting_row(self.t(K::SetCatalogRow), Some(info), false, p)
                    .child(
                        btn("set-clear", Kind::Ghost, p, cx)
                            .w(u(108.))
                            .label(self.t(K::SetClear))
                            .off(self.busy)
                            .on_click(cx.listener(|v, _, window, cx| {
                                v.clean(prefs::clear_cache, K::SetCleared, window, cx)
                            })),
                    )
                    .child(
                        btn("set-refresh", Kind::Default, p, cx)
                            .w(u(80.))
                            .label(self.t(K::UpdateMod))
                            .accessibility_label(self.t(K::RefreshCatalog))
                            .off(self.busy || self.emu_dir.is_none())
                            .on_click(cx.listener(|v, _, window, cx| v.load_catalog(true, window, cx))),
                    ),
            )
            .child(nsz)
    }

    fn about_card(&self, p: &Pal, cx: &mut Context<Self>) -> Div {
        let links = [
            ("set-repo", K::SetRepo, REPO),
            ("set-releases", K::SetReleases, RELEASES),
            ("set-guide", K::SetGuide, GUIDE),
            ("set-report", K::SetReport, ISSUES),
        ]
        .map(|(id, label, url): (&'static str, K, &'static str)| -> Button {
            btn(id, Kind::Default, p, cx).w(u(136.)).label(self.t(label)).on_click(move |_, _, cx| cx.open_url(url))
        });
        panel(p)
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .items_center()
                    .min_h(u(56.))
                    .px(u(sp::XL))
                    .py(u(sp::MD))
                    .border_b_1()
                    .border_color(p.border_soft)
                    .text_size(u(font::SM))
                    .text_color(p.muted)
                    .child(self.paired(K::SetLegal).flex_1().min_w_0()),
            )
            .child(div().flex().flex_wrap().gap(u(sp::MD)).px(u(sp::XL)).py(u(sp::LG)).children(links))
    }

    fn files_card(&self, p: &Pal, cx: &mut Context<Self>) -> Div {
        let n = self.settings.folders.len();
        let labels = [("set-open-config", K::SetDirConfig), ("set-open-data", K::SetDirData), ("set-open-cache", K::SetDirCache)];
        let rows = labels.into_iter().zip(&self.settings.folders).enumerate().map(|(ix, ((id, k), dir))| {
            let title = self.t(k);
            let open = dir.clone();
            setting_row(title.clone(), Some(dir.display().to_string()), ix + 1 == n, p).child(
                btn(id, Kind::Default, p, cx)
                    .w(u(72.))
                    .label(self.t(K::SetOpen))
                    .accessibility_label(format!("{title}: {}", self.t(K::SetOpen)))
                    .on_click(cx.listener(move |v, _, window, cx| v.open_app_folder(open.clone(), window, cx))),
            )
        });
        panel(p).flex().flex_col().children(rows)
    }
}

pub(super) fn section_title(text: String) -> Div {
    div().text_size(u(font::LG)).line_height(u(20.)).font_weight(FontWeight::SEMIBOLD).child(text)
}

/// Cada seção é filha direta, para o `scroll_to_top_of_item` do Guia achá-la pelo índice.
pub(super) fn page(
    title: String,
    nav: Vec<AnyElement>,
    id: &'static str,
    scroll: &ScrollHandle,
    gap: f32,
    sections: Vec<AnyElement>,
    compact: bool,
    p: &Pal,
) -> AnyElement {
    let nav = div()
        .flex()
        .flex_col()
        .flex_none()
        .gap(u(sp::XS))
        .when(!compact, |d| d.w(u(dim::SIDEBAR)).p(u(sp::LG)).border_r_1().border_color(p.border))
        .child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .h(u(48.))
                .px(u(sp::LG))
                .child(section_title(title)),
        )
        .children(nav);
    let body: Stateful<Div> = div()
        .id(id)
        .size_full()
        .overflow_y_scroll()
        .track_scroll(scroll)
        .flex()
        .flex_col()
        .gap(u(gap))
        .p(u(if compact { sp::XL } else { sp::PAGE }));
    let (sidebar, body) = if compact { (None, body.child(nav)) } else { (Some(nav), body) };
    let body = body.children(sections);
    div()
        .flex()
        .flex_1()
        .min_w_0()
        .min_h_0()
        .children(sidebar)
        .child(div().relative().flex_1().min_w_0().min_h_0().child(body).vertical_scrollbar(scroll))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_stats_ignore_gamebanana_and_count_each_game_once() {
        let entry = |source: Source, tid: Option<&str>| crate::catalog::ModEntry {
            id: String::new(),
            tid: tid.map(Into::into),
            name: String::new(),
            version: None,
            kind: crate::catalog::ModKind::Files,
            files: Vec::new(),
            size: 0,
            group: String::new(),
            source,
            revision: None,
        };
        let catalog = Catalog {
            tree_sha: String::new(),
            fetched_at: 0,
            mods: vec![
                entry(Source::Official, Some("A")),
                entry(Source::Wiki, Some("A")),
                entry(Source::Ptbr, None),
                entry(Source::Gamebanana, Some("B")),
            ],
            names: Default::default(),
            schema: crate::catalog::SCHEMA,
        };
        assert_eq!(CatalogStats::of(&catalog), CatalogStats { games: 1, mods: 3, sources: [1, 0, 1, 1] });
    }
}
