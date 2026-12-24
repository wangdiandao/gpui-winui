//! Port of WinUI-Gallery `Samples/Spacing/SpacingPage.xaml`.

use std::path::Path;

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, RenderOnce, Styled,
    Window, div, px,
};
use gpui_winui::{
    Image, active_theme,
    common::presenter::chrome_layer,
    paint::{BackgroundSizing, Chrome, hsla},
    text::{TextSpec, TypeRamp},
    theme::{Brush, Color, CornerRadius, Theme, ThemeVariant, Thickness, keys},
};

use crate::{
    catalog::GALLERY_ROOT, resources, sample_pages::horizontal_viewer, sample_theme::app_themed,
};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| SpacingPage).into()
}

struct SpacingPage;

const ROWS: [(f32, &str); 7] = [
    (4.0, "Spacing used for compact sizing."),
    (8.0, "Spacing between UI controls, control + label."),
    (
        12.0,
        "Spacing between control + header, surface and edge text, text sections.",
    ),
    (16.0, "Padding used in list styles, cards."),
    (24.0, "Spacing between content sections."),
    (36.0, "Padding on pages."),
    (48.0, "Spacing between page sections with title."),
];

fn chrome(background: Brush, radius: CornerRadius) -> Chrome {
    Chrome {
        background,
        background_sizing: BackgroundSizing::InnerBorderEdge,
        border_brush: Brush::Solid(Color::TRANSPARENT),
        border_thickness: Thickness::default(),
        corner_radius: radius,
    }
}

/// `DesignRowCardStyle` (odd rows add `DesignRowLightCardStyle`'s card background).
fn row(
    theme: &Theme,
    window: &Window,
    value: f32,
    usage: &'static str,
    light: bool,
) -> impl IntoElement {
    let caption = TextSpec::ramp(theme, TypeRamp::Caption);
    let radius = theme.corner_radius(keys::CONTROL_CORNER_RADIUS);
    let background = if light {
        theme.brush(keys::CARD_BACKGROUND_FILL_COLOR_DEFAULT_BRUSH)
    } else {
        Brush::Solid(Color::TRANSPARENT)
    };
    div()
        .relative()
        .min_h(px(68.0))
        .flex()
        .items_center()
        .child(chrome_layer(chrome(background, radius)))
        // ValueTextStyle: Margin="16,0,0,0" in an 86 px column.
        .child(
            div()
                .flex_none()
                .w(px(86.0))
                .pl(px(16.0))
                .child(format!("{value}epx")),
        )
        // VisualBorderStyle: 20 px high accent bar, Width = the value.
        .child(
            div()
                .flex_none()
                .w(px(136.0))
                .child(
                    div()
                        .relative()
                        .w(px(value))
                        .h(px(20.0))
                        .child(chrome_layer(chrome(
                            theme.brush(keys::ACCENT_FILL_COLOR_DEFAULT_BRUSH),
                            radius,
                        ))),
                ),
        )
        // DescriptionTextStyle: CaptionTextBlockStyle, wrapping.
        .child(
            div()
                .flex_1()
                .min_w_0()
                .font(caption.font())
                .text_size(caption.size)
                .line_height(caption.line_height(window))
                .child(usage),
        )
}

impl Render for SpacingPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let variant = match active_theme(cx).variant() {
            ThemeVariant::Light => "light",
            _ => "dark",
        };
        app_themed(SpacingContent { variant }, window, cx)
    }
}

/// The page in the app theme, with its illustrations (its `SampleThemeListener`s) in
/// the theme button's.
#[derive(IntoElement)]
struct SpacingContent {
    /// The suffix of the illustrations' files.
    variant: &'static str,
}

impl RenderOnce for SpacingContent {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let variant = self.variant;
        let theme = active_theme(cx).clone();
        let caption = TextSpec::ramp(&theme, TypeRamp::Caption);
        let subtitle = TextSpec::ramp(&theme, TypeRamp::Subtitle);
        let secondary = hsla(theme.color(keys::TEXT_FILL_COLOR_SECONDARY_BRUSH));
        let illustration = |title: &'static str, image: &str| {
            div()
                .flex()
                .flex_col()
                .gap(px(12.0))
                .child(
                    div()
                        .flex()
                        .justify_center()
                        .font(subtitle.font())
                        .text_size(subtitle.size)
                        .line_height(subtitle.line_height(window))
                        .child(title),
                )
                .child(Image::new(
                    Path::new(GALLERY_ROOT).join(format!("Assets/Design/{image}.{variant}.png")),
                ))
        };
        let illustrations = div()
            .flex()
            .items_start()
            .gap(px(36.0))
            .child(illustration("Page with cards layout", "Cards"))
            .child(illustration("Form layout", "Dialog"));
        // Upstream clips the second illustration in a narrow window.
        let illustrations = horizontal_viewer("spacing-illustrations", window, cx)
            .mt(px(24.0))
            .mb(px(16.0))
            .child(illustrations);
        let overlay = theme.corner_radius(keys::OVERLAY_CORNER_RADIUS).top_left;
        let header = |text: &'static str| {
            div()
                .font(caption.font())
                .text_size(caption.size)
                .line_height(caption.line_height(window))
                .text_color(secondary)
                .child(text)
        };
        div()
            .flex()
            .flex_col()
            .child(
                div()
                    .whitespace_normal()
                    .child("The use of consistently sized spacing and gutters semantically groups an experience into separate components. These values map to our rounded corner logic and together help create a cohesive and usable layout. A best practice in design is to use a 4px grid. This means that any spacing or sizing should be a multiple of 4. This helps to create a consistent and harmonious layout and these values are easy to scale.")
                    .child(div().child("Below, you can find a few examples of common layout types with highlighted spacing values (in epx).")),
            )
            .child(illustrations)
            .child(
                // GalleryTileGridStyle.
                div()
                    .mt(px(36.0 - 16.0))
                    .relative()
                    .p(px(1.0))
                    .child(chrome_layer(Chrome {
                        background: resources::gallery_background(&theme),
                        background_sizing: BackgroundSizing::InnerBorderEdge,
                        border_brush: resources::gallery_border(&theme),
                        border_thickness: Thickness::uniform(1.0),
                        corner_radius: CornerRadius::uniform(overlay),
                    }))
                    .child(
                        div()
                            .pt(px(24.0))
                            .px(px(12.0))
                            .pb(px(12.0))
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .ml(px(16.0))
                                    .flex()
                                    .child(header("Value").w(px(206.0)))
                                    .child(header("Usage")),
                            )
                            .child(div().h(px(24.0)))
                            .children(ROWS.iter().enumerate().map(|(index, (value, usage))| {
                                row(&theme, window, *value, usage, index % 2 == 0)
                            })),
                    ),
            )
    }
}
