//! Authentic WinUI 3 Gallery landing page ([`HomePage`]) featuring a Fluent layered hero banner,
//! recently added & updated control showcase tiles with [`InfoBadge`] indicators, and a
//! category showcase grid with live item counts.

use gpui::{
    AnyView, App, AppContext as _, Context, InteractiveElement, IntoElement, ParentElement as _,
    Render, SharedString, StatefulInteractiveElement as _, Styled, Window, div, px,
};
use gpui_base::{LogicalStyledExt as _, TestSupportExt as _};
use gpui_winui::{
    Button, Card, ColorRole, CornerRadiusRole, ElevationLevel, Icon, IconName, InfoBadge,
    InfoBadgeSeverity, StackPanel, Surface, TextBlock, WrapPanel,
};

use crate::{
    catalog::{DesignTopic, GalleryCategory, control_count, items_in_category},
    pages::{GalleryRoute, PageContext},
};

/// Status marker shown on recently shipped highlight tiles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HighlightBadge {
    /// Newly added control or design system.
    New,
    /// Recently upgraded control or subsystem.
    Updated,
}

impl HighlightBadge {
    /// Human-readable short badge text.
    pub const fn label(self) -> &'static str {
        match self {
            Self::New => "New",
            Self::Updated => "Updated",
        }
    }

    /// Fluent icon displayed inside the accompanying [`InfoBadge`].
    pub const fn icon(self) -> IconName {
        match self {
            Self::New => IconName::Sparkle,
            Self::Updated => IconName::Sync,
        }
    }

    /// Semantic [`InfoBadgeSeverity`] matching WinUI-Gallery tile indicators.
    pub const fn severity(self) -> InfoBadgeSeverity {
        match self {
            Self::New => InfoBadgeSeverity::Attention,
            Self::Updated => InfoBadgeSeverity::Informational,
        }
    }
}

/// Curated showcase entry featured in the Home page's **Recently added & updated** section.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HomeHighlight {
    /// Stable lowercase kebab-case identifier used for element and accessibility IDs.
    pub id: &'static str,
    /// Display title rendered on the showcase card.
    pub title: &'static str,
    /// Concise summary describing the control or feature family.
    pub subtitle: &'static str,
    /// Built-in Fluent icon representing this showcase entry.
    pub icon: IconName,
    /// `New` or `Updated` status marker.
    pub badge: HighlightBadge,
    /// Target [`GalleryRoute`] opened when the tile is activated.
    pub route: GalleryRoute,
}

/// Newly shipped WinUI 3 controls and design systems highlighted on [`HomePage`].
pub const HOME_HIGHLIGHTS: &[HomeHighlight] = &[
    HomeHighlight {
        id: "layout-panels",
        title: "Layout Panels",
        subtitle: "StackPanel, Grid, WrapPanel, UniformGrid, TwoPaneView, GridSplitter, RelativePanel, Canvas, and Viewbox.",
        icon: IconName::Layout,
        badge: HighlightBadge::New,
        route: GalleryRoute::Category(GalleryCategory::Layout),
    },
    HomeHighlight {
        id: "items-view",
        title: "ItemsView & ItemsRepeater",
        subtitle: "Data-driven WinUI 3 collection views with Stack, UniformGrid, and LinedFlow layouts.",
        icon: IconName::Grid,
        badge: HighlightBadge::New,
        route: GalleryRoute::Control("items-view"),
    },
    HomeHighlight {
        id: "rich-edit-box",
        title: "RichEditBox",
        subtitle: "Interactive rich text editor with bold, italic, underline, strikethrough, alignment, and undo/redo.",
        icon: IconName::Bold,
        badge: HighlightBadge::New,
        route: GalleryRoute::Control("rich-edit-box"),
    },
    HomeHighlight {
        id: "animated-icon",
        title: "AnimatedIcon",
        subtitle: "State-driven procedural Fluent icons transitioning smoothly across pointer and fallback states.",
        icon: IconName::Sparkle,
        badge: HighlightBadge::New,
        route: GalleryRoute::Control("animated-icon"),
    },
    HomeHighlight {
        id: "parallax-view",
        title: "ParallaxView",
        subtitle: "Scroll-linked parallax motion translating background visuals for subtle Fluent depth.",
        icon: IconName::Layers,
        badge: HighlightBadge::New,
        route: GalleryRoute::Control("parallax-view"),
    },
    HomeHighlight {
        id: "scroll-view",
        title: "ScrollView",
        subtitle: "Modern WinUI 3 scrolling and zooming viewport with scroll snap points and content orientation.",
        icon: IconName::ZoomIn,
        badge: HighlightBadge::New,
        route: GalleryRoute::Control("scroll-view"),
    },
    HomeHighlight {
        id: "annotated-scroll-bar",
        title: "AnnotatedScrollBar",
        subtitle: "Section-labeled vertical scrollbar with hover detail pill and direct anchor jumping.",
        icon: IconName::Sort,
        badge: HighlightBadge::New,
        route: GalleryRoute::Control("annotated-scroll-bar"),
    },
    HomeHighlight {
        id: "standard-ui-command",
        title: "StandardUICommand",
        subtitle: "Reusable desktop commands paired with CommandBar overflow, MenuBar, and keyboard accelerators.",
        icon: IconName::MoreHorizontal,
        badge: HighlightBadge::Updated,
        route: GalleryRoute::Category(GalleryCategory::MenusAndToolbars),
    },
    HomeHighlight {
        id: "motion-transitions",
        title: "Motion & Transitions",
        subtitle: "PageTransitions, all five XAML ThemeTransitions, ConnectedAnimation, and spring physics.",
        icon: IconName::Animation,
        badge: HighlightBadge::New,
        route: GalleryRoute::Category(GalleryCategory::Motion),
    },
    HomeHighlight {
        id: "design-guidance",
        title: "Design Guidance",
        subtitle: "9 interactive Fluent Design System pages covering Color, Typography, Icons, Geometry, Spacing, Materials, Motion, Elevation, and Accessibility.",
        icon: IconName::Design,
        badge: HighlightBadge::New,
        route: GalleryRoute::DesignGuidance,
    },
    HomeHighlight {
        id: "media-transport-controls",
        title: "MediaTransportControls",
        subtitle: "WinUI 3 audio/video playback bar with play/pause, scrubber, volume, captions, and rate menu.",
        icon: IconName::Play,
        badge: HighlightBadge::New,
        route: GalleryRoute::Control("media-transport-controls"),
    },
    HomeHighlight {
        id: "color-picker",
        title: "ColorPicker",
        subtitle: "2D Box and Ring HSV color spectrum with Hue/Value/Alpha sliders and collapsible RGB/HSV/Hex inputs.",
        icon: IconName::Color,
        badge: HighlightBadge::Updated,
        route: GalleryRoute::Control("color-picker"),
    },
];

/// Constructs the Gallery [`HomePage`] view.
pub fn build(page_ctx: PageContext, _window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| HomePage::new(page_ctx)).into()
}

/// Authentic WinUI 3 Gallery landing page view.
pub struct HomePage {
    page_ctx: PageContext,
}

impl HomePage {
    /// Creates a new [`HomePage`] backed by `page_ctx`.
    pub fn new(page_ctx: PageContext) -> Self {
        Self { page_ctx }
    }

    fn render_hero(&self, cx: &App) -> impl IntoElement {
        let total_controls = control_count();
        let total_design_topics = DesignTopic::ALL.len();
        let ctx_all = self.page_ctx.clone();
        let ctx_design = self.page_ctx.clone();
        let ctx_settings = self.page_ctx.clone();

        Surface::layer()
            .corner_radius(CornerRadiusRole::Overlay)
            .elevation(ElevationLevel::Card)
            .padding(px(28.0))
            .child(
                div()
                    .id("home-hero-banner")
                    .test_support()
                    .accessibility_id("gallery.home.hero")
                    .w_full()
                    .child(
                        StackPanel::vertical()
                            .spacing(px(14.0))
                            .w_full()
                            .child(
                                div()
                                    .flex_row_dir(cx)
                                    .items_center()
                                    .gap(px(10.0))
                                    .child(
                                        Surface::card_solid()
                                            .corner_radius(CornerRadiusRole::Control)
                                            .padding(px(10.0))
                                            .child(
                                                Icon::new(IconName::AllApps)
                                                    .size(px(24.0))
                                                    .color_spec(ColorRole::AccentTextFillPrimary),
                                            ),
                                    )
                                    .child(
                                        StackPanel::vertical()
                                            .spacing(px(2.0))
                                            .child(TextBlock::title_large("WinUI 3 Gallery"))
                                            .child(TextBlock::caption(
                                                "Fluent Design System · Native Rust & GPUI",
                                            )),
                                    ),
                            )
                            .child(
                                TextBlock::body(format!(
                                    "Explore {total_controls} WinUI 3 desktop controls and {total_design_topics} interactive Fluent Design System guidance topics built natively with gpui-winui (WebView2 excluded)."
                                ))
                                .color(ColorRole::TextFillSecondary)
                                .wrap(true),
                            )
                            .child(
                                WrapPanel::new()
                                    .horizontal_spacing(px(16.0))
                                    .vertical_spacing(px(8.0))
                                    .child(
                                        div()
                                            .flex_row_dir(cx)
                                            .items_center()
                                            .gap(px(6.0))
                                            .child(
                                                InfoBadge::value(total_controls as i32)
                                                    .id("home-hero-controls-count")
                                                    .severity(InfoBadgeSeverity::Attention)
                                                    .accessibility_label(format!(
                                                        "{total_controls} WinUI 3 controls"
                                                    ))
                                                    .accessibility_id(
                                                        "gallery.home.hero.controls-count",
                                                    ),
                                            )
                                            .child(TextBlock::caption("WinUI 3 controls")),
                                    )
                                    .child(
                                        div()
                                            .flex_row_dir(cx)
                                            .items_center()
                                            .gap(px(6.0))
                                            .child(
                                                InfoBadge::value(total_design_topics as i32)
                                                    .id("home-hero-design-count")
                                                    .severity(InfoBadgeSeverity::Informational)
                                                    .accessibility_label(format!(
                                                        "{total_design_topics} Design guidance topics"
                                                    ))
                                                    .accessibility_id(
                                                        "gallery.home.hero.design-count",
                                                    ),
                                            )
                                            .child(TextBlock::caption("Design guidance topics")),
                                    ),
                            )
                            .child(
                                WrapPanel::new()
                                    .horizontal_spacing(px(10.0))
                                    .vertical_spacing(px(8.0))
                                    .child(
                                        Button::new("home-hero-all-controls")
                                            .accent()
                                            .leading_icon(IconName::AllApps)
                                            .label("All controls")
                                            .accessibility_label("Open All controls")
                                            .accessibility_id("gallery.home.hero.all-controls")
                                            .on_click(move |_, window, cx| {
                                                ctx_all.navigate_to(
                                                    GalleryRoute::AllControls,
                                                    window,
                                                    cx,
                                                );
                                            }),
                                    )
                                    .child(
                                        Button::new("home-hero-design-guidance")
                                            .leading_icon(IconName::Design)
                                            .label("Design guidance")
                                            .accessibility_label("Open Design guidance")
                                            .accessibility_id("gallery.home.hero.design-guidance")
                                            .on_click(move |_, window, cx| {
                                                ctx_design.navigate_to(
                                                    GalleryRoute::DesignGuidance,
                                                    window,
                                                    cx,
                                                );
                                            }),
                                    )
                                    .child(
                                        Button::new("home-hero-settings")
                                            .subtle()
                                            .leading_icon(IconName::Settings)
                                            .label("App settings")
                                            .accessibility_label("Open Gallery Settings")
                                            .accessibility_id("gallery.home.hero.settings")
                                            .on_click(move |_, window, cx| {
                                                ctx_settings.navigate_to(
                                                    GalleryRoute::Settings,
                                                    window,
                                                    cx,
                                                );
                                            }),
                                    ),
                            ),
                    ),
            )
    }

    fn render_highlight_tile(
        &self,
        highlight: &'static HomeHighlight,
        cx: &App,
    ) -> impl IntoElement {
        let ctx_nav = self.page_ctx.clone();
        let card_id = SharedString::from(format!("home-highlight-{}", highlight.id));
        let badge_id = SharedString::from(format!("home-highlight-badge-{}", highlight.id));
        let a11y_id = SharedString::from(format!("gallery.home.highlight.{}", highlight.id));
        let badge_a11y_id =
            SharedString::from(format!("gallery.home.highlight.{}.badge", highlight.id));
        let badge_color = match highlight.badge {
            HighlightBadge::New => ColorRole::AccentTextFillPrimary,
            HighlightBadge::Updated => ColorRole::TextFillSecondary,
        };

        Card::interactive(card_id)
            .w_full()
            .padding(px(16.0))
            .accessibility_label(format!(
                "Open {} ({})",
                highlight.title,
                highlight.badge.label()
            ))
            .accessibility_id(a11y_id)
            .on_click(move |window, cx| {
                ctx_nav.navigate_to(highlight.route, window, cx);
            })
            .child(
                div()
                    .w_full()
                    .flex_row_dir(cx)
                    .items_start()
                    .gap(px(12.0))
                    .child(
                        div().flex_shrink_0().child(
                            Surface::card_solid()
                                .corner_radius(CornerRadiusRole::Control)
                                .padding(px(10.0))
                                .child(
                                    Icon::new(highlight.icon)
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
                            .gap(px(6.0))
                            .child(
                                div()
                                    .w_full()
                                    .flex_row_dir(cx)
                                    .items_center()
                                    .justify_between()
                                    .gap(px(8.0))
                                    .child(div().flex_1().min_w_0().child(
                                        TextBlock::body_strong(highlight.title).truncate(true),
                                    ))
                                    .child(
                                        div()
                                            .flex_row_dir(cx)
                                            .items_center()
                                            .gap(px(4.0))
                                            .flex_shrink_0()
                                            .whitespace_nowrap()
                                            .child(
                                                InfoBadge::icon(highlight.badge.icon())
                                                    .id(badge_id)
                                                    .severity(highlight.badge.severity())
                                                    .accessibility_label(highlight.badge.label())
                                                    .accessibility_id(badge_a11y_id),
                                            )
                                            .child(
                                                div().flex_shrink_0().whitespace_nowrap().child(
                                                    TextBlock::caption(highlight.badge.label())
                                                        .color(badge_color),
                                                ),
                                            ),
                                    ),
                            )
                            .child(TextBlock::caption(highlight.subtitle).wrap(true)),
                    ),
            )
    }

    fn render_category_tile(&self, category: GalleryCategory, cx: &App) -> impl IntoElement {
        let ctx_nav = self.page_ctx.clone();
        let count = items_in_category(category).len();
        let route = if category == GalleryCategory::DesignGuidance {
            GalleryRoute::DesignGuidance
        } else {
            GalleryRoute::Category(category)
        };
        let card_id = SharedString::from(format!("home-category-{}", category.id()));
        let badge_id = SharedString::from(format!("home-category-count-{}", category.id()));
        let a11y_id = SharedString::from(format!("gallery.home.category.{}", category.id()));
        let badge_a11y_id =
            SharedString::from(format!("gallery.home.category.{}.count", category.id()));

        Card::interactive(card_id)
            .w_full()
            .padding(px(16.0))
            .accessibility_label(format!("Browse {} ({count} items)", category.title()))
            .accessibility_id(a11y_id)
            .on_click(move |window, cx| {
                ctx_nav.navigate_to(route, window, cx);
            })
            .child(
                div()
                    .w_full()
                    .flex_row_dir(cx)
                    .items_start()
                    .gap(px(12.0))
                    .child(
                        div().flex_shrink_0().child(
                            Surface::card_solid()
                                .corner_radius(CornerRadiusRole::Control)
                                .padding(px(10.0))
                                .child(
                                    Icon::new(category.icon())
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
                                        TextBlock::body_strong(category.title()).truncate(true),
                                    ))
                                    .child(
                                        div().flex_shrink_0().whitespace_nowrap().child(
                                            InfoBadge::value(count as i32)
                                                .id(badge_id)
                                                .severity(InfoBadgeSeverity::Informational)
                                                .accessibility_label(format!("{count} items"))
                                                .accessibility_id(badge_a11y_id),
                                        ),
                                    ),
                            )
                            .child(TextBlock::caption(category.description()).wrap(true)),
                    ),
            )
    }
}

impl Render for HomePage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let viewport_w = f32::from(window.viewport_size().width);
        let grid_cols: u16 = if viewport_w < 720.0 {
            1
        } else if viewport_w < 1040.0 {
            2
        } else if viewport_w < 1440.0 {
            3
        } else {
            4
        };

        let highlight_tiles = HOME_HIGHLIGHTS
            .iter()
            .map(|highlight| self.render_highlight_tile(highlight, cx));

        let category_tiles = std::iter::once(GalleryCategory::DesignGuidance)
            .chain(GalleryCategory::CONTROL_CATEGORIES.iter().copied())
            .map(|category| self.render_category_tile(category, cx));

        StackPanel::vertical()
            .spacing(px(24.0))
            .w_full()
            .child(self.render_hero(cx))
            .child(
                StackPanel::vertical()
                    .spacing(px(12.0))
                    .w_full()
                    .child(
                        div()
                            .flex_row_dir(cx)
                            .items_center()
                            .gap(px(8.0))
                            .child(TextBlock::subtitle("Recently added & updated"))
                            .child(
                                InfoBadge::value(HOME_HIGHLIGHTS.len() as i32)
                                    .id("home-highlights-count")
                                    .severity(InfoBadgeSeverity::Attention)
                                    .accessibility_label(format!(
                                        "{} recently added and updated highlights",
                                        HOME_HIGHLIGHTS.len()
                                    ))
                                    .accessibility_id("gallery.home.highlights.count"),
                            ),
                    )
                    .child(
                        div()
                            .w_full()
                            .grid()
                            .grid_cols(grid_cols)
                            .gap(px(12.0))
                            .children(highlight_tiles),
                    ),
            )
            .child(
                StackPanel::vertical()
                    .spacing(px(12.0))
                    .w_full()
                    .child(TextBlock::subtitle("Browse by category"))
                    .child(
                        div()
                            .w_full()
                            .grid()
                            .grid_cols(grid_cols)
                            .gap(px(12.0))
                            .children(category_tiles),
                    ),
            )
    }
}
