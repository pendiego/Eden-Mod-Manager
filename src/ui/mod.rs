//! Interface: `View` é a única entidade de estado.
//! Este arquivo tem o que é comum (estado global, trilho, barra superior, avisos, eventos, zoom e
//! chamadas ao backend). Cada área acrescenta um `impl View` e o próprio estado no seu arquivo.

pub(crate) mod dialogs;
#[cfg(feature = "gallery")]
pub(crate) mod gallery;
pub(crate) mod gb;
pub(crate) mod guide;
pub(crate) mod home;
pub(crate) mod images;
pub(crate) mod model;
pub(crate) mod mods;
pub(crate) mod nsz;
pub(crate) mod onboarding;
pub(crate) mod profiles;
pub(crate) mod saves;
pub(crate) mod settings;
pub(crate) mod theme;
pub(crate) mod widgets;

use std::future::Future;
use std::rc::Rc;
use std::sync::Arc;

use futures::StreamExt as _;
use futures::channel::mpsc::UnboundedReceiver;
use gpui_kit::component::button::Button;
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenu, PopupMenuItem};
use gpui_kit::component::{ActiveTheme as _, Theme};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    Anchor, AnyElement, App, AppContext as _, AsyncWindowContext, Context, ElementId, Entity, FontWeight, InteractiveElement as _,
    IntoElement, KeyBinding, ParentElement as _, PromptButton, PromptLevel, Render, Role, ScrollHandle, SharedString,
    StatefulInteractiveElement as _, Styled as _, Subscription, Task, WeakEntity, Window, div, img, relative,
};

use crate::app::{AppHandle, Event};
use crate::catalog::Catalog;
use crate::emu::Kind as Emu;
use crate::i18n::{self, K, Lang};
use crate::prefs::{self, UiPrefs};
use crate::{rt, trace};

use images::Thumbs;
use theme::{Pal, dim, font, radius, sp, u};
use widgets::{BtnExt as _, Ico, Kind, btn, icon, logo, panel, progress_track, spinner};

gpui_kit::actions!(app, [ZoomIn, ZoomOut, ZoomReset]);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Tab {
    Mods,
    Nsz,
    Guide,
    Settings,
}

pub(crate) type Pick = Rc<dyn Fn(&mut View, &mut Window, &mut Context<View>)>;
pub(crate) type MenuItem = (String, bool, Pick);

pub(crate) fn menu_items(menu: PopupMenu, items: &[MenuItem], view: &WeakEntity<View>) -> PopupMenu {
    items.iter().fold(menu, |menu, (label, on, pick)| {
        let (pick, view) = (pick.clone(), view.clone());
        menu.item(PopupMenuItem::new(label.clone()).checked(*on).on_click(move |_, window, cx| {
            let (pick, view) = (pick.clone(), view.clone());
            window.defer(cx, move |window, cx| {
                view.update(cx, |v, cx| pick(v, window, cx)).ok();
            });
        }))
    })
}

pub(crate) fn menu_btn(id: impl Into<ElementId>, label: String, p: &Pal, cx: &App) -> Button {
    btn(id, Kind::Outline, p, cx)
        .accessibility_label(label.clone())
        .child(div().flex_1().min_w_0().truncate().text_size(u(font::MD)).child(label))
        .child(icon(Ico::Down).size(u(dim::ICON_MD)).ml(u(sp::XS)).text_color(p.muted))
}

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
    pub(crate) guide_section: usize,
    pub(crate) guide_scroll: ScrollHandle,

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
    pub(crate) onboarding: Option<onboarding::Onboarding>,
    pub(crate) settings: settings::SettingsState,
    pub(crate) nsz: nsz::NszState,
    pub(crate) profiles: profiles::ProfilesState,
    /// Backups do save do jogo aberto, do mais novo ao mais antigo.
    pub(crate) saves: Vec<crate::saves::SaveBackup>,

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

/// Limpa o erro, espera e, se falhar, guarda o erro e devolve `None`.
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
                let alive = this.update_in(cx, |v, _, cx| {
                    for e in batch {
                        v.on_event(e, cx);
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
            v.start_update_check(window, cx);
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
            guide_section: 0,
            guide_scroll: ScrollHandle::default(),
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
            onboarding: None,
            settings: settings::SettingsState::default(),
            nsz: nsz::NszState::new(lang, window, cx),
            profiles: profiles::ProfilesState::new(lang, window, cx),
            saves: Vec::new(),
            prefs,
            saving: Task::ready(()),
            _events,
            _subs,
        };
        view.reload_emu(window, cx);
        if !view.prefs.guide_seen {
            view.open_onboarding(window, cx);
        }
        view
    }

    fn on_event(&mut self, e: Event, cx: &mut Context<Self>) {
        match e {
            Event::Download { received, total } => self.progress = Some(Progress { received, total }),
            Event::GbMore(m) => self.on_gb_more(m, cx),
            Event::NszStage(s) => self.on_nsz_stage(s),
            Event::NszProgress { percent, step } => self.on_nsz_progress(percent, step),
            Event::NszLog(line) => self.on_nsz_log(line),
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

    pub(crate) fn tv(&self, k: K, vars: &[(&str, &str)]) -> String {
        i18n::t(self.lang, self.emu_name(), k, vars)
    }

    // As duas traduções ocupam a mesma célula. A maior define a altura na largura e no zoom atuais.
    fn bilingual(&self, text: impl Fn(Lang) -> String) -> gpui_kit::Div {
        let other = if self.lang == Lang::Pt { Lang::En } else { Lang::Pt };
        let cell = || div().col_start(1).row_start(1).min_w_0();
        div()
            .grid()
            .grid_cols(1)
            .child(cell().invisible().child(text(other)))
            .child(cell().child(text(self.lang)))
    }

    fn paired(&self, k: K) -> gpui_kit::Div {
        self.bilingual(|lang| i18n::t(lang, self.emu_name(), k, &[]))
    }

    pub(crate) fn count_text(&self, n: usize, zero: Option<K>, one: K, many: K) -> String {
        let k = match (n, zero) {
            (0, Some(zero)) => zero,
            (1, _) => one,
            _ => many,
        };
        self.tv(k, &[("n", &n.to_string())])
    }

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
        self.profiles_lang_changed(window, cx);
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

    pub(crate) fn select(
        &self,
        id: impl Into<ElementId>,
        label: String,
        items: Vec<MenuItem>,
        width: f32,
        p: &Pal,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let view = cx.weak_entity();
        menu_btn(id, label.clone(), p, cx)
            .w(u(width))
            .px(u(sp::MD))
            .tooltip(label)
            .dropdown_menu_with_anchor(Anchor::TopLeft, move |menu, _, _| menu_items(menu, &items, &view))
            .into_any_element()
    }

    fn rail_btn(&self, id: &'static str, i: AnyElement, label: String, on: bool, p: &Pal, cx: &App) -> Button {
        btn(id, Kind::Icon, p, cx)
            .w(u(dim::NAV_W))
            .h(u(dim::NAV_H))
            .px(u(0.))
            .accessibility_label(label.clone())
            .aria_selected(on)
            .when(on, |b| b.bg(p.sel).text_color(p.fg))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(u(sp::XS))
                    .text_size(u(font::XS))
                    .font_weight(FontWeight::MEDIUM)
                    .child(i)
                    .child(label),
            )
    }

    fn render_rail(&self, p: &Pal, cx: &mut Context<Self>) -> AnyElement {
        let no_emu = self.emu_dir.is_none();
        let refresh_tip = self.t(if self.loading_catalog { K::Refreshing } else { K::RefreshCatalog });
        let ico = |i| icon(i).size(u(dim::ICON_NAV)).into_any_element();
        let mark = if p.dark {
            div().child(img(logo()).size(u(dim::LOGO)))
        } else {
            div().p(u(sp::XS)).rounded(u(radius::MD)).bg(p.primary).child(img(logo()).size(u(dim::ICON_LG)))
        };
        let slot = || div().relative().flex().flex_none().justify_center().py(u(sp::XXS)).w_full();
        let updates = self.mods.updates.len();
        let refresh_icon = if self.loading_catalog {
            spinner(dim::ICON_NAV, cx).icon(icon(Ico::Refresh)).into_any_element()
        } else {
            ico(Ico::Refresh)
        };
        let home = self.t(K::Home);
        let top = div()
            .flex()
            .flex_col()
            .flex_none()
            .items_center()
            .gap(u(sp::XS))
            .child(
                btn("logo", Kind::Icon, p, cx)
                    .size(u(dim::LOGO))
                    .px(u(0.))
                    .rounded_full()
                    .tooltip(home.clone())
                    .accessibility_label(home)
                    .child(mark)
                    .on_click(cx.listener(|v, _, _, cx| {
                        v.tab = Tab::Mods;
                        v.mods.selected = None;
                        v.mods_changed(cx);
                    })),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .h(u(dim::ICON_XL))
                    .child(div().w(u(dim::CONTROL)).h(u(1.)).bg(p.border)),
            )
            .child(
                slot()
                    .child(
                        self.rail_btn("tab-mods", ico(Ico::Mods), self.t(K::TabMods), self.tab == Tab::Mods, p, cx)
                            .on_click(cx.listener(|v, _, _, cx| {
                                v.tab = Tab::Mods;
                                cx.notify();
                            })),
                    )
                    .when(updates > 0, |d| {
                        d.child(
                            div()
                                .absolute()
                                .top(u(sp::MD - sp::XXS))
                                .right(u(sp::MD + sp::XXS))
                                .flex()
                                .items_center()
                                .justify_center()
                                .min_w(u(dim::ICON))
                                .h(u(dim::ICON))
                                .rounded_full()
                                .bg(p.warn_fg)
                                .text_color(p.on_primary)
                                .text_size(u(font::XS))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(updates.to_string()),
                        )
                    }),
            )
            .child(
                slot().child(
                    self.rail_btn("tab-nsz", ico(Ico::Nsz), self.t(K::Compress), self.tab == Tab::Nsz, p, cx)
                        .off(no_emu)
                        .on_click(cx.listener(|v, _, window, cx| v.show_nsz(None, window, cx))),
                ),
            );
        let bottom = div()
            .flex()
            .flex_col()
            .flex_none()
            .items_center()
            .gap(u(sp::XS))
            .child(
                slot().child(
                    self.rail_btn("refresh", refresh_icon, self.t(K::UpdateMod), false, p, cx)
                        .tooltip(refresh_tip)
                        .off(self.busy || no_emu)
                        .on_click(cx.listener(|v, _, window, cx| v.load_catalog(true, window, cx))),
                ),
            )
            .child(
                slot().child(
                    self.rail_btn("nav-guide", ico(Ico::Help), self.t(K::GuideOpen), self.tab == Tab::Guide, p, cx)
                        .on_click(cx.listener(|v, _, _, cx| v.open_guide(cx))),
                ),
            )
            .child(
                slot().child(
                    self.rail_btn(
                        "nav-settings",
                        ico(Ico::Settings),
                        self.t(K::NavSettings),
                        self.tab == Tab::Settings,
                        p,
                        cx,
                    )
                    .on_click(cx.listener(|v, _, window, cx| v.open_settings(window, cx))),
                ),
            );
        div()
            .id("rail")
            .role(Role::Navigation)
            .aria_label("Eden Mod Manager")
            .flex()
            .flex_col()
            .flex_none()
            .items_center()
            .justify_between()
            .w(u(dim::RAIL))
            .h_full()
            .overflow_y_scroll()
            .py(u(sp::LG))
            .border_r_1()
            .border_color(p.border)
            .child(top)
            .child(bottom)
            .into_any_element()
    }

    pub(crate) fn render_no_emu(&self, p: &Pal, cx: &mut Context<Self>) -> AnyElement {
        div()
            .flex_1()
            .flex()
            .justify_center()
            .items_start()
            .child(
                panel(p)
                    .mt(relative(0.12))
                    .max_w(u(460.))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(u(sp::MD))
                    .p(u(sp::PAGE))
                    .text_center()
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
            .gap(u(sp::MD))
            .border_color(color)
            .child(icon(i).size(u(dim::ICON)).text_color(color))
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
                    .mb(u(sp::MD))
                    .text_size(u(font::SM))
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
                .px(u(sp::XXL))
                .flex()
                .flex_col()
                .items_center()
                .gap(u(sp::MD))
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
        .pl(u(sp::XL))
        .pr(u(sp::LG))
        .py(u(sp::MD))
        .rounded(u(radius::LG))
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
        let content = if let Some(ob) = self.onboarding.as_ref() {
            self.render_onboarding(ob, &p, cx)
        } else {
            let body = if !self.emu_ready {
                div().flex_1().into_any_element()
            } else {
                match self.tab {
                    Tab::Settings => self.render_settings(&p, window, cx),
                    Tab::Guide => self.render_guide(&p, window, cx),
                    Tab::Nsz if self.emu_dir.is_some() => self.render_nsz(&p, cx),
                    _ => self.render_mods(&p, window, cx),
                }
            };
            div()
                .flex()
                .flex_1()
                .min_w_0()
                .min_h_0()
                .child(self.render_rail(&p, cx))
                .child(div().flex().flex_col().flex_1().min_w_0().min_h_0().child(body))
                .into_any_element()
        };
        let drawer = self.render_drawer(&p, window, cx);
        div()
            .relative()
            .flex()
            .size_full()
            .bg(p.base)
            .text_color(p.fg)
            .text_size(u(font::BASE))
            .line_height(relative(1.45))
            .child(content)
            .children(drawer)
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
    use gpui_kit::TestAppContext;
    use gpui_kit::test::TestWindowExt as _;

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
