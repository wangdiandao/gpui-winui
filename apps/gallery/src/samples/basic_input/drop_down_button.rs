//! Port of WinUI-Gallery `Samples/DropDownButton/DropDownButtonPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div,
};
use gpui_winui::{
    DropDownButton, FlyoutPlacementMode, MenuFlyout, MenuFlyoutItem, active_theme,
    icons::{Glyph, glyphs},
    text::TextSpec,
};

use crate::{control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| DropDownButtonPage).into()
}

struct DropDownButtonPage;

/// A `FontIcon` (default `FontSize` 20).
fn font_icon(glyph: Glyph, cx: &App) -> impl IntoElement + use<> {
    let spec = TextSpec::symbol(active_theme(cx), 20.0);
    div()
        .font(spec.font())
        .text_size(spec.size)
        .child(glyph.char().to_string())
}

impl Render for DropDownButtonPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "drop-down-button-1",
                    sample_definition!("DropDownButton/DropDownButtonSimple.txt"),
                )
                .example(
                    div().flex().child(
                        DropDownButton::new("Control1").content("Email").flyout(
                            MenuFlyout::new("Control1Flyout")
                                .placement(FlyoutPlacementMode::BottomEdgeAlignedLeft)
                                .item(MenuFlyoutItem::new("Send"))
                                .item(MenuFlyoutItem::new("Reply"))
                                .item(MenuFlyoutItem::new("Reply All")),
                        ),
                    ),
                )
                .source(include_str!("drop_down_button.rs")),
            )
            .child(
                ControlExample::new(
                    "drop-down-button-2",
                    sample_definition!("DropDownButton/DropDownButtonIcon.txt"),
                )
                .example(
                    div().flex().child(
                        DropDownButton::new("Control2")
                            .accessibility_label("Email")
                            .content(font_icon(glyphs::MAIL, cx).into_any_element())
                            .flyout(
                                MenuFlyout::new("Control2Flyout")
                                    .placement(FlyoutPlacementMode::BottomEdgeAlignedLeft)
                                    .item(MenuFlyoutItem::new("Send").icon(glyphs::SEND_FILL))
                                    .item(MenuFlyoutItem::new("Reply").icon(glyphs::MAIL_REPLY))
                                    .item(
                                        MenuFlyoutItem::new("Reply All")
                                            .icon(glyphs::MAIL_REPLY_ALL),
                                    ),
                            ),
                    ),
                ),
            )
    }
}
