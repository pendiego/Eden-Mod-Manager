//! Assistente de primeira abertura; reaberto pelo menu do logotipo ("Guia").

use gpui_kit::accesskit::{Role, Toggled};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, Context, FocusHandle, FontWeight, InteractiveElement as _, IntoElement, KeyDownEvent,
    ParentElement as _, StatefulInteractiveElement as _, Styled as _, Task, TestSupportExt as _, Window, div, img,
};

use super::theme::{Pal, dim, font, radius, sp, u};
use super::widgets::{
    BtnExt as _, Ico, Kind, Tone, badge, btn, icon, logo, seg, seg_btn, small, spinner, step_number, tip,
};
use super::{View, block};
use crate::app;
use crate::emu::Kind as Emu;
use crate::i18n::{self, K};

const COLUMN: f32 = 560.;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Step {
    Welcome,
    Emulator,
    Ready,
}

struct Found {
    kind: Emu,
    dir: Option<String>,
    games: Option<usize>,
}

pub(crate) struct Onboarding {
    step: Step,
    /// `None` = ainda procurando os emuladores.
    pick: Option<Emu>,
    /// Vazio = ainda procurando.
    emus: Vec<Found>,
    focus: FocusHandle,
    /// Trocar cancela a busca anterior.
    scan: Task<()>,
}

impl View {
    /// Abre o assistente e procura os emuladores instalados.
    pub(crate) fn open_onboarding(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.onboarding.is_some() {
            return;
        }
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        self.onboarding = Some(Onboarding {
            step: Step::Welcome,
            pick: None,
            emus: Vec::new(),
            focus,
            scan: Task::ready(()),
        });
        self.scan_emus(window, cx);
        cx.notify();
    }

    /// Fecha o assistente; na primeira vez, grava que ele já foi visto.
    pub(crate) fn close_onboarding(&mut self, cx: &mut Context<Self>) {
        if self.onboarding.take().is_none() {
            return;
        }
        if !self.prefs.guide_seen {
            self.prefs.guide_seen = true;
            self.save_prefs(cx);
        }
        cx.notify();
    }

    pub(crate) fn scan_emus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.onboarding.is_none() || cfg!(test) {
            return;
        }
        let app = self.app.clone();
        let scan = cx.spawn_in(window, async move |this, cx| {
            let (dirs, saved) = {
                let a = app.clone();
                match block(move || Ok((app::get_emu_dirs(a.clone()), app::get_emu(a).kind))).await {
                    Ok(v) => v,
                    Err(_) => return,
                }
            };
            let found: Vec<Found> =
                dirs.into_iter().map(|d| Found { kind: d.kind, dir: d.dir, games: None }).collect();
            let pick = if found.iter().any(|f| f.kind == saved && f.dir.is_some()) {
                saved
            } else {
                found.iter().find(|f| f.dir.is_some()).map_or(saved, |f| f.kind)
            };
            let kinds: Vec<Emu> = found.iter().filter(|f| f.dir.is_some()).map(|f| f.kind).collect();
            let ready = this.update(cx, |v, cx| {
                let ob = v.onboarding.as_mut()?;
                ob.emus = found;
                ob.pick.get_or_insert(pick);
                cx.notify();
                Some(kinds)
            });
            let Ok(Some(kinds)) = ready else { return };
            for kind in kinds {
                let a = app.clone();
                let Ok(n) = block(move || Ok(app::count_games(a, kind))).await else { continue };
                let updated = this.update(cx, |v, cx| {
                    if let Some(ob) = v.onboarding.as_mut() {
                        if let Some(e) = ob.emus.iter_mut().find(|e| e.kind == kind) {
                            e.games = Some(n);
                            cx.notify();
                        }
                    }
                });
                if updated.is_err() {
                    break;
                }
            }
        });
        if let Some(ob) = self.onboarding.as_mut() {
            ob.scan = scan;
        }
    }

    pub(crate) fn pick_emu(&mut self, kind: Emu, cx: &mut Context<Self>) {
        if let Some(ob) = self.onboarding.as_mut() {
            ob.pick = Some(kind);
            cx.notify();
        }
    }

    fn onboarding_can_next(&self) -> bool {
        let Some(ob) = &self.onboarding else { return false };
        match ob.step {
            Step::Emulator => {
                ob.pick.is_some_and(|k| ob.emus.iter().any(|e| e.kind == k && e.dir.is_some()))
            }
            _ => true,
        }
    }

    pub(crate) fn onboarding_next(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(ob) = self.onboarding.as_mut() else { return };
        match ob.step {
            Step::Welcome => {
                ob.step = Step::Emulator;
                ob.focus.focus(window, cx);
                cx.notify();
            }
            Step::Emulator => {
                let Some(pick) = ob.pick.filter(|k| ob.emus.iter().any(|e| e.kind == *k && e.dir.is_some()))
                else {
                    return;
                };
                ob.step = Step::Ready;
                ob.focus.focus(window, cx);
                cx.notify();
                if pick != self.emu {
                    self.switch_emu(pick, window, cx);
                }
            }
            Step::Ready => self.close_onboarding(cx),
        }
    }

    pub(crate) fn onboarding_back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(ob) = self.onboarding.as_mut() else { return };
        ob.step = match ob.step {
            Step::Welcome => return,
            Step::Emulator => Step::Welcome,
            Step::Ready => Step::Emulator,
        };
        ob.focus.focus(window, cx);
        cx.notify();
    }

    // ------------------------------------------------------------ desenho

    pub(crate) fn render_onboarding(&self, ob: &Onboarding, p: &Pal, cx: &mut Context<Self>) -> AnyElement {
        let step = ob.step;
        let current = match step {
            Step::Welcome => 1,
            Step::Emulator => 2,
            Step::Ready => 3,
        };
        let label = self.t(match step {
            Step::Welcome => K::ObWelcomeTitle,
            Step::Emulator => K::ObEmuTitle,
            Step::Ready => K::ObReadyTitle,
        });
        let bars = (1..=3usize).map(|n| {
            div()
                .id(("ob-step", n))
                .w(u(28.))
                .h(u(sp::XS))
                .rounded_full()
                .bg(if n <= current { p.fg } else { p.border })
                .aria_label(self.tv(K::ObStep, &[("n", &n.to_string()), ("total", "3")]))
        });
        let top = div()
            .flex()
            .flex_none()
            .items_center()
            .justify_between()
            .h(u(52.))
            .border_b_1()
            .border_color(p.border)
            .child(div().flex().items_center().gap(u(sp::MD)).children(bars))
            .child(
                btn("ob-skip", Kind::Ghost, p, cx)
                    .label(self.t(K::ObSkip))
                    .on_click(cx.listener(|v, _, _, cx| v.close_onboarding(cx))),
            );
        let body: AnyElement = match step {
            Step::Welcome => self.render_onboarding_welcome(p, cx),
            Step::Emulator => self.render_onboarding_emulator(ob, p, cx),
            Step::Ready => self.render_onboarding_ready(ob, p),
        };
        let middle = div().w_full().flex_1().min_h_0().child(
            div().size_full().overflow_y_scrollbar().id("ob-body").child(
                div().pr(u(sp::LG)).py(u(sp::XXL)).child(body),
            ),
        );
        let back = (step != Step::Welcome).then(|| {
            btn("ob-back", Kind::Ghost, p, cx)
                .label(self.t(K::ObBack))
                .on_click(cx.listener(|v, _, window, cx| v.onboarding_back(window, cx)))
        });
        let next = self.t(if step == Step::Ready { K::ObFinish } else { K::ObNext });
        let footer = div()
            .flex()
            .flex_none()
            .items_center()
            .h(u(64.))
            .border_t_1()
            .border_color(p.border)
            .children(back)
            .child(div().flex_1())
            .child(
                btn("ob-next", Kind::Primary, p, cx)
                    .label(next)
                    .off(!self.onboarding_can_next())
                    .on_click(cx.listener(|v, _, window, cx| v.onboarding_next(window, cx))),
            );
        let column = div()
            .w_full()
            .max_w(u(COLUMN))
            .h_full()
            .flex()
            .flex_col()
            .child(top)
            .child(middle)
            .child(footer);
        div()
            .id("onboarding")
            .role(Role::Group)
            .aria_label(label)
            .track_focus(&ob.focus)
            .on_key_down(cx.listener(|v, ev: &KeyDownEvent, window, cx| {
                let own = v.onboarding.as_ref().is_some_and(|ob| ob.focus.is_focused(window));
                match ev.keystroke.key.as_str() {
                    "escape" => v.close_onboarding(cx),
                    "enter" if own => v.onboarding_next(window, cx),
                    _ => {}
                }
            }))
            .size_full()
            .flex()
            .justify_center()
            .px(u(sp::PAGE))
            .child(column)
            .into_any_element()
    }

    fn render_onboarding_welcome(&self, p: &Pal, cx: &mut Context<Self>) -> AnyElement {
        let mark = if p.dark {
            div().flex_none().child(img(logo()).size(u(72.)))
        } else {
            div()
                .flex_none()
                .p(u(sp::MD))
                .rounded(u(radius::LG))
                .bg(p.primary)
                .child(img(logo()).size(u(56.)))
        };
        let langs = [(crate::i18n::Lang::Pt, "Português"), (crate::i18n::Lang::En, "English")].map(|(lang, name)| {
            seg_btn(name, name, self.lang == lang, p, cx)
                .on_click(cx.listener(move |v, _, window, cx| v.set_lang(lang, window, cx)))
        });
        div()
            .flex()
            .flex_col()
            .items_center()
            .text_center()
            .child(mark)
            .child(
                div()
                    .mt(u(sp::XL))
                    .text_size(u(font::XL))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(self.t(K::ObWelcomeTitle)),
            )
            .child(div().mt(u(sp::MD)).text_color(p.muted).child(self.t(K::ObWelcomeText)))
            .child(
                div()
                    .mt(u(sp::XL))
                    .child(seg("ob-lang", self.t(K::Language), p).children(langs)),
            )
            .child(small(self.t(K::SetLegal), p.muted).mt(u(sp::XL)))
            .into_any_element()
    }

    fn render_onboarding_emulator(&self, ob: &Onboarding, p: &Pal, cx: &mut Context<Self>) -> AnyElement {
        let title = self.t(K::ObEmuTitle);
        let mut col = div()
            .flex()
            .flex_col()
            .child(div().text_size(u(font::XL)).font_weight(FontWeight::SEMIBOLD).child(title.clone()))
            .child(div().mt(u(sp::MD)).text_color(p.muted).child(self.t(K::ObEmuText)));
        if ob.emus.is_empty() {
            col = col.child(
                div()
                    .mt(u(sp::XL))
                    .flex()
                    .items_center()
                    .gap(u(sp::MD))
                    .text_color(p.muted)
                    .child(spinner(14., cx))
                    .child(self.t(K::ObEmuScanning)),
            );
        } else {
            let rows = ob.emus.iter().map(|f| self.render_onboarding_emu_row(f, p, cx));
            col = col.child(
                div()
                    .id("ob-emus")
                    .role(Role::RadioGroup)
                    .aria_label(title)
                    .mt(u(sp::XL))
                    .flex()
                    .flex_col()
                    .gap(u(sp::MD))
                    .children(rows),
            );
            if let Some(f) = ob.pick.and_then(|k| ob.emus.iter().find(|e| e.kind == k)) {
                let name = i18n::emu_name(f.kind);
                let hint = if f.dir.is_none() {
                    Some(i18n::t(self.lang, name, K::NoEdenHint, &[("path", &i18n::emu_hint(f.kind))]))
                } else if f.games == Some(0) {
                    Some(i18n::t(self.lang, name, K::NoGames, &[]))
                } else {
                    None
                };
                if let Some(hint) = hint {
                    col = col.child(div().mt(u(sp::MD)).text_size(u(font::MD)).text_color(p.muted).child(hint));
                }
            }
        }
        col.into_any_element()
    }

    fn render_onboarding_emu_row(&self, f: &Found, p: &Pal, cx: &mut Context<Self>) -> AnyElement {
        let kind = f.kind;
        let name = i18n::emu_name(kind);
        let on = self.onboarding.as_ref().and_then(|o| o.pick) == Some(kind);
        let has_dir = f.dir.is_some();
        let path_text = f.dir.clone().unwrap_or_else(|| self.t(K::NotFound));
        let count: AnyElement = match f.games {
            Some(n) => badge(i18n::t(self.lang, name, K::ObGames, &[("n", &n.to_string())]), Tone::Plain, p)
                .into_any_element(),
            None if has_dir => spinner(12., cx).into_any_element(),
            None => badge(self.t(K::NotFound), Tone::Plain, p).into_any_element(),
        };
        let change = if has_dir {
            i18n::t(self.lang, name, K::Change, &[])
        } else {
            i18n::t(self.lang, name, K::PickEden, &[])
        };
        div()
            .id(("ob-emu", kind as usize))
            .test_support()
            .role(Role::RadioButton)
            .aria_label(name.to_string())
            .aria_toggled(if on { Toggled::True } else { Toggled::False })
            .tab_index(0)
            .flex()
            .items_center()
            .gap(u(sp::MD))
            .px(u(sp::LG))
            .py(u(sp::MD))
            .rounded(u(radius::MD))
            .border_1()
            .border_color(if on { p.fg } else { p.border })
            .when(on, |d| d.bg(p.sel))
            .cursor_pointer()
            .focus_visible(|s| s.border_color(p.focus))
            .on_click(cx.listener(move |v, _, _, cx| v.pick_emu(kind, cx)))
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size(u(18.))
                    .rounded_full()
                    .border_1()
                    .border_color(if on { p.fg } else { p.muted })
                    .when(on, |d| d.child(icon(Ico::Check).size(u(dim::ICON_SM)).text_color(p.fg))),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(u(sp::XXS))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(u(sp::MD))
                            .child(div().font_weight(FontWeight::SEMIBOLD).child(name))
                            .child(count),
                    )
                    .child(
                        small(path_text.clone(), p.muted)
                            .id(("ob-path", kind as usize))
                            .min_w_0()
                            .truncate()
                            .tooltip(tip(path_text)),
                    ),
            )
            .child(
                btn(("ob-change", kind as usize), Kind::Link, p, cx)
                    .label(change)
                    .on_click(cx.listener(move |v, _, window, cx| {
                        v.pick_emu(kind, cx);
                        v.change_dir(kind, window, cx);
                    })),
            )
            .into_any_element()
    }

    fn render_onboarding_ready(&self, ob: &Onboarding, p: &Pal) -> AnyElement {
        let emu = ob.pick.unwrap_or_default();
        let name = i18n::emu_name(emu);
        let tip = |n, head: K, text: String| {
            div()
                .flex()
                .items_start()
                .gap(u(sp::LG))
                .child(step_number(n, false, p))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(div().font_weight(FontWeight::SEMIBOLD).child(self.t(head)))
                        .child(div().text_color(p.muted).child(text)),
                )
        };
        let g3b = if emu == Emu::Ryujinx {
            i18n::t(self.lang, name, K::Ob3bRyu, &[])
        } else {
            i18n::t(self.lang, name, K::Ob3b, &[])
        };
        div()
            .flex()
            .flex_col()
            .child(
                div()
                    .text_size(u(font::XL))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(self.t(K::ObReadyTitle)),
            )
            .child(
                div()
                    .mt(u(sp::XL))
                    .flex()
                    .flex_col()
                    .gap(u(sp::LG))
                    .child(tip(1, K::Ob1t, i18n::t(self.lang, name, K::Ob1b, &[])))
                    .child(tip(2, K::Ob2t, self.t(K::Ob2b)))
                    .child(tip(3, K::Ob3t, g3b))
                    .child(tip(4, K::Ob4t, self.t(K::Ob4b))),
            )
            .into_any_element()
    }
}

#[cfg(all(test, feature = "driver"))]
mod window_tests {
    use super::*;
    use crate::i18n::Lang;
    use crate::prefs::UiPrefs;
    use crate::ui;
    use gpui_kit::test::TestWindowExt as _;
    use gpui_kit::{AnyWindowHandle, AppContext as _, Entity, TestAppContext, px, size};

    #[gpui_kit::test]
    fn onboarding_opens_once_and_can_be_skipped(cx: &mut TestAppContext) {
        let (window, view) = ui::testing::open(UiPrefs::default(), cx);
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            assert!(view.read(cx).onboarding.is_some());
            window.press(if cfg!(target_os = "macos") { "cmd-=" } else { "ctrl-=" }, cx);
            assert_eq!(view.read(cx).zoom, 1.1, "zoom vale com o assistente aberto");
            window.press("escape", cx);
            assert!(view.read(cx).onboarding.is_none());
            assert!(view.read(cx).prefs.guide_seen);
        })
        .unwrap();
        cx.executor().advance_clock(std::time::Duration::from_secs(1));
        cx.run_until_parked();
        cx.update_window(window, |_, window, cx| {
            view.update(cx, |v, cx| v.open_onboarding(window, cx));
            window.render_frame(cx);
            assert_eq!(view.read(cx).onboarding.as_ref().map(|o| o.step), Some(Step::Welcome));
            window.press("enter", cx);
            window.render_frame(cx);
            assert_eq!(view.read(cx).onboarding.as_ref().map(|o| o.step), Some(Step::Emulator));
        })
        .unwrap();
    }

    /// Emuladores montados à mão: o teste não lê as pastas reais do computador.
    fn opened(prefs: UiPrefs, cx: &mut TestAppContext) -> (AnyWindowHandle, Entity<View>) {
        let (window, view) = ui::testing::open(prefs, cx);
        cx.simulate_window_resize(window, size(px(900.), px(600.)));
        cx.update_window(window, |_, window, cx| {
            view.update(cx, |v, cx| {
                v.set_zoom(2., cx);
                let ob = v.onboarding.as_mut().expect("assistente aberto");
                ob.emus = vec![
                    Found { kind: Emu::Eden, dir: Some("C:\\emu\\eden".into()), games: Some(3) },
                    Found { kind: Emu::Yuzu, dir: None, games: None },
                    Found { kind: Emu::Ryujinx, dir: None, games: None },
                ];
                ob.pick = Some(Emu::Yuzu);
                ob.focus.focus(window, cx);
            });
            window.render_frame(cx);
        })
        .unwrap();
        cx.run_until_parked();
        (window, view)
    }

    /// O rodapé fica sempre dentro da janela, mesmo com zoom 2 em 900×600.
    fn next_is_visible(window: &mut gpui_kit::Window) -> bool {
        let b = window.find("ob-next").bounds();
        let v = window.viewport_size();
        b.left() >= px(0.) && b.top() >= px(0.) && b.right() <= v.width && b.bottom() <= v.height
    }

    #[gpui_kit::test]
    fn onboarding_needs_a_found_emulator(cx: &mut TestAppContext) {
        let (window, view) = opened(UiPrefs { lang: Some(Lang::En), ..Default::default() }, cx);
        let step = |cx: &gpui_kit::App| view.read(cx).onboarding.as_ref().map(|o| o.step);
        cx.update_window(window, |_, window, cx| {
            assert_eq!(step(cx), Some(Step::Welcome));
            assert!(next_is_visible(window), "Welcome");
            window.click("ob-next", cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            assert_eq!(step(cx), Some(Step::Emulator));
            assert!(next_is_visible(window), "Emulator");
            // yuzu não tem pasta: "Continuar" não avança
            window.click("ob-next", cx);
            assert_eq!(step(cx), Some(Step::Emulator));
            // escolher o Eden (com pasta) libera o botão
            window.click(("ob-emu", Emu::Eden as usize), cx);
            assert_eq!(view.read(cx).onboarding.as_ref().unwrap().pick, Some(Emu::Eden));
            window.click("ob-next", cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            assert_eq!(step(cx), Some(Step::Ready));
            assert!(next_is_visible(window), "Ready");
            window.click("ob-next", cx);
            assert_eq!(step(cx), None);
            assert!(view.read(cx).prefs.guide_seen);
        })
        .unwrap();
    }
}
