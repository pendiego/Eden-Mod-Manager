use std::future::Future;

use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, Window, div, px,
};

use super::dialogs::DrawerKind;
use super::theme::{Pal, dim, font, radius, sp, u};
use super::widgets::{BtnExt as _, Ico, Kind, Tone, btn, btn_lg, callout, icon, notice};
use super::{View, back, block, confirm, model, run};
use crate::i18n::K;
use crate::saves;

impl View {
    pub(crate) fn open_saves(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.error = None;
        self.notice = None;
        self.saves.clear();
        self.open_drawer(DrawerKind::Saves, window, cx);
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
        let confirmed_ids: Vec<String> = old.iter().map(|s| s.id.clone()).collect();
        let size = model::fmt_size(old.iter().map(|s| s.bytes).sum(), self.lang);
        let (n, keep) = (confirmed_ids.len().to_string(), saves::KEEP.to_string());
        let detail = self.tv(K::SavesPruneDetail, &[("old", &n), ("size", &size), ("keep", &keep)]);
        let [title, ok, cancel] = [K::SavesPruneTitle, K::SavesPruneOk, K::Cancel].map(|k| self.t(k));
        let app = self.app.clone();
        cx.spawn_in(window, async move |this, cx| {
            if !confirm(cx, &title, &detail, &ok, &cancel).await {
                return None;
            }
            this.update_in(cx, |v, window, cx| {
                v.save_job(saves::delete_backups(app, tid, confirmed_ids), K::SavesPruned, window, cx);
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

    pub(super) fn render_saves(&self, p: &Pal, cx: &mut Context<Self>) -> AnyElement {
        let name = self.selected_game().map_or("", |g| g.name.as_deref().unwrap_or(&g.tid)).to_string();
        let header = div()
            .flex()
            .flex_none()
            .items_center()
            .justify_between()
            .gap(u(sp::LG))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .min_w_0()
                    .gap(u(sp::XS))
                    .line_height(gpui_kit::relative(1.2))
                    .child(div().text_size(u(font::LG)).font_weight(FontWeight::SEMIBOLD).child(self.t(K::Saves)))
                    .child(div().truncate().text_size(u(font::MD)).text_color(p.muted).child(name)),
            )
            .child(
                btn("saves-close", Kind::Icon, p, cx)
                    .icon(icon(Ico::X).size(u(dim::ICON_NAV)))
                    .accessibility_label(self.t(K::SetClose))
                    .tooltip(self.t(K::SetClose))
                    .on_click(cx.listener(|v, _, window, cx| v.close_drawer(window, cx))),
            );
        let now = btn_lg("saves-now", Kind::Primary, p, cx)
            .flex_none()
            .w_full()
            .icon(icon(Ico::Save).size(u(dim::ICON)).mr(u(sp::XS)))
            .label(self.t(K::SavesNow))
            .off(self.busy)
            .on_click(cx.listener(|v, _, window, cx| {
                let Some(tid) = v.mods.selected.clone() else { return };
                v.save_job(saves::backup_save(v.app.clone(), tid), K::SavesBackedUp, window, cx);
            }));
        let old = self.saves.len().saturating_sub(saves::KEEP);
        let many = (old > 0).then(|| {
            let size = model::fmt_size(self.saves.iter().map(|s| s.bytes).sum(), self.lang);
            let (n, old) = (self.saves.len().to_string(), old.to_string());
            let text = self.bilingual(|lang| {
                crate::i18n::t(lang, self.emu_name(), K::SavesMany, &[("n", &n), ("size", &size), ("old", &old)])
            });
            callout(Ico::Alert, div().text_size(u(font::SM)).child(text), p).child(
                btn("saves-prune", Kind::Danger, p, cx)
                    .w(u(132.))
                    .label(self.t(K::SavesPrune))
                    .off(self.busy)
                    .on_click(cx.listener(|v, _, window, cx| v.prune_saves(window, cx))),
            )
        });
        let rows = self.saves.iter().enumerate().map(|(n, s)| {
            let when = model::date_time(s.created_at as i64, self.lang);
            let size = model::fmt_size(s.bytes, self.lang);
            let sub = if n == 0 { format!("{size} · {}", self.t(K::SavesLatest)) } else { size };
            let id = s.id.clone();
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(u(sp::LG))
                .min_h(u(60.))
                .px(u(sp::LG))
                .when(n > 0, |d| d.border_t_1().border_color(p.border_soft))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .gap(u(sp::XS))
                        .child(div().truncate().font_weight(FontWeight::MEDIUM).child(when.clone()))
                        .child(div().text_size(u(font::SM)).text_color(p.muted).child(sub)),
                )
                .child(
                    btn(("save-restore", n), Kind::Default, p, cx)
                        .w(u(92.))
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
        let list = div()
            .id("saves-list")
            .flex()
            .flex_col()
            .min_h(u(60.))
            .overflow_y_scroll()
            .rounded(u(radius::LG))
            .border_1()
            .border_color(p.border)
            .when(self.saves.is_empty(), |d| d.p(u(sp::LG)).text_color(p.muted).child(self.t(K::SavesEmpty)))
            .children(rows);
        let open_label = self.t(K::SavesOpen);
        let open = btn("saves-open", Kind::Ghost, p, cx)
            .w(u(158.))
            .px(px(0.))
            .text_color(p.fg_soft)
            .icon(icon(Ico::Folder).size(u(dim::ICON_MD)).mr(u(sp::XS)).text_color(p.muted))
            .accessibility_label(open_label.clone())
            .child(div().text_size(u(font::MD)).font_weight(FontWeight::NORMAL).child(open_label))
            .on_click(cx.listener(|v, _, window, cx| v.open_save_folder(window, cx)));
        div()
            .id("saves-body")
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .size_full()
            .gap(u(sp::XL))
            .p(u(sp::X3))
            .child(header)
            .child(now)
            .child(
                notice(Tone::Warn, self.paired(K::SavesHint), p)
                    .flex_none()
                    .py(u(sp::LG))
                    .text_size(u(font::SM))
                    .line_height(u(18.)),
            )
            .children(many)
            .child(
                div()
                    .flex_none()
                    .text_size(u(font::SM))
                    .line_height(u(14.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(p.muted)
                    .child(self.t(K::SavesBackups)),
            )
            .child(list)
            .child(div().flex().flex_none().child(open))
            .into_any_element()
    }
}
