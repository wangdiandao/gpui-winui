//! Port of WinUI-Gallery `Samples/Flyout/FlyoutPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div, px,
};
use gpui_winui::{
    Button, Flyout, active_theme,
    text::TextSpec,
    theme::{keys, styles},
};

use crate::{control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| FlyoutPage).into()
}

struct FlyoutPage;

/// `BaseTextBlockStyle`.
fn base_text(cx: &App) -> TextSpec {
    let theme = active_theme(cx);
    let style = theme.style(styles::BASE_TEXT_BLOCK_STYLE);
    let size = style
        .and_then(|s| s.get("FontSize"))
        .and_then(|v| v.double())
        .unwrap_or_else(|| theme.double(keys::CONTROL_CONTENT_THEME_FONT_SIZE));
    let weight = style
        .and_then(|s| s.get("FontWeight"))
        .and_then(|v| v.font_weight())
        .map_or(400.0, |w| f32::from(w.0));
    TextSpec::new("XamlAutoFontFamily", size as f32, weight)
}

impl Render for FlyoutPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().flex().flex_col().child(
            ControlExample::new("flyout-1", sample_definition!("Flyout/ButtonFlyout.txt"))
                .example(
                    Flyout::new("Control1Flyout")
                        .target(|handle, _, _| {
                            let handle = handle.clone();
                            Button::new("Control1")
                                .content("Empty cart")
                                .on_click(move |_, window, cx| handle.show(window, cx))
                        })
                        .content(|handle, window, cx| {
                            let text = base_text(cx);
                            let hide = handle.clone();
                            div()
                                .flex()
                                .flex_col()
                                .items_start()
                                .child(
                                    div()
                                        .mb(px(12.0))
                                        .font(text.font())
                                        .text_size(text.size)
                                        .line_height(text.line_height(window))
                                        .child(
                                            "All items will be removed. Do you want to continue?",
                                        ),
                                )
                                .child(
                                    Button::new("DeleteConfirmation")
                                        .content("Yes, empty my cart")
                                        .on_click(move |_, window, cx| hide.hide(window, cx)),
                                )
                        }),
                )
                .source(include_str!("flyout.rs")),
        )
    }
}
