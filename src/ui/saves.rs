//! Diálogo de backups do save do jogo aberto.

use std::future::Future;

use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{AnyElement, Context, IntoElement, ParentElement as _, Styled as _, Window, div};

use super::dialogs::{ModalKind, actions, body, heading, middle_height, scroll};
use super::mods::action_notice;
use super::theme::{Pal, font, sp, u};
use super::widgets::{BtnExt as _, Kind, Tone, btn, small};
use super::{View, back, block, confirm, model, run};
use crate::i18n::K;
use crate::saves;

impl View {
    pub(crate) fn open_saves(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.error = None;
        self.notice = None;
        self.saves.clear();
        self.open_modal(ModalKind::Saves, window, cx);
        self.load_saves(window, cx);
    }

    fn load_saves(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(tid) = self.mods.selected.clone() else { return };
        let app = self.app.clone();
        cx.spawn_in(window, async move |this, cx| {
            let asked = tid.clone();
            // sem `run`: ele apagaria o erro da operação que pediu a recarga
            let list = block(move || saves::list_backups(app, asked)).await;
            this.update(cx, |v, cx| {
                if v.mods.selected.as_deref() == Some(tid.as_str()) {
                    match list {
                        Ok(list) => v.saves = list,
                        Err(e) => v.error = Some(e),
                    }
                    cx.notify();
                }
            })
            .ok()
        })
        .detach();
    }

    fn save_job(
        &mut self,
        job: impl Future<Output = Result<(), String>> + Send + 'static,
        done: K,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.busy {
            return;
        }
        self.busy = true;
        self.notice = None;
        cx.notify();
        cx.spawn_in(window, async move |this, cx| {
            let ok = run(&this, cx, back(job)).await.is_some();
            this.update_in(cx, |v, window, cx| {
                v.idle();
                if ok {
                    v.notice = Some(v.t(done));
                }
                v.load_saves(window, cx);
                cx.notify();
            })
            .ok()
        })
        .detach();
    }

    fn prune_saves(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(tid) = self.mods.selected.clone() else { return };
        let old = self.saves.get(saves::KEEP..).unwrap_or_default();
        // só o que estava na lista quando o usuário confirmou
        let ids: Vec<String> = old.iter().map(|s| s.id.clone()).collect();
        let size = model::fmt_size(old.iter().map(|s| s.bytes).sum(), self.lang);
        let (n, keep) = (ids.len().to_string(), saves::KEEP.to_string());
        let detail = self.tv(K::SavesPruneDetail, &[("old", &n), ("size", &size), ("keep", &keep)]);
        let [title, ok, cancel] = [K::SavesPruneTitle, K::SavesPruneOk, K::Cancel].map(|k| self.t(k));
        let app = self.app.clone();
        cx.spawn_in(window, async move |this, cx| {
            if !confirm(cx, &title, &detail, &ok, &cancel).await {
                return None;
            }
            this.update_in(cx, |v, window, cx| {
                v.save_job(saves::delete_backups(app, tid, ids), K::SavesPruned, window, cx);
            })
            .ok()
        })
        .detach();
    }

    fn open_save_folder(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(tid) = self.mods.selected.clone() else { return };
        let app = self.app.clone();
        cx.spawn_in(window, async move |this, cx| {
            let dir = run(&this, cx, block(move || saves::save_parent(app, tid))).await?;
            this.update(cx, |_, cx| cx.open_with_system(&dir)).ok()
        })
        .detach();
    }

    pub(super) fn render_saves(&self, p: &Pal, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let name = self.selected_game().map_or("", |g| g.name.as_deref().unwrap_or(&g.tid));
        let title = self.tv(K::SavesTitle, &[("name", name)]);
        let rows = self.saves.iter().enumerate().map(|(n, s)| {
            let when = model::date_time(s.created_at as i64, self.lang);
            let id = s.id.clone();
            div()
                .flex()
                .items_center()
                .gap(u(sp::LG))
                .child(div().flex_1().min_w_0().truncate().child(when.clone()))
                .child(small(model::fmt_size(s.bytes, self.lang), p.muted).flex_none())
                .child(
                    btn(("save-restore", n), Kind::Default, p, cx)
                        .label(self.t(K::SavesRestore))
                        .accessibility_label(format!("{}: {when}", self.t(K::SavesRestore)))
                        .off(self.busy)
                        .on_click(cx.listener(move |v, _, window, cx| {
                            let Some(tid) = v.mods.selected.clone() else { return };
                            let job = saves::restore_save(v.app.clone(), tid, id.clone());
                            v.save_job(job, K::SavesRestored, window, cx);
                        })),
                )
        });
        let old = self.saves.len().saturating_sub(saves::KEEP);
        let many = (old > 0).then(|| {
            let size = model::fmt_size(self.saves.iter().map(|s| s.bytes).sum(), self.lang);
            let (n, old) = (self.saves.len().to_string(), old.to_string());
            let text = self.tv(K::SavesMany, &[("n", &n), ("size", &size), ("old", &old)]);
            let prune = btn("saves-prune", Kind::Danger, p, cx)
                .label(self.t(K::SavesPrune))
                .off(self.busy)
                .on_click(cx.listener(|v, _, window, cx| v.prune_saves(window, cx)));
            action_notice(Tone::Warn, text, [prune], p).flex_none().mt(u(sp::LG))
        });
        body(&title, p)
            .child(heading(title))
            .child(div().text_size(u(font::MD)).text_color(p.muted).child(self.t(K::SavesHint)))
            .children(many)
            .child(
                scroll("saves-body", middle_height(0.66, window, cx)).my(u(sp::LG)).child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(u(sp::MD))
                        .when(self.saves.is_empty(), |d| d.text_color(p.muted).child(self.t(K::SavesEmpty)))
                        .children(rows),
                ),
            )
            .children(self.modal_status(p).map(|s| s.mb(u(sp::MD))))
            .child(
                actions()
                    .child(
                        btn("saves-open", Kind::Ghost, p, cx)
                            .label(self.t(K::SavesOpen))
                            .on_click(cx.listener(|v, _, window, cx| v.open_save_folder(window, cx))),
                    )
                    .child(div().flex_1())
                    .child(
                        btn("saves-now", Kind::Default, p, cx)
                            .label(self.t(K::SavesNow))
                            .off(self.busy)
                            .on_click(cx.listener(|v, _, window, cx| {
                                let Some(tid) = v.mods.selected.clone() else { return };
                                v.save_job(saves::backup_save(v.app.clone(), tid), K::SavesBackedUp, window, cx);
                            })),
                    )
                    .child(self.close_btn("saves-close", Kind::Primary, K::SetClose, ModalKind::Saves, p, cx)),
            )
            .into_any_element()
    }
}
