//! Port of WinUI-Gallery `Samples/RadioButton/RadioButtonPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, SharedString, Styled,
    Window, div, px, rgb,
};
use gpui_winui::RadioButtons;

use crate::{control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| RadioButtonPage {
        option: None,
        output: "Select an option.".into(),
        background: 0,
        border: 1,
    })
    .into()
}

struct RadioButtonPage {
    option: Option<usize>,
    output: SharedString,
    background: usize,
    border: usize,
}

const OPTIONS: [&str; 3] = ["Option 1", "Option 2", "Option 3"];
const COLORS: [&str; 3] = ["Green", "Yellow", "White"];

impl Render for RadioButtonPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let options = cx.entity();
        let background = cx.entity();
        let border = cx.entity();
        // BackgroundColor_SelectionChanged and BorderBrush_SelectionChanged use these
        // `Colors` values in the sample code.
        let background_color = [rgb(0x008000), rgb(0xFFFF00), rgb(0xFFFFFF)][self.background];
        let border_color = [rgb(0x006400), rgb(0xFFD700), rgb(0xFFFFFF)][self.border];
        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "radio-1",
                    sample_definition!("RadioButton/RadioButtonGroup.txt"),
                )
                .example(
                    RadioButtons::new("options")
                        .header("Options:")
                        .items(OPTIONS)
                        .selected_index(self.option)
                        .on_change(move |index, _, cx| {
                            options.update(cx, |page, cx| {
                                page.option = Some(index);
                                page.output = format!("You selected {}", OPTIONS[index]).into();
                                cx.notify();
                            })
                        }),
                )
                .output(div().child(self.output.clone()))
                .source(include_str!("radio_button.rs")),
            )
            .child(
                ControlExample::new(
                    "radio-2",
                    sample_definition!("RadioButton/RadioButtonStrings.txt"),
                )
                .example(
                    div()
                        .flex()
                        .flex_col()
                        .child(
                            RadioButtons::new("BackgroundRadioButtons")
                                .header("Background")
                                .max_columns(3)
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
                            RadioButtons::new("BorderRadioButtons")
                                .header("Border")
                                .max_columns(3)
                                .items(COLORS)
                                .selected_index(Some(self.border))
                                .on_change(move |index, _, cx| {
                                    border.update(cx, |page, cx| {
                                        page.border = index;
                                        cx.notify();
                                    })
                                }),
                        )
                        .child(
                            // Border Height="50" Margin="0,10,0,10" BorderThickness="10".
                            div()
                                .w_full()
                                .h(px(50.0))
                                .my(px(10.0))
                                .bg(background_color)
                                .border(px(10.0))
                                .border_color(border_color),
                        ),
                ),
            )
    }
}
