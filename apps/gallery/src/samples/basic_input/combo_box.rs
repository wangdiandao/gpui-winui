//! Port of WinUI-Gallery `Samples/ComboBox/ComboBoxPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Rgba, SharedString,
    Styled, Window, div, px, rgb,
};
use gpui_winui::{ComboBox, ContentDialog, ContentDialogButton, text::TextSpec};

use crate::{control_example::ControlExample, sample_definition};

/// `Helpers/FontHelper.cs` `FontHelper.Fonts`.
const FONTS: [&str; 5] = [
    "Arial",
    "Comic Sans MS",
    "Courier New",
    "Segoe UI",
    "Times New Roman",
];

/// `ComboBoxPage.FontSizes`.
const FONT_SIZES: [f64; 14] = [
    8.0, 9.0, 10.0, 11.0, 12.0, 14.0, 16.0, 18.0, 20.0, 24.0, 28.0, 36.0, 48.0, 72.0,
];

/// The colors `ColorComboBox_SelectionChanged` maps item names to (`Colors.*`).
fn color(name: &str) -> Rgba {
    match name {
        "Yellow" => rgb(0xFFFF00),
        "Green" => rgb(0x008000),
        "Blue" => rgb(0x0000FF),
        _ => rgb(0xFF0000),
    }
}

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| ComboBoxPage {
        color: None,
        font: Some(2),
        size_index: Some(2),
        size: FONT_SIZES[2],
        invalid: false,
    })
    .into()
}

struct ComboBoxPage {
    color: Option<usize>,
    font: Option<usize>,
    size_index: Option<usize>,
    size: f64,
    invalid: bool,
}

const COLORS: [&str; 4] = ["Blue", "Green", "Red", "Yellow"];

fn format_size(size: f64) -> SharedString {
    format!("{size}").into()
}

impl Render for ComboBoxPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let page = entity.clone();
        let combo1 = ComboBox::new("Combo1")
            .width(200.0)
            .header("Colors")
            .placeholder("Pick a color")
            .items(COLORS)
            .selected_index(self.color)
            .on_selection_changed(move |index, _, cx| {
                page.update(cx, |page, cx| {
                    page.color = index;
                    cx.notify();
                })
            });
        // Rectangle Width="100" Height="30" Margin="0,8,0,0".
        let mut rectangle = div().w(px(100.0)).h(px(30.0)).mt(px(8.0));
        if let Some(index) = self.color {
            rectangle = rectangle.bg(color(COLORS[index]));
        }

        let page = entity.clone();
        let combo2 = ComboBox::new("Combo2")
            .min_width(200.0)
            .header("Font")
            .items(FONTS)
            .selected_index(self.font)
            .on_selection_changed(move |index, _, cx| {
                page.update(cx, |page, cx| {
                    page.font = index;
                    cx.notify();
                })
            });
        // OutputTextBlockStyle: BodyTextBlockStyle with Margin="8,8,0,0".
        let mut output2 = div()
            .ml(px(8.0))
            .mt(px(8.0))
            .child("You can set the font used for this text.");
        if let Some(index) = self.font {
            output2 = output2.font_family(FONTS[index]);
        }

        let page = entity.clone();
        let combo3 = ComboBox::new("Combo3")
            .width(200.0)
            .header("Font Size")
            .editable(true)
            .items(FONT_SIZES.map(format_size))
            .selected_index(self.size_index)
            .text(format_size(self.size))
            .on_selection_changed({
                let page = entity.clone();
                move |index, _, cx| {
                    if let Some(index) = index {
                        page.update(cx, |page, cx| {
                            page.size_index = Some(index);
                            page.size = FONT_SIZES[index];
                            cx.notify();
                        })
                    }
                }
            })
            .on_text_submitted(move |text, _, cx| {
                // Combo3_TextSubmitted: accept a listed size or a custom size between 8 and 100.
                page.update(cx, |page, cx| {
                    if let Ok(value) = text.trim().parse::<f64>()
                        && (FONT_SIZES.contains(&value) || (value < 100.0 && value > 8.0))
                    {
                        page.size_index = FONT_SIZES.iter().position(|size| *size == value);
                        page.size = value;
                    } else {
                        // The text reverts to the selected value, and a dialog explains why.
                        page.invalid = true;
                    }
                    cx.notify();
                });
                true
            });
        // FontFamily="Segoe UI", FontSize bound to the selected value.
        let output3_font = TextSpec::new("Segoe UI", self.size as f32, 400.0);
        let output3 = div()
            .ml(px(8.0))
            .mt(px(8.0))
            .font(output3_font.font())
            .text_size(output3_font.size)
            .line_height(output3_font.line_height(window))
            .child("You can set the font size used for this text.");

        let page = entity.clone();
        let dialog = ContentDialog::new("Combo3Dialog")
            .open(self.invalid)
            .content(div().child("The font size must be a number between 8 and 100."))
            .close_button_text("Close")
            .default_button(ContentDialogButton::Close)
            .on_result(move |_, _, cx| {
                page.update(cx, |page, cx| {
                    page.invalid = false;
                    cx.notify();
                })
            });

        div()
            .flex()
            .flex_col()
            .child(dialog)
            .child(
                ControlExample::new(
                    "combo-box-1",
                    sample_definition!("ComboBox/ComboBoxInline.txt"),
                )
                .example(div().flex().flex_col().child(combo1).child(rectangle))
                .source(include_str!("combo_box.rs")),
            )
            .child(
                ControlExample::new(
                    "combo-box-2",
                    sample_definition!("ComboBox/ComboBoxItemsSource.txt"),
                )
                .example(div().flex().flex_col().child(combo2).child(output2)),
            )
            .child(
                ControlExample::new(
                    "combo-box-3",
                    sample_definition!("ComboBox/ComboBoxEditable.txt"),
                )
                .example(div().flex().flex_col().child(combo3).child(output3)),
            )
    }
}
