//! Gallery page routing, live [`GalleryAppState`], and page-factory hooks.
//!
//! This module defines the shared routing & state boundary between [`crate::shell::GalleryShell`]
//! and individual Gallery pages so downstream PRs can plug dedicated implementations into
//! `pages/{home,all_controls,settings}.rs` and `pages/design/*.rs` cleanly with zero shell churn.

use std::rc::Rc;

use gpui::{
    AnyView, App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render,
    SharedString, Styled, Window, div, px,
};
use gpui_base::LogicalStyledExt as _;
use gpui_winui::{
    AccentPalette, Argb, Button, Card, ColorRole, Density, Direction, ElementSoundPlayerState,
    Icon, IconName, MaterialBackdrop, PageTransitionKind, ReduceMotionPreference, SettingsCard,
    SoundSettings, StackPanel, Surface, TextBlock, ThemeMode, ToggleSwitch, WinUiTheme, WrapPanel,
    current_winui_theme, resolve_color_role, set_reduce_motion_preference, set_winui_theme,
    system_accent_palette, system_theme_mode,
};

use crate::{
    catalog::{
        CatalogItem, DesignTopic, GalleryCategory, control_count, design_guidance_items,
        featured_catalog_items, find_catalog_item, items_in_category, new_catalog_items,
    },
    control_example::{ControlExample, RelatedControl},
    stories,
};

/// Theme mode selection exposed by the Gallery application state and Settings page.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AppThemePreference {
    /// Follow the host operating system's Light / Dark / High Contrast mode.
    #[default]
    System,
    /// Force Windows 11 Light theme.
    Light,
    /// Force Windows 11 Dark theme.
    Dark,
    /// Force Windows 11 High Contrast (Aquatic) theme.
    HighContrast,
}

impl AppThemePreference {
    /// Resolves this preference into a concrete [`ThemeMode`] for `cx`.
    pub fn resolve(self, cx: &App) -> ThemeMode {
        match self {
            Self::System => system_theme_mode(cx),
            Self::Light => ThemeMode::Light,
            Self::Dark => ThemeMode::Dark,
            Self::HighContrast => ThemeMode::HighContrast,
        }
    }
}

/// Curated Windows 11 accent color presets available in Gallery Settings.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AccentPreset {
    /// Follow the host OS accent palette (or Fluent Blue fallback on non-Windows).
    #[default]
    System,
    /// Default Windows 11 Fluent Blue (`#0078D4`).
    Blue,
    /// Fluent Teal (`#008272`).
    Teal,
    /// Fluent Plum (`#881798`).
    Plum,
    /// Fluent Crimson (`#D13438`).
    Crimson,
    /// Fluent Forest (`#107C10`).
    Forest,
    /// Fluent Amber (`#CA5010`).
    Amber,
    /// Custom user-selected accent seed color.
    Custom(Argb),
}

impl AccentPreset {
    /// Named presets suitable for Settings quick-select swatches.
    pub const PRESETS: &'static [(Self, &'static str)] = &[
        (Self::System, "System"),
        (Self::Blue, "Blue"),
        (Self::Teal, "Teal"),
        (Self::Plum, "Plum"),
        (Self::Crimson, "Crimson"),
        (Self::Forest, "Forest"),
        (Self::Amber, "Amber"),
    ];

    /// Resolves this preset to a 7-step [`AccentPalette`].
    pub fn palette(self) -> AccentPalette {
        match self {
            Self::System => system_accent_palette(),
            Self::Blue => AccentPalette::DEFAULT,
            Self::Teal => AccentPalette::from_seed(Argb::from_rgb(0x00, 0x82, 0x72)),
            Self::Plum => AccentPalette::from_seed(Argb::from_rgb(0x88, 0x17, 0x98)),
            Self::Crimson => AccentPalette::from_seed(Argb::from_rgb(0xD1, 0x34, 0x38)),
            Self::Forest => AccentPalette::from_seed(Argb::from_rgb(0x10, 0x7C, 0x10)),
            Self::Amber => AccentPalette::from_seed(Argb::from_rgb(0xCA, 0x50, 0x10)),
            Self::Custom(seed) => AccentPalette::from_seed(seed),
        }
    }
}

/// Live application-wide settings model owned by [`crate::shell::GalleryShell`] and shared with
/// Settings and Design Guidance pages so every toggle drives the entire application live.
#[derive(Clone, Debug, PartialEq)]
pub struct GalleryAppState {
    /// Theme mode preference (`System`, `Light`, `Dark`, or `HighContrast`).
    pub theme_preference: AppThemePreference,
    /// Resolved active [`ThemeMode`].
    pub mode: ThemeMode,
    /// Active accent color preset or custom seed.
    pub accent_preset: AccentPreset,
    /// Active 7-step [`AccentPalette`].
    pub accent: AccentPalette,
    /// Active window [`MaterialBackdrop`] (`Mica`, `MicaAlt`, `Acrylic`, or `Solid`).
    pub backdrop: MaterialBackdrop,
    /// Active layout [`Density`] (`Standard` or `Compact`).
    pub density: Density,
    /// Active layout [`Direction`] (`Ltr` or `Rtl`).
    pub direction: Direction,
    /// Active [`ReduceMotionPreference`] (`System`, `Reduce`, or `Allow`).
    pub reduce_motion: ReduceMotionPreference,
    /// Active [`PageTransitionKind`] used by the shell's `PageTransitionContainer`.
    pub page_transition: PageTransitionKind,
    /// Active clamped typography text scale (`1.0..=2.0`).
    pub text_scale: f32,
    /// Active UI [`SoundSettings`] (`ElementSoundPlayerState`, spatial audio, volume).
    pub sound: SoundSettings,
}

impl GalleryAppState {
    /// Captures the initial [`GalleryAppState`] from the currently active [`WinUiTheme`].
    pub fn from_current_theme(window: &Window, cx: &App) -> Self {
        let theme = current_winui_theme(window, cx);
        let mode = theme.mode();
        let reduce_motion = if theme.motion.reduced_motion {
            ReduceMotionPreference::Reduce
        } else {
            ReduceMotionPreference::System
        };
        Self {
            theme_preference: match mode {
                ThemeMode::Light => AppThemePreference::Light,
                ThemeMode::Dark => AppThemePreference::Dark,
                ThemeMode::HighContrast => AppThemePreference::HighContrast,
            },
            mode,
            accent_preset: AccentPreset::System,
            accent: system_accent_palette(),
            backdrop: theme.backdrop,
            density: theme.layout.density,
            direction: theme.layout.direction,
            reduce_motion,
            page_transition: theme.motion.page_transition,
            text_scale: theme.typography.text_scale(),
            sound: theme.sound,
        }
    }

    /// Returns `true` when motion is explicitly reduced in the theme policy.
    pub const fn is_reduced_motion(&self) -> bool {
        matches!(self.reduce_motion, ReduceMotionPreference::Reduce)
    }

    /// Constructs the [`WinUiTheme`] corresponding to the current application settings.
    pub fn build_theme(&self) -> WinUiTheme {
        WinUiTheme::with_accent(self.mode, self.accent)
            .backdrop(self.backdrop)
            .density(self.density)
            .direction(self.direction)
            .reduced_motion(self.is_reduced_motion())
            .page_transition(self.page_transition)
            .text_scale(self.text_scale)
            .sound(self.sound)
    }

    /// Applies the current settings to the global WinUI theme and reduced-motion preference.
    pub fn apply(&self, cx: &mut App) {
        set_reduce_motion_preference(self.reduce_motion, cx);
        set_winui_theme(self.build_theme(), cx);
    }

    /// Updates [`Self::theme_preference`] and resolves [`Self::mode`].
    pub fn set_theme_preference(&mut self, preference: AppThemePreference, cx: &App) {
        self.theme_preference = preference;
        self.mode = preference.resolve(cx);
    }

    /// Sets an explicit [`ThemeMode`] (`Light`, `Dark`, or `HighContrast`).
    pub fn set_mode(&mut self, mode: ThemeMode) {
        self.mode = mode;
        self.theme_preference = match mode {
            ThemeMode::Light => AppThemePreference::Light,
            ThemeMode::Dark => AppThemePreference::Dark,
            ThemeMode::HighContrast => AppThemePreference::HighContrast,
        };
    }

    /// Updates [`Self::accent_preset`] and resolves [`Self::accent`].
    pub fn set_accent_preset(&mut self, preset: AccentPreset) {
        self.accent_preset = preset;
        self.accent = preset.palette();
    }

    /// Applies a custom seed [`Argb`] color as the active accent palette.
    pub fn set_custom_accent(&mut self, seed: Argb) {
        self.set_accent_preset(AccentPreset::Custom(seed));
    }

    /// Updates [`Self::backdrop`].
    pub fn set_backdrop(&mut self, backdrop: MaterialBackdrop) {
        self.backdrop = backdrop;
    }

    /// Updates [`Self::density`].
    pub fn set_density(&mut self, density: Density) {
        self.density = density;
    }

    /// Updates [`Self::direction`].
    pub fn set_direction(&mut self, direction: Direction) {
        self.direction = direction;
    }

    /// Updates [`Self::reduce_motion`].
    pub fn set_reduce_motion(&mut self, preference: ReduceMotionPreference) {
        self.reduce_motion = preference;
    }

    /// Updates [`Self::page_transition`].
    pub fn set_page_transition(&mut self, transition: PageTransitionKind) {
        self.page_transition = transition;
    }

    /// Updates [`Self::text_scale`], clamped to WinUI's `1.0..=2.0` range.
    pub fn set_text_scale(&mut self, scale: f32) {
        self.text_scale = if scale.is_finite() {
            scale.clamp(1.0, 2.0)
        } else {
            1.0
        };
    }

    /// Updates [`Self::sound`].
    pub fn set_sound(&mut self, sound: SoundSettings) {
        self.sound = sound;
    }
}

/// All navigable routes supported by [`crate::shell::GalleryShell`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum GalleryRoute {
    /// Gallery Home landing page (Hero banner, Featured & Recently Added controls).
    #[default]
    Home,
    /// Filterable / searchable grid of all WinUI 3 controls.
    AllControls,
    /// Design Guidance overview page listing all 9 Fluent Design System topics.
    DesignGuidance,
    /// One of the 9 dedicated Design Guidance pages.
    DesignTopic(DesignTopic),
    /// A WinUI-Gallery control category showcase page.
    Category(GalleryCategory),
    /// A specific control page identified by its [`CatalogItem::id`].
    Control(&'static str),
    /// Application Settings page controlling live theme, accent, backdrop, density, RTL, motion, and sound.
    Settings,
}

/// Single breadcrumb entry generated from a [`GalleryRoute`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BreadcrumbEntry {
    /// Target route activated when the breadcrumb item is clicked.
    pub route: GalleryRoute,
    /// Visible breadcrumb label.
    pub label: &'static str,
    /// Optional leading Fluent icon.
    pub icon: Option<IconName>,
}

/// Header display metadata for a [`GalleryRoute`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RouteHeaderInfo {
    /// Page title rendered in `TypeRole::Title`.
    pub title: &'static str,
    /// Page subtitle rendered below the title.
    pub subtitle: &'static str,
    /// Optional official Microsoft Learn WinUI 3 documentation URL.
    pub doc_url: Option<&'static str>,
    /// Optional badge label (`"New"` or `"Updated"`).
    pub badge: Option<&'static str>,
}

impl GalleryRoute {
    /// Parses a navigation key, CLI story/route argument, or catalog ID into a [`GalleryRoute`].
    pub fn from_key(raw: &str) -> Option<Self> {
        let key = raw.trim();
        if key.is_empty() {
            return None;
        }
        if key.eq_ignore_ascii_case("home") || key.eq_ignore_ascii_case("overview") {
            return Some(Self::Home);
        }
        if key.eq_ignore_ascii_case("all-controls") || key.eq_ignore_ascii_case("all") {
            return Some(Self::AllControls);
        }
        if key.eq_ignore_ascii_case("settings") {
            return Some(Self::Settings);
        }
        if key.eq_ignore_ascii_case("color-rich-text") {
            return Some(Self::Control("color-picker"));
        }
        if let Some(topic) = DesignTopic::from_key(key) {
            return Some(Self::DesignTopic(topic));
        }
        if let Some(category) = GalleryCategory::from_key(key) {
            return Some(if category == GalleryCategory::DesignGuidance {
                Self::DesignGuidance
            } else {
                Self::Category(category)
            });
        }
        if let Some(item) = find_catalog_item(key) {
            return Some(item.route);
        }
        None
    }

    /// Returns the `NavigationView` item key that should be highlighted for this route.
    pub fn nav_selection_key(self) -> SharedString {
        match self {
            Self::Home => SharedString::new_static("home"),
            Self::AllControls => SharedString::new_static("all-controls"),
            Self::DesignGuidance => SharedString::new_static("design-guidance"),
            Self::DesignTopic(topic) => SharedString::new_static(topic.id()),
            Self::Category(category) => SharedString::new_static(category.id()),
            Self::Control(id) => {
                if let Some(item) = find_catalog_item(id) {
                    SharedString::new_static(item.category.id())
                } else {
                    SharedString::new_static("all-controls")
                }
            }
            Self::Settings => SharedString::new_static("settings"),
        }
    }

    /// Returns a stable unique route key used by `PageTransitionContainer` and accessibility IDs.
    pub fn route_key(self) -> SharedString {
        match self {
            Self::Home => SharedString::new_static("home"),
            Self::AllControls => SharedString::new_static("all-controls"),
            Self::DesignGuidance => SharedString::new_static("design-guidance"),
            Self::DesignTopic(topic) => SharedString::new_static(topic.id()),
            Self::Category(category) => SharedString::new_static(category.id()),
            Self::Control(id) => SharedString::from(format!("control-{id}")),
            Self::Settings => SharedString::new_static("settings"),
        }
    }

    /// Returns whether navigating from `previous` to `self` represents a deeper drill-in navigation.
    pub fn is_drill_in_from(self, previous: Self) -> bool {
        matches!(
            (previous, self),
            (
                Self::Home | Self::AllControls | Self::Category(_),
                Self::Control(_)
            ) | (Self::Home | Self::DesignGuidance, Self::DesignTopic(_))
        )
    }

    /// Builds the ordered [`BreadcrumbEntry`] trail for the page header's `BreadcrumbBar`.
    pub fn breadcrumbs(self) -> Vec<BreadcrumbEntry> {
        let home = BreadcrumbEntry {
            route: Self::Home,
            label: "Home",
            icon: Some(IconName::Home),
        };
        match self {
            Self::Home => vec![home],
            Self::AllControls => vec![
                home,
                BreadcrumbEntry {
                    route: Self::AllControls,
                    label: "All controls",
                    icon: Some(IconName::AllApps),
                },
            ],
            Self::DesignGuidance => vec![
                home,
                BreadcrumbEntry {
                    route: Self::DesignGuidance,
                    label: "Design guidance",
                    icon: Some(IconName::Design),
                },
            ],
            Self::DesignTopic(topic) => vec![
                home,
                BreadcrumbEntry {
                    route: Self::DesignGuidance,
                    label: "Design guidance",
                    icon: None,
                },
                BreadcrumbEntry {
                    route: Self::DesignTopic(topic),
                    label: topic.title(),
                    icon: Some(topic.icon()),
                },
            ],
            Self::Category(category) => vec![
                home,
                BreadcrumbEntry {
                    route: Self::Category(category),
                    label: category.title(),
                    icon: Some(category.icon()),
                },
            ],
            Self::Control(id) => {
                if let Some(item) = find_catalog_item(id) {
                    vec![
                        home,
                        BreadcrumbEntry {
                            route: Self::Category(item.category),
                            label: item.category.title(),
                            icon: None,
                        },
                        BreadcrumbEntry {
                            route: Self::Control(item.id),
                            label: item.title,
                            icon: Some(item.icon),
                        },
                    ]
                } else {
                    vec![
                        home,
                        BreadcrumbEntry {
                            route: Self::AllControls,
                            label: "All controls",
                            icon: None,
                        },
                    ]
                }
            }
            Self::Settings => vec![
                home,
                BreadcrumbEntry {
                    route: Self::Settings,
                    label: "Settings",
                    icon: Some(IconName::Settings),
                },
            ],
        }
    }

    /// Returns the page header title, subtitle, documentation URL, and optional status badge.
    pub fn header_info(self) -> RouteHeaderInfo {
        match self {
            Self::Home => RouteHeaderInfo {
                title: "WinUI 3 Gallery",
                subtitle: "Interactive showcase of Fluent Design System guidance and WinUI 3 controls built with gpui-winui.",
                doc_url: Some("https://learn.microsoft.com/en-us/windows/apps/winui/winui3/"),
                badge: None,
            },
            Self::AllControls => RouteHeaderInfo {
                title: "All controls",
                subtitle: "Browse every WinUI 3 control implemented in gpui-winui across all categories.",
                doc_url: Some("https://learn.microsoft.com/en-us/windows/apps/design/controls/"),
                badge: None,
            },
            Self::DesignGuidance => RouteHeaderInfo {
                title: "Design guidance",
                subtitle: GalleryCategory::DesignGuidance.description(),
                doc_url: Some(GalleryCategory::DesignGuidance.doc_url()),
                badge: None,
            },
            Self::DesignTopic(topic) => RouteHeaderInfo {
                title: topic.title(),
                subtitle: topic.subtitle(),
                doc_url: Some(topic.doc_url()),
                badge: None,
            },
            Self::Category(category) => RouteHeaderInfo {
                title: category.title(),
                subtitle: category.description(),
                doc_url: Some(category.doc_url()),
                badge: None,
            },
            Self::Control(id) => {
                if let Some(item) = find_catalog_item(id) {
                    RouteHeaderInfo {
                        title: item.title,
                        subtitle: item.subtitle,
                        doc_url: Some(item.doc_url),
                        badge: if item.is_new {
                            Some("New")
                        } else if item.is_updated {
                            Some("Updated")
                        } else {
                            None
                        },
                    }
                } else {
                    RouteHeaderInfo {
                        title: "Control",
                        subtitle: "WinUI 3 control example.",
                        doc_url: Some(
                            "https://learn.microsoft.com/en-us/windows/apps/design/controls/",
                        ),
                        badge: None,
                    }
                }
            }
            Self::Settings => RouteHeaderInfo {
                title: "Settings",
                subtitle: "Configure live theme mode, accent color, window backdrop, density, RTL direction, motion, text scale, and UI sound.",
                doc_url: Some("https://learn.microsoft.com/en-us/windows/apps/design/style/color"),
                badge: None,
            },
        }
    }
}

/// Callback invoked by pages to request shell navigation to another [`GalleryRoute`].
pub type NavigateCallback = Rc<dyn Fn(GalleryRoute, &mut Window, &mut App)>;

/// Runtime context passed into every Gallery page constructor.
#[derive(Clone)]
pub struct PageContext {
    /// Live application settings entity driving `WinUiTheme` and reduced motion.
    pub app_state: Entity<GalleryAppState>,
    /// Callback that navigates [`crate::shell::GalleryShell`] to any [`GalleryRoute`].
    pub navigate: NavigateCallback,
}

impl PageContext {
    /// Navigates the Gallery shell to `route`.
    pub fn navigate_to(&self, route: GalleryRoute, window: &mut Window, cx: &mut App) {
        (self.navigate)(route, window, cx);
    }
}

/// Central page router building the active GPUI view for `route`.
pub fn build_page(
    route: GalleryRoute,
    page_ctx: PageContext,
    window: &mut Window,
    cx: &mut App,
) -> AnyView {
    match route {
        GalleryRoute::Home => build_home_page(page_ctx, window, cx),
        GalleryRoute::AllControls => build_all_controls_page(page_ctx, window, cx),
        GalleryRoute::DesignGuidance => build_design_guidance_page(None, page_ctx, window, cx),
        GalleryRoute::DesignTopic(topic) => {
            build_design_guidance_page(Some(topic), page_ctx, window, cx)
        }
        GalleryRoute::Category(category) => build_category_page(category, page_ctx, window, cx),
        GalleryRoute::Control(id) => build_control_page(id, page_ctx, window, cx),
        GalleryRoute::Settings => build_settings_page(page_ctx, window, cx),
    }
}

/// Factory hook for the Gallery Home page (`pages/home.rs` drop-in point for Wave 4B).
pub fn build_home_page(page_ctx: PageContext, _window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| HomeOverviewPage { page_ctx }).into()
}

/// Factory hook for the All Controls page (`pages/all_controls.rs` drop-in point for Wave 4B).
pub fn build_all_controls_page(
    page_ctx: PageContext,
    _window: &mut Window,
    cx: &mut App,
) -> AnyView {
    cx.new(|_| AllControlsOverviewPage { page_ctx }).into()
}

/// Factory hook for the live Settings page (`pages/settings.rs` drop-in point for Wave 4B).
pub fn build_settings_page(page_ctx: PageContext, _window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| SettingsPlaceholderPage { page_ctx }).into()
}

/// Factory hook for the Design Guidance overview & 9 topic pages (`pages/design/*.rs` drop-in point for Wave 4C).
pub fn build_design_guidance_page(
    topic: Option<DesignTopic>,
    page_ctx: PageContext,
    window: &mut Window,
    cx: &mut App,
) -> AnyView {
    let embedded = if topic.is_none() {
        Some((stories::overview::ENTRY.build)(window, cx))
    } else {
        None
    };
    cx.new(|_| DesignGuidancePlaceholderPage {
        topic,
        page_ctx,
        embedded,
    })
    .into()
}

/// Builds a WinUI-Gallery category page listing every control in `category` and embedding the
/// matching interactive story showcase.
pub fn build_category_page(
    category: GalleryCategory,
    page_ctx: PageContext,
    window: &mut Window,
    cx: &mut App,
) -> AnyView {
    let embedded_story = category
        .default_story_id()
        .map(|story_id| (stories::find_story(Some(story_id)).build)(window, cx));
    cx.new(|_| CategoryShowcasePage {
        category,
        page_ctx,
        embedded_story,
    })
    .into()
}

/// Builds a control detail page featuring a [`ControlExample`] card plus any backing interactive story.
pub fn build_control_page(
    control_id: &'static str,
    page_ctx: PageContext,
    window: &mut Window,
    cx: &mut App,
) -> AnyView {
    let item = find_catalog_item(control_id);
    let embedded_story = item
        .and_then(|entry| entry.story_id)
        .map(|story_id| (stories::find_story(Some(story_id)).build)(window, cx));
    cx.new(|_| ControlDetailPage {
        item,
        page_ctx,
        embedded_story,
    })
    .into()
}

// ============================================================================
// Built-in Page Views (cleanly replaceable by Wave 4B/4C dedicated page modules)
// ============================================================================

fn render_catalog_tile(
    prefix: &str,
    item: &'static CatalogItem,
    page_ctx: &PageContext,
    cx: &App,
) -> impl IntoElement {
    let ctx_nav = page_ctx.clone();
    let badge = if item.is_new {
        Some("New")
    } else if item.is_updated {
        Some("Updated")
    } else {
        None
    };
    let card_id = SharedString::from(format!("{prefix}-tile-{}", item.id));
    let a11y_id = SharedString::from(format!("gallery.{prefix}.tile.{}", item.id));

    Card::interactive(card_id)
        .w(px(276.0))
        .padding(px(14.0))
        .accessibility_label(format!("Open {}", item.title))
        .accessibility_id(a11y_id)
        .on_click(move |window, cx| {
            ctx_nav.navigate_to(item.route, window, cx);
        })
        .child(
            div()
                .flex_row_dir(cx)
                .items_start()
                .gap(px(12.0))
                .child(
                    Surface::card_solid().padding(px(8.0)).child(
                        Icon::new(item.icon)
                            .size(px(20.0))
                            .color_spec(ColorRole::AccentTextFillPrimary),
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
                                .flex_row_dir(cx)
                                .items_center()
                                .justify_between()
                                .gap(px(6.0))
                                .child(TextBlock::body_strong(item.title).truncate(true))
                                .children(badge.map(|tag| {
                                    TextBlock::caption(tag).color(ColorRole::AccentTextFillPrimary)
                                })),
                        )
                        .child(TextBlock::caption(item.subtitle).max_lines(2)),
                ),
        )
}

struct HomeOverviewPage {
    page_ctx: PageContext,
}

impl Render for HomeOverviewPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let accent_subtle = resolve_color_role(ColorRole::SubtleFillSecondary, &theme);
        let ctx_all = self.page_ctx.clone();
        let ctx_design = self.page_ctx.clone();
        let ctx_settings = self.page_ctx.clone();

        let hero = Card::new()
            .w_full()
            .padding(px(24.0))
            .bg(accent_subtle)
            .child(
                StackPanel::vertical()
                    .spacing(px(12.0))
                    .child(TextBlock::subtitle("Explore WinUI 3 controls & Fluent Design"))
                    .child(
                        TextBlock::body(format!(
                            "Browse {} WinUI 3 controls and 9 Fluent Design System guidance topics rendered natively with GPUI.",
                            control_count()
                        ))
                        .wrap(true),
                    )
                    .child(
                        WrapPanel::new()
                            .horizontal_spacing(px(8.0))
                            .vertical_spacing(px(8.0))
                            .child(
                                Button::new("home-browse-all")
                                    .accent()
                                    .leading_icon(IconName::AllApps)
                                    .label("Browse all controls")
                                    .accessibility_id("gallery.home.browse-all")
                                    .on_click(move |_, window, cx| {
                                        ctx_all.navigate_to(GalleryRoute::AllControls, window, cx);
                                    }),
                            )
                            .child(
                                Button::new("home-design-guidance")
                                    .leading_icon(IconName::Design)
                                    .label("Design guidance")
                                    .accessibility_id("gallery.home.design-guidance")
                                    .on_click(move |_, window, cx| {
                                        ctx_design.navigate_to(
                                            GalleryRoute::DesignGuidance,
                                            window,
                                            cx,
                                        );
                                    }),
                            )
                            .child(
                                Button::new("home-settings")
                                    .subtle()
                                    .leading_icon(IconName::Settings)
                                    .label("Appearance & Settings")
                                    .accessibility_id("gallery.home.settings")
                                    .on_click(move |_, window, cx| {
                                        ctx_settings.navigate_to(
                                            GalleryRoute::Settings,
                                            window,
                                            cx,
                                        );
                                    }),
                            ),
                    ),
            );

        let featured_tiles = featured_catalog_items()
            .into_iter()
            .map(|item| render_catalog_tile("home-featured", item, &self.page_ctx, cx));

        let new_tiles = new_catalog_items()
            .into_iter()
            .take(8)
            .map(|item| render_catalog_tile("home-new", item, &self.page_ctx, cx));

        StackPanel::vertical()
            .spacing(px(20.0))
            .w_full()
            .child(hero)
            .child(
                StackPanel::vertical()
                    .spacing(px(10.0))
                    .child(TextBlock::subtitle("Featured"))
                    .child(
                        WrapPanel::new()
                            .horizontal_spacing(px(12.0))
                            .vertical_spacing(px(12.0))
                            .children(featured_tiles),
                    ),
            )
            .child(
                StackPanel::vertical()
                    .spacing(px(10.0))
                    .child(TextBlock::subtitle("Recently added"))
                    .child(
                        WrapPanel::new()
                            .horizontal_spacing(px(12.0))
                            .vertical_spacing(px(12.0))
                            .children(new_tiles),
                    ),
            )
    }
}

struct AllControlsOverviewPage {
    page_ctx: PageContext,
}

impl Render for AllControlsOverviewPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut sections = StackPanel::vertical().spacing(px(20.0)).w_full();
        for &category in GalleryCategory::CONTROL_CATEGORIES {
            let items = items_in_category(category);
            if items.is_empty() {
                continue;
            }
            let tiles = items
                .into_iter()
                .map(|item| render_catalog_tile("all-controls", item, &self.page_ctx, cx));
            sections = sections.child(
                StackPanel::vertical()
                    .spacing(px(10.0))
                    .child(TextBlock::subtitle(category.title()))
                    .child(
                        WrapPanel::new()
                            .horizontal_spacing(px(12.0))
                            .vertical_spacing(px(12.0))
                            .children(tiles),
                    ),
            );
        }
        sections
    }
}

struct DesignGuidancePlaceholderPage {
    topic: Option<DesignTopic>,
    page_ctx: PageContext,
    embedded: Option<AnyView>,
}

impl Render for DesignGuidancePlaceholderPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(topic) = self.topic {
            let snippet = format!(
                "use gpui_winui::{{WinUiTheme, current_winui_theme}};\n\
                 // Design Guidance: {}\n\
                 let theme = current_winui_theme(window, cx);",
                topic.title()
            );
            let ctx_nav = self.page_ctx.clone();
            let related = DesignTopic::ALL
                .iter()
                .copied()
                .filter(|other| *other != topic)
                .take(4)
                .map(|other| RelatedControl::new(other.id(), other.title()));

            return StackPanel::vertical()
                .spacing(px(16.0))
                .w_full()
                .child(
                    ControlExample::new(
                        SharedString::from(format!("design-topic-{}", topic.id())),
                        format!("{} overview", topic.title()),
                    )
                    .description(topic.subtitle())
                    .doc_url(topic.doc_url())
                    .source_code(snippet)
                    .related_controls(related)
                    .on_related_click(move |target, window, cx| {
                        if let Some(route) = GalleryRoute::from_key(target) {
                            ctx_nav.navigate_to(route, window, cx);
                        }
                    })
                    .preview(
                        div()
                            .flex_row_dir(cx)
                            .items_center()
                            .gap(px(12.0))
                            .child(
                                Icon::new(topic.icon())
                                    .size(px(24.0))
                                    .color_spec(ColorRole::AccentTextFillPrimary),
                            )
                            .child(TextBlock::body(topic.subtitle()).wrap(true)),
                    ),
                )
                .into_any_element();
        }

        let tiles = design_guidance_items()
            .map(|item| render_catalog_tile("design-overview", item, &self.page_ctx, cx));

        StackPanel::vertical()
            .spacing(px(20.0))
            .w_full()
            .child(
                WrapPanel::new()
                    .horizontal_spacing(px(12.0))
                    .vertical_spacing(px(12.0))
                    .children(tiles),
            )
            .children(self.embedded.clone())
            .into_any_element()
    }
}

struct SettingsPlaceholderPage {
    page_ctx: PageContext,
}

impl Render for SettingsPlaceholderPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.page_ctx.app_state.read(cx).clone();
        let app_state = self.page_ctx.app_state.clone();

        let theme_buttons = {
            let modes = [
                ("Light", ThemeMode::Light, "light"),
                ("Dark", ThemeMode::Dark, "dark"),
                ("High Contrast", ThemeMode::HighContrast, "hc"),
            ];
            let mut row = WrapPanel::new()
                .horizontal_spacing(px(6.0))
                .vertical_spacing(px(6.0));
            for (label, mode, slug) in modes {
                let entity = app_state.clone();
                let mut btn = Button::new(SharedString::from(format!("settings-mode-{slug}")))
                    .label(label)
                    .accessibility_id(format!("gallery.settings.theme.{slug}"))
                    .on_click(move |_, _, cx| {
                        entity.update(cx, |s, cx| {
                            s.set_mode(mode);
                            s.apply(cx);
                            cx.notify();
                        });
                    });
                if state.mode == mode {
                    btn = btn.accent();
                }
                row = row.child(btn);
            }
            row
        };

        let accent_buttons = {
            let mut row = WrapPanel::new()
                .horizontal_spacing(px(6.0))
                .vertical_spacing(px(6.0));
            for &(preset, label) in AccentPreset::PRESETS {
                let entity = app_state.clone();
                let slug = label.to_ascii_lowercase();
                let mut btn = Button::new(SharedString::from(format!("settings-accent-{slug}")))
                    .label(label)
                    .accessibility_id(format!("gallery.settings.accent.{slug}"))
                    .on_click(move |_, _, cx| {
                        entity.update(cx, |s, cx| {
                            s.set_accent_preset(preset);
                            s.apply(cx);
                            cx.notify();
                        });
                    });
                if state.accent_preset == preset {
                    btn = btn.accent();
                }
                row = row.child(btn);
            }
            row
        };

        let backdrop_buttons = {
            let options = [
                ("Mica", MaterialBackdrop::Mica, "mica"),
                ("MicaAlt", MaterialBackdrop::MicaAlt, "mica-alt"),
                ("Acrylic", MaterialBackdrop::Acrylic, "acrylic"),
                ("Solid", MaterialBackdrop::Solid, "solid"),
            ];
            let mut row = WrapPanel::new()
                .horizontal_spacing(px(6.0))
                .vertical_spacing(px(6.0));
            for (label, backdrop, slug) in options {
                let entity = app_state.clone();
                let mut btn = Button::new(SharedString::from(format!("settings-backdrop-{slug}")))
                    .label(label)
                    .accessibility_id(format!("gallery.settings.backdrop.{slug}"))
                    .on_click(move |_, _, cx| {
                        entity.update(cx, |s, cx| {
                            s.set_backdrop(backdrop);
                            s.apply(cx);
                            cx.notify();
                        });
                    });
                if state.backdrop == backdrop {
                    btn = btn.accent();
                }
                row = row.child(btn);
            }
            row
        };

        let density_entity = app_state.clone();
        let rtl_entity = app_state.clone();
        let motion_entity = app_state.clone();
        let sound_entity = app_state.clone();

        StackPanel::vertical()
            .spacing(px(8.0))
            .w_full()
            .child(
                SettingsCard::new("settings-card-theme", "App theme")
                    .header_icon(IconName::DarkTheme)
                    .description(
                        "Switch live between Windows 11 Light, Dark, and High Contrast modes.",
                    )
                    .accessibility_id("gallery.settings.card.theme")
                    .content(theme_buttons),
            )
            .child(
                SettingsCard::new("settings-card-accent", "Accent color")
                    .header_icon(IconName::Color)
                    .description("Select a curated Fluent accent ramp applied across all controls.")
                    .accessibility_id("gallery.settings.card.accent")
                    .content(accent_buttons),
            )
            .child(
                SettingsCard::new("settings-card-backdrop", "Window backdrop")
                    .header_icon(IconName::Layers)
                    .description("Choose Mica, MicaAlt, Acrylic, or Solid window material.")
                    .accessibility_id("gallery.settings.card.backdrop")
                    .content(backdrop_buttons),
            )
            .child(
                SettingsCard::new("settings-card-density", "Compact density")
                    .header_icon(IconName::Layout)
                    .description(
                        "Toggle between Standard (32 epx) and Compact (24 epx) control sizing.",
                    )
                    .accessibility_id("gallery.settings.card.density")
                    .content(
                        ToggleSwitch::new("settings-toggle-density")
                            .checked(state.density == Density::Compact)
                            .on_content("Compact")
                            .off_content("Standard")
                            .accessibility_label("Toggle Compact Density")
                            .accessibility_id("gallery.settings.toggle.density")
                            .on_change(move |compact, _, _, cx| {
                                density_entity.update(cx, |s, cx| {
                                    s.set_density(if compact {
                                        Density::Compact
                                    } else {
                                        Density::Standard
                                    });
                                    s.apply(cx);
                                    cx.notify();
                                });
                            }),
                    ),
            )
            .child(
                SettingsCard::new("settings-card-rtl", "Right-to-left layout")
                    .header_icon(IconName::AlignRight)
                    .description(
                        "Mirror logical layout direction, chevrons, and slide transitions.",
                    )
                    .accessibility_id("gallery.settings.card.rtl")
                    .content(
                        ToggleSwitch::new("settings-toggle-rtl")
                            .checked(state.direction == Direction::Rtl)
                            .on_content("RTL")
                            .off_content("LTR")
                            .accessibility_label("Toggle Right to Left Layout")
                            .accessibility_id("gallery.settings.toggle.rtl")
                            .on_change(move |rtl, _, _, cx| {
                                rtl_entity.update(cx, |s, cx| {
                                    s.set_direction(if rtl {
                                        Direction::Rtl
                                    } else {
                                        Direction::Ltr
                                    });
                                    s.apply(cx);
                                    cx.notify();
                                });
                            }),
                    ),
            )
            .child(
                SettingsCard::new("settings-card-motion", "Reduce motion")
                    .header_icon(IconName::Animation)
                    .description(
                        "Collapse page transitions and control animations to instant updates.",
                    )
                    .accessibility_id("gallery.settings.card.motion")
                    .content(
                        ToggleSwitch::new("settings-toggle-motion")
                            .checked(state.is_reduced_motion())
                            .on_content("Reduced")
                            .off_content("Full")
                            .accessibility_label("Toggle Reduce Motion")
                            .accessibility_id("gallery.settings.toggle.motion")
                            .on_change(move |reduced, _, _, cx| {
                                motion_entity.update(cx, |s, cx| {
                                    s.set_reduce_motion(if reduced {
                                        ReduceMotionPreference::Reduce
                                    } else {
                                        ReduceMotionPreference::Allow
                                    });
                                    s.apply(cx);
                                    cx.notify();
                                });
                            }),
                    ),
            )
            .child(
                SettingsCard::new("settings-card-sound", "UI sound effects")
                    .header_icon(IconName::Volume)
                    .description("Enable opt-in Fluent ElementSoundPlayer feedback on desktop.")
                    .accessibility_id("gallery.settings.card.sound")
                    .content(
                        ToggleSwitch::new("settings-toggle-sound")
                            .checked(state.sound.state == ElementSoundPlayerState::On)
                            .accessibility_label("Toggle UI Sound Effects")
                            .accessibility_id("gallery.settings.toggle.sound")
                            .on_change(move |enabled, _, _, cx| {
                                sound_entity.update(cx, |s, cx| {
                                    let next = s.sound.with_state(if enabled {
                                        ElementSoundPlayerState::On
                                    } else {
                                        ElementSoundPlayerState::Off
                                    });
                                    s.set_sound(next);
                                    s.apply(cx);
                                    cx.notify();
                                });
                            }),
                    ),
            )
    }
}

struct CategoryShowcasePage {
    category: GalleryCategory,
    page_ctx: PageContext,
    embedded_story: Option<AnyView>,
}

impl Render for CategoryShowcasePage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let items = items_in_category(self.category);
        let tiles = items
            .into_iter()
            .map(|item| render_catalog_tile("category", item, &self.page_ctx, cx));

        StackPanel::vertical()
            .spacing(px(20.0))
            .w_full()
            .child(
                WrapPanel::new()
                    .horizontal_spacing(px(12.0))
                    .vertical_spacing(px(12.0))
                    .children(tiles),
            )
            .children(self.embedded_story.clone())
    }
}

struct ControlDetailPage {
    item: Option<&'static CatalogItem>,
    page_ctx: PageContext,
    embedded_story: Option<AnyView>,
}

impl Render for ControlDetailPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(item) = self.item else {
            return TextBlock::body("Requested control was not found in the catalog.")
                .into_any_element();
        };

        let related = items_in_category(item.category)
            .into_iter()
            .filter(|other| other.id != item.id)
            .take(5)
            .map(|other| RelatedControl::new(other.id, other.title));

        let ctx_nav = self.page_ctx.clone();
        let snippet = format!(
            "use gpui_winui::*;\n\
             // {} ({})\n\
             // Docs: {}",
            item.title,
            item.category.title(),
            item.doc_url
        );

        let example = ControlExample::new(
            SharedString::from(format!("control-detail-{}", item.id)),
            format!("{} overview", item.title),
        )
        .description(item.subtitle)
        .doc_url(item.doc_url)
        .source_code(snippet)
        .related_controls(related)
        .on_related_click(move |target, window, cx| {
            if let Some(route) = GalleryRoute::from_key(target) {
                ctx_nav.navigate_to(route, window, cx);
            }
        })
        .preview(
            div()
                .flex_row_dir(cx)
                .items_center()
                .gap(px(12.0))
                .child(
                    Icon::new(item.icon)
                        .size(px(24.0))
                        .color_spec(ColorRole::AccentTextFillPrimary),
                )
                .child(
                    StackPanel::vertical()
                        .spacing(px(4.0))
                        .child(TextBlock::body_strong(item.title))
                        .child(TextBlock::caption(item.subtitle).wrap(true)),
                ),
        );

        StackPanel::vertical()
            .spacing(px(20.0))
            .w_full()
            .child(example)
            .children(self.embedded_story.clone())
            .into_any_element()
    }
}
