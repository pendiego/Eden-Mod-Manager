//! Início: a tela sem jogo aberto.

use gpui_kit::{AnyElement, Context, IntoElement as _, Styled as _};

use super::View;
use super::theme::Pal;
use super::widgets::{Ico, empty_state};
use crate::i18n::K;

impl View {
    pub(crate) fn render_home(&self, p: &Pal, _cx: &mut Context<Self>) -> AnyElement {
        empty_state(Ico::Mods, self.t(K::SelectGame), p).size_full().into_any_element()
    }
}
