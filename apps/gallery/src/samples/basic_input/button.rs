//! Port of WinUI-Gallery `Samples/Button/ButtonPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, SharedString, Styled,
    Window, div, img, px,
};
use gpui_winui::{Button, ButtonStyle, CheckBox, ToggleState};

use crate::{catalog::GALLERY_ROOT, control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| ButtonPage::default()).into()
}

#[derive(Default)]
struct ButtonPage {
    output1: SharedString,
    output2: SharedString,
    disable_button1: bool,
}

impl Render for ButtonPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let clicked = |name: &'static str, which: u8| {
            let entity = entity.clone();
            move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| {
                entity.update(cx, |page, cx| {
                    let text = SharedString::from(format!("You clicked: {name}"));
                    if which == 1 {
                        page.output1 = text
                    } else {
                        page.output2 = text
                    }
                    cx.notify();
                });
            }
        };
        let disable = entity.clone();
        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new("button-1", sample_definition!("Button/ButtonSimple.txt"))
                    // DefaultButtonStyle: VerticalAlignment="Center" in the example area.
                    .example(
                        crate::control_example::horizontal_stack().child(
                            Button::new("Button1")
                                .accessibility_label("Standard XAML")
                                .content("Standard XAML button")
                                .disabled(self.disable_button1)
                                .on_click(clicked("Button1", 1)),
                        ),
                    )
                    .output(div().child(self.output1.clone()))
                    .options(
                        CheckBox::new("DisableButton1")
                            .content("Disable button")
                            .checked(self.disable_button1)
                            .on_change(move |state: ToggleState, _, cx| {
                                disable.update(cx, |page, cx| {
                                    page.disable_button1 = state.is_checked();
                                    cx.notify();
                                })
                            }),
                    )
                    .source(include_str!("button.rs")),
            )
            .child(
                ControlExample::new("button-2", sample_definition!("Button/ButtonWithImage.txt"))
                    .example(crate::control_example::horizontal_stack().child(// Width="50" Height="50" with an Image inside the default padding.
                        Button::new("Button2")
                            .accessibility_label("Pie")
                            .content(
                                img(std::path::Path::new(GALLERY_ROOT)
                                    .join("Assets/SampleMedia/Slices.png"))
                                .size_full()
                                .into_any_element(),
                            )
                            .size(px(50.0))
                            .on_click(clicked("Button2", 2))))
                    .output(div().child(self.output2.clone())),
            )
            .child(
                ControlExample::new(
                    "button-3",
                    sample_definition!("Button/ButtonBuiltInStyles.txt"),
                )
                .example(
                    div()
                        .flex()
                        .gap(px(16.0))
                        .child(
                            Button::new("accent")
                                .accessibility_label("Accent style")
                                .style(ButtonStyle::Accent)
                                .content("Accent style button"),
                        )
                        .child(
                            Button::new("subtle")
                                .accessibility_label("Subtle style")
                                .style(ButtonStyle::Subtle)
                                .content("Subtle style button"),
                        ),
                ),
            )
            .child(
                ControlExample::new("button-4", sample_definition!("Button/ButtonWrapping.txt"))
                    .example(
                        div()
                            .w_full()
                            .flex()
                            .flex_col()
                            .child(div().mb(px(8.0)).child(
                                "The following buttons' content may get clipped if we don't pay careful attention to their layout containers.",
                            ))
                            .child(div().mb(px(8.0)).child(
                                "One option to mitigate clipped content is to place Buttons underneath each other, allowing for more space to grow horizontally:",
                            ))
                            .child(
                                Button::new("wrap-stretch-1")
                                    .content("This is some text that is too long and will get cut off")
                                    .w_full()
                                    .mb(px(5.0)),
                            )
                            .child(
                                Button::new("wrap-stretch-2")
                                    .content("This is another text that would result in being cut off")
                                    .w_full(),
                            )
                            .child(
                                div()
                                    .mt(px(8.0))
                                    .mb(px(8.0))
                                    .child("Another option is to explicitly wrap the Button's content"),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .justify_center()
                                    .child(
                                        Button::new("wrap-1")
                                            .content(div().min_w_0().child(
                                                "This is some text that is too long and will get cut off without wrapping",
                                            ).into_any_element())
                                            .max_w(px(240.0))
                                            .mr(px(8.0)),
                                    )
                                    .child(
                                        Button::new("wrap-2")
                                            .content(div().min_w_0().child(
                                                "This is another text that would result in being cut off without wrapping",
                                            ).into_any_element())
                                            .max_w(px(240.0)),
                                    ),
                            ),
                    ),
            )
    }
}
