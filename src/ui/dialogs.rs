//! Diálogos e gavetas laterais.

use std::cell::Cell;
use std::collections::HashMap;
use std::sync::Arc;

use gpui_kit::base::Sheet;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{ActiveTheme as _, WindowExt as _, dialog::DialogId};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, AppContext as _, Context, Div, Entity, FocusHandle, FontWeight, InteractiveElement as _,
    IntoElement, ObjectFit, ParentElement as _, Pixels, Render, Role, SharedString, Stateful, StatefulInteractiveElement as _,
    Styled as _, StyledImage as _, Subscription, Window, div, img, px, relative,
};

use super::theme::{Pal, dim, font, radius, sp, u, zoom};
use super::widgets::{BtnExt as _, Ico, Kind, btn, btn_lg, check, icon, radio, small, spinner};
use super::{Progress, View, back, model, run};
use crate::gamebanana::{self, GbDetail, GbMod};
use crate::i18n::K;
use crate::install::{Destination, Installed};
use crate::update::{self, UpdateInfo};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum ModalKind {
    Choose,
    Save,
    Remove,
    Update,
    Profiles,
}

impl ModalKind {
    fn width(self) -> f32 {
        match self {
            ModalKind::Remove => 440.,
            ModalKind::Choose | ModalKind::Save | ModalKind::Update | ModalKind::Profiles => 520.,
        }
    }
}

/// Pasta oferecida em `Choose`. Cópia de `mods.prepared`, que `commit` consome antes de o diálogo sumir.
struct Choice {
    key: String,
    name: String,
    files: usize,
    on: bool,
}

/// Conteúdo de um diálogo aberto: redesenha quando a `View` muda.
pub(crate) struct Modal {
    view: Entity<View>,
    kind: ModalKind,
    /// Foco inicial: o corpo. O kit focaria o primeiro botão, e um Enter logo depois de abrir
    /// trocaria o idioma ou abriria o navegador.
    focus: FocusHandle,
    _obs: Subscription,
}

impl Render for Modal {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let kind = self.kind;
        let content = self.view.update(cx, |v, cx| v.render_modal(kind, window, cx));
        div().track_focus(&self.focus).child(content)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum DrawerKind {
    Saves,
    GbMod,
}

pub(crate) struct Drawer {
    pub(crate) kind: DrawerKind,
    pub(crate) focus: FocusHandle,
    pub(crate) back_to: Option<FocusHandle>,
}

#[derive(Default)]
pub(crate) struct DialogState {
    pub(crate) drawer: Option<Drawer>,
    /// Diálogos abertos, do mais antigo ao mais novo.
    open: Vec<(ModalKind, DialogId)>,
    // Os dados abaixo ficam depois de fechar: o diálogo ainda é desenhado durante a animação de saída.
    choices: Vec<Choice>,
    replacing: bool,
    /// `Remove`: mod à espera de confirmação.
    removing: Option<Installed>,
    /// `GbMod`: mod do popup.
    gb_mod: Option<GbMod>,
    /// Detalhes já lidos, por id do mod; `text` já sem HTML.
    gb_details: HashMap<String, Arc<GbDetail>>,
    /// Erro cru do detalhe do mod aberto.
    gb_detail_err: Option<String>,
    update: Option<UpdateInfo>,
}

impl View {
    pub(crate) fn modal_open(&self, kind: ModalKind) -> bool {
        self.dialogs.open.iter().any(|(k, _)| *k == kind)
    }

    /// Abre um diálogo. Os dados dele têm de estar em `self` antes.
    pub(crate) fn open_modal(&mut self, kind: ModalKind, window: &mut Window, cx: &mut Context<Self>) {
        if self.modal_open(kind) {
            return;
        }
        if kind == ModalKind::Choose {
            self.dialogs.replacing = self.mods.prepared.as_ref().is_some_and(|p| p.replaces_installed);
            let roots = self.mods.prepared.iter().flat_map(|p| &p.roots);
            self.dialogs.choices = roots
                .map(|r| Choice { key: r.key.clone(), name: r.name.clone(), files: r.file_count, on: false })
                .collect();
        }
        let view = cx.entity();
        // fora do construtor abaixo, que roda de novo a cada redesenho
        let focus = cx.focus_handle();
        let modal = cx.new(|cx| Modal {
            _obs: cx.observe(&view, |_, _, cx| cx.notify()),
            view: view.clone(),
            kind,
            focus: focus.clone(),
        });
        let weak = cx.weak_entity();
        let just_opened = Cell::new(true);
        let id = window.open_dialog(cx, move |dialog, window, cx| {
            if just_opened.replace(false) {
                focus.focus(window, cx);
            }
            let (on_cancel, on_close) = (weak.clone(), weak.clone());
            dialog
                .centered()
                .w(px(kind.width() * zoom(cx)))
                .px(u(sp::XXL))
                .py(u(sp::XXL))
                .bg(cx.theme().popover)
                .close_button(false)
                // Enter fora de um botão "confirmaria" e fecharia o diálogo sem passar pelas regras dele
                .on_ok(|_, _, _| false)
                .on_cancel(move |_, window, cx| {
                    on_cancel.update(cx, |v, cx| v.modal_canceled(kind, window, cx)).ok();
                    true
                })
                .on_close(move |_, _, cx| {
                    on_close.update(cx, |v, cx| v.modal_closed(kind, cx)).ok();
                })
                .child(modal.clone())
        });
        self.dialogs.open.push((kind, id));
    }

    /// Fecha pelo botão do próprio diálogo. Não cancela instalação pendente: quem chama decide.
    pub(crate) fn close_modal(&mut self, kind: ModalKind, window: &mut Window, cx: &mut Context<Self>) {
        if let Some((_, id)) = self.dialogs.open.iter().find(|(k, _)| *k == kind) {
            window.close_dialog_by_id(*id, cx);
            self.modal_closed(kind, cx);
        }
    }

    /// Escape ou clique fora, antes de fechar.
    fn modal_canceled(&mut self, kind: ModalKind, window: &mut Window, cx: &mut Context<Self>) {
        if matches!(kind, ModalKind::Choose | ModalKind::Save) {
            self.cancel_install(window, cx);
        }
    }

    /// Depois de fechar, por qualquer caminho.
    fn modal_closed(&mut self, kind: ModalKind, cx: &mut Context<Self>) {
        self.dialogs.open.retain(|(k, _)| *k != kind);
        cx.notify();
    }

    pub(crate) fn start_update_check(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // os testes de janela não usam a rede
        if cfg!(test) || !(self.prefs.auto_update || update_now()) {
            return;
        }
        cx.spawn_in(window, async move |this, cx| {
            // sem rede na abertura não é erro para o usuário
            if let Ok(info) = back(update::check_update()).await {
                this.update_in(cx, |v, window, cx| v.startup_update(info, window, cx)).ok();
            }
        })
        .detach();
    }

    fn startup_update(&mut self, info: UpdateInfo, window: &mut Window, cx: &mut Context<Self>) {
        if info.version.is_none() {
            return;
        }
        if update_now() {
            self.install_update(window, cx);
        } else if self.onboarding.is_none() {
            self.dialogs.update = Some(info);
            self.open_modal(ModalKind::Update, window, cx);
        }
    }

    /// Pergunta antes de remover; confirmar chama `self.uninstall`.
    pub(crate) fn ask_remove(&mut self, item: Installed, window: &mut Window, cx: &mut Context<Self>) {
        self.dialogs.removing = Some(item);
        self.open_modal(ModalKind::Remove, window, cx);
    }

    /// Gaveta com o detalhe de um cartão do GameBanana.
    pub(crate) fn open_gb_mod(&mut self, m: GbMod, window: &mut Window, cx: &mut Context<Self>) {
        self.dialogs.gb_mod = Some(m);
        self.open_drawer(DrawerKind::GbMod, window, cx);
        self.load_gb_detail(window, cx);
    }

    fn load_gb_detail(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.dialogs.gb_detail_err = None;
        cx.notify();
        let Some(m) = &self.dialogs.gb_mod else { return };
        let id = m.entry.id.clone();
        if self.dialogs.gb_details.contains_key(&id) {
            return;
        }
        let Ok(number) = model::mod_path(&m.entry).parse::<u64>() else { return };
        cx.spawn_in(window, async move |this, cx| {
            let detail = back(async move {
                let mut d = gamebanana::detail(number).await?;
                d.text = model::plain(&d.text);
                Ok(d)
            })
            .await;
            this.update(cx, |v, cx| {
                match detail {
                    Ok(d) => {
                        v.dialogs.gb_details.insert(id, Arc::new(d));
                    }
                    Err(e) if v.dialogs.gb_mod.as_ref().is_some_and(|m| m.entry.id == id) => {
                        v.dialogs.gb_detail_err = Some(e);
                    }
                    Err(_) => {}
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Procura atualização a pedido: abre `Update` ou avisa que já é a mais recente.
    pub(crate) fn check_update(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        cx.spawn_in(window, async move |this, cx| {
            let Some(info) = run(&this, cx, back(update::check_update())).await else { return };
            this.update_in(cx, |v, window, cx| v.show_update(info, window, cx)).ok();
        })
        .detach();
    }

    fn show_update(&mut self, info: UpdateInfo, window: &mut Window, cx: &mut Context<Self>) {
        if info.version.is_some() {
            self.dialogs.update = Some(info);
            self.open_modal(ModalKind::Update, window, cx);
        } else {
            self.notice = Some(self.tv(K::UpdLatest, &[("v", &info.current)]));
            cx.notify();
        }
    }

    /// Baixa e instala. Com sucesso o processo termina; o que vem depois só roda em falha.
    fn install_update(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.close_modal(ModalKind::Update, window, cx);
        self.busy = true;
        self.progress = Some(Progress { received: 0, total: None });
        cx.notify();
        let app = self.app.clone();
        cx.spawn_in(window, async move |this, cx| {
            run(&this, cx, back(update::install_update(app))).await;
            this.update(cx, |v, cx| {
                v.busy = false;
                v.progress = None;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    // ------------------------------------------------------------ gavetas

    /// Abre uma gaveta lateral e passa o foco para ela.
    pub(crate) fn open_drawer(&mut self, kind: DrawerKind, window: &mut Window, cx: &mut Context<Self>) {
        let focus = cx.focus_handle();
        // trocar de gaveta mantém para onde o foco volta
        let back_to = match self.dialogs.drawer.take() {
            Some(d) => d.back_to,
            None => window.focused(cx),
        };
        focus.focus(window, cx);
        self.dialogs.drawer = Some(Drawer { kind, focus, back_to });
        cx.notify();
    }

    pub(crate) fn close_drawer(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(focus) = self.dialogs.drawer.take().and_then(|d| d.back_to) {
            focus.focus(window, cx);
        }
        cx.notify();
    }

    /// Gaveta aberta, desenhada entre o conteúdo e os avisos.
    pub(crate) fn render_drawer(&mut self, p: &Pal, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let drawer = self.dialogs.drawer.as_ref()?;
        let (kind, focus) = (drawer.kind, drawer.focus.clone());
        let (width, label, content) = match kind {
            DrawerKind::Saves => (460., self.t(K::Saves), self.render_saves(p, cx)),
            DrawerKind::GbMod => {
                let name = self.dialogs.gb_mod.as_ref().map(|m| m.entry.name.clone()).unwrap_or_default();
                (520., name, self.render_gb_mod(p, window, cx))
            }
        };
        let weak = cx.weak_entity();
        let surface = div()
            .id("drawer")
            .role(Role::Dialog)
            .aria_label(SharedString::from(label))
            .absolute()
            .top_0()
            .right_0()
            .h_full()
            .w(px(width * self.zoom).min(window.viewport_size().width))
            .flex()
            .flex_col()
            .bg(p.toast)
            .border_l_1()
            .border_color(p.border)
            .occlude()
            .child(content);
        let sheet = Sheet::new(cx)
            .focus_handle(focus)
            .request_close(move |window, cx| {
                weak.update(cx, |v, cx| v.close_drawer(window, cx)).ok();
            })
            .overlay(div().absolute().inset_0().bg(p.backdrop).occlude())
            .surface(surface);
        Some(sheet.into_any_element())
    }

    // ------------------------------------------------------------ corpos

    /// Corpo do diálogo `kind`, sem moldura (largura, fundo e margens vêm de `open_modal`).
    pub(crate) fn render_modal(&mut self, kind: ModalKind, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let p = self.pal();
        match kind {
            ModalKind::Choose => self.render_choose(&p, window, cx),
            ModalKind::Save => self.render_save(&p, cx),
            ModalKind::Remove => self.render_remove(&p, cx),
            ModalKind::Update => self.render_update(&p, cx),
            ModalKind::Profiles => self.render_profiles(&p, window, cx),
        }
    }

    fn render_choose(&self, p: &Pal, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let single = self.dialogs.replacing;
        let (title, hint, ok) = if single {
            (K::ChooseUpdateTitle, K::ChooseUpdateHint, K::UpdateMod)
        } else {
            (K::ChooseTitle, K::ChooseHint, K::InstallSelected)
        };
        let title = self.t(title);
        let rows = self.dialogs.choices.iter().enumerate().map(|(ix, c)| {
            div()
                .flex()
                .items_center()
                .gap(u(sp::MD))
                .px(u(sp::LG))
                .rounded(u(radius::MD))
                .bg(p.input)
                .border_1()
                .border_color(p.border_soft)
                .child(if single {
                    radio(("choice", ix), c.name.clone(), c.on)
                        .flex_1()
                        .min_w_0()
                        .py(u(sp::MD))
                        .on_change(cx.listener(move |v, _: &bool, _, cx| {
                            for (n, c) in v.dialogs.choices.iter_mut().enumerate() {
                                c.on = n == ix;
                            }
                            cx.notify();
                        }))
                        .into_any_element()
                } else {
                    check(("choice", ix), c.name.clone(), c.on)
                        .flex_1()
                        .min_w_0()
                        .py(u(sp::MD))
                        .on_change(cx.listener(move |v, on: &bool, _, cx| {
                            if let Some(c) = v.dialogs.choices.get_mut(ix) {
                                c.on = *on;
                            }
                            cx.notify();
                        }))
                        .into_any_element()
                })
                .child(small(self.tv(K::FilesCount, &[("n", &c.files.to_string())]), p.muted).flex_none())
        });
        body(&title, p)
            .child(heading(title))
            .child(div().text_color(p.muted).child(self.t(hint)))
            .child(
                scroll("choices", middle_height(0.8, window, cx))
                    .my(u(sp::MD))
                    .child(div().flex().flex_col().gap(u(sp::MD)).children(rows)),
            )
            .child(
                actions()
                    .mt(u(sp::LG))
                    .child(self.cancel_btn("choose-cancel", ModalKind::Choose, p, cx))
                    .child(
                        btn("choose-ok", Kind::Primary, p, cx)
                            .label(self.t(ok))
                            .off(!self.dialogs.choices.iter().any(|c| c.on))
                            .on_click(cx.listener(|v, _, window, cx| {
                                let picked = v.dialogs.choices.iter().filter(|c| c.on);
                                let keys = picked.map(|c| c.key.clone()).collect();
                                v.close_modal(ModalKind::Choose, window, cx);
                                v.commit_prepared(keys, window, cx);
                            })),
                    ),
            )
            .into_any_element()
    }

    /// "Cancelar" de `Choose` e `Save`: o mesmo que Escape.
    fn cancel_btn(&self, id: &'static str, kind: ModalKind, p: &Pal, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        btn(id, Kind::Ghost, p, cx).label(self.t(K::Cancel)).on_click(cx.listener(move |v, _, window, cx| {
            v.close_modal(kind, window, cx);
            v.modal_canceled(kind, window, cx);
        }))
    }

    fn render_save(&self, p: &Pal, cx: &mut Context<Self>) -> AnyElement {
        let title = self.t(K::SaveTitle);
        body(&title, p)
            .child(heading(title))
            .child(div().mt(u(sp::MD)).child(self.t(K::SaveWarning)))
            .child(
                div()
                    .my(u(sp::LG))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.muted)
                    .child(self.t(K::SaveEmuClosedNotice)),
            )
            .child(actions().child(self.cancel_btn("save-cancel", ModalKind::Save, p, cx)).child(
                btn("save-ok", Kind::Primary, p, cx).label(self.t(K::SaveConfirmBtn)).on_click(cx.listener(
                    |v, _, window, cx| {
                        let key = v.mods.prepared.as_ref().and_then(|p| p.roots.first()).map(|r| r.key.clone());
                        v.close_modal(ModalKind::Save, window, cx);
                        match key {
                            Some(key) => v.commit_prepared(vec![key], window, cx),
                            None => v.cancel_install(window, cx),
                        }
                    },
                )),
            ))
            .into_any_element()
    }

    fn render_remove(&self, p: &Pal, cx: &mut Context<Self>) -> AnyElement {
        let Some(item) = &self.dialogs.removing else { return div().into_any_element() };
        let title = self.t(K::ConfirmRemoveTitle);
        let name = if item.name.is_empty() { &item.folder } else { &item.name };
        let desc =
            if item.destination == Destination::Save { K::ConfirmRemoveSaveDesc } else { K::ConfirmRemoveDesc };
        body(&title, p)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(u(sp::LG))
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .size(u(42.))
                            .rounded(u(radius::LG))
                            .bg(p.danger_bg)
                            .text_color(p.danger)
                            .child(icon(Ico::Trash).size(u(dim::ICON))),
                    )
                    .child(
                        div().flex_1().min_w_0().child(heading(title)).child(
                            div().mt(u(sp::XXS)).truncate().text_size(u(font::MD)).text_color(p.fg_soft).child(name.clone()),
                        ),
                    ),
            )
            .child(
                div()
                    .mt(u(sp::LG))
                    .mb(u(sp::XL))
                    .text_size(u(font::MD))
                    .line_height(relative(1.5))
                    .text_color(p.fg_soft)
                    .child(self.t(desc)),
            )
            .child(
                actions()
                    .child(self.close_btn("remove-cancel", Kind::Ghost, K::Cancel, ModalKind::Remove, p, cx))
                    .child(
                        btn("remove-ok", Kind::Danger, p, cx)
                            .icon(icon(Ico::Trash))
                            .label(self.t(K::Remove))
                            .on_click(cx.listener(|v, _, window, cx| {
                                let Some(item) = &v.dialogs.removing else { return };
                                let (tid, folder) = (item.tid.clone(), item.folder.clone());
                                v.close_modal(ModalKind::Remove, window, cx);
                                v.uninstall(tid, folder, window, cx);
                            })),
                    ),
            )
            .into_any_element()
    }

    /// Erro ou aviso dentro do diálogo: o da janela fica atrás dele.
    pub(super) fn modal_status(&self, p: &Pal) -> Option<Stateful<Div>> {
        match (self.error_text(), &self.notice) {
            (Some(e), _) => Some(small(e, p.danger).id("modal-error").role(Role::Alert)),
            (None, Some(n)) => Some(small(n.clone(), p.muted).id("modal-notice").role(Role::Status)),
            (None, None) => None,
        }
    }

    /// Botão que só fecha o diálogo.
    pub(super) fn close_btn(
        &self,
        id: &'static str,
        style: Kind,
        label: K,
        kind: ModalKind,
        p: &Pal,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        btn(id, style, p, cx)
            .label(self.t(label))
            .on_click(cx.listener(move |v, _, window, cx| v.close_modal(kind, window, cx)))
    }

    fn render_gb_mod(&self, p: &Pal, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(m) = &self.dialogs.gb_mod else { return div().into_any_element() };
        let detail = self.dialogs.gb_details.get(&m.entry.id);
        let installed = self.is_installed(&m.entry.id);
        let cover = |url: &String| {
            img(url.clone()).image_cache(&self.thumbs).absolute().inset_0().size_full().object_fit(ObjectFit::Cover)
        };
        let mut meta: Vec<String> = m.category.iter().cloned().collect();
        if let Some(d) = detail {
            meta.extend(d.submitter.iter().map(|n| self.tv(K::GbBy, &[("name", n)])));
            meta.extend(d.version.iter().map(|v| format!("v{v}")));
            if d.updated > 0 {
                let date = model::date(d.updated as i64, self.lang);
                meta.push(self.tv(K::GbUpdated, &[("date", &date)]));
            }
        }
        // o que só o detalhe traz: "…" enquanto carrega, "–" se não vier
        let pending = if self.dialogs.gb_detail_err.is_some() { "–" } else { "…" };
        let downloads = detail.map_or_else(|| pending.into(), |d| model::compact(d.downloads, self.lang));
        let size = match detail {
            Some(d) if d.size > 0 => model::fmt_size(d.size, self.lang),
            Some(_) => "–".into(),
            None => pending.into(),
        };
        let stat = |value: String, label: K| {
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .items_center()
                .justify_center()
                .gap(u(sp::XS))
                .h(u(56.))
                .rounded(u(radius::MD))
                .bg(p.ghost)
                .child(div().font_weight(FontWeight::SEMIBOLD).child(value))
                .child(div().text_size(u(font::XS)).text_color(p.muted).child(self.t(label)))
        };
        let stats = div()
            .flex()
            .flex_none()
            .gap(u(sp::MD))
            .child(stat(model::compact(m.views.into(), self.lang), K::StatViews))
            .child(stat(model::compact(m.likes.into(), self.lang), K::StatLikes))
            .child(stat(downloads, K::StatDownloads))
            .child(stat(size, K::StatSize));
        let text = if let Some(e) = &self.dialogs.gb_detail_err {
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(u(sp::MD))
                .text_color(p.muted)
                .child(crate::i18n::tr_err(self.lang, e))
                .child(
                    btn("gbm-retry", Kind::Link, p, cx)
                        .label(self.t(K::Retry))
                        .on_click(cx.listener(|v, _, window, cx| v.load_gb_detail(window, cx))),
                )
        } else if let Some(d) = detail {
            div().child(if d.text.is_empty() { self.t(K::GbNoText) } else { d.text.clone() })
        } else {
            div()
                .flex()
                .items_center()
                .gap(u(sp::MD))
                .text_color(p.muted)
                .child(spinner(14., cx))
                .child(self.t(K::GbDetailLoading))
        };
        let warn = |text: String, color| {
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(u(sp::MD))
                .text_size(u(font::SM))
                .text_color(color)
                .child(icon(Ico::Alert).size(u(dim::ICON)).flex_none().text_color(p.warn_fg))
                .child(div().flex_1().min_w_0().child(text))
        };
        let url = model::github_url(&m.entry);
        let view_label = self.t(K::ViewGb);
        let footer = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(u(sp::MD))
            .h(u(76.))
            .px(u(sp::X3))
            .border_t_1()
            .border_color(p.border)
            .child(
                btn_lg("gbm-install", Kind::Primary, p, cx)
                    .flex_1()
                    .label(self.t(if installed { K::GbInstalled } else { K::Install }))
                    .off(self.busy || installed)
                    .on_click(cx.listener(|v, _, window, cx| {
                        let Some(m) = &v.dialogs.gb_mod else { return };
                        let (entry, nsfw) = (m.entry.clone(), m.nsfw);
                        v.close_drawer(window, cx);
                        v.install(entry, nsfw, None, window, cx);
                    })),
            )
            .child(
                btn("gbm-open", Kind::Outline, p, cx)
                    .h(u(dim::CONTROL_LG))
                    .icon(icon(Ico::External).size(u(dim::ICON_MD)).mr(u(sp::XS)))
                    .accessibility_label(view_label.clone())
                    .child(div().text_size(u(font::MD)).font_weight(FontWeight::NORMAL).child(view_label))
                    .on_click(move |_, _, cx| cx.open_url(&url)),
            )
            .child(
                btn("gbm-close", Kind::Icon, p, cx)
                    .size(u(dim::CONTROL_LG))
                    .icon(icon(Ico::X).size(u(dim::ICON_NAV)))
                    .accessibility_label(self.t(K::SetClose))
                    .tooltip(self.t(K::SetClose))
                    .on_click(cx.listener(|v, _, window, cx| v.close_drawer(window, cx))),
            );
        div()
            .flex()
            .flex_col()
            .size_full()
            .child(
                div()
                    .relative()
                    .flex_none()
                    .h(px(280. * self.zoom).min(window.viewport_size().height * 0.4))
                    .overflow_hidden()
                    .bg(p.badge)
                    // a miniatura fica por baixo até a imagem grande chegar
                    .children(m.thumb.as_ref().map(cover))
                    .children(detail.and_then(|d| d.image.as_ref()).map(cover)),
            )
            .child(
                div()
                    .id("gbm-details")
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .gap(u(sp::LG))
                    .p(u(sp::X3))
                    .child(
                        div()
                            .flex_none()
                            .text_size(u(font::XL))
                            .line_height(u(24.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(m.entry.name.clone()),
                    )
                    .child(div().flex_none().text_size(u(font::SM)).text_color(p.muted).child(meta.join(" · ")))
                    .child(stats)
                    .child(
                        // uma posição de rolagem por mod
                        div()
                            .id(SharedString::from(format!("gbm-text-{}", m.entry.id)))
                            .min_h(u(dim::COVER))
                            .overflow_y_scroll()
                            .text_size(u(font::MD))
                            .line_height(u(dim::ICON_XL))
                            .text_color(p.fg_soft)
                            .child(text),
                    )
                    .when(m.nsfw, |d| d.child(warn(self.t(K::NsfwModWarn), p.warn_fg)))
                    .child(warn(self.t(K::GbWarnShort), p.muted)),
            )
            .child(footer)
            .into_any_element()
    }

    fn render_update(&self, p: &Pal, cx: &mut Context<Self>) -> AnyElement {
        let Some(info) = &self.dialogs.update else { return div().into_any_element() };
        let title = self.tv(K::UpdTitle, &[("v", info.version.as_deref().unwrap_or_default())]);
        body(&title, p)
            .child(heading(title))
            .child(div().text_color(p.muted).child(self.tv(K::UpdBody, &[("cur", &info.current)])))
            .children(info.notes.as_ref().filter(|n| !n.is_empty()).map(|notes| {
                div()
                    .mt(u(sp::MD))
                    .bg(p.input)
                    .border_1()
                    .border_color(p.border_soft)
                    .rounded(u(radius::MD))
                    .text_size(u(font::MD))
                    .child(
                        scroll("upd-notes", px(240. * self.zoom))
                            .px(u(sp::LG))
                            .py(u(sp::MD))
                            .child(notes.replace('\r', "")),
                    )
            }))
            .child(
                actions()
                    .mt(u(sp::XL))
                    .child(self.close_btn("upd-later", Kind::Ghost, K::UpdLater, ModalKind::Update, p, cx))
                    .child(
                        // instalar encerra o app: não pode cortar outra tarefa no meio
                        btn("upd-now", Kind::Primary, p, cx)
                            .label(self.t(K::UpdNow))
                            .off(self.busy)
                            .on_click(cx.listener(|v, _, window, cx| v.install_update(window, cx))),
                    ),
            )
            .into_any_element()
    }
}

/// `EMM_UPDATE_NOW=1` instala a atualização encontrada na abertura sem clique; só com `trace`.
fn update_now() -> bool {
    cfg!(feature = "trace") && std::env::var("EMM_UPDATE_NOW").is_ok_and(|v| v == "1")
}

// ---------------------------------------------------------------- peças dos diálogos

/// Raiz do corpo, com o nome do diálogo para leitores de tela.
pub(super) fn body(title: &str, p: &Pal) -> Stateful<Div> {
    div()
        .id("modal-body")
        .role(Role::Group)
        .aria_label(SharedString::from(title.to_string()))
        .flex()
        .flex_col()
        .text_size(u(font::BASE))
        .line_height(relative(1.45))
        .text_color(p.fg)
}

pub(super) fn heading(text: impl Into<SharedString>) -> Div {
    div().flex_none().mb(u(sp::XS)).text_size(u(font::LG)).font_weight(FontWeight::SEMIBOLD).child(text.into())
}

pub(super) fn actions() -> Div {
    div().flex().flex_none().items_center().justify_end().gap(u(sp::MD))
}

/// Área do meio que rola, para título e botões ficarem sempre visíveis.
pub(super) fn scroll(id: impl Into<gpui_kit::ElementId>, max_h: Pixels) -> Scroll {
    // espaço para a barra de rolagem não cobrir o conteúdo
    div().h_auto().max_h(max_h).pr(u(sp::LG)).overflow_y_scrollbar().id(id)
}

type Scroll = gpui_kit::component::scroll::Scrollable<Div>;

/// Altura do meio: `share` da janela menos margens, título e botões.
pub(super) fn middle_height(share: f32, window: &Window, cx: &App) -> Pixels {
    (window.viewport_size().height * share - px(130. * zoom(cx))).max(px(80.))
}

#[cfg(all(test, feature = "driver"))]
mod window_tests {
    use super::super::{Tab, testing};
    use super::*;
    use crate::i18n::Lang;
    use crate::install::{Prepared, RootInfo};
    use crate::prefs::UiPrefs;
    use gpui_kit::test::TestWindowExt as _;
    use gpui_kit::{AnyWindowHandle, TestAppContext};
    use crate::catalog::{ModEntry, ModKind, Source};

    fn open(cx: &mut TestAppContext) -> (AnyWindowHandle, Entity<View>) {
        testing::open(UiPrefs { lang: Some(Lang::En), guide_seen: true, ..Default::default() }, cx)
    }

    /// Estado de `stage` à espera de resposta.
    fn prepared(v: &mut View, is_save: bool) {
        let root = |k: &str| RootInfo {
            key: k.into(),
            name: format!("Folder {k}"),
            file_count: 2,
        };
        v.busy = true;
        v.mods.prepared = Some(Prepared { token: "none".into(), roots: vec![root("a"), root("b")], is_save, replaces_installed: false });
    }

    fn update(version: Option<&str>) -> UpdateInfo {
        UpdateInfo { current: "0.5.0".into(), version: version.map(Into::into), notes: Some("notes".into()) }
    }

    #[gpui_kit::test]
    fn escape_and_cancel_release_the_pending_install(cx: &mut TestAppContext) {
        let (window, view) = open(cx);
        for (kind, cancel) in [(ModalKind::Choose, "choose-cancel"), (ModalKind::Save, "save-cancel")] {
            for by_key in [true, false] {
                cx.update_window(window, |_, window, cx| {
                    view.update(cx, |v, cx| {
                        prepared(v, kind == ModalKind::Save);
                        v.open_modal(kind, window, cx);
                    });
                    window.render_frame(cx);
                    if by_key { window.press("escape", cx) } else { window.click(cancel, cx) }
                    assert!(!view.read(cx).modal_open(kind));
                })
                .unwrap();
                // o backend responde de outra thread
                for _ in 0..200 {
                    cx.run_until_parked();
                    if !view.read_with(cx, |v, _| v.busy) {
                        break;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(10));
                }
                view.read_with(cx, |v, _| assert!(!v.busy && v.mods.prepared.is_none(), "{kind:?} {by_key}"));
                cx.executor().advance_clock(std::time::Duration::from_secs(1));
            }
        }
    }

    #[gpui_kit::test]
    fn choose_needs_a_checked_folder(cx: &mut TestAppContext) {
        let (window, view) = open(cx);
        cx.update_window(window, |_, window, cx| {
            view.update(cx, |v, cx| {
                prepared(v, false);
                v.open_modal(ModalKind::Choose, window, cx);
            });
            window.render_frame(cx);
            window.click("choose-ok", cx);
            assert!(view.read(cx).modal_open(ModalKind::Choose), "nada marcado: botão desativado");
            window.click(("choice", 1usize), cx);
            let on: Vec<_> = view.read(cx).dialogs.choices.iter().map(|c| c.on).collect();
            assert_eq!(on, [false, true]);
            window.click("choose-ok", cx);
            assert!(!view.read(cx).modal_open(ModalKind::Choose));
        })
        .unwrap();
    }

    #[gpui_kit::test]
    fn choosing_an_update_variant_keeps_a_single_choice(cx: &mut TestAppContext) {
        let (window, view) = open(cx);
        cx.update_window(window, |_, window, cx| {
            view.update(cx, |v, cx| {
                prepared(v, false);
                v.mods.prepared.as_mut().unwrap().replaces_installed = true;
                v.open_modal(ModalKind::Choose, window, cx);
            });
            window.render_frame(cx);
            for (ix, want) in [(0usize, [true, false]), (1, [false, true])] {
                window.click(("choice", ix), cx);
                window.render_frame(cx);
                let on: Vec<_> = view.read(cx).dialogs.choices.iter().map(|c| c.on).collect();
                assert_eq!(on, want);
            }
        })
        .unwrap();
    }

    #[gpui_kit::test]
    fn rail_opens_pages(cx: &mut TestAppContext) {
        let (window, view) = open(cx);
        cx.update_window(window, |_, window, cx| {
            // A leitura do emulador roda fora do executor de teste.
            view.update(cx, |v, _| v.emu_ready = true);
            window.render_frame(cx);
            window.click("nav-settings", cx);
            window.render_frame(cx);
            assert_eq!(view.read(cx).tab, Tab::Settings);
            window.click("Português", cx);
            assert_eq!(view.read(cx).lang, Lang::Pt);
            window.click("nav-guide", cx);
            assert_eq!(view.read(cx).tab, Tab::Guide);
            window.click("logo", cx);
            assert_eq!(view.read(cx).tab, Tab::Mods);
            assert_eq!(view.read(cx).mods.selected, None);
        })
        .unwrap();
    }

    /// Botões do rodapé dentro da menor janela, também com zoom.
    #[gpui_kit::test]
    fn every_dialog_keeps_its_buttons_reachable(cx: &mut TestAppContext) {
        let (window, view) = open(cx);
        let kinds = [(ModalKind::Update, "upd-later"), (ModalKind::Profiles, "profiles-close")];
        cx.simulate_window_resize(window, gpui_kit::size(px(900.), px(600.)));
        for (kind, button) in kinds {
            cx.update_window(window, |_, window, cx| {
                view.update(cx, |v, cx| {
                    v.busy = false;
                    v.fill_library(40);
                    v.dialogs.update =
                        Some(UpdateInfo { notes: Some("line\r\n".repeat(80)), ..update(Some("9.0.0")) });
                    v.open_modal(kind, window, cx);
                });
                window.render_frame(cx);
                let (b, view_size) = (window.find(button).bounds(), window.viewport_size());
                assert!(b.bottom() < view_size.height && b.top() > px(0.), "{kind:?} {b:?} {view_size:?}");
                window.click(button, cx);
                assert!(!view.read(cx).modal_open(kind), "{kind:?}");
            })
            .unwrap();
            cx.executor().advance_clock(std::time::Duration::from_secs(1));
            cx.run_until_parked();
        }
    }

    #[gpui_kit::test]
    fn drawers_keep_buttons_reachable_and_restore_focus(cx: &mut TestAppContext) {
        let (window, view) = open(cx);
        cx.simulate_window_resize(window, gpui_kit::size(px(900.), px(600.)));
        // o primeiro botão de cada gaveta é o de fechar
        let drawers = [
            (DrawerKind::Saves, ["saves-close", "saves-now", "saves-open"]),
            (DrawerKind::GbMod, ["gbm-close", "gbm-install", "gbm-open"]),
        ];
        for (kind, buttons) in drawers {
            for by_key in [true, false] {
                cx.update_window(window, |_, window, cx| {
                    let before = cx.focus_handle();
                    before.focus(window, cx);
                    view.update(cx, |v, cx| {
                        v.busy = false;
                        match kind {
                            DrawerKind::Saves => v.open_saves(window, cx),
                            DrawerKind::GbMod => open_long_gb_mod(v, window, cx),
                        }
                        v.fill_library(40);
                        v.error = None;
                    });
                    window.render_frame(cx);
                    assert_ne!(window.focused(cx), Some(before.clone()), "{kind:?}: foco na gaveta");
                    let view_size = window.viewport_size();
                    for button in buttons {
                        let b = window.find(button).bounds();
                        assert!(
                            b.top() >= px(0.) && b.bottom() <= view_size.height && b.right() <= view_size.width,
                            "{button} {b:?} {view_size:?}"
                        );
                    }
                    if by_key { window.press("escape", cx) } else { window.click(buttons[0], cx) }
                    assert!(view.read(cx).dialogs.drawer.is_none(), "{kind:?} {by_key}");
                    assert_eq!(window.focused(cx), Some(before), "{kind:?} {by_key}");
                })
                .unwrap();
                cx.run_until_parked();
            }
        }
    }

    /// Detalhe já em cache, com texto longo: sem rede.
    fn open_long_gb_mod(v: &mut View, window: &mut Window, cx: &mut Context<View>) {
        let entry = ModEntry {
            id: "gamebanana:1".into(),
            tid: None,
            name: "Mod with a long name ".repeat(6),
            version: None,
            kind: ModKind::Archive,
            files: Vec::new(),
            size: 0,
            group: String::new(),
            source: Source::Gamebanana,
            revision: None,
        };
        let detail = GbDetail {
            text: "line\n".repeat(80),
            image: None,
            submitter: Some("someone".into()),
            version: Some("1.0".into()),
            downloads: 51_900,
            size: 12 << 20,
            updated: 1,
        };
        v.dialogs.gb_details.insert(entry.id.clone(), Arc::new(detail));
        let m = GbMod { entry, thumb: None, likes: 1, views: 2, featured: false, nsfw: true, category: None };
        v.open_gb_mod(m, window, cx);
    }

    #[gpui_kit::test]
    fn update_result_opens_dialog_or_notice(cx: &mut TestAppContext) {
        let (window, view) = open(cx);
        cx.update_window(window, |_, window, cx| {
            view.update(cx, |v, cx| {
                v.startup_update(update(None), window, cx);
                assert!(v.notice.is_none() && !v.modal_open(ModalKind::Update), "silencioso sem novidade");
                v.show_update(update(None), window, cx);
                assert_eq!(v.notice.as_deref(), Some("You're on the latest version (0.5.0)"));
                v.open_onboarding(window, cx);
                v.startup_update(update(Some("9.0.0")), window, cx);
                assert!(!v.modal_open(ModalKind::Update), "o assistente tem prioridade");
                v.close_onboarding(cx);
                v.startup_update(update(Some("9.0.0")), window, cx);
                assert!(v.modal_open(ModalKind::Update));
            });
        })
        .unwrap();
    }
}
