//! Diálogo de Configurações.

use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, Context, Div, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _, Role,
    StatefulInteractiveElement as _, Styled as _, Window, div,
};

use super::dialogs::{ModalKind, actions, body, heading, middle_height, scroll};
use super::theme::{Pal, font, sp, u};
use super::widgets::{BtnExt as _, Kind, btn, check, seg, seg_btn, small, tip};
use super::{View, block, model, run};
use crate::app::{self, AppHandle, EmuDir};
use crate::i18n::{self, K, Lang};
use crate::prefs::{self, StorageInfo};

const REPO: &str = "https://github.com/pendiego/Eden-Mod-Manager";
const RELEASES: &str = "https://github.com/pendiego/Eden-Mod-Manager/releases/latest";

#[derive(Default)]
pub(crate) struct SettingsState {
    emu_dirs: Vec<EmuDir>,
    storage: Option<StorageInfo>,
}

impl View {
    /// Limpa erro e aviso, abre e relê pastas e tamanhos.
    pub(crate) fn open_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.error = None;
        self.notice = None;
        self.open_modal(ModalKind::Settings, window, cx);
        self.refresh_settings(window, cx);
    }

    /// Relê pastas e tamanhos; sem Configurações aberta não faz nada.
    pub(crate) fn refresh_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.modal_open(ModalKind::Settings) {
            return;
        }
        let app = self.app.clone();
        cx.spawn_in(window, async move |this, cx| {
            let a = app.clone();
            let dirs = run(&this, cx, block(move || Ok(app::get_emu_dirs(a)))).await.unwrap_or_default();
            this.update(cx, |v, cx| {
                v.settings.emu_dirs = dirs;
                cx.notify();
            })
            .ok();
            let storage = run(&this, cx, block(move || prefs::storage_info(app))).await;
            this.update(cx, |v, cx| {
                v.settings.storage = storage;
                cx.notify();
            })
            .ok();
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
        let title = self.t(K::Settings);
        let muted = |s: String| small(s, p.muted);
        let size = |n: u64| model::fmt_size(n, self.lang);
        let (cache, tools) = self.settings.storage.as_ref().map_or((0, 0), |s| (s.cache_bytes, s.tools_bytes));
        let cache = if cache > 0 { size(cache) } else { "0 KB".into() };

        let langs = [(Lang::Pt, "Português"), (Lang::En, "English")].map(|(lang, name)| {
            seg_btn(name, name, self.lang == lang, p, cx)
                .on_click(cx.listener(move |v, _, window, cx| v.set_lang(lang, window, cx)))
        });
        let dirs = self.settings.emu_dirs.iter().map(|d| {
            let kind = d.kind;
            let name = i18n::emu_name(kind);
            let path = d.dir.clone().unwrap_or_else(|| self.t(K::NotFound));
            div()
                .flex()
                .items_center()
                .gap(u(sp::MD))
                .child(div().flex_none().w(u(64.)).font_weight(FontWeight::SEMIBOLD).child(name))
                .child(
                    small(path.clone(), p.muted)
                        .id(name)
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .tooltip(tip(path)),
                )
                .child(
                    btn(("set-dir", kind as usize), Kind::Default, p, cx)
                        .label(self.t(K::Change))
                        .accessibility_label(format!("{name}: {}", self.t(K::Change)))
                        .off(self.busy)
                        .on_click(cx.listener(move |v, _, window, cx| v.change_dir(kind, window, cx))),
                )
        });

        let language = self.t(K::Language);
        let rows = [
            Some((language.clone(), column().child(seg("set-lang", language, p).children(langs)))),
            self.mica_ok.then(|| {
                let mica = check("set-mica", self.t(K::SetMica), self.prefs.mica)
                    .on_change(cx.listener(|v, on: &bool, window, cx| v.set_mica(*on, window, cx)));
                (self.t(K::SetAppearance), column().child(mica))
            }),
            Some((
                self.t(K::SetUpdates),
                column()
                    .child(muted(self.tv(K::SetVersion, &[("v", env!("CARGO_PKG_VERSION"))])))
                    .child(check("set-auto", self.t(K::SetAutoCheck), self.prefs.auto_update).on_change(cx.listener(
                        |v, on: &bool, _, cx| {
                            v.prefs.auto_update = *on;
                            v.save_prefs(cx);
                        },
                    )))
                    .child(
                        btn("set-check", Kind::Default, p, cx)
                            .label(self.t(K::UpdCheck))
                            .off(self.busy)
                            .on_click(cx.listener(|v, _, window, cx| v.check_update(window, cx))),
                    ),
            )),
            Some((
                "GameBanana".to_string(),
                column()
                    .child(
                        check("set-nsfw", self.t(K::FilterNsfw), self.prefs.hide_nsfw)
                            .on_change(cx.listener(|v, _: &bool, window, cx| v.toggle_nsfw(window, cx))),
                    )
                    .child(muted(self.t(K::FilterNsfwTip))),
            )),
            Some((
                self.t(K::SetFolders),
                column().child(div().w_full().flex().flex_col().gap(u(sp::MD)).children(dirs)),
            )),
            Some((
                self.t(K::SetCatalog),
                column()
                    .children(self.catalog_date().map(muted))
                    .child(muted(self.tv(K::SetCache, &[("size", &cache)])))
                    .child(
                        buttons()
                            .child(
                                btn("set-refresh", Kind::Default, p, cx)
                                    .label(self.t(K::RefreshCatalog))
                                    .off(self.busy || self.emu_dir.is_none())
                                    .on_click(cx.listener(|v, _, window, cx| v.load_catalog(true, window, cx))),
                            )
                            .child(
                                btn("set-clear", Kind::Default, p, cx)
                                    .label(self.t(K::SetClear))
                                    .off(self.busy)
                                    .on_click(cx.listener(|v, _, window, cx| {
                                        v.clean(prefs::clear_cache, K::SetCleared, window, cx)
                                    })),
                            ),
                    ),
            )),
            Some((
                self.t(K::SetNsz),
                column()
                    .child(muted(if tools > 0 { size(tools) } else { self.t(K::SetNszNone) }))
                    .child(
                        btn("set-tools", Kind::Default, p, cx)
                            .label(self.t(K::SetNszRemove))
                            .off(self.busy || self.nsz_running() || tools == 0)
                            .on_click(cx.listener(|v, _, window, cx| {
                                v.clean(prefs::remove_tools, K::SetNszRemoved, window, cx)
                            })),
                    ),
            )),
            Some((
                self.t(K::SetAbout),
                column()
                    .child(
                        buttons()
                            .child(
                                btn("set-repo", Kind::Default, p, cx)
                                    .label(self.t(K::SetRepo))
                                    .on_click(|_, _, cx| cx.open_url(REPO)),
                            )
                            .child(
                                btn("set-releases", Kind::Default, p, cx)
                                    .label(self.t(K::SetReleases))
                                    .on_click(|_, _, cx| cx.open_url(RELEASES)),
                            ),
                    )
                    .child(muted(self.t(K::SetLegal))),
            )),
        ];
        let rows = rows.into_iter().flatten().enumerate().map(|(ix, (head, controls))| {
            div()
                .flex()
                .gap(u(sp::XL))
                .py(u(sp::LG))
                .when(ix > 0, |d| d.border_t_1().border_color(p.border_soft))
                .child(
                    div()
                        .flex_none()
                        .w(u(150.))
                        .pt(u(sp::XS))
                        .text_size(u(font::MD))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.fg_soft)
                        .child(head),
                )
                .child(controls)
        });

        let status = match (self.error_text(), &self.notice) {
            (Some(e), _) => Some(small(e, p.danger).id("set-error").role(Role::Alert)),
            (None, Some(n)) => Some(small(n.clone(), p.muted).id("set-notice").role(Role::Status)),
            (None, None) => None,
        };
        body(&title, p)
            .child(heading(title))
            .child(
                scroll("settings-body", middle_height(0.86, window, cx))
                    .mt(u(sp::MD))
                    .child(div().flex().flex_col().children(rows)),
            )
            .child(
                actions()
                    .mt(u(sp::XL))
                    .child(div().flex_1().min_w_0().children(status))
                    .child(self.close_btn("set-close", Kind::Primary, K::SetClose, ModalKind::Settings, p, cx)),
            )
            .into_any_element()
    }
}

/// Coluna da direita de uma seção.
fn column() -> Div {
    div().flex_1().min_w_0().flex().flex_col().items_start().gap(u(sp::MD))
}

fn buttons() -> Div {
    div().flex().flex_wrap().gap(u(sp::MD))
}
