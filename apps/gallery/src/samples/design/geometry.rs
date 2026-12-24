//! Port of WinUI-Gallery `Samples/Geometry/GeometryPage.xaml`: the corner radius
//! illustration with its teaching tips, and the corner radius table
//! (`DesignRowCardStyle` / `DesignRowLightCardStyle` rows from `Styles/Grid.xaml`).

use std::path::Path;

use gpui::{
    AnyView, App, AppContext, Context, InteractiveElement, IntoElement, ParentElement, Render,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_winui::{
    Button, Canvas, CanvasItem, FontIcon, Image, Inline, Paragraph, RichTextBlock, Run,
    TeachingTip, ToolTip, ToolTipExt, active_theme,
    common::presenter::chrome_layer,
    paint::{BackgroundSizing, Chrome, hsla},
    text::{TextSpec, TypeRamp},
    theme::{Brush, Color, CornerRadius, ResourceKey, Theme, ThemeVariant, Thickness, keys},
};

use crate::{
    catalog::GALLERY_ROOT, control_example::ControlExample, copy_button::CopyButton,
    sample_definition,
};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| GeometryPage::default()).into()
}

#[derive(Default)]
struct GeometryPage {
    /// `ShowGeometryInfoTooltip1..3.IsOpen`.
    open: [bool; 3],
}

/// An info button on the illustration with its teaching tip.
struct Tip {
    left: f32,
    top: f32,
    label: &'static str,
    tooltip: &'static str,
    title: &'static str,
    subtitle: Option<&'static str>,
}

const TIPS: [Tip; 3] = [
    Tip {
        left: 16.0,
        top: 16.0,
        label: "Show Geometry",
        tooltip: "8px",
        title: "8px",
        subtitle: Some("OverlayCornerRadius"),
    },
    Tip {
        left: 16.0,
        top: 148.0,
        label: "Show Geometry",
        tooltip: "Body",
        title: "0px",
        subtitle: None,
    },
    Tip {
        left: 240.0,
        top: 168.0,
        label: "Show geometry",
        tooltip: "4px",
        title: "4px",
        subtitle: Some("ControlCornerRadius"),
    },
];

/// A table row: the radius resource (`None` for square corners), its label, the
/// usage, and the style name.
struct Row {
    radius: Option<ResourceKey>,
    value: &'static str,
    usage: &'static str,
    style: &'static str,
}

const ROWS: [Row; 3] = [
    Row {
        radius: Some(keys::OVERLAY_CORNER_RADIUS),
        value: "8px",
        usage: "Top-level containers such as app windows, flyouts, cards and dialogs.",
        style: "OverlayCornerRadius",
    },
    Row {
        radius: Some(keys::CONTROL_CORNER_RADIUS),
        value: "4px",
        usage: "In-page elements such as controls and list backplates.",
        style: "ControlCornerRadius",
    },
    Row {
        radius: None,
        value: "0px",
        usage: "Straight edges that intersect with other straight edges.",
        style: "N/a",
    },
];

/// Column widths: `148`, `*` (`MaxWidth="400"`), `160` (`112` in the header).
const FIRST: f32 = 148.0;
const USAGE_MAX: f32 = 400.0;
const STYLE: f32 = 160.0;
const STYLE_HEADER: f32 = 112.0;

fn text(spec: &TextSpec, window: &Window) -> gpui::Div {
    div()
        .font(spec.font())
        .text_size(spec.size)
        .line_height(spec.line_height(window))
}

fn row(theme: &Theme, window: &Window, index: usize, row: &Row) -> impl IntoElement + use<> {
    let caption = TextSpec::ramp(theme, TypeRamp::Caption);
    let mono = TextSpec::new("Consolas", f32::from(caption.size), 400.0);
    // Rows 1 and 3 use `DesignRowLightCardStyle`.
    let background = if index.is_multiple_of(2) {
        theme.brush(keys::CARD_BACKGROUND_FILL_COLOR_DEFAULT_BRUSH)
    } else {
        Brush::Solid(Color::TRANSPARENT)
    };
    let swatch = Chrome {
        background: theme.brush(keys::ACCENT_FILL_COLOR_DEFAULT_BRUSH),
        background_sizing: BackgroundSizing::InnerBorderEdge,
        border_brush: Brush::Solid(Color::TRANSPARENT),
        border_thickness: Thickness::default(),
        corner_radius: row
            .radius
            .map_or(CornerRadius::default(), |key| theme.corner_radius(key)),
    };
    div()
        .relative()
        .w_full()
        .min_h(px(68.0))
        .flex()
        .items_center()
        .child(chrome_layer(Chrome {
            background,
            background_sizing: BackgroundSizing::InnerBorderEdge,
            border_brush: Brush::Solid(Color::TRANSPARENT),
            border_thickness: Thickness::default(),
            corner_radius: theme.corner_radius(keys::CONTROL_CORNER_RADIUS),
        }))
        // StackPanel Orientation="Horizontal" Spacing="12".
        .child(
            div()
                .flex_none()
                .w(px(FIRST))
                .flex()
                .items_center()
                .gap(px(12.0))
                .child(
                    div()
                        .relative()
                        .ml(px(16.0))
                        .size(px(20.0))
                        .child(chrome_layer(swatch)),
                )
                .child(row.value),
        )
        .child(
            text(&caption, window)
                .flex_1()
                .min_w_0()
                .max_w(px(USAGE_MAX))
                .child(row.usage),
        )
        .child(
            text(&mono, window)
                .flex_none()
                .w(px(STYLE))
                .child(row.style),
        )
        .children((row.radius.is_some()).then(|| {
            div()
                .ml(px(4.0))
                .mt(px(2.0))
                .mr(px(8.0))
                .child(CopyButton::new(("geometry-copy", index), row.style))
        }))
}

impl Render for GeometryPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = active_theme(cx).clone();
        let caption = TextSpec::ramp(&theme, TypeRamp::Caption);
        let secondary = hsla(theme.color(keys::TEXT_FILL_COLOR_SECONDARY_BRUSH));
        // `HeaderImage`: the dark image in the Default dictionary, light in Light.
        let image = match theme.variant() {
            ThemeVariant::Light => "Assets/Design/Geometry.light.png",
            _ => "Assets/Design/Geometry.dark.png",
        };
        let entity = cx.entity();
        let mut illustration = Canvas::new()
            .w(px(505.0))
            .h(px(271.0))
            .item(CanvasItem::new(
                0.0,
                0.0,
                Image::new(Path::new(GALLERY_ROOT).join(image)).h(px(271.0)),
            ));
        for (index, tip) in TIPS.iter().enumerate() {
            let toggle = entity.clone();
            let close = entity.clone();
            let button = Button::new(("ShowGeometryButton", index))
                .accessibility_label(tip.label)
                .padding(Thickness::uniform(4.0))
                .content(
                    FontIcon::text("\u{E946}")
                        .font_size(16.0)
                        .into_any_element(),
                )
                .on_click(move |_, _, cx| {
                    toggle.update(cx, |page, cx| {
                        page.open[index] = !page.open[index];
                        cx.notify();
                    })
                })
                .tool_tip(
                    ("ShowGeometryButton-tooltip", index),
                    ToolTip::new(tip.tooltip),
                );
            let mut teaching_tip = TeachingTip::new(("ShowGeometryInfoTooltip", index))
                .open(self.open[index])
                .title(tip.title)
                .target(button)
                .on_closed(move |_, _, cx| {
                    close.update(cx, |page, cx| {
                        page.open[index] = false;
                        cx.notify();
                    })
                });
            if let Some(subtitle) = tip.subtitle {
                teaching_tip = teaching_tip.subtitle(subtitle);
            }
            illustration =
                illustration.item(CanvasItem::new(tip.left, tip.top, teaching_tip).z_index(1));
        }
        let header =
            |content: &'static str| text(&caption, window).text_color(secondary).child(content);
        let table = div()
            .w_full()
            .flex()
            .flex_col()
            .child(
                div()
                    .mt(px(48.0))
                    .mb(px(24.0))
                    .flex()
                    .child(
                        header("Corner radius")
                            .flex_none()
                            .w(px(FIRST))
                            .pl(px(16.0)),
                    )
                    .child(header("Usage").flex_1().max_w(px(USAGE_MAX)))
                    .child(header("Style").flex_none().w(px(STYLE_HEADER))),
            )
            .children(
                ROWS.iter()
                    .enumerate()
                    .map(|(index, r)| row(&theme, window, index, r)),
            );
        div()
            .flex()
            .flex_col()
            .child(
                RichTextBlock::new("intro")
                    .text_selection_enabled(false)
                    .paragraph(Paragraph::new([
                        Inline::text(
                            "Geometry describes the shape, size and position of UI elements on screen. These fundamental design elements help experiences feel coherent across the entire design system. WinUI uses three levels of rounding depending on what UI component is being rounded and how that component is arranged relative to neighboring elements. ",
                        ),
                        Inline::text("You can reference built-in corner radii styles using: "),
                        Run::new("CornerRadius=\"{StaticResource ControlCornerRadius}\"")
                            .italic()
                            .into(),
                        Inline::text(" ."),
                    ])),
            )
            .child(
                ControlExample::new("Example1", sample_definition!("Geometry/Geometry.txt"))
                    .example(
                        // HorizontalContentAlignment="Stretch".
                        div()
                            .w_full()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .id("geometry-illustration")
                                    .overflow_x_scroll().restrict_scroll_to_axis()
                                    .child(illustration),
                            )
                            .child(div().id("geometry-table").overflow_x_scroll().restrict_scroll_to_axis().child(table)),
                    )
                    .source(include_str!("geometry.rs")),
            )
    }
}
