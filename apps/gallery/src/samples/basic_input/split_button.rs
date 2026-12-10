//! Port of WinUI-Gallery `Samples/SplitButton/SplitButtonPage.xaml`.
//!
//! The color grid stands in for the sample's `GridView` (3 columns of 32 px
//! swatches) until the collections family ports `GridView`.

use gpui::{
    AnyView, App, AppContext, Context, InteractiveElement, IntoElement, ParentElement, Render,
    Rgba, SharedString, StatefulInteractiveElement, Styled, Window, div, px, rgb,
};
use gpui_winui::{Button, Flyout, FlyoutPlacementMode, RichEditBox, SplitButton, theme::Thickness};

use crate::{control_example::ControlExample, sample_definition};

/// `SwatchSize`.
const SWATCH_SIZE: f32 = 32.0;
/// The swatch `Rectangle` style's `RadiusX`/`RadiusY`.
const SWATCH_RADIUS: f32 = 4.0;

/// The sample's colors (XAML named colors).
const COLORS: [(&str, u32); 9] = [
    ("Red", 0xFF0000),
    ("Orange", 0xFFA500),
    ("Yellow", 0xFFFF00),
    ("Green", 0x008000),
    ("Blue", 0x0000FF),
    ("Indigo", 0x4B0082),
    ("Violet", 0xEE82EE),
    ("Gray", 0x808080),
    ("Black", 0x000000),
];

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| SplitButtonPage {
        current: rgb(0x008000),
    })
    .into()
}

struct SplitButtonPage {
    current: Rgba,
}

fn swatch(color: u32) -> gpui::Div {
    div()
        .size(px(SWATCH_SIZE))
        .rounded(px(SWATCH_RADIUS))
        .bg(rgb(color))
}

impl Render for SplitButtonPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let current = self.current;
        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "split-button-1",
                    sample_definition!("SplitButton/SplitButtonColorPicker.txt"),
                )
                .example(
                    div().flex().items_start().child(
                        SplitButton::new("myColorButton")
                            .accessibility_label("Font color")
                            .padding(Thickness::uniform(0.0))
                            .content(
                                // CurrentColor: CornerRadius="4,0,0,4".
                                div()
                                    .size(px(SWATCH_SIZE))
                                    .rounded_l(px(SWATCH_RADIUS))
                                    .bg(current)
                                    .into_any_element(),
                            )
                            .flyout(
                                Flyout::new("myColorButtonFlyout")
                                    .placement(FlyoutPlacementMode::Bottom)
                                    .content(move |handle, _, _| {
                                        // GridView with ItemsWrapGrid MaximumRowsOrColumns="3"
                                        // (8 colors, without Black).
                                        div()
                                            .w(px(3.0 * (SWATCH_SIZE + 4.0)))
                                            .flex()
                                            .flex_wrap()
                                            .gap(px(4.0))
                                            .children(COLORS[..8].iter().map(|(name, color)| {
                                                let handle = handle.clone();
                                                let entity = entity.clone();
                                                let color = *color;
                                                swatch(color)
                                                    .id(SharedString::from(*name))
                                                    .cursor_pointer()
                                                    .on_click(move |_, window, cx| {
                                                        entity.update(cx, |page, cx| {
                                                            page.current = rgb(color);
                                                            cx.notify();
                                                        });
                                                        handle.hide(window, cx);
                                                    })
                                            }))
                                    }),
                            ),
                    ),
                )
                // pending: applying the chosen color to the RichEditBox text.
                .options(
                    RichEditBox::new("myRichEditBox")
                        .width(240.0)
                        .placeholder("Type something here")
                        .text(
                            "Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Tempor commodo ullamcorper a lacus.",
                        ),
                )
                .source(include_str!("split_button.rs")),
            )
            .child(
                ControlExample::new(
                    "split-button-2",
                    sample_definition!("SplitButton/SplitButtonText.txt"),
                )
                .example(
                    SplitButton::new("myColorButtonReveal")
                        .accessibility_label("Font color with text")
                        .padding(Thickness::uniform(5.0))
                        .content("Choose color")
                        .flyout(
                            Flyout::new("myColorButtonRevealFlyout")
                                .placement(FlyoutPlacementMode::Bottom)
                                .content(|handle, _, _| {
                                    // VariableSizedWrapGrid MaximumRowsOrColumns="3"; each
                                    // Button has Padding="0" and Margin="6".
                                    div()
                                        .flex()
                                        .flex_col()
                                        .children(COLORS.chunks(3).map(|row| {
                                            div().flex().children(row.iter().map(
                                                |(name, color)| {
                                                    let handle = handle.clone();
                                                    div().m(px(6.0)).child(
                                                        Button::new(SharedString::from(*name))
                                                            .accessibility_label(*name)
                                                            .padding(Thickness::uniform(0.0))
                                                            .content(
                                                                swatch(*color).into_any_element(),
                                                            )
                                                            .on_click(move |_, window, cx| {
                                                                handle.hide(window, cx)
                                                            }),
                                                    )
                                                },
                                            ))
                                        }))
                                }),
                        ),
                ),
            )
    }
}
