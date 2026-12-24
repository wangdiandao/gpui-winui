//! Port of WinUI-Gallery `Samples/SplitButton/SplitButtonPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Rgba, SharedString,
    Styled, Window, div, px, rgb,
};
use gpui_winui::{
    Button, Flyout, FlyoutPlacementMode, GridView, Orientation, RichEditBox, SplitButton,
    VariableSizedWrapGrid, WrapGridItem,
    theme::{Color, Thickness},
};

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
        text: "Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Tempor commodo ullamcorper a lacus.".into(),
    })
    .into()
}

struct SplitButtonPage {
    current: Rgba,
    /// The text of `myRichEditBox`.
    text: SharedString,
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
        let edited = entity.clone();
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
                                        // GridView IsItemClickEnabled="True" with ItemsWrapGrid
                                        // MaximumRowsOrColumns="3" (8 colors, without Black).
                                        let handle = handle.clone();
                                        let entity = entity.clone();
                                        GridView::new("ColorGridView", 8, |ix, _, _| {
                                            swatch(COLORS[ix].1).into_any_element()
                                        })
                                        .item_label(|ix| SharedString::from(COLORS[ix].0))
                                        .maximum_columns(3)
                                        .item_click_enabled(true)
                                        .on_item_click(
                                            move |ix, window, cx| {
                                                // GridView_ItemClick.
                                                entity.update(cx, |page, cx| {
                                                    page.current = rgb(COLORS[ix].1);
                                                    cx.notify();
                                                });
                                                handle.hide(window, cx);
                                            },
                                        )
                                    }),
                            ),
                    ),
                )
                .options(
                    // Loaded: the text takes currentColor (Colors.Green).
                    RichEditBox::new("myRichEditBox")
                        .width(240.0)
                        .foreground(Color::from_argb(0xFF00_8000))
                        .placeholder("Type something here")
                        .text(self.text.clone())
                        .on_text_changed(move |text, _, cx| {
                            let text = text.clone();
                            edited.update(cx, |page, cx| {
                                page.text = text;
                                cx.notify();
                            })
                        }),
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
                                    // VariableSizedWrapGrid MaximumRowsOrColumns="3"
                                    // Orientation="Horizontal"; each Button has Padding="0" and
                                    // Margin="6", so a cell is the 32 px swatch plus 12.
                                    let cell = SWATCH_SIZE + 12.0;
                                    let mut grid = VariableSizedWrapGrid::new(cell, cell)
                                        .orientation(Orientation::Horizontal)
                                        .maximum_rows_or_columns(3);
                                    for (name, color) in COLORS {
                                        let handle = handle.clone();
                                        grid = grid.item(WrapGridItem::new(
                                            div().m(px(6.0)).child(
                                                Button::new(SharedString::from(name))
                                                    .accessibility_label(name)
                                                    .padding(Thickness::uniform(0.0))
                                                    .content(swatch(color).into_any_element())
                                                    // RevealColorButton_Click.
                                                    .on_click(move |_, window, cx| {
                                                        handle.hide(window, cx)
                                                    }),
                                            ),
                                        ));
                                    }
                                    grid
                                }),
                        ),
                ),
            )
    }
}
