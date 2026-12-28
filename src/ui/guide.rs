//! Página Guia.

use gpui_kit::{AnyElement, Context, IntoElement as _, ParentElement as _, Styled as _, Window, div};

use super::theme::{Pal, font, sp, u};
use super::{Tab, View};
use crate::i18n::K;

impl View {
    pub(crate) fn open_guide(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        self.tab = Tab::Guide;
        cx.notify();
    }

    pub(crate) fn render_guide(&mut self, _p: &Pal, _window: &mut Window, _cx: &mut Context<Self>) -> AnyElement {
        div().flex_1().p(u(sp::PAGE)).text_size(u(font::XL)).child(self.t(K::GuideOpen)).into_any_element()
    }
}
