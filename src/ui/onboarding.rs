//! Assistente de primeira abertura; reaberto pelo menu do logotipo ("Guia").

use gpui_kit::accesskit::{Role, Toggled};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, Context, FocusHandle, FontWeight, InteractiveElement as _, IntoElement, KeyDownEvent,
    ParentElement as _, StatefulInteractiveElement as _, Styled as _, Task, TestSupportExt as _, Window, div, img,
    relative,
};

use super::theme::{Pal, dim, font, radius, sp, u};
use super::widgets::{BtnExt as _, Ico, Kind, btn, btn_lg, icon, logo, seg, small, spinner, tip};
use super::{Tab, View, block};
use crate::app;
use crate::emu::Kind as Emu;
use crate::i18n::{self, K, Lang};

const COLUMN: f32 = 640.;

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
            Step::Ready => {
                self.tab = Tab::Mods;
                self.close_onboarding(cx);
            }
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
        let (current, label) = match step {
            Step::Welcome => (1usize, K::ObWelcomeTitle),
            Step::Emulator => (2, K::ObEmuTitle),
            Step::Ready => (3, K::ObReadyTitle),
        };
        let steps = [K::ObStep1, K::Emulator, K::ObStep3].into_iter().zip(1usize..).map(|(name, n)| {
            let dot = div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(u(22.))
                .rounded_full()
                .bg(if n <= current { p.primary } else { p.badge })
                .text_color(if n <= current { p.on_primary } else { p.muted })
                .text_size(u(font::XS))
                .font_weight(FontWeight::SEMIBOLD);
            let dot = if n < current {
                dot.child(icon(Ico::Check).size(u(dim::ICON_SM)))
            } else {
                dot.child(n.to_string())
            };
            div()
                .id(("ob-step", n))
                .aria_label(self.tv(K::ObStep, &[("n", &n.to_string()), ("total", "3")]))
                .flex()
                .min_w(u(92.))
                .items_center()
                .gap(u(sp::MD))
                .child(dot)
                .child(
                    div()
                        .min_w_0()
                        .text_size(u(font::MD))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(if n == current { p.fg } else { p.muted })
                        .child(self.t(name)),
                )
        });
        let skip = self.t(K::ObSkip);
        let top = div()
            .flex()
            .flex_none()
            .items_center()
            .h(u(72.))
            .border_b_1()
            .border_color(p.border)
            .child(div().flex_1())
            .child(div().flex().min_w_0().items_center().gap(u(sp::X3)).children(steps))
            .child(
                div().flex_1().min_w(u(48.)).flex().justify_end().child(
                    btn("ob-skip", Kind::Ghost, p, cx)
                        // o texto encosta na borda da coluna; o respiro do hover sai para fora
                        .mr(u(-sp::LG))
                        .accessibility_label(skip.clone())
                        .child(div().text_size(u(font::MD)).font_weight(FontWeight::NORMAL).child(skip))
                        .on_click(cx.listener(|v, _, _, cx| v.close_onboarding(cx))),
                ),
            );
        let body: AnyElement = match step {
            Step::Welcome => self.render_onboarding_welcome(p, cx),
            Step::Emulator => self.render_onboarding_emulator(ob, p, cx),
            Step::Ready => self.render_onboarding_ready(ob, p),
        };
        let middle = div()
            .w_full()
            .flex_1()
            .min_h_0()
            .child(div().size_full().overflow_y_scrollbar().id("ob-body").child(body));
        let back = (step != Step::Welcome).then(|| {
            let text = self.t(K::ObBack);
            btn_lg("ob-back", Kind::Ghost, p, cx)
                .accessibility_label(text.clone())
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(u(sp::MD))
                        .font_weight(FontWeight::MEDIUM)
                        .child(icon(Ico::ArrowLeft).size(u(dim::ICON_MD)))
                        .child(text),
                )
                .on_click(cx.listener(|v, _, window, cx| v.onboarding_back(window, cx)))
        });
        let next = match step {
            Step::Welcome => self.t(K::ObStart),
            Step::Emulator => {
                let name = i18n::emu_name(ob.pick.unwrap_or(self.emu));
                i18n::t(self.lang, name, K::ObContinue, &[])
            }
            Step::Ready => self.t(K::ObFinish),
        };
        let footer = div()
            .flex()
            .flex_none()
            .items_center()
            .h(u(80.))
            .border_t_1()
            .border_color(p.border)
            .children(back)
            .child(div().flex_1())
            .child(
                btn_lg("ob-next", Kind::Primary, p, cx)
                    .accessibility_label(next.clone())
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(u(sp::MD))
                            .child(next)
                            .child(icon(Ico::ArrowRight).size(u(dim::ICON_MD))),
                    )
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
            .aria_label(self.t(label))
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
            div().flex_none().child(img(logo()).size(u(88.)))
        } else {
            div()
                .flex_none()
                .p(u(sp::MD))
                .rounded(u(radius::LG))
                .bg(p.primary)
                .child(img(logo()).size(u(72.)))
        };
        let langs = [(Lang::Pt, "Português"), (Lang::En, "English")].map(|(lang, name)| {
            let on = self.lang == lang;
            btn(name, Kind::Ghost, p, cx)
                .accessibility_label(name)
                .toggled(on)
                .w(u(112.))
                .text_color(if on { p.fg } else { p.muted })
                .when(on, |b| b.bg(p.sel))
                .child(div().text_size(u(font::MD)).font_weight(FontWeight::MEDIUM).child(name))
                .on_click(cx.listener(move |v, _, window, cx| v.set_lang(lang, window, cx)))
        });
        div()
            .flex()
            .flex_col()
            .items_center()
            .min_h_full()
            .pb(u(sp::XXL))
            .text_center()
            .child(
                div()
                    .flex_1()
                    .w_full()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(u(sp::XXL))
                    .py(u(sp::XXL))
                    .child(mark)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(u(sp::MD))
                            .child(title(self.t(K::ObWelcomeTitle)))
                            .child(div().line_height(u(17.)).text_color(p.muted).child(self.t(K::ObWelcomeText))),
                    )
                    .child(
                        seg("ob-lang", self.t(K::Language), p)
                            .gap(u(sp::XS))
                            .p(u(sp::XS))
                            .bg(p.panel)
                            .children(langs),
                    ),
            )
            .child(small(self.t(K::SetLegal), p.muted))
            .into_any_element()
    }

    fn render_onboarding_emulator(&self, ob: &Onboarding, p: &Pal, cx: &mut Context<Self>) -> AnyElement {
        let heading = self.t(K::ObEmuTitle);
        let mut col = div()
            .flex()
            .flex_col()
            .gap(u(dim::ICON_LG))
            .pt(u(56.))
            .pb(u(sp::XXL))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(u(sp::MD))
                    .child(title(heading.clone()))
                    .child(div().line_height(u(18.)).text_color(p.muted).child(self.t(K::ObEmuText))),
            );
        if ob.emus.is_empty() {
            return col
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(u(sp::MD))
                        .text_color(p.muted)
                        .child(spinner(14., cx))
                        .child(self.t(K::ObEmuScanning)),
                )
                .into_any_element();
        }
        let cards = ob.emus.iter().map(|f| self.render_onboarding_emu_card(f, p, cx));
        col = col.child(
            div()
                .id("ob-emus")
                .role(Role::RadioGroup)
                .aria_label(heading)
                .flex()
                .flex_wrap()
                .gap(u(17.))
                .children(cards),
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
                col = col.child(div().text_size(u(font::MD)).text_color(p.muted).child(hint));
            }
        }
        col.child(
            div()
                .flex()
                .items_center()
                .gap(u(sp::MD))
                .text_color(p.muted)
                .child(icon(Ico::Info).size(u(dim::ICON_MD)))
                .child(small(self.t(K::ObEmuLater), p.muted).flex_1().min_w_0()),
        )
        .into_any_element()
    }

    fn render_onboarding_emu_card(&self, f: &Found, p: &Pal, cx: &mut Context<Self>) -> AnyElement {
        let kind = f.kind;
        let name = i18n::emu_name(kind);
        let on = self.onboarding.as_ref().and_then(|o| o.pick) == Some(kind);
        let count: AnyElement = match f.games {
            Some(n) => div().child(self.count_text(n, None, K::Games1, K::GamesN)).into_any_element(),
            None if f.dir.is_some() => spinner(12., cx).into_any_element(),
            None => div().child(self.t(K::NotFound)).into_any_element(),
        };
        let path = f.dir.clone().map(|dir| {
            div()
                .id(("ob-path", kind as usize))
                .w_full()
                .truncate()
                .text_center()
                .text_size(u(font::XS))
                .line_height(u(sp::XL))
                .text_color(p.muted)
                .child(short_path(&dir))
                .tooltip(tip(dir))
        });
        let change = self.t(if f.dir.is_some() { K::ObChange } else { K::ChooseFolder });
        let focus = p.focus;
        div()
            .id(("ob-emu", kind as usize))
            .test_support()
            .role(Role::RadioButton)
            .aria_label(name.to_string())
            .aria_toggled(if on { Toggled::True } else { Toggled::False })
            .tab_index(0)
            .flex()
            .flex_col()
            .flex_1()
            .items_center()
            .justify_center()
            .gap(u(sp::MD))
            .line_height(relative(1.2))
            .min_w(u(180.))
            .min_h(u(224.))
            .px(u(sp::LG))
            .rounded(u(radius::LG))
            .border_1()
            .border_color(if on { p.fg } else { p.border })
            .bg(if on { p.sel } else { p.panel })
            .cursor_pointer()
            .focus_visible(move |s| s.border_color(focus))
            .on_click(cx.listener(move |v, _, _, cx| v.pick_emu(kind, cx)))
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size(u(56.))
                    .rounded(u(radius::LG))
                    .bg(p.badge)
                    .text_size(u(font::XL))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(name.chars().take(1).collect::<String>()),
            )
            .child(div().text_size(u(font::LG)).font_weight(FontWeight::SEMIBOLD).child(name))
            .child(div().text_size(u(font::MD)).text_color(p.muted).child(count))
            // sem pasta, a linha fica vazia para os três cartões alinharem
            .child(div().w_full().h(u(sp::XL)).children(path))
            .child(
                btn(("ob-change", kind as usize), Kind::Ghost, p, cx)
                    .h(u(dim::ICON_BTN))
                    .accessibility_label(change.clone())
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(u(sp::MD))
                            .text_color(p.fg_soft)
                            .font_weight(FontWeight::NORMAL)
                            .child(icon(Ico::Folder).size(u(dim::ICON_SM)).text_color(p.muted))
                            .child(change),
                    )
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
        let games = ob.emus.iter().find(|e| e.kind == emu).and_then(|e| e.games);
        let set = games.map(|n| i18n::t(self.lang, name, K::ObSet, &[("n", &n.to_string())]));
        let card = |i: Ico, head: K, text: K| {
            div()
                .flex()
                .items_center()
                .gap(u(sp::XL))
                .p(u(sp::XL - 1.))
                .rounded(u(radius::LG))
                .bg(p.panel)
                .border_1()
                .border_color(p.border)
                .child(
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .justify_center()
                        .size(u(dim::CONTROL_LG))
                        .rounded(u(radius::MD))
                        .bg(p.badge)
                        .child(icon(i).size(u(dim::ICON_XL))),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(u(sp::XS))
                        .line_height(relative(1.25))
                        .child(div().font_weight(FontWeight::SEMIBOLD).child(self.t(head)))
                        .child(
                            div()
                                .text_size(u(font::MD))
                                .text_color(p.muted)
                                .child(i18n::t(self.lang, name, text, &[])),
                        ),
                )
        };
        div()
            .flex()
            .flex_col()
            .gap(u(sp::X3))
            .py(u(56.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(u(sp::MD))
                    .child(title(self.t(K::ObReadyTitle)))
                    .children(set.map(|s| div().line_height(u(18.)).text_color(p.muted).child(s))),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(u(sp::MD))
                    .child(card(Ico::Gamepad, K::Ob1t, K::Ob1b))
                    .child(card(Ico::Update, K::Ob2t, K::Ob2b))
                    .child(card(Ico::Toggle, K::Ob3t, K::Ob3b))
                    .child(card(Ico::Nsz, K::Ob4t, K::Ob4b)),
            )
            .into_any_element()
    }
}

/// Título grande de cada passo.
fn title(text: String) -> gpui_kit::Div {
    div().text_size(u(font::XXL)).line_height(relative(1.2)).font_weight(FontWeight::SEMIBOLD).child(text)
}

/// Últimos dois componentes com "…" na frente; o caminho inteiro fica na dica.
fn short_path(path: &str) -> String {
    const SEPS: [char; 2] = ['/', '\\'];
    let trimmed = path.trim_end_matches(SEPS);
    match trimmed.rmatch_indices(SEPS).nth(1) {
        Some((i, _)) if i > 0 => format!("…{}", &trimmed[i..]),
        _ => path.to_string(),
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
                // "Ir para meus jogos" tem de voltar para Mods, venha de onde vier
                v.tab = Tab::Settings;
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
            // escolher o Eden (com pasta) libera o botão; com zoom 2 o cartão fica abaixo da dobra
            view.update(cx, |v, cx| v.set_zoom(1., cx));
            window.render_frame(cx);
            window.click(("ob-emu", Emu::Eden as usize), cx);
            assert_eq!(view.read(cx).onboarding.as_ref().unwrap().pick, Some(Emu::Eden));
            view.update(cx, |v, cx| v.set_zoom(2., cx));
            window.render_frame(cx);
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
            assert_eq!(view.read(cx).tab, Tab::Mods);
            assert!(view.read(cx).prefs.guide_seen);
        })
        .unwrap();
    }

    #[test]
    fn short_path_keeps_the_last_two_components() {
        assert_eq!(short_path("C:\\Users\\a\\Roaming\\eden"), "…\\Roaming\\eden");
        assert_eq!(short_path("/home/a/.local/share/eden/"), "…/share/eden");
        assert_eq!(short_path("/eden"), "/eden");
    }
}
