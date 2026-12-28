//! Perfis de mods do jogo aberto: menu na barra de Instalados e diálogo.

use std::rc::Rc;

use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::component::menu::DropdownMenu as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    Anchor, AnyElement, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Styled as _, Subscription,
    Window, div,
};

use super::dialogs::{ModalKind, actions, body, heading, middle_height, scroll};
use super::mods::reload_installed;
use super::theme::{Pal, dim, font, sp, u};
use super::widgets::{BtnExt as _, Ico, Kind, btn, icon, small, text_box};
use super::{MenuItem, Pick, View, back, block, menu_items, run};
use crate::i18n::{self, K, Lang};
use crate::install::{Destination, InstalledView};
use crate::profiles::{self, Profile};

pub(crate) struct ProfilesState {
    pub(super) list: Vec<Profile>,
    name: Entity<InputState>,
    _sub: Subscription,
}

impl ProfilesState {
    pub(crate) fn new(lang: Lang, window: &mut Window, cx: &mut Context<View>) -> Self {
        let name = cx.new(|cx| InputState::new(window, cx).placeholder(i18n::t(lang, "", K::ProfileName, &[])));
        let _sub = cx.subscribe_in(&name, window, |v, _, e: &InputEvent, window, cx| match e {
            InputEvent::PressEnter { .. } => v.save_profile(window, cx),
            InputEvent::Change => cx.notify(),
            _ => {}
        });
        Self { list: Vec::new(), name, _sub }
    }
}

fn is_active(profile: &Profile, installed: &[InstalledView]) -> bool {
    installed
        .iter()
        .filter(|i| i.item.destination != Destination::Save)
        .all(|i| i.enabled == profile.folders.contains(&i.item.folder))
}

impl View {
    pub(crate) fn profiles_lang_changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.t(K::ProfileName);
        self.profiles.name.update(cx, |s, cx| s.set_placeholder(text, window, cx));
    }

    fn open_profiles(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.error = None;
        self.notice = None;
        self.profiles.name.update(cx, |s, cx| s.set_value("", window, cx));
        self.open_modal(ModalKind::Profiles, window, cx);
    }

    fn apply_profile(&mut self, name: String, window: &mut Window, cx: &mut Context<Self>) {
        let Some(tid) = self.mods.selected.clone().filter(|_| !self.busy) else { return };
        self.busy = true;
        self.notice = None;
        cx.notify();
        let job = profiles::apply_profile(self.app.clone(), tid, name.clone());
        cx.spawn_in(window, async move |this, cx| {
            let ok = run(&this, cx, back(job)).await.is_some();
            this.update(cx, |v, cx| {
                v.idle();
                if ok {
                    v.notice = Some(v.tv(K::ProfileApplied, &[("name", &name)]));
                }
                cx.notify();
            })
            .ok()?;
            reload_installed(&this, cx).await
        })
        .detach();
    }

    fn save_profile(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.profiles.name.read(cx).value().trim().to_string();
        let Some(tid) = self.mods.selected.clone().filter(|_| !name.is_empty() && !self.busy) else { return };
        let app = self.app.clone();
        cx.spawn_in(window, async move |this, cx| {
            let saved = name.clone();
            run(&this, cx, block(move || profiles::save_profile(app, tid, saved))).await?;
            this.update_in(cx, |v, window, cx| {
                v.notice = Some(v.tv(K::ProfileSaved, &[("name", &name)]));
                v.profiles.name.update(cx, |s, cx| s.set_value("", window, cx));
            })
            .ok()?;
            reload_installed(&this, cx).await
        })
        .detach();
    }

    fn delete_profile(&mut self, name: String, window: &mut Window, cx: &mut Context<Self>) {
        let Some(tid) = self.mods.selected.clone() else { return };
        let app = self.app.clone();
        cx.spawn_in(window, async move |this, cx| {
            run(&this, cx, block(move || profiles::delete_profile(app, tid, name))).await?;
            this.update(cx, |v, _| v.notice = None).ok()?;
            reload_installed(&this, cx).await
        })
        .detach();
    }

    /// Nome de cada perfil e se está aplicado; `None` sem mod que um perfil possa ligar.
    pub(super) fn profile_bar(&self) -> Option<Vec<(String, bool)>> {
        let installed = &self.mods.installed;
        installed
            .iter()
            .any(|i| i.item.destination != Destination::Save)
            .then(|| self.profiles.list.iter().map(|p| (p.name.clone(), is_active(p, installed))).collect())
    }

    /// Menu "Perfil: X": os perfis do jogo e, abaixo, o diálogo de perfis.
    pub(super) fn render_profile_bar(
        &self,
        profiles: Vec<(String, bool)>,
        p: &Pal,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let current = profiles.iter().find(|(_, on)| *on).map(|(n, _)| n.clone());
        let label = self.tv(K::ProfileCurrent, &[("name", &current.unwrap_or_else(|| self.t(K::ProfileNone)))]);
        let items: Vec<MenuItem> = profiles
            .into_iter()
            .map(|(name, on)| {
                let apply = name.clone();
                let pick: Pick = Rc::new(move |v, window, cx| v.apply_profile(apply.clone(), window, cx));
                (name, on, pick)
            })
            .collect();
        let manage: [MenuItem; 1] = [(
            self.t(K::ProfileManage),
            false,
            Rc::new(|v: &mut View, window: &mut Window, cx: &mut Context<View>| v.open_profiles(window, cx)),
        )];
        let view = cx.weak_entity();
        btn("profile", Kind::Outline, p, cx)
            .accessibility_label(label.clone())
            .child(div().text_size(u(font::MD)).child(label))
            .child(icon(Ico::Down).size(u(dim::ICON_MD)).ml(u(sp::XS)).text_color(p.muted))
            .off(self.busy)
            .dropdown_menu_with_anchor(Anchor::TopLeft, move |menu, _, _| {
                let menu = menu_items(menu, &items, &view);
                menu_items(menu.separator(), &manage, &view)
            })
            .into_any_element()
    }

    pub(super) fn render_profiles(&self, p: &Pal, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let title = self.t(K::Profiles);
        let empty_name = self.profiles.name.read(cx).value().trim().is_empty();
        let rows = self.profiles.list.iter().enumerate().map(|(n, profile)| {
            let name = profile.name.clone();
            let mods = self.tv(K::ProfileCount, &[("n", &profile.folders.len().to_string())]);
            div()
                .flex()
                .items_center()
                .gap(u(sp::LG))
                .child(div().flex_1().min_w_0().truncate().child(name.clone()))
                .child(small(mods, p.muted).flex_none())
                .child(
                    btn(("profile-remove", n), Kind::Danger, p, cx)
                        .label(self.t(K::Remove))
                        .accessibility_label(format!("{}: {name}", self.t(K::Remove)))
                        .off(self.busy)
                        .on_click(cx.listener(move |v, _, window, cx| v.delete_profile(name.clone(), window, cx))),
                )
        });
        body(&title, p)
            .child(heading(title))
            .child(div().text_size(u(font::MD)).text_color(p.muted).child(self.t(K::ProfileHint)))
            .child(
                div()
                    .flex()
                    .flex_none()
                    .gap(u(sp::MD))
                    .mt(u(sp::LG))
                    .child(text_box(&self.profiles.name, self.t(K::ProfileName), p).flex_1().min_w_0())
                    .child(
                        btn("profile-save", Kind::Default, p, cx)
                            .label(self.t(K::ProfileSave))
                            .off(self.busy || empty_name)
                            .on_click(cx.listener(|v, _, window, cx| v.save_profile(window, cx))),
                    ),
            )
            .child(
                scroll("profiles-body", middle_height(0.66, window, cx)).my(u(sp::LG)).child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(u(sp::MD))
                        .when(self.profiles.list.is_empty(), |d| d.text_color(p.muted).child(self.t(K::ProfileEmpty)))
                        .children(rows),
                ),
            )
            .child(
                actions()
                    .child(div().flex_1().min_w_0().children(self.modal_status(p)))
                    .child(self.close_btn("profiles-close", Kind::Primary, K::SetClose, ModalKind::Profiles, p, cx)),
            )
            .into_any_element()
    }
}
