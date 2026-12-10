//! Port of WinUI-Gallery `Samples/AnimatedIcon/AnimatedIconPage.xaml`.
//!
//! The "Kind" ComboBox starts on `AnimatedFindVisualSource`; without that visual
//! source the icon shows its `FallbackIconSource` (`Symbol.Find`).

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div, px,
};
use gpui_winui::{AnimatedIcon, Button, Symbol};

use crate::{control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| AnimatedIconPage).into()
}

struct AnimatedIconPage;

impl Render for AnimatedIconPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().flex().flex_col().child(
            ControlExample::new(
                "animatedicon-1",
                sample_definition!("AnimatedIcon/AddingAnimatediconButton.txt"),
            )
            .example(
                div()
                    .flex()
                    .flex_col()
                    .items_start()
                    .child(
                        div()
                            .whitespace_normal()
                            .child("The following example is a button that the user clicks to load a search experience. The AnimatedIcon consumes the animation created using Adobe AfterEffects and translated into Microsoft.UI.Composition objects using Lottie-Windows. For guidance on how to properly structure your animation file see the AnimatedIcon Guidance page."),
                    )
                    .child(div().h(px(20.0)))
                    .child(
                        Button::new("SearchButton")
                            .accessibility_label("AnimatedIcon Example")
                            .content(
                                // `Button Width="75"` inside its 11 px padding and 1 px border.
                                div()
                                    .w(px(75.0 - 24.0))
                                    .flex()
                                    .justify_center()
                                    .child(
                                        AnimatedIcon::new("SearchAnimatedIcon")
                                            .fallback(Symbol::Find.glyph()),
                                    )
                                    .into_any_element(),
                            ),
                    ),
            )
            .source(include_str!("animated_icon.rs")),
        )
    }
}
