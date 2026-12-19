//! `ControlExample`: the frame around every sample.
//!
//! Port of WinUI-Gallery v3.0.4 `Controls/ControlExample.xaml`: a heading, then a
//! card with the example, an optional output column, an optional options column,
//! and a "Source code" expander. The expander is drawn from the WinUI `Expander`
//! resources until the `Expander` control port is used here.

use gpui::{
    AnyElement, App, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    SharedString, StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder as _, px,
};
use gpui_winui::{
    active_theme,
    icons::glyphs,
    paint::{BackgroundSizing, Chrome, hsla},
    text::{TextSpec, TypeRamp},
    theme::{Brush, CornerRadius, Thickness, keys},
};

use crate::{catalog::SampleDefinition, resources};

/// A sample with its heading, options, output, and source.
#[derive(IntoElement)]
pub struct ControlExample {
    id: ElementId,
    header: SharedString,
    example: Option<AnyElement>,
    output: Option<AnyElement>,
    options: Option<AnyElement>,
    source: Option<SharedString>,
    stretch: bool,
    experimental: bool,
    wide_options: bool,
}

impl ControlExample {
    /// An example whose heading comes from a WinUI-Gallery sample definition.
    pub fn new(id: impl Into<ElementId>, definition: SampleDefinition) -> Self {
        Self {
            id: id.into(),
            header: definition.header.into(),
            example: None,
            output: None,
            options: None,
            source: None,
            stretch: false,
            experimental: false,
            wide_options: false,
        }
    }

    /// The example content (`ControlExample.Example`).
    pub fn example(mut self, example: impl IntoElement) -> Self {
        self.example = Some(example.into_any_element());
        self
    }

    /// The output content (`ControlExample.Output`).
    pub fn output(mut self, output: impl IntoElement) -> Self {
        self.output = Some(output.into_any_element());
        self
    }

    /// The options content (`ControlExample.Options`).
    pub fn options(mut self, options: impl IntoElement) -> Self {
        self.options = Some(options.into_any_element());
        self
    }

    /// `HorizontalContentAlignment="Stretch"`: the example fills the width.
    pub fn stretch(mut self) -> Self {
        self.stretch = true;
        self
    }

    /// Options that cannot shrink to the column's `MaxWidth="320"`. XAML's Grid
    /// measures the column at 320 and then gives it the content's desired width,
    /// so options of a fixed width wider than 320 keep their width.
    pub fn wide_options(mut self) -> Self {
        self.wide_options = true;
        self
    }

    /// `IsExperimental="True"`: the "EXPERIMENTAL" badge, the warning border, and
    /// the "Experimental API" InfoBar above the source.
    pub fn experimental(mut self) -> Self {
        self.experimental = true;
        self
    }

    /// The Rust source shown under "Source code".
    pub fn source(mut self, source: impl Into<SharedString>) -> Self {
        self.source = Some(source.into());
        self
    }
}

/// A horizontal `StackPanel` as the example: it fills the example's height, so
/// children with `VerticalAlignment="Center"` (most controls) center in it.
pub fn horizontal_stack() -> gpui::Div {
    div().flex_1().flex().flex_row().items_center()
}

fn chrome_layer(chrome: Chrome) -> impl IntoElement {
    gpui::canvas(
        |bounds, _, _| bounds,
        move |bounds, _, window, _| chrome.paint(bounds, window),
    )
    .absolute()
    .inset_0()
    .size_full()
}

impl RenderOnce for ControlExample {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = active_theme(cx).clone();
        let body = TextSpec::ramp(&theme, TypeRamp::Body);
        let strong = TextSpec::ramp(&theme, TypeRamp::BodyStrong);
        let overlay = theme.corner_radius(keys::OVERLAY_CORNER_RADIUS).top_left;
        let display = resources::control_example_display(&theme);
        let expanded =
            window.use_keyed_state((self.id.clone(), "source-expanded"), cx, |_, _| false);
        let is_expanded = *expanded.read(cx);

        // Header: StackPanel Margin="0,12" with a BodyStrongTextBlockStyle TextBlock,
        // collapsed when the header text is empty.
        let warning = hsla(theme.color(keys::INFO_BAR_WARNING_SEVERITY_ICON_BACKGROUND));
        let badge_symbol = TextSpec::symbol(&theme, 10.0);
        let header = div()
            .py(px(12.0))
            .flex()
            .flex_row()
            .items_center()
            .gap(px(8.0))
            .children((!self.header.is_empty()).then(|| {
                div()
                    .font(strong.font())
                    .text_size(strong.size)
                    .line_height(strong.line_height(window))
                    .child(self.header.clone())
            }))
            .when(self.experimental, |header| {
                // Border Padding="8,2" CornerRadius="8" with a FontSize="10" icon and text.
                header.child(
                    div()
                        .relative()
                        .px(px(8.0 + 1.0))
                        .py(px(2.0 + 1.0))
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(4.0))
                        .text_size(px(10.0))
                        .text_color(warning)
                        .child(chrome_layer(Chrome {
                            background: theme
                                .brush(keys::INFO_BAR_WARNING_SEVERITY_BACKGROUND_BRUSH),
                            background_sizing: BackgroundSizing::InnerBorderEdge,
                            border_brush: theme
                                .brush(keys::INFO_BAR_WARNING_SEVERITY_ICON_BACKGROUND),
                            border_thickness: Thickness::uniform(1.0),
                            corner_radius: CornerRadius::uniform(8.0),
                        }))
                        .child(
                            div()
                                .font(badge_symbol.font())
                                .text_size(badge_symbol.size)
                                .child(glyphs::WARNING.char().to_string()),
                        )
                        .child("EXPERIMENTAL"),
                )
            });

        // ExampleContainer: GalleryTileGridStyle with CornerRadius="8,8,0,0".
        let tile = Chrome {
            background: resources::gallery_background(&theme),
            background_sizing: BackgroundSizing::InnerBorderEdge,
            border_brush: resources::gallery_border(&theme),
            border_thickness: Thickness::uniform(1.0),
            corner_radius: CornerRadius::new(overlay, overlay, 0.0, 0.0),
        };
        let border = resources::control_example_display_border(&theme);
        // Grid lays its children out inside its 1px border.
        let mut row = div()
            .relative()
            .flex()
            .flex_row()
            .p(px(1.0))
            .child(chrome_layer(tile));
        // ControlPresenter: Padding="12", ControlExampleDisplayBrush, CornerRadius="8,8,0,0".
        row = row.child(
            div()
                .relative()
                .flex_1()
                .min_w_0()
                .p(px(12.0 + border))
                // HorizontalContentAlignment defaults to Left: content keeps its own width.
                .flex()
                .flex_col()
                .when(!self.stretch, |el| el.items_start())
                .child(chrome_layer(Chrome {
                    background: display.clone(),
                    background_sizing: BackgroundSizing::InnerBorderEdge,
                    border_brush: theme.brush(keys::CARD_STROKE_COLOR_DEFAULT_BRUSH),
                    border_thickness: Thickness::uniform(border),
                    corner_radius: CornerRadius::new(overlay, overlay, 0.0, 0.0),
                }))
                .children(self.example),
        );
        // Output: Margin="0,12,12,12" Padding="16", CornerRadius="8", "Output:".
        if let Some(output) = self.output {
            row = row.child(
                div()
                    .relative()
                    .flex_none()
                    .max_w(px(320.0))
                    .mt(px(12.0))
                    .mb(px(12.0))
                    .mr(px(12.0))
                    .p(px(16.0))
                    .child(chrome_layer(Chrome {
                        background: display,
                        background_sizing: BackgroundSizing::InnerBorderEdge,
                        border_brush: Brush::Solid(Default::default()),
                        border_thickness: Thickness::default(),
                        corner_radius: CornerRadius::uniform(overlay),
                    }))
                    .child(div().child("Output:"))
                    .child(output),
            );
        }
        // Options: Padding="16", CardBackgroundFillColorDefaultBrush, left divider, CornerRadius="0,8,0,0".
        if let Some(options) = self.options {
            row = row.child(
                div()
                    .relative()
                    .flex_none()
                    .when(!self.wide_options, |pane| pane.max_w(px(320.0)))
                    .p(px(16.0))
                    .pl(px(16.0 + 1.0))
                    .child(chrome_layer(Chrome {
                        background: theme.brush(keys::CARD_BACKGROUND_FILL_COLOR_DEFAULT_BRUSH),
                        background_sizing: BackgroundSizing::InnerBorderEdge,
                        border_brush: theme.brush(keys::DIVIDER_STROKE_COLOR_DEFAULT_BRUSH),
                        border_thickness: Thickness::new(1.0, 0.0, 0.0, 0.0),
                        corner_radius: CornerRadius::new(0.0, overlay, 0.0, 0.0),
                    }))
                    .child(options),
            );
        }

        // Source code expander (Expander with CardBackgroundFillColorSecondaryBrush, CornerRadius="0,0,8,8").
        let min_height = theme.double(keys::EXPANDER_MIN_HEIGHT) as f32;
        let header_padding = theme.thickness(keys::EXPANDER_HEADER_PADDING);
        let chevron_size = theme.double(keys::EXPANDER_CHEVRON_BUTTON_SIZE) as f32;
        let glyph_size = theme.double(keys::EXPANDER_CHEVRON_GLYPH_SIZE) as f32;
        let symbol = TextSpec::symbol(&theme, glyph_size);
        let toggle = expanded.clone();
        let bottom = if is_expanded { 0.0 } else { overlay };
        let source_header = div()
            .id((self.id.clone(), "source-header"))
            .relative()
            .flex()
            .items_center()
            .min_h(px(min_height))
            .pl(px(header_padding.left + 1.0))
            .pr(px(8.0))
            .cursor_pointer()
            .child(chrome_layer(Chrome {
                background: theme.brush(keys::CARD_BACKGROUND_FILL_COLOR_SECONDARY_BRUSH),
                background_sizing: BackgroundSizing::InnerBorderEdge,
                border_brush: theme.brush(keys::EXPANDER_HEADER_BORDER_BRUSH),
                border_thickness: Thickness::new(1.0, 0.0, 1.0, 1.0),
                corner_radius: CornerRadius::new(0.0, 0.0, bottom, bottom),
            }))
            .child(div().flex_1().child("Source code"))
            .child(
                div()
                    .size(px(chevron_size))
                    .flex()
                    .items_center()
                    .justify_center()
                    .font(symbol.font())
                    .text_size(symbol.size)
                    .child(if is_expanded {
                        glyphs::CHEVRON_UP.char().to_string()
                    } else {
                        glyphs::CHEVRON_DOWN.char().to_string()
                    }),
            )
            .on_click(move |_, _, cx| {
                toggle.update(cx, |open, cx| {
                    *open = !*open;
                    cx.notify();
                })
            });
        let content_padding = theme.thickness(keys::EXPANDER_CONTENT_PADDING);
        let source_body = is_expanded.then(|| {
            div()
                .relative()
                .p(px(content_padding.left))
                .child(chrome_layer(Chrome {
                    background: theme.brush(keys::EXPANDER_CONTENT_BACKGROUND),
                    background_sizing: BackgroundSizing::InnerBorderEdge,
                    border_brush: theme.brush(keys::EXPANDER_CONTENT_BORDER_BRUSH),
                    border_thickness: Thickness::new(1.0, 0.0, 1.0, 1.0),
                    corner_radius: CornerRadius::new(0.0, 0.0, overlay, overlay),
                }))
                .font_family("Cascadia Mono")
                .text_size(px(12.0))
                .whitespace_normal()
                .when(self.experimental, |body| {
                    body.child(
                        gpui_winui::InfoBar::new((self.id.clone(), "experimental"))
                            .title("Experimental API")
                            .message("This example uses an experimental Windows App SDK API that may change before release.")
                            .severity(gpui_winui::InfoBarSeverity::Warning)
                            .closable(false)
                            .is_open(true),
                    )
                })
                .child(self.source.clone().unwrap_or_default())
        });

        div()
            .mt(px(16.0))
            .flex()
            .flex_col()
            .font(body.font())
            .text_size(body.size)
            .line_height(body.line_height(window))
            .text_color(hsla(theme.color(keys::TEXT_FILL_COLOR_PRIMARY_BRUSH)))
            .child(header)
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .child(row)
                    .child(source_header)
                    .children(source_body)
                    .when(self.experimental, |body| {
                        body.child(chrome_layer(Chrome {
                            background: Brush::Solid(Default::default()),
                            background_sizing: BackgroundSizing::InnerBorderEdge,
                            border_brush: theme
                                .brush(keys::INFO_BAR_WARNING_SEVERITY_ICON_BACKGROUND),
                            border_thickness: Thickness::uniform(1.0),
                            corner_radius: CornerRadius::uniform(overlay),
                        }))
                    }),
            )
    }
}
