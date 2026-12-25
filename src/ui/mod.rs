//! Interface: `View` é a única entidade de estado, como era a página Svelte.
//! Este arquivo tem o que é comum (estado global, trilho, barra superior, avisos, eventos, zoom e
//! chamadas ao backend). Cada área acrescenta um `impl View` e o próprio estado no seu arquivo.

pub(crate) mod dialogs;
pub(crate) mod gb;
pub(crate) mod images;
pub(crate) mod model;
pub(crate) mod mods;
pub(crate) mod nsz;
pub(crate) mod settings;
pub(crate) mod theme;
pub(crate) mod widgets;

use std::future::Future;
use std::sync::Arc;

use futures::StreamExt as _;
use futures::channel::mpsc::UnboundedReceiver;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme as _, Theme};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, AppContext as _, AsyncWindowContext, Context, Entity, FontWeight, InteractiveElement as _,
    IntoElement, KeyBinding, ParentElement as _, PromptButton, PromptLevel, Render, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, Subscription, Task, WeakEntity, Window, div, px, relative,
};

use crate::app::{AppHandle, Event};
use crate::catalog::Catalog;
use crate::emu::Kind as Emu;
use crate::i18n::{self, K, Lang};
use crate::prefs::{self, UiPrefs};
use crate::{rt, trace};

use images::Thumbs;
use theme::{Pal, u};
use widgets::{BtnExt as _, Ico, Kind, btn, icon, progress_track, seg, seg_btn, small, spinner, tip};

gpui_kit::actions!(app, [ZoomIn, ZoomOut, ZoomReset]);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Tab {
    Mods,
    Nsz,
}

/// Download em andamento (evento `Download`).
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Progress {
    pub(crate) received: u64,
    pub(crate) total: Option<u64>,
}

impl Progress {
    /// `None` quando o servidor não informou o tamanho.
    pub(crate) fn percent(&self) -> Option<f32> {
        self.total.filter(|t| *t > 0).map(|t| (self.received as f32 / t as f32 * 100.).min(100.))
    }
}

pub(crate) struct View {
    pub(crate) app: AppHandle,
    pub(crate) prefs: UiPrefs,
    pub(crate) lang: Lang,
    pub(crate) dark: bool,
    pub(crate) mica_ok: bool,
    pub(crate) zoom: f32,
    pub(crate) tab: Tab,

    pub(crate) emu: Emu,
    /// Pasta de dados do emulador atual; `None` = não encontrada.
    pub(crate) emu_dir: Option<String>,
    /// Falso até o primeiro `reload_emu` responder: evita piscar "pasta não encontrada" na abertura.
    pub(crate) emu_ready: bool,
    /// Catálogo do repositório (sem os mods do GameBanana).
    pub(crate) catalog: Option<Arc<Catalog>>,
    pub(crate) loading_catalog: bool,

    pub(crate) busy: bool,
    /// Erro cru, em português; traduzido ao desenhar.
    pub(crate) error: Option<String>,
    /// Aviso já traduzido.
    pub(crate) notice: Option<String>,
    pub(crate) progress: Option<Progress>,

    /// Miniaturas por URL, com limite. Limpar ao trocar de jogo.
    pub(crate) thumbs: Entity<Thumbs>,

    pub(crate) mods: mods::ModsState,
    pub(crate) gb: gb::GbState,
    pub(crate) dialogs: dialogs::DialogState,
    pub(crate) settings: settings::SettingsState,
    pub(crate) nsz: nsz::NszState,

    /// Última gravação de `prefs.json`: a próxima espera por ela, para não gravar fora de ordem.
    saving: Task<()>,
    _events: Task<()>,
    _subs: Vec<Subscription>,
}

// ---------------------------------------------------------------- chamadas ao backend

/// Roda um futuro do backend no tokio.
pub(crate) async fn back<T: Send + 'static>(
    fut: impl Future<Output = Result<T, String>> + Send + 'static,
) -> Result<T, String> {
    rt::spawn(fut).await.map_err(|e| e.to_string())?
}

/// Roda uma função síncrona do backend (disco) fora da thread da interface.
pub(crate) async fn block<T: Send + 'static>(
    f: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    rt::spawn_blocking(f).await.map_err(|e| e.to_string())?
}

/// `run` do Svelte: limpa o erro, espera e, se falhar, guarda o erro e devolve `None`.
///
/// ```ignore
/// cx.spawn_in(window, async move |this, cx| {
///     let Some(games) = run(&this, cx, block(move || app::list_games(app))).await else { return };
///     this.update_in(cx, |v, window, cx| { /* ... */ cx.notify() }).ok();
/// }).detach();
/// ```
pub(crate) async fn run<T>(
    this: &WeakEntity<View>,
    cx: &mut AsyncWindowContext,
    fut: impl Future<Output = Result<T, String>>,
) -> Option<T> {
    this.update(cx, |v, cx| {
        if v.error.take().is_some() {
            cx.notify();
        }
    })
    .ok()?;
    match fut.await {
        Ok(v) => Some(v),
        Err(e) => {
            this.update(cx, |v, cx| {
                v.error = Some(e);
                cx.notify();
            })
            .ok();
            None
        }
    }
}

/// Confirmação nativa. Fechar a janela dela conta como "não".
pub(crate) async fn confirm(cx: &mut AsyncWindowContext, title: &str, detail: &str, ok: &str, cancel: &str) -> bool {
    let answers = [PromptButton::ok(ok.to_string()), PromptButton::cancel(cancel.to_string())];
    cx.prompt(PromptLevel::Warning, title, Some(detail), &answers).await == Ok(0)
}

/// Seletor de arquivo ou pasta preso à janela. `None` na resposta = cancelado.
pub(crate) fn file_dialog(window: &Window) -> rfd::AsyncFileDialog {
    rfd::AsyncFileDialog::new().set_parent(window)
}

impl View {
    pub(crate) fn new(
        app: AppHandle,
        events: UnboundedReceiver<Event>,
        prefs: UiPrefs,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let lang = prefs.lang.unwrap_or_else(i18n::initial_lang);
        gpui_kit::component::set_locale(lang.locale());

        let _events = cx.spawn_in(window, async move |this, cx| {
            let mut events = events.ready_chunks(256);
            while let Some(batch) = events.next().await {
                let alive = this.update_in(cx, |v, window, cx| {
                    for e in batch {
                        v.on_event(e, window, cx);
                    }
                    cx.notify();
                });
                if alive.is_err() {
                    break;
                }
            }
        });
        let _subs = vec![
            cx.observe_window_appearance(window, |v, window, cx| {
                v.dark = theme::is_dark(window.appearance());
                v.apply_theme(window, cx);
            }),
            // o tema do kit também muda por fora da janela (o `appearance` do driver)
            cx.observe_global_in::<Theme>(window, |v, window, cx| {
                let dark = cx.theme().mode.is_dark();
                if v.dark != dark {
                    v.dark = dark;
                    v.apply_theme(window, cx);
                }
            }),
            cx.observe_window_activation(window, |v, window, cx| {
                if window.is_window_active() {
                    v.refresh_fw(window, cx);
                }
            }),
        ];

        #[cfg(target_os = "macos")]
        let keys = ["cmd-=", "cmd-+", "cmd--", "cmd-0"];
        #[cfg(not(target_os = "macos"))]
        let keys = ["ctrl-=", "ctrl-+", "ctrl--", "ctrl-0"];
        cx.bind_keys([
            KeyBinding::new(keys[0], ZoomIn, None),
            KeyBinding::new(keys[1], ZoomIn, None),
            KeyBinding::new(keys[2], ZoomOut, None),
            KeyBinding::new(keys[3], ZoomReset, None),
        ]);
        // globais: valem também com um diálogo aberto, quando o foco está fora da `View`
        let this = cx.weak_entity();
        let zoom_to = move |f: fn(f32) -> f32| {
            let this = this.clone();
            move |cx: &mut App| {
                this.update(cx, |v, cx| v.set_zoom(f(v.zoom), cx)).ok();
            }
        };
        let (zoom_in, zoom_out, reset) = (zoom_to(|z| z + 0.1), zoom_to(|z| z - 0.1), zoom_to(|_| 1.));
        App::on_action(cx, move |_: &ZoomIn, cx| zoom_in(cx));
        App::on_action(cx, move |_: &ZoomOut, cx| zoom_out(cx));
        App::on_action(cx, move |_: &ZoomReset, cx| reset(cx));

        // Depois do primeiro quadro: aí já existe a camada de diálogos da janela.
        cx.on_next_frame(window, |v, window, cx| {
            trace::mark("first");
            v.start_dialogs(window, cx);
            #[cfg(feature = "trace")]
            window.on_next_frame(|_, _| {
                trace::mark("shown");
                if let Some(path) = std::env::var_os("SPIKE_TRACE") {
                    trace::flush_marks(path.as_ref());
                }
            });
        });

        let mut view = View {
            app,
            lang,
            dark: theme::is_dark(window.appearance()),
            mica_ok: theme::mica_available(),
            zoom: 1.,
            tab: Tab::Mods,
            emu: Emu::default(),
            emu_dir: None,
            emu_ready: false,
            catalog: None,
            loading_catalog: false,
            busy: false,
            error: None,
            notice: None,
            progress: None,
            thumbs: cx.new(|_| Thumbs::default()),
            mods: mods::ModsState::new(lang, window, cx),
            gb: gb::GbState::default(),
            dialogs: dialogs::DialogState::default(),
            settings: settings::SettingsState::default(),
            nsz: nsz::NszState::new(lang, window, cx),
            prefs,
            saving: Task::ready(()),
            _events,
            _subs,
        };
        view.reload_emu(window, cx);
        view
    }

    fn on_event(&mut self, e: Event, window: &mut Window, cx: &mut Context<Self>) {
        match e {
            Event::Download { received, total } => self.progress = Some(Progress { received, total }),
            Event::GbMore(m) => self.on_gb_more(m, window, cx),
            Event::NszStage(s) => self.on_nsz_stage(s, cx),
            Event::NszProgress { percent, step } => self.on_nsz_progress(percent, step, cx),
            Event::NszLog(line) => self.on_nsz_log(line, cx),
        }
    }

    // ------------------------------------------------------------ textos

    pub(crate) fn emu_name(&self) -> &'static str {
        i18n::emu_name(self.emu)
    }

    /// Texto da interface sem variáveis (`{emu}` entra sozinho).
    pub(crate) fn t(&self, k: K) -> String {
        self.tv(k, &[])
    }

    /// Texto da interface com variáveis.
    pub(crate) fn tv(&self, k: K, vars: &[(&str, &str)]) -> String {
        i18n::t(self.lang, self.emu_name(), k, vars)
    }

    /// Erro atual, já no idioma da interface.
    pub(crate) fn error_text(&self) -> Option<String> {
        self.error.as_deref().map(|e| i18n::tr_err(self.lang, e))
    }

    // ------------------------------------------------------------ preferências e aparência

    pub(crate) fn mica(&self) -> bool {
        self.mica_ok && self.prefs.mica
    }

    pub(crate) fn pal(&self) -> Pal {
        theme::pal(self.dark, self.mica())
    }

    fn apply_theme(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        window.set_background_appearance(theme::window_background(self.mica()));
        theme::apply(&self.pal(), self.zoom, cx);
        cx.notify();
    }

    /// Grava `self.prefs` em segundo plano; falha aparece como erro.
    pub(crate) fn save_prefs(&mut self, cx: &mut Context<Self>) {
        let (app, prefs) = (self.app.clone(), self.prefs.clone());
        let previous = std::mem::replace(&mut self.saving, Task::ready(()));
        self.saving = cx.spawn(async move |this, cx| {
            previous.await;
            if let Err(e) = block(move || prefs::save_ui(&app, &prefs)).await {
                this.update(cx, |v, cx| {
                    v.error = Some(e);
                    cx.notify();
                })
                .ok();
            }
        });
        cx.notify();
    }

    pub(crate) fn set_lang(&mut self, lang: Lang, window: &mut Window, cx: &mut Context<Self>) {
        if lang == self.lang && self.prefs.lang == Some(lang) {
            return;
        }
        self.lang = lang;
        self.prefs.lang = Some(lang);
        gpui_kit::component::set_locale(lang.locale());
        self.mods_lang_changed(window, cx);
        self.nsz_lang_changed(window, cx);
        self.save_prefs(cx);
        cx.refresh_windows();
    }

    pub(crate) fn set_mica(&mut self, on: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.prefs.mica = on;
        self.apply_theme(window, cx);
        self.save_prefs(cx);
    }

    /// Zoom do teclado: não é gravado.
    fn set_zoom(&mut self, zoom: f32, cx: &mut Context<Self>) {
        self.zoom = clamp_zoom(zoom);
        theme::apply(&self.pal(), self.zoom, cx);
        self.mods_zoomed();
        cx.notify();
    }

    // ------------------------------------------------------------ desenho

    fn rail_btn(&self, id: &'static str, i: Ico, label: String, on: bool, p: &Pal, cx: &App) -> Button {
        btn(id, Kind::Icon, p, cx)
            .icon(icon(i))
            .size(u(38.))
            .rounded(px(10. * self.zoom))
            .tooltip(label.clone())
            .accessibility_label(label)
            .aria_selected(on)
            .when(on, |b| b.bg(p.sel).text_color(p.fg))
    }

    fn render_rail(&self, p: &Pal, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let no_emu = self.emu_dir.is_none();
        let refresh_tip = self.t(if self.loading_catalog { K::Refreshing } else { K::RefreshCatalog });
        div()
            .id("rail")
            .role(Role::Navigation)
            .aria_label("Eden Mod Manager")
            .flex()
            .flex_col()
            .flex_none()
            .items_center()
            .gap(u(6.))
            .w(u(56.))
            .h_full()
            .py(u(12.))
            .border_r_1()
            .border_color(p.border)
            .child(div().mb(u(10.)).child(self.render_logo_menu(p, window, cx)))
            .child(
                self.rail_btn("tab-mods", Ico::Mods, self.t(K::TabMods), self.tab == Tab::Mods, p, cx).on_click(
                    cx.listener(|v, _, _, cx| {
                        v.tab = Tab::Mods;
                        cx.notify();
                    }),
                ),
            )
            .child(
                self.rail_btn("tab-nsz", Ico::Nsz, self.t(K::TabNsz), self.tab == Tab::Nsz, p, cx)
                    .off(no_emu)
                    .on_click(cx.listener(|v, _, window, cx| v.show_nsz(None, window, cx))),
            )
            .child(div().flex_1())
            .child(
                self.rail_btn("refresh", Ico::Refresh, refresh_tip, false, p, cx)
                    .when(self.loading_catalog, |b| b.icon(spinner(16., cx).icon(icon(Ico::Refresh))))
                    .off(self.busy || no_emu)
                    .on_click(cx.listener(|v, _, window, cx| v.load_catalog(true, window, cx))),
            )
            .into_any_element()
    }

    /// "Catálogo de 25/12/2026", ou `None` sem catálogo.
    pub(crate) fn catalog_date(&self) -> Option<String> {
        let c = self.catalog.as_ref()?;
        Some(self.tv(K::CatalogFrom, &[("date", &model::date(c.fetched_at as i64, self.lang))]))
    }

    fn render_topbar(&self, p: &Pal, cx: &mut Context<Self>) -> AnyElement {
        let title = self.t(if self.tab == Tab::Nsz { K::TabNsz } else { K::TabMods });
        let dir = self.emu_dir.clone().unwrap_or_else(|| self.t(K::NotFound));
        let emus = [Emu::Eden, Emu::Yuzu, Emu::Ryujinx].map(|k| {
            let name = i18n::emu_name(k);
            seg_btn(name, name, self.emu == k, p, cx).off(self.busy).on_click(cx.listener(move |v, _, window, cx| {
                if v.emu != k {
                    v.switch_emu(k, window, cx);
                }
            }))
        });
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(u(14.))
            .h(u(52.))
            .px(u(20.))
            .border_b_1()
            .border_color(p.border)
            .child(div().flex_none().text_size(u(15.)).font_weight(FontWeight::SEMIBOLD).child(title))
            .child(seg("emus", self.t(K::Emulator), p).children(emus))
            .child(div().flex_1())
            .children(self.catalog_date().map(|s| small(s, p.muted).flex_none()))
            .child(
                div()
                    .id("emu-dir")
                    .max_w(relative(0.34))
                    .truncate()
                    .text_size(u(12.))
                    .text_color(p.muted)
                    .child(self.tv(K::EdenLabel, &[("path", &dir)]))
                    .tooltip(tip(dir)),
            )
            .child(
                btn("change-dir", Kind::Link, p, cx)
                    .label(self.t(K::Change))
                    .on_click(cx.listener(|v, _, window, cx| v.change_dir(v.emu, window, cx))),
            )
            .into_any_element()
    }

    /// Tela de "pasta do emulador não encontrada".
    fn render_no_emu(&self, p: &Pal, cx: &mut Context<Self>) -> AnyElement {
        div()
            .flex_1()
            .flex()
            .justify_center()
            .items_start()
            .child(
                div()
                    .mt(relative(0.12))
                    .max_w(u(460.))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(u(10.))
                    .p(u(28.))
                    .text_center()
                    .rounded(u(12.))
                    .bg(p.panel)
                    .border_1()
                    .border_color(p.border)
                    .child(self.t(K::NoEden))
                    .child(
                        div()
                            .text_color(p.muted)
                            .child(self.tv(K::NoEdenHint, &[("path", &i18n::emu_hint(self.emu))])),
                    )
                    .child(
                        btn("pick-dir", Kind::Primary, p, cx)
                            .label(self.t(K::PickEden))
                            .on_click(cx.listener(|v, _, window, cx| v.change_dir(v.emu, window, cx))),
                    ),
            )
            .into_any_element()
    }

    fn render_toast(&self, ok: bool, text: String, p: &Pal, cx: &mut Context<Self>) -> AnyElement {
        let (id, color, i) =
            if ok { ("dismiss-notice", p.ok, Ico::Check) } else { ("dismiss-error", p.danger, Ico::Alert) };
        let label = self.t(K::Dismiss);
        toast(p)
            .id(if ok { "notice" } else { "error" })
            .role(if ok { Role::Status } else { Role::Alert })
            .aria_label(SharedString::from(text.clone()))
            .flex()
            .items_center()
            .gap(u(10.))
            .border_color(color)
            .child(icon(i).size(u(16.)).text_color(color))
            .child(div().flex_1().min_w_0().child(text))
            .child(
                btn(id, Kind::Icon, p, cx)
                    .icon(icon(Ico::X))
                    .tooltip(label.clone())
                    .accessibility_label(label)
                    .on_click(cx.listener(move |v, _, _, cx| {
                        if ok {
                            v.notice = None;
                        } else {
                            v.error = None;
                        }
                        cx.notify();
                    })),
            )
            .into_any_element()
    }

    fn render_download(&self, d: Progress, p: &Pal) -> AnyElement {
        let label = self.t(K::DownloadLabel);
        let mut text = model::fmt_size(d.received, self.lang);
        if let Some(total) = d.total {
            text = format!("{text} / {}", model::fmt_size(total, self.lang));
        }
        toast(p)
            .id("download")
            .role(Role::ProgressIndicator)
            .aria_label(label.clone())
            .aria_min_numeric_value(0.)
            .aria_max_numeric_value(100.)
            .when_some(d.percent(), |t, v| t.aria_numeric_value(v.round() as f64))
            .border_color(p.accent)
            .child(
                div()
                    .flex()
                    .justify_between()
                    .mb(u(6.))
                    .text_size(u(12.))
                    .child(label)
                    .child(div().text_color(p.muted).child(text)),
            )
            .child(progress_track("download-bar", d.percent(), p))
            .into_any_element()
    }

    fn render_toasts(&self, p: &Pal, cx: &mut Context<Self>) -> Option<AnyElement> {
        let download = self.progress.filter(|_| self.busy);
        if download.is_none() && self.error.is_none() && self.notice.is_none() {
            return None;
        }
        Some(
            div()
                .absolute()
                .left_0()
                .right_0()
                .bottom(u(20.))
                .px(u(20.))
                .flex()
                .flex_col()
                .items_center()
                .gap(u(8.))
                .children(download.map(|d| self.render_download(d, p)))
                .children(self.error_text().map(|e| self.render_toast(false, e, p, cx)))
                .children(self.notice.clone().map(|n| self.render_toast(true, n, p, cx)))
                .into_any_element(),
        )
    }
}

fn toast(p: &Pal) -> gpui_kit::Div {
    div()
        .w_full()
        .max_w(u(440.))
        .pl(u(16.))
        .pr(u(12.))
        .py(u(10.))
        .rounded(u(12.))
        .bg(p.toast)
        .border_1()
        .shadow(p.shadow())
        .occlude()
}

/// Passos de 0,1 entre 0,5 e 2, sem acumular erro de ponto flutuante.
fn clamp_zoom(z: f32) -> f32 {
    (z * 10.).round().clamp(5., 20.) / 10.
}

impl Render for View {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.pal();
        let body = if !self.emu_ready {
            div().flex_1().into_any_element()
        } else if self.emu_dir.is_none() {
            self.render_no_emu(&p, cx)
        } else if self.tab == Tab::Nsz {
            self.render_nsz(&p, window, cx)
        } else {
            self.render_mods(&p, window, cx)
        };
        div()
            .relative()
            .flex()
            .size_full()
            .bg(p.base)
            .text_color(p.fg)
            .text_size(u(14.))
            .line_height(relative(1.45))
            .child(self.render_rail(&p, window, cx))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .min_h_0()
                    .child(self.render_topbar(&p, cx))
                    .child(body),
            )
            .children(self.render_toasts(&p, cx))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zoom_steps_stay_in_range_without_drift() {
        let mut z = 1.;
        for _ in 0..30 {
            z = clamp_zoom(z + 0.1);
        }
        assert_eq!(z, 2.);
        for _ in 0..10 {
            z = clamp_zoom(z - 0.1);
        }
        assert_eq!(z, 1.);
        for _ in 0..30 {
            z = clamp_zoom(z - 0.1);
        }
        assert_eq!(z, 0.5);
    }

    #[test]
    fn progress_percent_handles_unknown_and_overrun() {
        assert_eq!(Progress { received: 5, total: None }.percent(), None);
        assert_eq!(Progress { received: 5, total: Some(0) }.percent(), None);
        assert_eq!(Progress { received: 1, total: Some(4) }.percent(), Some(25.));
        assert_eq!(Progress { received: 9, total: Some(4) }.percent(), Some(100.));
    }
}

/// Janela sem tela para testar a interface: `cargo test --features driver`.
#[cfg(all(test, feature = "driver"))]
pub(crate) mod testing {
    use super::*;
    use gpui_kit::{AnyWindowHandle, TestAppContext};

    /// Dados do app nesses testes: `data/` ao lado do exe de teste, nunca as pastas do usuário.
    fn isolate() {
        let dir = std::env::current_exe().unwrap().parent().unwrap().to_path_buf();
        std::fs::write(dir.join("portable"), b"").unwrap();
        assert_eq!(crate::app::portable_dir(), Some(dir));
    }

    /// Abre a `View` e desenha até as tarefas prontas terminarem.
    pub(crate) fn open(prefs: UiPrefs, cx: &mut TestAppContext) -> (AnyWindowHandle, Entity<View>) {
        isolate();
        cx.executor().allow_parking();
        let (app, events) = AppHandle::new();
        let task = cx.update(|cx| {
            gpui_kit::init(cx);
            theme::register_fonts(cx);
            theme::apply(&theme::pal(true, false), 1., cx);
            gpui_kit::open_window(Default::default(), cx, move |window, cx| {
                cx.new(|cx| View::new(app, events, prefs, window, cx))
            })
        });
        cx.run_until_parked();
        let mut task = Some(task);
        let opened = cx.foreground_executor().block_test(async { task.take().unwrap().await }).unwrap();
        cx.update_window(opened.0, |_, window, cx| window.simulate_next_frame(cx)).unwrap();
        cx.run_until_parked();
        opened
    }
}

#[cfg(all(test, feature = "driver"))]
mod window_tests {
    use super::*;
    use dialogs::ModalKind;
    use gpui_kit::TestAppContext;
    use gpui_kit::test::TestWindowExt as _;

    #[gpui_kit::test]
    fn guide_opens_once_and_escape_closes_it(cx: &mut TestAppContext) {
        let (window, view) = testing::open(UiPrefs { lang: Some(Lang::En), ..Default::default() }, cx);
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            assert!(view.read(cx).modal_open(ModalKind::Guide));
            window.press(if cfg!(target_os = "macos") { "cmd-=" } else { "ctrl-=" }, cx);
            assert_eq!(view.read(cx).zoom, 1.1, "zoom vale com diálogo aberto");
            window.press("escape", cx);
            assert!(!view.read(cx).modal_open(ModalKind::Guide));
            assert!(view.read(cx).prefs.guide_seen);
        })
        .unwrap();
        // o foco começa no corpo: Enter só vale depois de Tab chegar ao botão
        cx.executor().advance_clock(std::time::Duration::from_secs(1));
        cx.update_window(window, |_, window, cx| {
            view.update(cx, |v, cx| v.open_modal(ModalKind::Guide, window, cx));
            window.render_frame(cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            window.press("enter", cx);
            assert!(view.read(cx).modal_open(ModalKind::Guide));
            window.press("tab", cx);
            window.press("enter", cx);
            assert!(!view.read(cx).modal_open(ModalKind::Guide));
        })
        .unwrap();
    }

    #[gpui_kit::test]
    fn toasts_dismiss_and_language_switches(cx: &mut TestAppContext) {
        let prefs = UiPrefs { lang: Some(Lang::En), guide_seen: true, ..Default::default() };
        let (window, view) = testing::open(prefs, cx);
        cx.update_window(window, |_, window, cx| {
            view.update(cx, |v, cx| {
                v.error = Some("Falha de rede: x".into());
                v.busy = true;
                v.progress = Some(Progress { received: 1, total: None });
                cx.notify();
            });
            window.render_frame(cx);
            assert_eq!(view.read(cx).error_text().as_deref(), Some("Network error: x"));
            window.click("dismiss-error", cx);
            assert_eq!(view.read(cx).error, None);
            view.update(cx, |v, cx| v.set_lang(Lang::Pt, window, cx));
            window.render_frame(cx);
            assert_eq!(view.read(cx).t(K::Dismiss), "Fechar aviso");
        })
        .unwrap();
    }
}
