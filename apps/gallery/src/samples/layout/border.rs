//! Port of WinUI-Gallery `Samples/Border/BorderPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div, px,
};
use gpui_winui::{Border, RadioButtons, Slider, theme::Thickness};

use crate::{control_example::ControlExample, resources::named, sample_definition};

/// The radio button contents of both groups.
const COLORS: [&str; 4] = ["Green", "Yellow", "Blue", "White"];
/// `BGRadioButton_Checked`: `Colors.Green`, `Yellow`, `Blue`, and `White`.
const BACKGROUNDS: [&str; 4] = ["Green", "Yellow", "Blue", "White"];
/// `RadioButton_Checked`: `Colors.DarkGreen`, `Gold`, `DarkBlue`, and `White`.
const BORDER_BRUSHES: [&str; 4] = ["DarkGreen", "Gold", "DarkBlue", "White"];

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    // ThicknessSlider Value="2"; "White" background and "Yellow" border are checked.
    cx.new(|_| BorderPage {
        thickness: 2.0,
        background: 3,
        border: 1,
    })
    .into()
}

struct BorderPage {
    thickness: f64,
    background: usize,
    border: usize,
}

impl Render for BorderPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let black = gpui_winui::paint::hsla(named("Black").representative_color());
        let thickness = cx.entity();
        let background = cx.entity();
        let border = cx.entity();
        div().flex().flex_col().child(
            ControlExample::new(
                "border-1",
                sample_definition!("Border/BorderAroundTextblock.txt"),
            )
            .example(
                Border::new()
                    .background(named(BACKGROUNDS[self.background]))
                    .border_brush(named(BORDER_BRUSHES[self.border]))
                    .border_thickness(Thickness::uniform(self.thickness as f32))
                    .child(
                        // TextBlock Margin="8,5" FontSize="18" Foreground="Black".
                        div()
                            .mx(px(8.0))
                            .my(px(5.0))
                            .text_size(px(18.0))
                            .text_color(black)
                            .child("Text inside a border"),
                    ),
            )
            .options(
                div()
                    .flex()
                    .flex_col()
                    .child(
                        Slider::new("ThicknessSlider")
                            .header("BorderThickness")
                            .range(0.0, 10.0)
                            .step_frequency(1.0)
                            .value(self.thickness)
                            .on_change(move |value, _, cx| {
                                // ThicknessSlider_ValueChanged.
                                thickness.update(cx, |page, cx| {
                                    page.thickness = value;
                                    cx.notify();
                                })
                            }),
                    )
                    .child(
                        // Grid ColumnSpacing="8" with two star columns.
                        div()
                            .flex()
                            .flex_row()
                            .gap(px(8.0))
                            .child(
                                RadioButtons::new("BGColor")
                                    .flex_1()
                                    .header("Background")
                                    .items(COLORS)
                                    .selected_index(Some(self.background))
                                    .on_change(move |index, _, cx| {
                                        background.update(cx, |page, cx| {
                                            page.background = index;
                                            cx.notify();
                                        })
                                    }),
                            )
                            .child(
                                RadioButtons::new("BorderBrush")
                                    .flex_1()
                                    .header("BorderBrush")
                                    .items(COLORS)
                                    .selected_index(Some(self.border))
                                    .on_change(move |index, _, cx| {
                                        border.update(cx, |page, cx| {
                                            page.border = index;
                                            cx.notify();
                                        })
                                    }),
                            ),
                    ),
            )
            .source(include_str!("border.rs")),
        )
    }
}
