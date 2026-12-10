//! Port of WinUI-Gallery `Samples/AppBarSeparator/AppBarSeparatorPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div,
};
use gpui_winui::{AppBarButton, AppBarSeparator, CommandBar, icons::glyphs};

use crate::{control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| AppBarSeparatorPage).into()
}

struct AppBarSeparatorPage;

impl Render for AppBarSeparatorPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        // The sample's `ScrollViewer` scrolls horizontally with hidden scroll bars;
        // the command bar keeps its width (no dynamic overflow inside it).
        let bar = CommandBar::new("Control1")
            .dynamic_overflow(false)
            .primary(
                AppBarButton::new("AttachCamera")
                    .icon(glyphs::ATTACH_CAMERA)
                    .label("Attach Camera"),
            )
            .primary(AppBarSeparator::new("Separator1"))
            .primary(AppBarButton::new("Like").icon(glyphs::LIKE).label("Like"))
            .primary(
                AppBarButton::new("Dislike")
                    .icon(glyphs::DISLIKE)
                    .label("Dislike"),
            )
            .primary(AppBarSeparator::new("Separator2"))
            .primary(
                AppBarButton::new("Orientation")
                    .icon(glyphs::ORIENTATION)
                    .label("Orientation"),
            );
        div().flex().flex_col().child(
            ControlExample::new(
                "Example1",
                sample_definition!("AppBarSeparator/AppbarbuttonsSeparatedAppbarseparators.txt"),
            )
            .example(bar)
            .source(include_str!("app_bar_separator.rs")),
        )
    }
}
