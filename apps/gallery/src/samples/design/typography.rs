//! Port of WinUI-Gallery `Samples/Typography/TypographyPage.xaml`: the type ramp
//! illustration and the `TypographyControl` rows
//! (`Controls/DesignGuidance/TypographyControl.xaml`).

use std::path::Path;

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div, px,
};
use gpui_winui::{
    Button, Canvas, CanvasItem, FontIcon, Image, Inline, Paragraph, RichTextBlock, active_theme,
    common::presenter::chrome_layer,
    paint::{BackgroundSizing, Chrome, hsla},
    text::{TextSpec, TypeRamp},
    theme::{Brush, Color, Theme, ThemeVariant, Thickness, keys},
};

use crate::{
    catalog::GALLERY_ROOT, control_example::ControlExample, copy_button::CopyButton,
    sample_definition, sample_pages::horizontal_viewer,
};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| TypographyPage).into()
}

struct TypographyPage;

/// Column widths of the type ramp table.
const COLUMNS: [f32; 4] = [272.0, 136.0, 112.0, 194.0];

struct Row {
    example: &'static str,
    ramp: TypeRamp,
    resource: &'static str,
    size_line_height: &'static str,
    variable_font: &'static str,
}

const ROWS: [Row; 9] = [
    Row {
        example: "Caption",
        ramp: TypeRamp::Caption,
        resource: "CaptionTextBlockStyle",
        size_line_height: "12/16 epx",
        variable_font: "Small, Regular",
    },
    Row {
        example: "Body",
        ramp: TypeRamp::Body,
        resource: "BodyTextBlockStyle",
        size_line_height: "14/20 epx",
        variable_font: "Text, Regular",
    },
    Row {
        example: "Body Strong",
        ramp: TypeRamp::BodyStrong,
        resource: "BodyStrongTextBlockStyle",
        size_line_height: "14/20 epx",
        variable_font: "Text, SemiBold",
    },
    Row {
        example: "Body Large",
        ramp: TypeRamp::BodyLarge,
        resource: "BodyLargeTextBlockStyle",
        size_line_height: "18/24 epx",
        variable_font: "Text, Regular",
    },
    Row {
        example: "Body Large Strong",
        ramp: TypeRamp::BodyLargeStrong,
        resource: "BodyLargeStrongTextBlockStyle",
        size_line_height: "18/24 epx",
        variable_font: "Text, SemiBold",
    },
    Row {
        example: "Subtitle",
        ramp: TypeRamp::Subtitle,
        resource: "SubtitleTextBlockStyle",
        size_line_height: "20/28 epx",
        variable_font: "Display, SemiBold",
    },
    Row {
        example: "Title",
        ramp: TypeRamp::Title,
        resource: "TitleTextBlockStyle",
        size_line_height: "28/36 epx",
        variable_font: "Display, SemiBold",
    },
    Row {
        example: "Title Large",
        ramp: TypeRamp::TitleLarge,
        resource: "TitleLargeTextBlockStyle",
        size_line_height: "40/52 epx",
        variable_font: "Display, SemiBold",
    },
    Row {
        example: "Display",
        ramp: TypeRamp::Display,
        resource: "DisplayTextBlockStyle",
        size_line_height: "68/92 epx",
        variable_font: "Display, SemiBold",
    },
];

fn text(spec: &TextSpec, window: &Window, content: &'static str) -> gpui::Div {
    div()
        .font(spec.font())
        .text_size(spec.size)
        .line_height(spec.line_height(window))
        .child(content)
}

/// An info button over the illustration (`Padding="4"`, a 16 px glyph).
fn info(id: &'static str) -> Button {
    Button::new(id)
        .accessibility_label("Show typography")
        .padding(Thickness::uniform(4.0))
        .content(
            FontIcon::text("\u{E946}")
                .font_size(16.0)
                .into_any_element(),
        )
}

fn row(theme: &Theme, window: &Window, row: &Row, index: usize, shaded: bool) -> impl IntoElement {
    let caption = TextSpec::ramp(theme, TypeRamp::Caption);
    let mono = TextSpec::new("Consolas", f32::from(caption.size), 400.0);
    let cell = |index: usize| {
        div()
            .flex_none()
            .w(px(COLUMNS[index]))
            .flex()
            .items_center()
    };
    let background = if shaded {
        theme.brush(keys::CARD_BACKGROUND_FILL_COLOR_DEFAULT_BRUSH)
    } else {
        Brush::Solid(Color::TRANSPARENT)
    };
    div()
        .relative()
        .min_h(px(68.0))
        .py(px(12.0))
        .flex()
        .items_center()
        .child(chrome_layer(Chrome {
            background,
            background_sizing: BackgroundSizing::InnerBorderEdge,
            border_brush: Brush::Solid(Color::TRANSPARENT),
            border_thickness: Thickness::default(),
            corner_radius: theme.corner_radius(keys::CONTROL_CORNER_RADIUS),
        }))
        .child(cell(0).pl(px(16.0)).child(text(
            &TextSpec::ramp(theme, row.ramp),
            window,
            row.example,
        )))
        .child(cell(1).child(text(&caption, window, row.variable_font)))
        .child(cell(2).child(text(&caption, window, row.size_line_height)))
        .child(cell(3).child(text(&mono, window, row.resource)))
        // CopyToClipboardButton: Grid.Column="4", Margin="4,2,8,0"; copies ResourceName.
        .child(
            div()
                .ml(px(4.0))
                .mt(px(2.0))
                .mr(px(8.0))
                .child(CopyButton::new(("typography-copy", index), row.resource)),
        )
}

impl Render for TypographyPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = active_theme(cx).clone();
        let caption = TextSpec::ramp(&theme, TypeRamp::Caption);
        let secondary = hsla(theme.color(keys::TEXT_FILL_COLOR_SECONDARY_BRUSH));
        let image = match theme.variant() {
            ThemeVariant::Light => "Assets/Design/Typography.light.png",
            _ => "Assets/Design/Typography.dark.png",
        };
        let header = |index: usize, content: &'static str| {
            text(&caption, window, content)
                .flex_none()
                .w(px(COLUMNS[index]))
                .text_color(secondary)
        };
        let illustration = Canvas::new()
            .w(px(750.0))
            .h(px(450.0))
            .item(CanvasItem::new(
                0.0,
                0.0,
                Image::new(Path::new(GALLERY_ROOT).join(image)).h(px(450.0)),
            ))
            .item(CanvasItem::new(650.0, 60.0, info("ShowTypographyButton1")).z_index(1))
            .item(CanvasItem::new(190.0, 280.0, info("ShowTypographyButton2")).z_index(1))
            .item(CanvasItem::new(83.0, 245.0, info("ShowTypographyButton3")).z_index(1))
            .item(CanvasItem::new(320.0, 20.0, info("ShowTypographyButton4")).z_index(1))
            .item(CanvasItem::new(160.0, 110.0, info("ShowTypographyButton5")).z_index(1));
        let table = div()
            .flex()
            .flex_col()
            .child(
                div()
                    .mt(px(48.0))
                    .mb(px(24.0))
                    .flex()
                    .child(header(0, "Example").pl(px(16.0)))
                    .child(header(1, "Variable Font"))
                    .child(header(2, "Size/Line height"))
                    .child(header(3, "Style")),
            )
            .children(
                ROWS.iter()
                    .enumerate()
                    .map(|(index, r)| row(&theme, window, r, index, index % 2 == 0)),
            );
        div()
            .flex()
            .flex_col()
            // `RichTextBlock Margin="0,4,0,0"` with a Hyperlink to the fonts download page.
            .child(
                div().mt(px(4.0)).child(
                    RichTextBlock::new("TypographyIntro").paragraph(Paragraph::new([
                        Inline::text(
                            "Typography helps provide structure and hierarchy to UI. The default font for Windows is ",
                        ),
                        Inline::hyperlink(
                            "Segoe UI Variable",
                            "https://learn.microsoft.com/windows/apps/design/downloads/#fonts",
                        ),
                        Inline::text(
                            " . Best practice is to use Regular weight for most text, use Semibold for titles. The minimum values should be 12px Regular, 14px Semibold.",
                        ),
                    ])),
                ),
            )
            .child(
                ControlExample::new(
                    "typography-1",
                    sample_definition!("Typography/TypographyTypeRamp.txt"),
                )
                .example(
                    // HorizontalContentAlignment="Stretch": the rows span the card.
                    div()
                        .w_full()
                        .flex()
                        .flex_col()
                        .child(
                            horizontal_viewer("typography-illustration", window, cx)
                                .h(px(450.0))
                                .child(illustration),
                        )
                        .child(horizontal_viewer("typography-table", window, cx).child(table)),
                ),
            )
    }
}
