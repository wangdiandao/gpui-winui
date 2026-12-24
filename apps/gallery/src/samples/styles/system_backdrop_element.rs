//! Port of WinUI-Gallery `Samples/SystemBackdropElement/SystemBackdropElementPage.xaml`.
//! The element draws its backdrop's fallback color; see [`SystemBackdropElement`].

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div, px,
};
use gpui_winui::{
    Button, ComboBox, Slider, SystemBackdrop, SystemBackdropElement, TextBlock, TextWrapping,
    theme::CornerRadius,
};

use crate::{control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    // BackdropTypeComboBox SelectedIndex="0"; CornerRadiusSlider Value="8".
    cx.new(|_| SystemBackdropElementPage {
        backdrop: 0,
        corner_radius: 8.0,
    })
    .into()
}

/// The `Tag`s of `BackdropTypeComboBox`, with their `Content`.
const BACKDROPS: [(&str, SystemBackdrop); 3] = [
    ("Acrylic", SystemBackdrop::DesktopAcrylic),
    ("Mica", SystemBackdrop::Mica),
    ("Mica Alt", SystemBackdrop::MicaAlt),
];

struct SystemBackdropElementPage {
    backdrop: usize,
    corner_radius: f32,
}

impl Render for SystemBackdropElementPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page = cx.entity();
        let radius_page = page.clone();
        // Grid Width="300" Height="200": the presenter is as wide as the grid, so
        // HorizontalAlignment="Center" has no room to move it.
        let example = div().child(
            div()
                .relative()
                .w(px(300.0))
                .h(px(200.0))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    div().absolute().inset_0().child(
                        SystemBackdropElement::new(BACKDROPS[self.backdrop].1)
                            .corner_radius(CornerRadius::uniform(self.corner_radius))
                            .size_full(),
                    ),
                )
                .child(Button::new("click-me").content("Click Me")),
        );
        let options = div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(
                ComboBox::new("BackdropTypeComboBox")
                    .header("Backdrop Type")
                    .items(BACKDROPS.map(|(name, _)| name))
                    .selected_index(Some(self.backdrop))
                    .on_selection_changed(move |index, _, cx| {
                        page.update(cx, |page, cx| {
                            page.backdrop = index.unwrap_or(0);
                            cx.notify();
                        })
                    }),
            )
            .child(
                Slider::new("CornerRadiusSlider")
                    .header("Corner radius")
                    .range(0.0, 50.0)
                    .step_frequency(1.0)
                    .value(f64::from(self.corner_radius))
                    .on_change(move |value, _, cx| {
                        radius_page.update(cx, |page, cx| {
                            page.corner_radius = value as f32;
                            cx.notify();
                        })
                    }),
            );
        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "Example1",
                    sample_definition!("SystemBackdropElement/SystembackdropelementSample.txt"),
                )
                .example(example)
                .options(options)
                .source(include_str!("system_backdrop_element.rs")),
            )
            .child(
                div().mt(px(12.0)).child(
                    TextBlock::new(
                        "Theme updates for SystemBackdropElement are triggered by app or OS theme changes, not by setting theme directly on the element or a parent control.",
                    )
                    .wrapping(TextWrapping::WrapWholeWords),
                ),
            )
    }
}
