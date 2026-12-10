//! Port of WinUI-Gallery `Samples/SplitView/SplitViewPage.xaml`.
//!
//! The page selects `DisplayMode` from its ComboBox when it loads (index 0,
//! `Inline`), and the pane starts open (`togglePaneButton.IsChecked="True"`).

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div, px,
};
use gpui_winui::{
    SplitView, SplitViewDisplayMode, active_theme,
    text::{TextSpec, TypeRamp},
    theme::keys,
};

use crate::{control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| SplitViewPage { open: true }).into()
}

struct SplitViewPage {
    open: bool,
}

impl Render for SplitViewPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = active_theme(cx).clone();
        // `BaseTextBlockStyle` has the size and weight of `BodyStrongTextBlockStyle`.
        let base = TextSpec::ramp(&theme, TypeRamp::BodyStrong);
        let base_text = |text: &'static str, window: &Window| {
            div()
                .font(base.font())
                .text_size(base.size)
                .line_height(base.line_height(window))
                .child(text)
        };
        let entity = cx.entity();
        div().flex().flex_col().child(
            ControlExample::new(
                "splitview-1",
                sample_definition!("SplitView/BasicSplitview.txt"),
            )
            .example(
                div().h(px(300.0)).w(px(400.0)).flex().flex_col().child(
                    SplitView::new("splitView")
                        .flex_1()
                        .max_w(px(400.0))
                        .display_mode(SplitViewDisplayMode::Inline)
                        .pane_open(self.open)
                        .open_pane_length(256.0)
                        .compact_pane_length(48.0)
                        .pane_background(
                            theme.brush(keys::SYSTEM_CONTROL_BACKGROUND_CHROME_MEDIUM_LOW_BRUSH),
                        )
                        .on_pane_open_change(move |open, _, cx| {
                            entity.update(cx, |page, cx| {
                                page.open = open;
                                cx.notify();
                            })
                        })
                        .pane(
                            div()
                                .flex()
                                .flex_col()
                                .child(base_text("PANE CONTENT", window).ml(px(60.0)).mt(px(12.0))),
                        )
                        .content(
                            div().flex().flex_col().child(
                                base_text("SPLITVIEW CONTENT", window)
                                    .ml(px(12.0))
                                    .mt(px(12.0)),
                            ),
                        ),
                ),
            )
            .source(include_str!("split_view.rs")),
        )
    }
}
