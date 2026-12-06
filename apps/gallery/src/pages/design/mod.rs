//! Interactive WinUI 3 Fluent Design System guidance pages (all 9 official topics).
//!
//! Provides the Design Guidance landing overview and dedicated interactive pages for:
//! - [`color`]: All 104 semantic `ColorRole` tokens across Light/Dark/High Contrast + 7-step `AccentPalette`.
//! - [`typography`]: Full 9-step Windows Type Ramp, live `TextScale`, font fallbacks, and `mono_text_style`.
//! - [`icons`]: Searchable browser of every `IconName` SVG, `SegoeGlyph` codepoint, and `Symbol` mapping.
//! - [`geometry`]: `CornerRadiusRole` hierarchy, interactive `CornerShape::nested(inset)`, and RTL mirroring.
//! - [`spacing`]: 4/8 epx spatial grid, `WindowWidthClass` breakpoints, and `Standard` vs `Compact` density.
//! - [`materials`]: `Mica`, `MicaAlt`, `DesktopAcrylic`, `InAppAcrylic`, `Smoke`, and fallback surfaces.
//! - [`motion`]: `MotionDuration`, `EasingCurve`, `SpringTransition`, page/theme/connected transitions, and `ReduceMotion`.
//! - [`elevation`]: All 6 `ElevationLevel` Z-tiers and directional `ElevationBorder` comparison.
//! - [`accessibility`]: Two-layer `FocusVisual`, 4 Windows 11 High Contrast themes, scaling, RTL, and UIA roles.

pub mod accessibility;
pub mod color;
pub mod elevation;
pub mod geometry;
pub mod icons;
pub mod materials;
pub mod motion;
pub mod spacing;
pub mod typography;

use gpui::{
    AnyView, App, AppContext as _, Context, IntoElement, ParentElement as _, Pixels, Render,
    SharedString, Styled, Window, div, px,
};
use gpui_base::LogicalStyledExt as _;
use gpui_winui::{
    Argb, Card, ColorRole, CornerRadiusRole, Icon, InfoBar, InfoBarSeverity, MaterialSurface,
    StackPanel, Surface, TextBlock,
};

use crate::{
    catalog::{DesignTopic, design_guidance_items},
    control_example::RelatedControl,
    pages::{GalleryRoute, PageContext},
};

/// Builds either the Design Guidance overview page (`topic == None`) or one of the 9 dedicated
/// interactive Design Guidance pages.
pub fn build_design_guidance_page(
    topic: Option<DesignTopic>,
    page_ctx: PageContext,
    window: &mut Window,
    cx: &mut App,
) -> AnyView {
    match topic {
        None => cx.new(|_| DesignGuidanceOverviewPage { page_ctx }).into(),
        Some(DesignTopic::Color) => color::build_page(page_ctx, window, cx),
        Some(DesignTopic::Typography) => typography::build_page(page_ctx, window, cx),
        Some(DesignTopic::Icons) => icons::build_page(page_ctx, window, cx),
        Some(DesignTopic::Geometry) => geometry::build_page(page_ctx, window, cx),
        Some(DesignTopic::Spacing) => spacing::build_page(page_ctx, window, cx),
        Some(DesignTopic::Materials) => materials::build_page(page_ctx, window, cx),
        Some(DesignTopic::Motion) => motion::build_page(page_ctx, window, cx),
        Some(DesignTopic::Elevation) => elevation::build_page(page_ctx, window, cx),
        Some(DesignTopic::Accessibility) => accessibility::build_page(page_ctx, window, cx),
    }
}

/// Returns the canonical WinUI 3 `ControlCornerRadius` (`4 epx`) from theme geometry tokens.
pub(crate) fn control_radius() -> Pixels {
    MaterialSurface::corner_radius_pixels(CornerRadiusRole::Control)
}

/// Returns the canonical WinUI 3 `OverlayCornerRadius` (`8 epx`) from theme geometry tokens.
pub(crate) fn overlay_radius() -> Pixels {
    MaterialSurface::corner_radius_pixels(CornerRadiusRole::Overlay)
}

/// Formats an [`Argb`] color as `#RRGGBB` (when opaque) or `#AARRGGBB` (when translucent).
pub(crate) fn format_argb_hex(argb: Argb) -> String {
    let [a, r, g, b] = argb.channels();
    if a == 255 {
        format!("#{r:02X}{g:02X}{b:02X}")
    } else {
        format!("#{a:02X}{r:02X}{g:02X}{b:02X}")
    }
}

/// Formats an [`Argb`] color with alpha percentage when translucent (e.g. `#FFFFFF · 70%`).
pub(crate) fn format_argb_detail(argb: Argb) -> String {
    let [a, r, g, b] = argb.channels();
    if a == 255 {
        format!("#{r:02X}{g:02X}{b:02X}")
    } else {
        let pct = (f32::from(a) / 255.0 * 100.0).round() as u8;
        format!("#{r:02X}{g:02X}{b:02X} ({pct}%)")
    }
}

/// Builds clickable [`RelatedControl`] chips linking to related Design Guidance topics.
pub(crate) fn related_topics(topics: &[DesignTopic]) -> Vec<RelatedControl> {
    topics
        .iter()
        .copied()
        .map(|topic| RelatedControl::new(topic.id(), topic.title()))
        .collect()
}

/// Returns a click handler that navigates the Gallery shell when a related-topic chip is clicked.
pub(crate) fn navigate_related(
    page_ctx: &PageContext,
) -> impl Fn(&str, &mut Window, &mut App) + 'static {
    let ctx = page_ctx.clone();
    move |target: &str, window: &mut Window, cx: &mut App| {
        if let Some(route) = GalleryRoute::from_key(target) {
            ctx.navigate_to(route, window, cx);
        }
    }
}

struct DesignGuidanceOverviewPage {
    page_ctx: PageContext,
}

impl Render for DesignGuidanceOverviewPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let viewport_w = f32::from(window.viewport_size().width);
        let grid_cols: u16 = if viewport_w < 720.0 {
            1
        } else if viewport_w < 1040.0 {
            2
        } else {
            3
        };

        let tiles = design_guidance_items().map(|item| {
            let ctx_nav = self.page_ctx.clone();
            let card_id = SharedString::from(format!("design-overview-tile-{}", item.id));
            let a11y_id = SharedString::from(format!("gallery.design.overview.{}", item.id));
            let badge = item.is_new.then_some("New");

            Card::interactive(card_id)
                .w_full()
                .padding(px(16.0))
                .accessibility_label(format!("Open {} design guidance", item.title))
                .accessibility_id(a11y_id)
                .on_click(move |window, cx| {
                    ctx_nav.navigate_to(item.route, window, cx);
                })
                .child(
                    div()
                        .w_full()
                        .flex_row_dir(cx)
                        .items_start()
                        .gap(px(12.0))
                        .child(
                            div().flex_shrink_0().child(
                                Surface::card_solid().padding(px(10.0)).child(
                                    Icon::new(item.icon)
                                        .size(px(20.0))
                                        .color_spec(ColorRole::AccentTextFillPrimary),
                                ),
                            ),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .gap(px(4.0))
                                .child(
                                    div()
                                        .w_full()
                                        .flex_row_dir(cx)
                                        .items_center()
                                        .justify_between()
                                        .gap(px(8.0))
                                        .child(div().flex_1().min_w_0().child(
                                            TextBlock::body_strong(item.title).truncate(true),
                                        ))
                                        .children(badge.map(|tag| {
                                            div().flex_shrink_0().whitespace_nowrap().child(
                                                TextBlock::caption(tag)
                                                    .color(ColorRole::AccentTextFillPrimary),
                                            )
                                        })),
                                )
                                .child(TextBlock::caption(item.subtitle).wrap(true)),
                        ),
                )
        });

        StackPanel::vertical()
            .spacing(px(16.0))
            .w_full()
            .child(
                InfoBar::new("design-overview-infobar")
                    .severity(InfoBarSeverity::Informational)
                    .closable(false)
                    .title("Fluent Design System foundations")
                    .message(
                        "Explore all 9 interactive WinUI 3 guidance pages—every swatch, type ramp step, icon, corner radius, material surface, motion curve, elevation tier, and High Contrast palette is powered live by gpui-winui tokens.",
                    )
                    .accessibility_id("gallery.design.overview.info"),
            )
            .child(
                div()
                    .w_full()
                    .grid()
                    .grid_cols(grid_cols)
                    .gap(px(12.0))
                    .children(tiles),
            )
    }
}
