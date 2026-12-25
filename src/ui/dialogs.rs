//! Menu do logotipo e diálogos. As seções de Configurações ficam em `settings.rs`.
//! O backend de atualização é `update.rs`.

use std::cell::Cell;
use std::collections::HashMap;
use std::sync::Arc;

use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{ActiveTheme as _, Sizable as _, Size, WindowExt as _, dialog::DialogId};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    Anchor, AnyElement, App, AppContext as _, Context, Div, Entity, FocusHandle, FontWeight, InteractiveElement as _,
    IntoElement, ObjectFit, ParentElement as _, Pixels, Render, Role, SharedString, Stateful, StatefulInteractiveElement as _,
    Styled as _, StyledImage as _, Subscription, Window, div, img, px, relative,
};

use super::theme::{Pal, u, zoom};
use super::widgets::{BtnExt as _, Ico, Kind, Tone, btn, icon, logo, notice, small, spinner, tip};
use super::{Progress, View, back, model, run};
use crate::emu::Kind as Emu;
use crate::gamebanana::{self, GbDetail, GbMod};
use crate::i18n::K;
use crate::install::{Destination, Installed};
use crate::update::{self, UpdateInfo};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum ModalKind {
    Choose,
    Save,
    Remove,
    GbMod,
    Guide,
    Dependencies,
    Update,
    Settings,
}

impl ModalKind {
    fn width(self) -> f32 {
        match self {
            ModalKind::Remove => 440.,
            ModalKind::GbMod => 640.,
            ModalKind::Dependencies | ModalKind::Settings => 680.,
            ModalKind::Choose | ModalKind::Save | ModalKind::Guide | ModalKind::Update => 520.,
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
    /// Foco inicial: o corpo, como no `<dialog>` antigo. O kit focaria o primeiro botão, e um Enter
    /// logo depois de abrir trocaria o idioma ou abriria o navegador.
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

#[derive(Default)]
pub(crate) struct DialogState {
    /// Diálogos abertos, do mais antigo ao mais novo.
    open: Vec<(ModalKind, DialogId)>,
    // Os dados abaixo ficam depois de fechar: o diálogo ainda é desenhado durante a animação de saída.
    choices: Vec<Choice>,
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
                .px(u(22.))
                .py(u(20.))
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
        if kind == ModalKind::Guide && !self.prefs.guide_seen {
            self.prefs.guide_seen = true;
            self.save_prefs(cx);
        }
        cx.notify();
    }

    // ------------------------------------------------------------ chamados por outras áreas

    /// Primeiro quadro pronto: guia na primeira vez e procura silenciosa por atualização.
    pub(crate) fn start_dialogs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.prefs.guide_seen {
            self.open_modal(ModalKind::Guide, window, cx);
        }
        // os testes de janela não usam a rede
        if cfg!(test) || !(self.prefs.auto_update || update_now()) {
            return;
        }
        let app = self.app.clone();
        cx.spawn_in(window, async move |this, cx| {
            // sem rede na abertura não é erro para o usuário
            if let Ok(info) = back(update::check_update(app)).await {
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
        } else if !self.modal_open(ModalKind::Guide) {
            self.dialogs.update = Some(info);
            self.open_modal(ModalKind::Update, window, cx);
        }
    }

    /// Pergunta antes de remover (chamado pela lista de instalados); confirmar chama `self.uninstall`.
    pub(crate) fn ask_remove(&mut self, item: Installed, window: &mut Window, cx: &mut Context<Self>) {
        self.dialogs.removing = Some(item);
        self.open_modal(ModalKind::Remove, window, cx);
    }

    /// Popup de um cartão do GameBanana.
    pub(crate) fn open_gb_mod(&mut self, m: GbMod, window: &mut Window, cx: &mut Context<Self>) {
        self.dialogs.gb_mod = Some(m);
        self.open_modal(ModalKind::GbMod, window, cx);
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

    /// Diálogo de dependências do Smash, com a situação relida.
    pub(crate) fn open_dependencies(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.refresh_fw(window, cx);
        self.open_modal(ModalKind::Dependencies, window, cx);
    }

    /// Procura atualização a pedido: abre `Update` ou avisa que já é a mais recente.
    pub(crate) fn check_update(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let app = self.app.clone();
        cx.spawn_in(window, async move |this, cx| {
            let Some(info) = run(&this, cx, back(update::check_update(app))).await else { return };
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

    // ------------------------------------------------------------ menu

    /// Botão do logotipo no trilho, com Configurações, Guia e Procurar atualizações.
    pub(crate) fn render_logo_menu(&self, p: &Pal, _: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        type Run = fn(&mut View, &mut Window, &mut Context<View>);
        let label = self.t(K::Menu);
        let items: [(Ico, SharedString, bool, Run); 3] = [
            (Ico::Settings, self.t(K::Settings).into(), false, |v, w, cx| v.open_settings(w, cx)),
            (Ico::Help, self.t(K::GuideOpen).into(), false, |v, w, cx| v.open_modal(ModalKind::Guide, w, cx)),
            (Ico::Update, self.t(K::UpdCheck).into(), self.busy, |v, w, cx| v.check_update(w, cx)),
        ];
        let view = cx.weak_entity();
        btn("logo", Kind::Icon, p, cx)
            .size(u(38.))
            .rounded(px(10. * self.zoom))
            .tooltip(label.clone())
            .accessibility_label(label)
            // o logotipo é branco: no tema claro precisa de um fundo escuro
            .child(if p.dark {
                div().child(img(logo()).size(u(32.)))
            } else {
                div().p(u(3.)).rounded(u(8.)).bg(p.primary).child(img(logo()).size(u(26.)))
            })
            // abaixo do logotipo: ao lado ele ficaria centrado e sairia pelo topo da janela
            .dropdown_menu_with_anchor(Anchor::TopLeft, move |menu, _, cx| {
                items.iter().fold(menu.min_w(px(210. * zoom(cx))), |menu, (i, label, off, run)| {
                    let (i, off, run, view, text) = (*i, *off, *run, view.clone(), label.clone());
                    let item = PopupMenuItem::element(move |_, _| {
                        div()
                            .flex()
                            .items_center()
                            .gap(u(6.))
                            .h(u(34.))
                            .text_size(u(13.))
                            .when(off, |d| d.opacity(0.4))
                            .child(icon(i).size(u(16.)))
                            .child(text.clone())
                    });
                    menu.item(item.accessibility_label(label.clone()).disabled(off).on_click(move |_, window, cx| {
                        let view = view.clone();
                        // o menu devolve o foco ao fechar: só depois disso o diálogo pode tomá-lo
                        window.defer(cx, move |window, cx| {
                            view.update(cx, |v, cx| run(v, window, cx)).ok();
                        });
                    }))
                })
            })
            .into_any_element()
    }

    // ------------------------------------------------------------ corpos

    /// Corpo do diálogo `kind`, sem moldura (largura, fundo e margens vêm de `open_modal`).
    pub(crate) fn render_modal(&mut self, kind: ModalKind, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let p = self.pal();
        match kind {
            ModalKind::Choose => self.render_choose(&p, window, cx),
            ModalKind::Save => self.render_save(&p, cx),
            ModalKind::Remove => self.render_remove(&p, cx),
            ModalKind::GbMod => self.render_gb_mod(&p, window, cx),
            ModalKind::Guide => self.render_guide(&p, window, cx),
            ModalKind::Dependencies => self.render_dependencies(&p, window, cx),
            ModalKind::Update => self.render_update(&p, cx),
            ModalKind::Settings => self.render_settings(&p, window, cx),
        }
    }

    fn render_choose(&self, p: &Pal, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let title = self.t(K::ChooseTitle);
        let rows = self.dialogs.choices.iter().enumerate().map(|(ix, c)| {
            div()
                .flex()
                .items_center()
                .gap(u(8.))
                .px(u(10.))
                .rounded(u(8.))
                .bg(p.input)
                .border_1()
                .border_color(p.border_soft)
                .child(
                    check(("choice", ix), c.name.clone(), c.on).flex_1().min_w_0().py(u(8.)).on_change(cx.listener(
                        move |v, on: &bool, _, cx| {
                            if let Some(c) = v.dialogs.choices.get_mut(ix) {
                                c.on = *on;
                            }
                            cx.notify();
                        },
                    )),
                )
                .child(small(self.tv(K::FilesCount, &[("n", &c.files.to_string())]), p.muted).flex_none())
        });
        body(&title, p)
            .child(heading(title))
            .child(div().text_color(p.muted).child(self.t(K::ChooseHint)))
            .child(
                scroll("choices", middle_height(0.8, window, cx))
                    .my(u(8.))
                    .child(div().flex().flex_col().gap(u(6.)).children(rows)),
            )
            .child(
                actions()
                    .mt(u(12.))
                    .child(self.cancel_btn("choose-cancel", ModalKind::Choose, p, cx))
                    .child(
                        btn("choose-ok", Kind::Primary, p, cx)
                            .label(self.t(K::InstallSelected))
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
            .child(div().mt(u(10.)).child(self.t(K::SaveWarning)))
            .child(
                div()
                    .my(u(14.))
                    .font_weight(FontWeight::BOLD)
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
                    .gap(u(14.))
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .size(u(42.))
                            .rounded(u(12.))
                            .bg(p.danger_bg)
                            .text_color(p.danger)
                            .child(icon(Ico::Trash).size(u(16.))),
                    )
                    .child(
                        div().flex_1().min_w_0().child(heading(title)).child(
                            div().mt(u(2.)).truncate().text_size(u(13.)).text_color(p.fg_soft).child(name.clone()),
                        ),
                    ),
            )
            .child(
                div()
                    .mt(u(12.))
                    .mb(u(18.))
                    .text_size(u(13.5))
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
        let stat = |i: Ico, n: u64| {
            let text = model::compact(n, self.lang);
            div().flex().items_center().gap(u(4.)).child(icon(i).size(u(12.))).child(text)
        };
        let stats = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x(u(14.))
            .gap_y(u(4.))
            .mt(u(2.))
            .mb(u(10.))
            .text_size(u(12.5))
            .text_color(p.muted)
            .children(m.category.clone().map(|c| {
                div()
                    .max_w(u(160.))
                    .truncate()
                    .px(u(5.))
                    .rounded(u(4.))
                    .bg(p.badge)
                    .text_size(u(11.))
                    .font_weight(FontWeight::MEDIUM)
                    .child(c)
            }))
            .when_some(detail, |d, i| {
                d.children(i.submitter.as_ref().map(|n| self.tv(K::GbBy, &[("name", n)])))
                    .children(i.version.as_ref().map(|v| format!("v{v}")))
            })
            .child(stat(Ico::Eye, m.views.into()).id("gbm-views").tooltip(tip(self.t(K::GbViews))))
            .child(stat(Ico::Heart, m.likes.into()))
            .when_some(detail, |d, i| {
                d.child(stat(Ico::Update, i.downloads))
                    .when(i.size > 0, |d| d.child(model::fmt_size(i.size, self.lang)))
                    .when(i.updated > 0, |d| {
                        let date = model::date(i.updated as i64, self.lang);
                        d.child(self.tv(K::GbUpdated, &[("date", &date)]))
                    })
            });
        let text = if let Some(e) = &self.dialogs.gb_detail_err {
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(u(6.))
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
                .gap(u(8.))
                .text_color(p.muted)
                .child(spinner(14., cx))
                .child(self.t(K::GbDetailLoading))
        };
        let warn = |text: String, color| {
            div()
                .flex()
                .items_start()
                .gap(u(8.))
                .mb(u(12.))
                .text_size(u(12.))
                .line_height(relative(1.4))
                .text_color(color)
                .child(icon(Ico::Alert).size(u(16.)).flex_none().text_color(p.warn_fg))
                .child(div().flex_1().min_w_0().child(text))
        };
        let url = model::github_url(&m.entry);
        body(&m.entry.name, p)
            .child(
                div()
                    .relative()
                    .mt(u(-6.))
                    .mx(u(-8.))
                    .mb(u(12.))
                    .h(px(320. * self.zoom).min(window.viewport_size().height * 0.4))
                    .rounded(u(10.))
                    .overflow_hidden()
                    .bg(p.badge)
                    // a miniatura fica por baixo até a imagem grande chegar
                    .children(m.thumb.as_ref().map(cover))
                    .children(detail.and_then(|d| d.image.as_ref()).map(cover)),
            )
            .child(heading(m.entry.name.clone()))
            .child(stats)
            .child(
                // uma posição de rolagem por mod
                scroll(SharedString::from(format!("gbm-text-{}", m.entry.id)), px(133. * self.zoom))
                    .min_h(u(42.))
                    .child(text),
            )
            .child(div().h(u(14.)))
            .when(m.nsfw, |d| d.child(warn(self.t(K::NsfwModWarn), p.warn_fg)))
            .child(warn(self.t(K::GbWarnShort), p.muted))
            .child(
                actions()
                    .child(
                        btn("gbm-open", Kind::Ghost, p, cx)
                            .label(self.t(K::ViewGb))
                            .on_click(move |_, _, cx| cx.open_url(&url)),
                    )
                    .child(div().flex_1())
                    .child(self.close_btn("gbm-close", Kind::Ghost, K::SetClose, ModalKind::GbMod, p, cx))
                    .child(
                        btn("gbm-install", Kind::Primary, p, cx)
                            .label(self.t(if installed { K::GbInstalled } else { K::Install }))
                            .off(self.busy || installed)
                            .on_click(cx.listener(|v, _, window, cx| {
                                let Some(m) = &v.dialogs.gb_mod else { return };
                                let (entry, nsfw) = (m.entry.clone(), m.nsfw);
                                v.close_modal(ModalKind::GbMod, window, cx);
                                v.install(entry, nsfw, None, window, cx);
                            })),
                    ),
            )
            .into_any_element()
    }

    fn render_guide(&self, p: &Pal, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let title = self.t(K::GuideTitle);
        let steps = [(K::G1t, K::G1b), (K::G2t, K::G2b), (K::G3t, K::G3b), (K::G4t, K::G4b)];
        let steps = steps.into_iter().enumerate().map(|(ix, (head, text))| {
            div()
                .flex()
                .items_start()
                .gap(u(12.))
                .child(
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .justify_center()
                        .size(u(24.))
                        .rounded_full()
                        .bg(p.badge)
                        .text_color(p.fg_soft)
                        .text_size(u(12.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child((ix + 1).to_string()),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(div().font_weight(FontWeight::SEMIBOLD).child(self.t(head)))
                        .child(div().text_color(p.muted).child(self.t(text))),
                )
        });
        body(&title, p)
            .child(heading(title))
            .child(
                scroll("guide-steps", middle_height(0.8, window, cx))
                    .mt(u(14.))
                    .child(div().flex().flex_col().gap(u(14.)).children(steps)),
            )
            .child(actions().mt(u(18.)).child(self.close_btn(
                "guide-done",
                Kind::Primary,
                K::GuideDone,
                ModalKind::Guide,
                p,
                cx,
            )))
            .into_any_element()
    }

    fn render_dependencies(&self, p: &Pal, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let title = self.t(K::Dependencies);
        let warning = match self.emu {
            Emu::Eden => None,
            Emu::Yuzu => Some(K::DependenciesYuzu),
            Emu::Ryujinx => Some(K::DependenciesRyujinx),
        };
        let step = |n: u8, head: K, text: K| {
            div()
                .flex()
                .items_start()
                .gap(u(8.))
                .mb(u(16.))
                .child(div().flex_none().w(u(16.)).child(format!("{n}.")))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .items_start()
                        .gap(u(8.))
                        .child(div().font_weight(FontWeight::BOLD).child(self.t(head)))
                        .child(self.t(text))
                        // a situação dos frameworks só aparece no primeiro passo
                        .when_some(self.fw_missing().filter(|_| n == 1 && self.emu != Emu::Yuzu), |d, missing| {
                            if missing.is_empty() {
                                return d.child(div().text_color(p.ok).child(self.t(K::DependenciesReady)));
                            }
                            let text = self.tv(K::DependenciesMissing, &[("list", &missing)]);
                            d.child(div().text_color(p.muted).child(text)).child(
                                btn("deps-install", Kind::Primary, p, cx)
                                    .label(self.t(K::DependenciesInstallNow))
                                    .off(self.busy)
                                    .on_click(cx.listener(|v, _, window, cx| v.install_frameworks(window, cx))),
                            )
                        }),
                )
        };
        let content = div()
            .child(div().mt(u(6.)).mb(u(12.)).child(self.t(K::DependenciesIntro)))
            .children(warning.map(|k| notice(Tone::Warn, self.t(k), p).mb(u(12.))))
            .child(step(1, K::DependenciesStep1, K::DependenciesAuto))
            .child(step(2, K::DependenciesStep3, K::DependenciesVerify))
            .child(step(3, K::DependenciesStep4, K::DependenciesInstall))
            .child(div().text_color(p.muted).child(self.t(K::DependenciesOther)));
        body(&title, p)
            .child(heading(title))
            .child(scroll("deps-body", middle_height(0.8, window, cx)).mt(u(8.)).child(content))
            .child(actions().mt(u(16.)).child(self.close_btn(
                "deps-close",
                Kind::Primary,
                K::SetClose,
                ModalKind::Dependencies,
                p,
                cx,
            )))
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
                    .mt(u(8.))
                    .bg(p.input)
                    .border_1()
                    .border_color(p.border_soft)
                    .rounded(u(8.))
                    .text_size(u(13.))
                    .child(
                        scroll("upd-notes", px(240. * self.zoom))
                            .px(u(12.))
                            .py(u(10.))
                            .child(notes.replace('\r', "")),
                    )
            }))
            .child(
                actions()
                    .mt(u(16.))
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
        .text_size(u(14.))
        .line_height(relative(1.45))
        .text_color(p.fg)
}

pub(super) fn heading(text: impl Into<SharedString>) -> Div {
    div().flex_none().mb(u(4.)).text_size(u(16.)).font_weight(FontWeight::BOLD).child(text.into())
}

pub(super) fn actions() -> Div {
    div().flex().flex_none().items_center().justify_end().gap(u(8.))
}

/// Área do meio que rola, para título e botões ficarem sempre visíveis.
pub(super) fn scroll(id: impl Into<gpui_kit::ElementId>, max_h: Pixels) -> Scroll {
    // espaço para a barra de rolagem não cobrir o conteúdo
    div().h_auto().max_h(max_h).pr(u(12.)).overflow_y_scrollbar().id(id)
}

type Scroll = gpui_kit::component::scroll::Scrollable<Div>;

/// Altura do meio: `share` da janela menos margens, título e botões.
pub(super) fn middle_height(share: f32, window: &Window, cx: &App) -> Pixels {
    (window.viewport_size().height * share - px(130. * zoom(cx))).max(px(80.))
}

pub(super) fn check(id: impl Into<gpui_kit::ElementId>, label: impl Into<SharedString>, on: bool) -> Checkbox {
    // `Size::Size` herda o texto de 14px; os tamanhos nomeados o reduziriam
    Checkbox::new(id).with_size(Size::Size(px(14.))).label(label.into()).checked(on)
}

#[cfg(all(test, feature = "driver"))]
mod window_tests {
    use super::super::testing;
    use super::*;
    use crate::i18n::Lang;
    use crate::install::{Prepared, RootInfo};
    use crate::prefs::UiPrefs;
    use gpui_kit::test::{TestQueryExt as _, TestWindowExt as _};
    use gpui_kit::{AnyWindowHandle, TestAppContext};

    fn open(cx: &mut TestAppContext) -> (AnyWindowHandle, Entity<View>) {
        testing::open(UiPrefs { lang: Some(Lang::En), guide_seen: true, ..Default::default() }, cx)
    }

    /// Estado de `stage` à espera de resposta.
    fn prepared(v: &mut View, is_save: bool) {
        let root = |k: &str| RootInfo {
            key: k.into(),
            name: format!("Folder {k}"),
            file_count: 2,
            destination: Destination::Emulator,
        };
        v.busy = true;
        v.mods.prepared = Some(Prepared { token: "none".into(), roots: vec![root("a"), root("b")], is_save });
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
    fn logo_menu_opens_settings_and_escape_closes_them(cx: &mut TestAppContext) {
        let (window, view) = open(cx);
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            window.click("logo", cx);
            window.render_frame(cx);
            let items = window.find_all_by_role(Role::MenuItem);
            assert_eq!(items.len(), 3);
            assert!(items.iter().all(|i| i.bounds().top() >= px(0.)), "menu cortado no topo da janela");
            window.press("down", cx);
            window.press("enter", cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            assert!(view.read(cx).modal_open(ModalKind::Settings));
            window.press("enter", cx);
            assert_eq!(view.read(cx).lang, Lang::En, "Enter logo ao abrir não troca o idioma");
            window.click("Português", cx);
            assert_eq!(view.read(cx).lang, Lang::Pt);
            window.press("escape", cx);
            assert!(!view.read(cx).modal_open(ModalKind::Settings), "o diálogo precisa ficar com o foco");
        })
        .unwrap();
    }

    /// Botões do rodapé dentro da menor janela, também com zoom.
    #[gpui_kit::test]
    fn every_dialog_keeps_its_buttons_reachable(cx: &mut TestAppContext) {
        let (window, view) = open(cx);
        let kinds = [
            (ModalKind::Guide, "guide-done"),
            (ModalKind::Dependencies, "deps-close"),
            (ModalKind::Update, "upd-later"),
            (ModalKind::Settings, "set-close"),
        ];
        cx.simulate_window_resize(window, gpui_kit::size(px(900.), px(600.)));
        for (kind, button) in kinds {
            cx.update_window(window, |_, window, cx| {
                view.update(cx, |v, cx| {
                    v.busy = false;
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
    fn update_result_opens_dialog_or_notice(cx: &mut TestAppContext) {
        let (window, view) = open(cx);
        cx.update_window(window, |_, window, cx| {
            view.update(cx, |v, cx| {
                v.startup_update(update(None), window, cx);
                assert!(v.notice.is_none() && !v.modal_open(ModalKind::Update), "silencioso sem novidade");
                v.show_update(update(None), window, cx);
                assert_eq!(v.notice.as_deref(), Some("You're on the latest version (0.5.0)"));
                v.open_modal(ModalKind::Guide, window, cx);
                v.startup_update(update(Some("9.0.0")), window, cx);
                assert!(!v.modal_open(ModalKind::Update), "o guia tem prioridade");
                v.close_modal(ModalKind::Guide, window, cx);
                v.startup_update(update(Some("9.0.0")), window, cx);
                assert!(v.modal_open(ModalKind::Update));
            });
        })
        .unwrap();
    }
}
