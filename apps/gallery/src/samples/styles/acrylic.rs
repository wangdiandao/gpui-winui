//! Port of WinUI-Gallery `Samples/Acrylic/AcrylicPage.xaml`. In-app acrylic is
//! drawn with the brush's fallback color, as every acrylic surface is; the
//! examples use the `WiderLayout` sizes (window width 800 or more).

use gpui::{
    AnyElement, AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled,
    Window, div, px,
};
use gpui_winui::{
    Border, ComboBox, Inline, Paragraph, RichTextBlock, Shape, Slider, active_theme,
    theme::{Brush, Color, keys},
};

use crate::{control_example::ControlExample, resources::named, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    // AcrylicPage_Loaded selects the first tint and fallback colors.
    cx.new(|_| AcrylicPage {
        tint: 0,
        fallback: 0,
        // OpacitySliderInApp.Value = OpacitySliderLumin.Value = 0.8; LuminositySlider.Value = 0.8.
        tint_opacity: 0.8,
        luminosity_tint_opacity: 0.8,
        tint_luminosity_opacity: 0.8,
    })
    .into()
}

/// The `SolidColorBrush` items of `ColorSelectorInApp`.
const TINT_COLORS: [&str; 3] = ["Black", "Red", "Blue"];
/// The `SolidColorBrush` items of `FallbackColorSelectorInApp`.
const FALLBACK_COLORS: [&str; 2] = ["Green", "Yellow"];

struct AcrylicPage {
    tint: usize,
    fallback: usize,
    // Tint values: the acrylic surfaces draw their fallback colors, so only the
    // sliders show them.
    tint_opacity: f64,
    luminosity_tint_opacity: f64,
    tint_luminosity_opacity: f64,
}

/// An Options slider: `Width="200"`, 0 to 1 in steps of 0.001.
fn opacity_slider(
    id: &'static str,
    label: &'static str,
    value: f64,
    page: gpui::Entity<AcrylicPage>,
    set: fn(&mut AcrylicPage, f64),
) -> Slider {
    Slider::new(id)
        .w(px(200.0))
        .accessibility_label(label)
        .range(0.0, 1.0)
        .small_change(0.001)
        .step_frequency(0.001)
        .value(value)
        .on_change(move |value, _, cx| {
            page.update(cx, |page, cx| {
                set(page, value);
                cx.notify();
            })
        })
}

/// The `ColorTemplate` text: `Color.ToString()`, `#AARRGGBB`.
fn color_text(name: &str) -> String {
    let Color { a, r, g, b } = named(name).representative_color();
    format!("#{a:02X}{r:02X}{g:02X}{b:02X}")
}

/// The shapes behind each acrylic rectangle.
fn shapes() -> impl IntoElement {
    div()
        .absolute()
        .inset_0()
        .child(
            // Rectangle Width="100" Height="200", top left, Fill="Aqua".
            div().absolute().top_0().left_0().child(
                Shape::rectangle()
                    .fill(named("Aqua"))
                    .w(px(100.0))
                    .h(px(200.0)),
            ),
        )
        .child(
            // Ellipse Width="152" Height="152", centered, Fill="Magenta".
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .child(
                    Shape::ellipse()
                        .fill(named("Magenta"))
                        .w(px(152.0))
                        .h(px(152.0)),
                ),
        )
        .child(
            // Rectangle Width="80" Height="100", bottom right, Fill="Yellow".
            div().absolute().bottom_0().right_0().child(
                Shape::rectangle()
                    .fill(named("Yellow"))
                    .w(px(80.0))
                    .h(px(100.0)),
            ),
        )
}

/// A grid of the shapes with an acrylic `Rectangle Margin="12"` over them. The
/// custom examples put both in the first of two columns (`*`, `252`).
fn example(width: f32, height: f32, acrylic: Brush, columns: bool) -> AnyElement {
    let first_column = if columns { width - 252.0 } else { width };
    div()
        .w(px(width))
        .h(px(height))
        .child(
            div()
                .relative()
                .w(px(first_column))
                .h_full()
                .child(shapes())
                .child(
                    div()
                        .absolute()
                        .inset_0()
                        .p(px(12.0))
                        .child(Border::new().background(acrylic).size_full()),
                ),
        )
        .into_any_element()
}

fn label(text: &'static str) -> gpui::Div {
    div().child(text)
}

impl Render for AcrylicPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = active_theme(cx).clone();
        let entity = cx.entity();

        // CustomAcrylicInAppBrush: FallbackColor="Green" TintColor="Black" TintOpacity="0.8".
        let custom = named(FALLBACK_COLORS[self.fallback]);
        // CustomAcrylicInAppLuminosity: FallbackColor="SkyBlue".
        let luminosity = named("SkyBlue");

        let page = entity.clone();
        let tint = ComboBox::new("ColorSelectorInApp")
            .accessibility_label("tint color")
            .items(TINT_COLORS.map(color_text))
            .selected_index(Some(self.tint))
            .on_selection_changed(move |index, _, cx| {
                page.update(cx, |page, cx| {
                    page.tint = index.unwrap_or(0);
                    cx.notify();
                })
            });
        let page = entity.clone();
        let fallback = ComboBox::new("FallbackColorSelectorInApp")
            .accessibility_label("fallback color")
            .items(FALLBACK_COLORS.map(color_text))
            .selected_index(Some(self.fallback))
            .on_selection_changed(move |index, _, cx| {
                page.update(cx, |page, cx| {
                    page.fallback = index.unwrap_or(0);
                    cx.notify();
                })
            });
        let custom_options = div()
            .flex()
            .flex_col()
            .child(label("Tint Opacity :").mb(px(12.0)))
            .child(opacity_slider(
                "OpacitySliderInApp",
                "tint opacity",
                self.tint_opacity,
                entity.clone(),
                |page, value| page.tint_opacity = value,
            ))
            .child(label("Tint Color :").my(px(12.0)))
            .child(tint)
            .child(label("Fallback Color :").my(px(12.0)))
            .child(fallback);
        let luminosity_options = div()
            .flex()
            .flex_col()
            .child(label("Tint Opacity :").mb(px(12.0)))
            .child(opacity_slider(
                "OpacitySliderLumin",
                "tint opacity",
                self.luminosity_tint_opacity,
                entity.clone(),
                |page, value| page.luminosity_tint_opacity = value,
            ))
            .child(label("Tint Luminosity Opacity :").mb(px(12.0)))
            .child(opacity_slider(
                "LuminositySlider",
                "tint luminosity",
                self.tint_luminosity_opacity,
                entity,
                |page, value| page.tint_luminosity_opacity = value,
            ));

        div()
            .flex()
            .flex_col()
            .child(
                RichTextBlock::new("intro")
                    .text_selection_enabled(false)
                    .paragraph(Paragraph::new([
                        Inline::text(
                            "Acrylic Brush might fall back to SolidColorbrush in certain scenarios. If you can't see the Acrylic effect, please refer to ",
                        ),
                        Inline::hyperlink(
                            "Acrylic brush adaptability documentation",
                            "https://learn.microsoft.com/windows/apps/design/style/acrylic#usability-and-adaptability",
                        ),
                        Inline::text(". Acrylic Brush uses in-app acrylic. See "),
                        Inline::hyperlink("SystemBackdrops (Mica/Acrylic)", ""),
                        Inline::text(" for background acrylic."),
                    ]))
                    // SystemBackdropLink_Click: the second hyperlink.
                    .on_hyperlink_click(|index, window, cx| {
                        if index == 1 {
                            crate::shell::navigate("SystemBackdrops", window, cx);
                        }
                    }),
            )
            .child(
                ControlExample::new(
                    "Example1",
                    sample_definition!("Acrylic/DefaultAppAcrylicBrush.txt"),
                )
                .example(example(
                    400.0,
                    252.0,
                    theme.brush(keys::ACRYLIC_IN_APP_FILL_COLOR_DEFAULT_BRUSH),
                    false,
                ))
                .source(include_str!("acrylic.rs")),
            )
            .child(
                ControlExample::new(
                    "Example3",
                    sample_definition!("Acrylic/CustomAcrylicAppBrush.txt"),
                )
                .example(example(652.0, 252.0, custom, true))
                .options(custom_options)
                .source(include_str!("acrylic.rs")),
            )
            .child(
                ControlExample::new(
                    "Example4",
                    sample_definition!("Acrylic/LuminosityAppAcrylic.txt"),
                )
                .example(example(652.0, 252.0, luminosity, true))
                .options(luminosity_options)
                .source(include_str!("acrylic.rs")),
            )
    }
}
