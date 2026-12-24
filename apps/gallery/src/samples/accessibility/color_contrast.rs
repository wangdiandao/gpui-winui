//! Port of WinUI-Gallery `Samples/AccessibilityColorContrast/AccessibilityColorContrastPage.xaml`
//! and its `Controls/InlineColorPicker.xaml`: the WCAG contrast ratio checker.

use gpui::{
    AnyView, App, AppContext, Context, Entity, IntoElement, ParentElement, Render, SharedString,
    Styled, Window, div, px,
};
use gpui_winui::{
    Border, ColorPicker, Flyout, FontIcon, Grid, GridItem, GridLength, HorizontalAlignment, Shape,
    SplitButton, StackPanel, TextBlock, TextBox, TextWrapping, VerticalAlignment, active_theme,
    paint::{BackgroundSizing, hsla},
    text::{TextSpec, TypeRamp},
    theme::{Brush, Color, CornerRadius, Thickness, keys},
};

use super::common::{br, heading, link, overview, rich, t};
use crate::{
    resources::{gallery_background, gallery_border},
    sample_theme::app_themed,
};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| ColorContrastPage {
        // `TextColorPicker` Color="Black"; `BackgroundColorPicker` keeps the default White.
        text: Picker::new(BLACK),
        background: Picker::new(WHITE),
    })
    .into()
}

/// `Colors.Black`.
const BLACK: Color = Color::from_argb(0xFF00_0000);
/// `Colors.White`.
const WHITE: Color = Color::from_argb(0xFFFF_FFFF);
/// `Colors.DarkGreen`, the passed check's ellipse.
const DARK_GREEN: Color = Color::from_argb(0xFF00_6400);
/// `Colors.DarkRed`, the failed check's ellipse.
const DARK_RED: Color = Color::from_argb(0xFF8B_0000);
/// Checkmark (`&#xE73E;`) and cancel (`&#xE711;`) glyphs set by `SetCheckState`.
const PASS_GLYPH: &str = "\u{E73E}";
const FAIL_GLYPH: &str = "\u{E711}";
/// The preview's last `FontIcon` (`&#xE735;`).
const STAR_GLYPH: &str = "\u{E735}";
const PREVIEW_TEXT: &str = "The quick brown fox jumped over the lazy fox.";

/// The state of one `InlineColorPicker`.
struct Picker {
    color: Color,
    /// `ColorHex.Text`.
    hex: SharedString,
}

impl Picker {
    fn new(color: Color) -> Self {
        Self {
            color,
            hex: hex(color),
        }
    }
}

/// `Color.ToString().Replace("#FF", "#")`.
fn hex(color: Color) -> SharedString {
    format!("#FF{:02X}{:02X}{:02X}", color.r, color.g, color.b)
        .replacen("#FF", "#", 1)
        .into()
}

/// `GetSolidColorBrush`: the first six hex digits after removing `#`.
fn parse_hex(text: &str) -> Option<Color> {
    let digits = text.replace('#', "");
    let channel = |index: usize| u8::from_str_radix(digits.get(index..index + 2)?, 16).ok();
    Some(Color {
        a: 255,
        r: channel(0)?,
        g: channel(2)?,
        b: channel(4)?,
    })
}

/// Relative luminance: <https://www.w3.org/WAI/GL/wiki/Relative_luminance>.
fn relative_luminance(color: Color) -> f64 {
    let linear = |channel: u8| {
        let srgb = f64::from(channel) / 255.0;
        if srgb <= 0.04045 {
            srgb / 12.92
        } else {
            ((srgb + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(color.r) + 0.7152 * linear(color.g) + 0.0722 * linear(color.b)
}

/// Contrast ratio: <https://www.w3.org/WAI/GL/wiki/Contrast_ratio>.
fn contrast_ratio(first: Color, second: Color) -> f64 {
    let one = relative_luminance(first);
    let two = relative_luminance(second);
    (one.max(two) + 0.05) / (one.min(two) + 0.05)
}

/// `Math.Round(ratio, 2).ToString() + ":1"` (.NET rounds half to even).
fn ratio_text(ratio: f64) -> String {
    format!("{}:1", (ratio * 100.0).round_ties_even() / 100.0)
}

struct ColorContrastPage {
    text: Picker,
    background: Picker,
}

fn select(page: &mut ColorContrastPage, text_picker: bool) -> &mut Picker {
    if text_picker {
        &mut page.text
    } else {
        &mut page.background
    }
}

/// `InlineColorPicker`: a header, a `SplitButton` showing the color, and a hex `TextBox`.
fn inline_color_picker(
    page: &Entity<ColorContrastPage>,
    id: &'static str,
    header: &'static str,
    picker: &Picker,
    text_picker: bool,
) -> impl IntoElement {
    let page = page.clone();
    // Grid ColumnSpacing="2" Margin="12,12,0,12".
    Grid::new(id)
        .m(px(12.0))
        .mr(px(0.0))
        .rows([GridLength::Auto, GridLength::Auto])
        .columns([GridLength::Auto, GridLength::Star(1.0)])
        .column_spacing(2.0)
        .item(
            GridItem::new(
                div()
                    .mb(px(12.0))
                    .child(TextBlock::new(header).style(TypeRamp::BodyStrong)),
            )
            .column_span(2)
            .vertical_alignment(VerticalAlignment::Bottom),
        )
        .item(
            GridItem::new(
                SplitButton::new(SharedString::from(format!("{id}Button")))
                    .accessibility_label(header)
                    .padding(Thickness::uniform(0.0))
                    .content(
                        Shape::rectangle()
                            .w(px(40.0))
                            .h(px(30.0))
                            .fill(Brush::Solid(picker.color))
                            .into_any_element(),
                    )
                    // `PickerFlyout_Opened` copies the preview color into the picker.
                    .flyout(
                        Flyout::new(SharedString::from(format!("{id}Flyout"))).content({
                            let page = page.clone();
                            let color = picker.color;
                            move |_, _, _| {
                                ColorPicker::new(SharedString::from(format!("{id}Picker")))
                                    .color(color)
                                    .more_button_visible(false)
                                    .hex_input_visible(false)
                                    .color_channel_text_input_visible(false)
                                    .on_change(move |color, _, cx| {
                                        // `Picker_ColorChanged`.
                                        page.update(cx, |page, cx| {
                                            let picker = select(page, text_picker);
                                            picker.color = color;
                                            picker.hex = hex(color);
                                            cx.notify();
                                        });
                                    })
                            }
                        }),
                    ),
            )
            .row(1)
            .horizontal_alignment(HorizontalAlignment::Left),
        )
        .item(
            GridItem::new(
                div().ml(px(4.0)).child(
                    TextBox::new(SharedString::from(format!("{id}Hex")))
                        .min_width(120.0)
                        .accessibility_label(header)
                        .text(picker.hex.clone())
                        .on_text_changed(move |text, _, cx| {
                            let text = text.clone();
                            page.update(cx, |page, cx| {
                                let picker = select(page, text_picker);
                                picker.hex = text.clone();
                                if let Some(color) = parse_hex(&text) {
                                    picker.color = color;
                                }
                                cx.notify();
                            });
                        }),
                ),
            )
            .row(1)
            .column(1),
        )
}

/// A glyph centered over a shape.
fn badge(shape: Shape, width: f32, glyph: &'static str) -> impl IntoElement {
    div()
        .relative()
        .w(px(width))
        .h(px(30.0))
        .child(shape.size_full())
        .child(
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .child(FontIcon::text(glyph).foreground(WHITE)),
        )
}

impl Render for ColorContrastPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = active_theme(cx).clone();
        let entity = cx.entity();
        let ratio = contrast_ratio(self.text.color, self.background.color);
        let control_radius = theme.corner_radius(keys::CONTROL_CORNER_RADIUS).top_left;

        // The checker Grid's rows and columns are laid out with flex boxes: rows 0-1
        // hold the two pickers (spanning both rows) and the ratio; row 2 the results.
        // Row 0 is as tall as a picker's header (`Margin="12,12,0,12"` plus the
        // 12 px header margin around one BodyStrong line).
        let header_row =
            px(12.0) + TextSpec::ramp(&theme, TypeRamp::BodyStrong).line_height(window) + px(12.0);

        // Status checks: `SetCheckState` for each row (Grid Padding="8",
        // ColumnSpacing="8", RowSpacing="16", three `*` rows).
        let check = |margin: f32, passed: bool, title: &'static str, needs: &'static str| {
            let (fill, glyph, result) = if passed {
                (DARK_GREEN, PASS_GLYPH, "Pass")
            } else {
                (DARK_RED, FAIL_GLYPH, "Fail")
            };
            div()
                .flex_1()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .child(div().ml(px(margin)).child(badge(
                    Shape::ellipse().fill(Brush::Solid(fill)),
                    30.0,
                    glyph,
                )))
                .child(
                    div()
                        .flex_none()
                        .w(px(40.0))
                        .child(TextBlock::new(result).style(TypeRamp::BodyStrong)),
                )
                .child(
                    div()
                        .flex_1()
                        .pr(px(margin))
                        .child(TextBlock::new(title).font_weight(700.0))
                        .child(TextBlock::new(needs)),
                )
        };
        let pane = |background: Brush, radius: CornerRadius| {
            Border::new()
                .flex_1()
                // A `*` column clips content wider than its share.
                .min_w_0()
                .overflow_hidden()
                .background(background)
                .corner_radius(radius)
                .padding(Thickness::uniform(8.0))
                .flex()
                .flex_col()
        };
        let checks = pane(
            theme.brush(keys::CONTROL_FILL_COLOR_DEFAULT_BRUSH),
            CornerRadius::new(control_radius, 0.0, 0.0, control_radius),
        )
        .gap(px(16.0))
        .child(check(
            12.0,
            ratio >= 4.5,
            "Regular text",
            "Requires at least 4.5:1",
        ))
        .child(check(
            12.0,
            ratio >= 3.0,
            "Large text (14 pt. bold or 18pt. regular)",
            "Requires at least 3:1",
        ))
        .child(check(
            10.0,
            ratio >= 3.0,
            "Graphical objects and UI components",
            "Requires at least 3:1",
        ));

        let text = self.text.color;
        let preview_row = || {
            div()
                .flex_1()
                .px(px(12.0))
                .flex()
                .flex_col()
                .justify_center()
        };
        let preview = pane(
            Brush::Solid(self.background.color),
            CornerRadius::new(0.0, control_radius, control_radius, 0.0),
        )
        .child(preview_row().child(TextBlock::new(PREVIEW_TEXT).foreground(text)))
        .child(
            preview_row()
                .child(
                    TextBlock::new(PREVIEW_TEXT)
                        .font_size(14.0)
                        .font_weight(700.0)
                        .foreground(text),
                )
                .child(
                    TextBlock::new(PREVIEW_TEXT)
                        .font_size(18.0)
                        .foreground(text),
                ),
        )
        .child(
            div()
                .flex_1()
                .px(px(12.0))
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .child(badge(
                    Shape::rectangle().radius(4.0, 4.0).fill(Brush::Solid(text)),
                    30.0,
                    PASS_GLYPH,
                ))
                .child(
                    div()
                        .relative()
                        .w(px(50.0))
                        .h(px(30.0))
                        .child(
                            Shape::rectangle()
                                .size_full()
                                .radius(15.0, 50.0)
                                .fill(Brush::Solid(text)),
                        )
                        .child(
                            div()
                                .absolute()
                                .inset_0()
                                .pr(px(5.0))
                                .flex()
                                .items_center()
                                .justify_end()
                                .child(
                                    Shape::ellipse()
                                        .w(px(15.0))
                                        .h(px(15.0))
                                        .fill(Brush::Solid(WHITE)),
                                ),
                        ),
                )
                .child(FontIcon::text(STAR_GLYPH).font_size(20.0).foreground(text)),
        );

        let checker = Border::new()
            .background(gallery_background(&theme))
            .background_sizing(BackgroundSizing::InnerBorderEdge)
            .border_brush(gallery_border(&theme))
            .border_thickness(Thickness::uniform(1.0))
            .corner_radius(theme.corner_radius(keys::OVERLAY_CORNER_RADIUS))
            .padding(Thickness::uniform(8.0))
            .child(
                div()
                    .text_color(hsla(theme.color(keys::TEXT_FILL_COLOR_PRIMARY_BRUSH)))
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap(px(8.0))
                            .child(inline_color_picker(
                                &entity,
                                "TextColorPicker",
                                "Text Color",
                                &self.text,
                                true,
                            ))
                            .child(inline_color_picker(
                                &entity,
                                "BackgroundColorPicker",
                                "Background Color",
                                &self.background,
                                false,
                            ))
                            .child(
                                div()
                                    .ml(px(12.0))
                                    .flex()
                                    .flex_col()
                                    .child(
                                        div().h(header_row).flex().items_center().child(
                                            TextBlock::new("Contrast Ratio")
                                                .style(TypeRamp::BodyStrong),
                                        ),
                                    )
                                    .child(div().mt(px(8.0 - 4.0)).child(
                                        TextBlock::new(ratio_text(ratio)).style(TypeRamp::Subtitle),
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .min_h(px(300.0))
                            .mx(px(12.0))
                            .mb(px(12.0))
                            .flex()
                            .flex_row()
                            .child(checks)
                            .child(preview),
                    ),
            );

        // The checker is the page's only `SampleThemeListener`.
        let introduction = StackPanel::new()
            .spacing(12.0)
            .child(rich(
                "Intro",
                [{
                    let mut inlines = overview();
                    inlines.extend([
                        br(),
                        t(
                            "To ensure optimal accessibility and usability, apps should strive to use high-contrast and easy-to-read color combinations for text and its background. Not only will this benefit users with lower visual acuity, but this will also ensure visibility and legibility under a wide range of lighting conditions, screens, and device settings.",
                        ),
                        br(),
                        br(),
                        t("Check out the "),
                        link("Accessibility Insights", "https://accessibilityinsights.io/"),
                        t(" app to help you find and fix accessibility issues in your Windows apps."),
                    ]);
                    inlines
                }],
            ))
            .child(heading(
                "ColorContrastCheckerHeading",
                "Color Contrast Checker",
                2,
                TypeRamp::Subtitle,
                20.0,
            ))
            .child(
                div().mb(px(10.0)).child(
                    TextBlock::new(
                        "Use this tool to calculate the contrast ratio of two colors and measure them against the Web Content Accessibility Guidelines (WCAG).",
                    )
                    .style(TypeRamp::Body)
                    .wrapping(TextWrapping::Wrap),
                ),
            );
        StackPanel::new()
            .spacing(12.0)
            .child(app_themed(introduction, window, cx))
            .child(checker)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contrast_ratio_matches_wcag() {
        assert_eq!(ratio_text(contrast_ratio(BLACK, WHITE)), "21:1");
        assert_eq!(ratio_text(contrast_ratio(WHITE, WHITE)), "1:1");
        let gray = parse_hex("#777777").unwrap();
        assert_eq!(ratio_text(contrast_ratio(gray, WHITE)), "4.48:1");
    }

    #[test]
    fn hex_round_trips_like_the_gallery() {
        assert_eq!(hex(BLACK), "#000000");
        assert_eq!(hex(WHITE), "#FFFFFF");
        assert_eq!(parse_hex("#00640012"), Some(DARK_GREEN));
        assert_eq!(parse_hex("#0064"), None);
    }
}
