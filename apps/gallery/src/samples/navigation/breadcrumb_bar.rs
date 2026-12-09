//! Placeholder.

use gpui::{AnyView, App, AppContext, Window};

struct Placeholder;

impl gpui::Render for Placeholder {
    fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        gpui::div()
    }
}

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| Placeholder).into()
}
