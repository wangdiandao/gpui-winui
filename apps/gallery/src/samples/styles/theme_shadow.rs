//! Placeholder; the port lands in this branch.

use gpui::{AnyView, App, AppContext, Context, IntoElement, Render, Window, div};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| Page).into()
}

struct Page;

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}
