//! Port of WinUI-Gallery `Samples/Button/ButtonPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, SharedString, Styled,
    Window, div, img, px,
};
use gpui_winui::{Button, ButtonStyle};

use crate::{catalog::GALLERY_ROOT, control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| ButtonPage::default()).into()
}

#[derive(Default)]
struct ButtonPage {
    output1: SharedString,
    output2: SharedString,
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
        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new("button-1", sample_definition!("Button/ButtonSimple.txt"))
                    .example(
                        Button::new("Button1")
                            .accessibility_label("Standard XAML")
                            .content("Standard XAML button")
                            .on_click(clicked("Button1", 1)),
                    )
                    .output(div().child(self.output1.clone()))
                    .source(include_str!("button.rs")),
            )
            .child(
                ControlExample::new("button-2", sample_definition!("Button/ButtonWithImage.txt"))
                    .example(
                        // Width="50" Height="50" with an Image inside the default padding.
                        Button::new("Button2")
                            .accessibility_label("Pie")
                            .content(
                                img(std::path::Path::new(GALLERY_ROOT)
                                    .join("Assets/SampleMedia/Slices.png"))
                                .size(px(50.0 - 22.0))
                                .into_any_element(),
                            )
                            .on_click(clicked("Button2", 2)),
                    )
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
    }
}
