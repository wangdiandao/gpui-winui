//! Complete WinUI 3 control and Design Guidance catalog for the Gallery shell, search, and tiles.
//!
//! Covers every control family implemented in `gpui-winui` (excluding WebView2) plus all nine
//! Fluent Design System guidance topics, with official Microsoft Learn documentation URLs and
//! search metadata.

use gpui_winui::IconName;

use crate::pages::GalleryRoute;

/// The 9 official WinUI 3 / Fluent Design System guidance topics.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DesignTopic {
    /// Semantic color roles, Light/Dark/High Contrast themes, and 7-step accent ramp.
    Color,
    /// Windows Type Ramp (9 roles), Segoe UI Variable optical sizing, and TextScale.
    Typography,
    /// Fluent UI System Icons (`IconName` Regular/Filled), `Symbol`, and `SegoeGlyph`.
    Icons,
    /// Corner radius hierarchy (`Control`, `Overlay`, `None`, `Pill`) and nested corner math.
    Geometry,
    /// 4/8 epx spacing grid, responsive width breakpoints (`641` / `1008 epx`), and Density.
    Spacing,
    /// Window backdrops (`Mica`, `MicaAlt`, `Acrylic`, `Solid`), Smoke scrim, and fallbacks.
    Materials,
    /// Motion durations, cubic Bézier easing, springs, page/theme transitions, and ReduceMotion.
    Motion,
    /// Elevation Z-tiers, directional elevation borders, and shadow layers.
    Elevation,
    /// Focus visuals, High Contrast palettes, Windows UIA / AccessKit semantics, and text scaling.
    Accessibility,
}

impl DesignTopic {
    /// All nine Design Guidance topics in WinUI-Gallery navigation order.
    pub const ALL: &'static [Self] = &[
        Self::Color,
        Self::Typography,
        Self::Icons,
        Self::Geometry,
        Self::Spacing,
        Self::Materials,
        Self::Motion,
        Self::Elevation,
        Self::Accessibility,
    ];

    /// Stable lowercase route and navigation identifier (e.g. `"design-color"`).
    pub const fn id(self) -> &'static str {
        match self {
            Self::Color => "design-color",
            Self::Typography => "design-typography",
            Self::Icons => "design-icons",
            Self::Geometry => "design-geometry",
            Self::Spacing => "design-spacing",
            Self::Materials => "design-materials",
            Self::Motion => "design-motion",
            Self::Elevation => "design-elevation",
            Self::Accessibility => "design-accessibility",
        }
    }

    /// Human-readable title shown in the navigation pane and page header.
    pub const fn title(self) -> &'static str {
        match self {
            Self::Color => "Color",
            Self::Typography => "Typography",
            Self::Icons => "Icons",
            Self::Geometry => "Geometry",
            Self::Spacing => "Spacing",
            Self::Materials => "Materials",
            Self::Motion => "Motion",
            Self::Elevation => "Elevation",
            Self::Accessibility => "Accessibility",
        }
    }

    /// Concise summary shown on tiles and page headers.
    pub const fn subtitle(self) -> &'static str {
        match self {
            Self::Color => {
                "Semantic color roles, Light/Dark/High Contrast themes, and 7-step accent ramps."
            }
            Self::Typography => {
                "Windows 11 Type Ramp (Caption to Display), optical font sizing, and text scaling."
            }
            Self::Icons => {
                "Searchable Fluent UI System Icons (Regular & Filled), Symbol, and Segoe Fluent glyphs."
            }
            Self::Geometry => {
                "Control and Overlay corner radii, rounded pills, and nested corner alignment."
            }
            Self::Spacing => {
                "4/8 epx spacing rhythm, responsive width breakpoints (641 / 1008 epx), and Standard vs Compact density."
            }
            Self::Materials => {
                "Mica, MicaAlt, Desktop & In-App Acrylic, Smoke scrims, and solid fallback behavior."
            }
            Self::Motion => {
                "Fluent durations, cubic Bézier easing, springs, page & theme transitions, and ReduceMotion."
            }
            Self::Elevation => {
                "Elevation Z-tiers, directional ControlElevationBorder strokes, and shadow layers."
            }
            Self::Accessibility => {
                "Two-layer keyboard focus visuals, High Contrast palettes, UIA roles, and text scale."
            }
        }
    }

    /// Built-in Fluent icon representing this topic.
    pub const fn icon(self) -> IconName {
        match self {
            Self::Color => IconName::Color,
            Self::Typography => IconName::Font,
            Self::Icons => IconName::Sparkle,
            Self::Geometry => IconName::Layout,
            Self::Spacing => IconName::AlignCenter,
            Self::Materials => IconName::Layers,
            Self::Motion => IconName::Animation,
            Self::Elevation => IconName::Layers,
            Self::Accessibility => IconName::Accessibility,
        }
    }

    /// Official Microsoft Learn documentation URL for this topic.
    pub const fn doc_url(self) -> &'static str {
        match self {
            Self::Color => "https://learn.microsoft.com/en-us/windows/apps/design/style/color",
            Self::Typography => {
                "https://learn.microsoft.com/en-us/windows/apps/design/style/typography"
            }
            Self::Icons => "https://learn.microsoft.com/en-us/windows/apps/design/style/icons",
            Self::Geometry => {
                "https://learn.microsoft.com/en-us/windows/apps/design/style/rounded-corner"
            }
            Self::Spacing => {
                "https://learn.microsoft.com/en-us/windows/apps/design/layout/alignment-margin-padding"
            }
            Self::Materials => "https://learn.microsoft.com/en-us/windows/apps/design/style/mica",
            Self::Motion => {
                "https://learn.microsoft.com/en-us/windows/apps/design/motion/timing-and-easing"
            }
            Self::Elevation => {
                "https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/layering"
            }
            Self::Accessibility => {
                "https://learn.microsoft.com/en-us/windows/apps/design/accessibility/accessibility-overview"
            }
        }
    }

    /// Looks up a [`DesignTopic`] from its canonical ID or short slug (`"color"` or `"design-color"`).
    pub fn from_key(key: &str) -> Option<Self> {
        let normalized = key.strip_prefix("design-").unwrap_or(key);
        match normalized.to_ascii_lowercase().as_str() {
            "color" | "colors" => Some(Self::Color),
            "typography" | "type" => Some(Self::Typography),
            "icons" | "iconography" => Some(Self::Icons),
            "geometry" | "corners" => Some(Self::Geometry),
            "spacing" | "density" => Some(Self::Spacing),
            "materials" | "material" | "backdrops" | "mica" | "acrylic" => Some(Self::Materials),
            "motion" | "animation" => Some(Self::Motion),
            "elevation" | "shadows" => Some(Self::Elevation),
            "accessibility" | "a11y" => Some(Self::Accessibility),
            _ => None,
        }
    }
}

/// Top-level WinUI-Gallery control and guidance categories.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GalleryCategory {
    /// Fluent Design System guidance (9 topics).
    DesignGuidance,
    /// Buttons, checkboxes, sliders, switches, pickers, and selection inputs.
    BasicInput,
    /// Virtualized lists, grids, trees, data tables, and collection views.
    Collections,
    /// Calendar and date/time pickers.
    DateAndTime,
    /// Modal dialogs, flyouts, context menus, and teaching tips.
    DialogsAndFlyouts,
    /// Panels, cards, dividers, expanders, split views, and responsive containers.
    Layout,
    /// Icons, images, animated visuals, media playback controls, and UI sound.
    Media,
    /// Command bars, app bar buttons, menu bars, and command flyouts.
    MenusAndToolbars,
    /// Connected animations, parallax, page transitions, and theme transitions.
    Motion,
    /// NavigationView, BreadcrumbBar, TabView, Pivot, and SelectorBar.
    Navigation,
    /// ScrollView, ScrollViewer, ScrollBar, and AnnotatedScrollBar.
    Scrolling,
    /// InfoBar, InfoBadge, Progress controls, PersonPicture, and ToolTip.
    StatusAndInfo,
    /// TextBlock, TextBox, RichEditBox, PasswordBox, NumberBox, AutoSuggestBox, and Markdown.
    Text,
    /// TitleBar, CaptionButtons, SettingsCard, SettingsExpander, and ThemeScope.
    WindowingAndSettings,
}

impl GalleryCategory {
    /// All control categories shown in the left navigation pane (excluding [`Self::DesignGuidance`],
    /// which is rendered as its own hierarchical top-level group).
    pub const CONTROL_CATEGORIES: &'static [Self] = &[
        Self::BasicInput,
        Self::Collections,
        Self::DateAndTime,
        Self::DialogsAndFlyouts,
        Self::Layout,
        Self::Media,
        Self::MenusAndToolbars,
        Self::Motion,
        Self::Navigation,
        Self::Scrolling,
        Self::StatusAndInfo,
        Self::Text,
        Self::WindowingAndSettings,
    ];

    /// Stable lowercase kebab-case identifier used as the `NavigationView` item key and route slug.
    pub const fn id(self) -> &'static str {
        match self {
            Self::DesignGuidance => "design-guidance",
            Self::BasicInput => "basic-input",
            Self::Collections => "collections",
            Self::DateAndTime => "date-time",
            Self::DialogsAndFlyouts => "dialogs-flyouts",
            Self::Layout => "layout",
            Self::Media => "media",
            Self::MenusAndToolbars => "menus-toolbars",
            Self::Motion => "motion",
            Self::Navigation => "navigation",
            Self::Scrolling => "scrolling",
            Self::StatusAndInfo => "status-info",
            Self::Text => "text",
            Self::WindowingAndSettings => "windowing-settings",
        }
    }

    /// WinUI-Gallery display title for this category.
    pub const fn title(self) -> &'static str {
        match self {
            Self::DesignGuidance => "Design guidance",
            Self::BasicInput => "Basic input",
            Self::Collections => "Collections",
            Self::DateAndTime => "Date & time",
            Self::DialogsAndFlyouts => "Dialogs & flyouts",
            Self::Layout => "Layout",
            Self::Media => "Media",
            Self::MenusAndToolbars => "Menus & toolbars",
            Self::Motion => "Motion",
            Self::Navigation => "Navigation",
            Self::Scrolling => "Scrolling",
            Self::StatusAndInfo => "Status & info",
            Self::Text => "Text",
            Self::WindowingAndSettings => "Windowing & Settings",
        }
    }

    /// Short description shown beneath the category page title.
    pub const fn description(self) -> &'static str {
        match self {
            Self::DesignGuidance => {
                "Core Fluent Design System foundations: color, typography, icons, geometry, spacing, materials, motion, elevation, and accessibility."
            }
            Self::BasicInput => {
                "Buttons, toggles, checkboxes, radio groups, combo boxes, sliders, ratings, and color pickers."
            }
            Self::Collections => {
                "Virtualized lists, grids, trees, data tables, semantic zoom, flip views, and pull-to-refresh."
            }
            Self::DateAndTime => {
                "Calendar views, calendar date pickers, date pickers, and 12h/24h time pickers."
            }
            Self::DialogsAndFlyouts => {
                "Modal ContentDialogs, anchored Flyouts, cascading MenuFlyouts, and contextual TeachingTips."
            }
            Self::Layout => {
                "WinUI 3 layout panels, responsive TwoPaneView, cards, borders, expanders, split views, and surfaces."
            }
            Self::Media => {
                "Fluent icon elements, images, animated icons & visual players, media transport controls, and UI audio."
            }
            Self::MenusAndToolbars => {
                "Top-level MenuBars, overflow-aware CommandBars, AppBarButtons, and contextual CommandBarFlyouts."
            }
            Self::Motion => {
                "Connected animations, parallax scrolling, page navigation transitions, and XAML theme transitions."
            }
            Self::Navigation => {
                "Adaptive NavigationView, BreadcrumbBar trails, TabView strips, Pivot, and SelectorBar."
            }
            Self::Scrolling => {
                "ScrollView with snap points and zoom, ScrollViewer, ScrollBar, and AnnotatedScrollBar."
            }
            Self::StatusAndInfo => {
                "InfoBar banners, InfoBadge indicators, PersonPicture avatars, progress indicators, and ToolTips."
            }
            Self::Text => {
                "Type-ramp TextBlock, TextBox, PasswordBox, NumberBox, AutoSuggestBox, RichEditBox, RichTextBlock, and MarkdownView."
            }
            Self::WindowingAndSettings => {
                "Custom TitleBar chrome, Windows 11 CaptionButtons, SettingsCard, SettingsExpander, and ThemeScope."
            }
        }
    }

    /// Built-in Fluent icon shown for this category in `NavigationView`.
    pub const fn icon(self) -> IconName {
        match self {
            Self::DesignGuidance => IconName::Design,
            Self::BasicInput => IconName::CheckmarkCircle,
            Self::Collections => IconName::List,
            Self::DateAndTime => IconName::Calendar,
            Self::DialogsAndFlyouts => IconName::Chat,
            Self::Layout => IconName::Layout,
            Self::Media => IconName::Play,
            Self::MenusAndToolbars => IconName::MoreHorizontal,
            Self::Motion => IconName::Animation,
            Self::Navigation => IconName::Navigation,
            Self::Scrolling => IconName::Sort,
            Self::StatusAndInfo => IconName::Info,
            Self::Text => IconName::Edit,
            Self::WindowingAndSettings => IconName::Window,
        }
    }

    /// Official Microsoft Learn overview URL for this category.
    pub const fn doc_url(self) -> &'static str {
        match self {
            Self::DesignGuidance => "https://learn.microsoft.com/en-us/windows/apps/design/",
            Self::BasicInput => {
                "https://learn.microsoft.com/en-us/windows/apps/design/controls/buttons"
            }
            Self::Collections => {
                "https://learn.microsoft.com/en-us/windows/apps/design/controls/lists"
            }
            Self::DateAndTime => {
                "https://learn.microsoft.com/en-us/windows/apps/design/controls/date-and-time"
            }
            Self::DialogsAndFlyouts => {
                "https://learn.microsoft.com/en-us/windows/apps/design/controls/dialogs-and-flyouts/"
            }
            Self::Layout => {
                "https://learn.microsoft.com/en-us/windows/apps/design/layout/layout-panels"
            }
            Self::Media => {
                "https://learn.microsoft.com/en-us/windows/apps/design/controls/media-playback"
            }
            Self::MenusAndToolbars => {
                "https://learn.microsoft.com/en-us/windows/apps/design/controls/menus"
            }
            Self::Motion => {
                "https://learn.microsoft.com/en-us/windows/apps/design/motion/timing-and-easing"
            }
            Self::Navigation => {
                "https://learn.microsoft.com/en-us/windows/apps/design/controls/navigationview"
            }
            Self::Scrolling => {
                "https://learn.microsoft.com/en-us/windows/apps/design/controls/scroll-controls"
            }
            Self::StatusAndInfo => {
                "https://learn.microsoft.com/en-us/windows/apps/design/controls/infobar"
            }
            Self::Text => {
                "https://learn.microsoft.com/en-us/windows/apps/design/controls/text-controls"
            }
            Self::WindowingAndSettings => {
                "https://learn.microsoft.com/en-us/windows/apps/design/basics/titlebar-design"
            }
        }
    }

    /// Backing story ID in `crate::stories` currently hosting interactive demos for this category.
    pub const fn default_story_id(self) -> Option<&'static str> {
        match self {
            Self::DesignGuidance => Some("overview"),
            Self::BasicInput => Some("basic-input"),
            Self::Collections => Some("collections"),
            Self::DateAndTime => Some("date-time"),
            Self::DialogsAndFlyouts => Some("overlays"),
            Self::Layout => Some("surfaces-feedback"),
            Self::Media => Some("surfaces-feedback"),
            Self::MenusAndToolbars => Some("menus-toolbars"),
            Self::Motion => Some("overview"),
            Self::Navigation => Some("navigation"),
            Self::Scrolling => Some("surfaces-feedback"),
            Self::StatusAndInfo => Some("surfaces-feedback"),
            Self::Text => Some("text-inputs"),
            Self::WindowingAndSettings => Some("window-chrome"),
        }
    }

    /// Parses a category key (including legacy story aliases).
    pub fn from_key(key: &str) -> Option<Self> {
        match key.to_ascii_lowercase().as_str() {
            "design-guidance" => Some(Self::DesignGuidance),
            "basic-input" => Some(Self::BasicInput),
            "collections" => Some(Self::Collections),
            "date-time" => Some(Self::DateAndTime),
            "dialogs-flyouts" | "overlays" => Some(Self::DialogsAndFlyouts),
            "layout" => Some(Self::Layout),
            "media" => Some(Self::Media),
            "menus-toolbars" => Some(Self::MenusAndToolbars),
            "motion" => Some(Self::Motion),
            "navigation" => Some(Self::Navigation),
            "scrolling" => Some(Self::Scrolling),
            "status-info" | "surfaces-feedback" => Some(Self::StatusAndInfo),
            "text" | "text-inputs" => Some(Self::Text),
            "windowing-settings" | "window-chrome" => Some(Self::WindowingAndSettings),
            _ => None,
        }
    }
}

/// Structured metadata for a single WinUI 3 control or Design Guidance topic in the Gallery catalog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CatalogItem {
    /// Stable lowercase kebab-case identifier (e.g. `"button"`, `"design-color"`).
    pub id: &'static str,
    /// Display title shown in cards, breadcrumbs, search suggestions, and page headers.
    pub title: &'static str,
    /// Concise summary shown on tiles and below the page title.
    pub subtitle: &'static str,
    /// Top-level WinUI-Gallery category this item belongs to.
    pub category: GalleryCategory,
    /// Built-in Fluent icon representing this item.
    pub icon: IconName,
    /// Official Microsoft Learn WinUI 3 documentation URL.
    pub doc_url: &'static str,
    /// Highlights newly implemented controls with a `"New"` badge.
    pub is_new: bool,
    /// Highlights recently upgraded controls with an `"Updated"` badge.
    pub is_updated: bool,
    /// Additional search keywords matched alongside `id`, `title`, `subtitle`, and category.
    pub keywords: &'static [&'static str],
    /// Navigation route opened when selecting this item.
    pub route: GalleryRoute,
    /// Backing story ID in `crate::stories` when this item has an interactive story view.
    pub story_id: Option<&'static str>,
}

const fn design_item(
    topic: DesignTopic,
    keywords: &'static [&'static str],
    is_new: bool,
) -> CatalogItem {
    CatalogItem {
        id: topic.id(),
        title: topic.title(),
        subtitle: topic.subtitle(),
        category: GalleryCategory::DesignGuidance,
        icon: topic.icon(),
        doc_url: topic.doc_url(),
        is_new,
        is_updated: false,
        keywords,
        route: GalleryRoute::DesignTopic(topic),
        story_id: Some("overview"),
    }
}

#[allow(clippy::too_many_arguments)]
const fn control_item(
    id: &'static str,
    title: &'static str,
    subtitle: &'static str,
    category: GalleryCategory,
    icon: IconName,
    doc_url: &'static str,
    is_new: bool,
    is_updated: bool,
    keywords: &'static [&'static str],
    story_id: Option<&'static str>,
) -> CatalogItem {
    CatalogItem {
        id,
        title,
        subtitle,
        category,
        icon,
        doc_url,
        is_new,
        is_updated,
        keywords,
        route: GalleryRoute::Control(id),
        story_id,
    }
}

/// Complete WinUI 3 Gallery catalog: all 9 Design Guidance topics and every `gpui-winui` control
/// (excluding WebView2).
pub const CATALOG: &[CatalogItem] = &[
    // --- Design guidance (9 topics) ---
    design_item(
        DesignTopic::Color,
        &[
            "palette",
            "theme",
            "accent",
            "light",
            "dark",
            "high contrast",
            "tokens",
        ],
        false,
    ),
    design_item(
        DesignTopic::Typography,
        &[
            "font",
            "type ramp",
            "segoe",
            "text scale",
            "caption",
            "display",
            "title",
        ],
        false,
    ),
    design_item(
        DesignTopic::Icons,
        &[
            "fluent icons",
            "glyph",
            "segoe",
            "symbol",
            "svg",
            "filled",
            "regular",
        ],
        true,
    ),
    design_item(
        DesignTopic::Geometry,
        &["corner radius", "rounded", "pill", "overlay", "shape"],
        false,
    ),
    design_item(
        DesignTopic::Spacing,
        &[
            "grid",
            "4px",
            "8px",
            "breakpoints",
            "compact",
            "standard",
            "density",
            "margin",
        ],
        false,
    ),
    design_item(
        DesignTopic::Materials,
        &[
            "mica",
            "mica alt",
            "acrylic",
            "smoke",
            "backdrop",
            "transparency",
            "dwm",
        ],
        false,
    ),
    design_item(
        DesignTopic::Motion,
        &[
            "animation",
            "easing",
            "bezier",
            "spring",
            "duration",
            "reduced motion",
        ],
        true,
    ),
    design_item(
        DesignTopic::Elevation,
        &["shadow", "z-index", "depth", "elevation border", "layering"],
        false,
    ),
    design_item(
        DesignTopic::Accessibility,
        &[
            "a11y",
            "focus visual",
            "uia",
            "accesskit",
            "high contrast",
            "keyboard",
            "rtl",
        ],
        false,
    ),
    // --- Basic input ---
    control_item(
        "button",
        "Button",
        "A control that responds to user click or keyboard activation in Standard, Accent, and Subtle styles.",
        GalleryCategory::BasicInput,
        IconName::Sparkle,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/buttons",
        false,
        true,
        &["push", "click", "action", "accent", "subtle", "loading"],
        Some("basic-input"),
    ),
    control_item(
        "drop-down-button",
        "DropDownButton",
        "A button with a chevron indicator that opens a contextual MenuFlyout.",
        GalleryCategory::BasicInput,
        IconName::ChevronDown,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/buttons#create-a-drop-down-button",
        false,
        false,
        &["dropdown", "chevron", "menu", "flyout"],
        Some("basic-input"),
    ),
    control_item(
        "hyperlink-button",
        "HyperlinkButton",
        "An accent-colored link button that navigates to a URI or route.",
        GalleryCategory::BasicInput,
        IconName::Link,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/hyperlinks",
        false,
        false,
        &["link", "url", "href", "navigate"],
        Some("basic-input"),
    ),
    control_item(
        "repeat-button",
        "RepeatButton",
        "A button that repeatedly raises click events while pressed and held.",
        GalleryCategory::BasicInput,
        IconName::Refresh,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/buttons#create-a-repeat-button",
        false,
        false,
        &["hold", "repeat", "increment", "step"],
        Some("basic-input"),
    ),
    control_item(
        "toggle-button",
        "ToggleButton",
        "A button that switches between unchecked Standard and checked Accent states.",
        GalleryCategory::BasicInput,
        IconName::Pin,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/buttons#create-a-toggle-button",
        false,
        false,
        &["toggle", "checked", "binary", "state"],
        Some("basic-input"),
    ),
    control_item(
        "split-button",
        "SplitButton",
        "A dual-part button pairing a primary action with a secondary dropdown flyout.",
        GalleryCategory::BasicInput,
        IconName::MoreHorizontal,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/buttons#create-a-split-button",
        false,
        false,
        &["split", "primary", "secondary", "flyout"],
        Some("basic-input"),
    ),
    control_item(
        "toggle-split-button",
        "ToggleSplitButton",
        "A split button whose primary segment toggles on and off alongside a flyout trigger.",
        GalleryCategory::BasicInput,
        IconName::Pin,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/buttons#create-a-toggle-split-button",
        false,
        false,
        &["toggle", "split", "flyout"],
        Some("basic-input"),
    ),
    control_item(
        "check-box",
        "CheckBox",
        "A binary or tri-state (indeterminate) selection control.",
        GalleryCategory::BasicInput,
        IconName::CheckmarkCircle,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/checkbox",
        false,
        false,
        &["checkbox", "checked", "indeterminate", "tri-state"],
        Some("basic-input"),
    ),
    control_item(
        "combo-box",
        "ComboBox",
        "A drop-down list letting users pick one option from a popup menu.",
        GalleryCategory::BasicInput,
        IconName::ChevronDown,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/combo-box",
        false,
        false,
        &["combobox", "select", "dropdown", "picker"],
        Some("basic-input"),
    ),
    control_item(
        "radio-button",
        "RadioButton",
        "A single mutually exclusive option button with animated inner dot.",
        GalleryCategory::BasicInput,
        IconName::CheckmarkCircle,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/radio-button",
        false,
        false,
        &["radio", "option", "choice", "single select"],
        Some("basic-input"),
    ),
    control_item(
        "radio-buttons",
        "RadioButtons",
        "A grouped multi-column RadioButton layout with roving arrow-key focus.",
        GalleryCategory::BasicInput,
        IconName::List,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/radio-button",
        false,
        false,
        &["radio group", "options", "columns"],
        Some("basic-input"),
    ),
    control_item(
        "rating-control",
        "RatingControl",
        "Interactive star rating control with hover preview, placeholder value, and clear support.",
        GalleryCategory::BasicInput,
        IconName::Star,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/rating",
        false,
        false,
        &["stars", "score", "review", "rating"],
        Some("basic-input"),
    ),
    control_item(
        "slider",
        "Slider",
        "A horizontal or vertical range slider with ticks, value tooltip, and smooth thumb drag.",
        GalleryCategory::BasicInput,
        IconName::Sort,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/slider",
        false,
        false,
        &["range", "volume", "ticks", "drag"],
        Some("basic-input"),
    ),
    control_item(
        "toggle-switch",
        "ToggleSwitch",
        "A physical switch representation for immediate On/Off settings.",
        GalleryCategory::BasicInput,
        IconName::Checkmark,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/toggles",
        false,
        false,
        &["switch", "on", "off", "boolean"],
        Some("basic-input"),
    ),
    control_item(
        "color-picker",
        "ColorPicker",
        "2D color spectrum, Hue/Alpha sliders, and editable RGB/HSV/Hex inputs.",
        GalleryCategory::BasicInput,
        IconName::Color,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/color-picker",
        false,
        true,
        &["color", "spectrum", "hsv", "rgb", "hex", "alpha"],
        Some("color-rich-text"),
    ),
    // --- Collections ---
    control_item(
        "list-view",
        "ListView",
        "Virtualized vertical list supporting single, multiple, and extended selection with accent pill.",
        GalleryCategory::Collections,
        IconName::List,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/listview-and-gridview",
        false,
        false,
        &["list", "virtualized", "selection", "rows"],
        Some("collections"),
    ),
    control_item(
        "grid-view",
        "GridView",
        "Responsive multi-column tile grid with selection checkboxes and keyboard navigation.",
        GalleryCategory::Collections,
        IconName::Grid,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/listview-and-gridview",
        false,
        false,
        &["grid", "tiles", "cards", "selection"],
        Some("collections"),
    ),
    control_item(
        "list-box",
        "ListBox",
        "Compact inline selectable list box supporting Single, Multiple, and Extended selection.",
        GalleryCategory::Collections,
        IconName::List,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/lists",
        true,
        false,
        &["listbox", "select", "items"],
        Some("collections"),
    ),
    control_item(
        "tree-view",
        "TreeView",
        "Hierarchical expandable tree with chevrons, indentation, and tri-state selection.",
        GalleryCategory::Collections,
        IconName::FolderOpen,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/tree-view",
        false,
        false,
        &["tree", "hierarchy", "folder", "nodes"],
        Some("collections"),
    ),
    control_item(
        "data-grid",
        "DataGrid",
        "Structured multi-column data table with sortable column headers and row selection.",
        GalleryCategory::Collections,
        IconName::Table,
        "https://learn.microsoft.com/en-us/windows/communitytoolkit/controls/datagrid",
        false,
        false,
        &["table", "columns", "sort", "rows", "spreadsheet"],
        Some("collections"),
    ),
    control_item(
        "flip-view",
        "FlipView",
        "One-item-at-a-time paged gallery view with previous/next controls.",
        GalleryCategory::Collections,
        IconName::Image,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/flipview",
        false,
        false,
        &["carousel", "pager", "slides", "gallery"],
        Some("collections"),
    ),
    control_item(
        "items-view",
        "ItemsView",
        "Modern WinUI 3 collection view pairing Stack, UniformGrid, or LinedFlow layouts with rich selection.",
        GalleryCategory::Collections,
        IconName::Grid,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/itemsview",
        true,
        false,
        &["itemsview", "lined flow", "uniform grid", "stack layout"],
        Some("collections"),
    ),
    control_item(
        "items-repeater",
        "ItemsRepeater",
        "Data-driven lightweight layout repeater supporting StackLayout, UniformGridLayout, and LinedFlowLayout.",
        GalleryCategory::Collections,
        IconName::Grid,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/items-repeater",
        true,
        false,
        &["repeater", "layout", "virtualized", "stack", "uniform"],
        Some("collections"),
    ),
    control_item(
        "pips-pager",
        "PipsPager",
        "Compact dot pagination indicator pairing with FlipView or paged content.",
        GalleryCategory::Collections,
        IconName::MoreHorizontal,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/pipspager",
        false,
        false,
        &["dots", "pagination", "pages", "indicator"],
        Some("collections"),
    ),
    control_item(
        "pull-to-refresh",
        "RefreshContainer",
        "Pull-to-refresh container and RefreshVisualizer progress indicator for lists.",
        GalleryCategory::Collections,
        IconName::Refresh,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/pull-to-refresh",
        false,
        true,
        &["refresh", "pull", "visualizer", "reload"],
        Some("collections"),
    ),
    control_item(
        "semantic-zoom",
        "SemanticZoom",
        "Switches between zoomed-in detail groups and a zoomed-out jump index overview.",
        GalleryCategory::Collections,
        IconName::ZoomOut,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/semantic-zoom",
        true,
        false,
        &["zoom", "groups", "jump list", "alphabet"],
        Some("collections"),
    ),
    control_item(
        "swipe-control",
        "SwipeControl",
        "Reveals execute or reveal swipe actions on list items.",
        GalleryCategory::Collections,
        IconName::ArrowRight,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/swipe",
        false,
        false,
        &["swipe", "gesture", "reveal", "execute"],
        Some("collections"),
    ),
    // --- Date & time ---
    control_item(
        "calendar-view",
        "CalendarView",
        "Interactive Month, Year, and Decade calendar grid supporting single or multi-date selection.",
        GalleryCategory::DateAndTime,
        IconName::Calendar,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/calendar-view",
        false,
        true,
        &["calendar", "month", "year", "decade", "date"],
        Some("date-time"),
    ),
    control_item(
        "calendar-date-picker",
        "CalendarDatePicker",
        "Compact button field opening an anchored CalendarView flyout.",
        GalleryCategory::DateAndTime,
        IconName::Calendar,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/calendar-date-picker",
        false,
        false,
        &["date", "calendar", "picker", "flyout"],
        Some("date-time"),
    ),
    control_item(
        "date-picker",
        "DatePicker",
        "Three-part Month/Day/Year selector optimized for known dates such as birthdays.",
        GalleryCategory::DateAndTime,
        IconName::Calendar,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/date-picker",
        false,
        false,
        &["date", "month", "day", "year", "picker"],
        Some("date-time"),
    ),
    control_item(
        "time-picker",
        "TimePicker",
        "12-hour (AM/PM) and 24-hour clock selector for choosing a time of day.",
        GalleryCategory::DateAndTime,
        IconName::Clock,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/time-picker",
        false,
        false,
        &["time", "clock", "hour", "minute", "am", "pm"],
        Some("date-time"),
    ),
    // --- Dialogs & flyouts ---
    control_item(
        "content-dialog",
        "ContentDialog",
        "Modal dialog with Smoke scrim, primary/secondary/close buttons, and focus trapping.",
        GalleryCategory::DialogsAndFlyouts,
        IconName::Window,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/dialogs-and-flyouts/dialogs",
        false,
        false,
        &["dialog", "modal", "alert", "confirm", "scrim"],
        Some("overlays"),
    ),
    control_item(
        "flyout",
        "Flyout",
        "Light-dismiss transient popup anchored to a trigger control.",
        GalleryCategory::DialogsAndFlyouts,
        IconName::Chat,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/dialogs-and-flyouts/flyouts",
        false,
        false,
        &["popup", "popover", "light dismiss", "anchor"],
        Some("overlays"),
    ),
    control_item(
        "menu-flyout",
        "MenuFlyout",
        "Contextual command menu supporting items, toggles, radio groups, shortcuts, and submenus.",
        GalleryCategory::DialogsAndFlyouts,
        IconName::MoreVertical,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/menus",
        false,
        false,
        &[
            "context menu",
            "submenu",
            "shortcut",
            "toggle item",
            "radio item",
        ],
        Some("overlays"),
    ),
    control_item(
        "teaching-tip",
        "TeachingTip",
        "Contextual coaching callout with optional tail, hero content, and action buttons.",
        GalleryCategory::DialogsAndFlyouts,
        IconName::Sparkle,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/dialogs-and-flyouts/teaching-tip",
        false,
        false,
        &["tip", "callout", "onboarding", "tail"],
        Some("overlays"),
    ),
    // --- Layout ---
    control_item(
        "border",
        "Border",
        "Draws a themed border, background, corner radius, and padding around a single child.",
        GalleryCategory::Layout,
        IconName::Layout,
        "https://learn.microsoft.com/en-us/windows/windows-app-sdk/api/winrt/microsoft.ui.xaml.controls.border",
        false,
        false,
        &["stroke", "frame", "container", "padding"],
        Some("surfaces-feedback"),
    ),
    control_item(
        "canvas",
        "Canvas",
        "Absolute coordinate positioning panel using explicit left/top offsets and z-order.",
        GalleryCategory::Layout,
        IconName::Layout,
        "https://learn.microsoft.com/en-us/windows/apps/design/layout/layout-panels#canvas",
        true,
        false,
        &["absolute", "coordinates", "position", "z-index"],
        Some("surfaces-feedback"),
    ),
    control_item(
        "card",
        "Card",
        "Fluent card surface (`CardBackgroundFillDefault`) in static or clickable interactive variants.",
        GalleryCategory::Layout,
        IconName::Layers,
        "https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/layering",
        false,
        true,
        &["surface", "container", "clickable", "elevation"],
        Some("surfaces-feedback"),
    ),
    control_item(
        "divider",
        "Divider",
        "1 epx hairline horizontal or vertical separator with logical edge insets.",
        GalleryCategory::Layout,
        IconName::Subtract,
        "https://learn.microsoft.com/en-us/windows/apps/design/layout/alignment-margin-padding",
        false,
        false,
        &["separator", "rule", "line", "hairline"],
        Some("surfaces-feedback"),
    ),
    control_item(
        "expander",
        "Expander",
        "Collapsible header card smoothly revealing expandable content downward or upward.",
        GalleryCategory::Layout,
        IconName::ChevronDown,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/expander",
        false,
        true,
        &["accordion", "collapse", "disclosure", "expand"],
        Some("surfaces-feedback"),
    ),
    control_item(
        "grid",
        "Grid",
        "Row-and-column layout panel supporting Auto, Pixel, and Star track sizing plus spans.",
        GalleryCategory::Layout,
        IconName::Grid,
        "https://learn.microsoft.com/en-us/windows/apps/design/layout/layout-panels#grid",
        true,
        false,
        &["rows", "columns", "star", "span", "layout"],
        Some("surfaces-feedback"),
    ),
    control_item(
        "grid-splitter",
        "GridSplitter",
        "Interactive drag and keyboard handle for resizing adjacent grid tracks.",
        GalleryCategory::Layout,
        IconName::Sort,
        "https://learn.microsoft.com/en-us/windows/communitytoolkit/controls/gridsplitter",
        true,
        false,
        &["resize", "splitter", "divider", "drag"],
        Some("surfaces-feedback"),
    ),
    control_item(
        "relative-panel",
        "RelativePanel",
        "Constraint-based panel aligning children relative to siblings or panel edges.",
        GalleryCategory::Layout,
        IconName::Layout,
        "https://learn.microsoft.com/en-us/windows/apps/design/layout/layout-panels#relativepanel",
        true,
        false,
        &["relative", "constraints", "align", "panel"],
        Some("surfaces-feedback"),
    ),
    control_item(
        "split-view",
        "SplitView",
        "Two-part container with Inline, CompactInline, Overlay, and CompactOverlay pane modes.",
        GalleryCategory::Layout,
        IconName::Layout,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/split-view",
        false,
        false,
        &["pane", "drawer", "sidebar", "compact"],
        Some("surfaces-feedback"),
    ),
    control_item(
        "stack-panel",
        "StackPanel",
        "Arranges children sequentially in a vertical column or RTL-aware horizontal row.",
        GalleryCategory::Layout,
        IconName::List,
        "https://learn.microsoft.com/en-us/windows/apps/design/layout/layout-panels#stackpanel",
        true,
        false,
        &["stack", "vertical", "horizontal", "spacing"],
        Some("surfaces-feedback"),
    ),
    control_item(
        "surface",
        "Surface",
        "Layered Fluent backdrop and material container (WindowBackdrop, Layer, MicaAlt, Acrylic, Card).",
        GalleryCategory::Layout,
        IconName::Layers,
        "https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/layering",
        false,
        true,
        &["layer", "mica", "acrylic", "material", "backdrop"],
        Some("surfaces-feedback"),
    ),
    control_item(
        "two-pane-view",
        "TwoPaneView",
        "Adaptive dual-pane layout switching between Wide, Tall, and SinglePane modes.",
        GalleryCategory::Layout,
        IconName::Layout,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/two-pane-view",
        true,
        false,
        &["dual pane", "master detail", "responsive", "wide", "tall"],
        Some("surfaces-feedback"),
    ),
    control_item(
        "uniform-grid",
        "UniformGrid",
        "Arranges children in equal-sized grid cells with configurable row/column counts.",
        GalleryCategory::Layout,
        IconName::Grid,
        "https://learn.microsoft.com/en-us/windows/apps/design/layout/layout-panels",
        true,
        false,
        &["equal cells", "grid", "tiles"],
        Some("surfaces-feedback"),
    ),
    control_item(
        "variable-sized-wrap-grid",
        "VariableSizedWrapGrid",
        "Grid layout where individual tiles can span multiple rows and columns.",
        GalleryCategory::Layout,
        IconName::Grid,
        "https://learn.microsoft.com/en-us/windows/apps/design/layout/layout-panels#variablesizedwrapgrid",
        true,
        false,
        &["mosaic", "span", "wrap grid", "tiles"],
        Some("surfaces-feedback"),
    ),
    control_item(
        "viewbox",
        "Viewbox",
        "Scales its child content according to Uniform, UniformToFill, Fill, or None stretch modes.",
        GalleryCategory::Layout,
        IconName::FullScreen,
        "https://learn.microsoft.com/en-us/windows/windows-app-sdk/api/winrt/microsoft.ui.xaml.controls.viewbox",
        true,
        false,
        &["scale", "stretch", "fit", "aspect ratio"],
        Some("surfaces-feedback"),
    ),
    control_item(
        "wrap-panel",
        "WrapPanel",
        "Flows children sequentially and wraps them onto new rows or columns.",
        GalleryCategory::Layout,
        IconName::Grid,
        "https://learn.microsoft.com/en-us/windows/communitytoolkit/controls/wrappanel",
        true,
        false,
        &["flow", "wrap", "chips", "tags"],
        Some("surfaces-feedback"),
    ),
    // --- Media ---
    control_item(
        "animated-icon",
        "AnimatedIcon",
        "State-driven animated icon transitioning smoothly across Normal, PointerOver, Pressed, and Fallback.",
        GalleryCategory::Media,
        IconName::Sparkle,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/animated-icon",
        true,
        false,
        &["icon", "motion", "stateful", "micro-interaction"],
        Some("surfaces-feedback"),
    ),
    control_item(
        "animated-visual-player",
        "AnimatedVisualPlayer",
        "Timeline-driven vector animation player supporting Play, Pause, Stop, rate, and progress scrubbing.",
        GalleryCategory::Media,
        IconName::Play,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/animated-visual-player",
        true,
        false,
        &["lottie", "animation", "timeline", "playback"],
        Some("surfaces-feedback"),
    ),
    control_item(
        "icon-elements",
        "Icons (Icon, FontIcon, PathIcon, SymbolIcon, BitmapIcon)",
        "Fluent vector icons, Segoe Fluent glyph icons, custom SVG path icons, WinUI Symbols, and tinted bitmaps.",
        GalleryCategory::Media,
        IconName::Sparkle,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/icon-element",
        false,
        true,
        &[
            "icon",
            "fonticon",
            "pathicon",
            "symbolicon",
            "bitmapicon",
            "svg",
        ],
        Some("surfaces-feedback"),
    ),
    control_item(
        "image",
        "Image",
        "Displays raster or vector imagery with WinUI stretch modes, corner radius, and fallback state.",
        GalleryCategory::Media,
        IconName::Image,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/images-imagebrushes",
        true,
        false,
        &["picture", "photo", "stretch", "uniform"],
        Some("surfaces-feedback"),
    ),
    control_item(
        "media-transport-controls",
        "MediaTransportControls",
        "WinUI 3 audio/video playback bar with play/pause, timeline scrubber, volume, captions, and playback rate.",
        GalleryCategory::Media,
        IconName::Play,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/media-playback",
        true,
        false,
        &[
            "audio",
            "video",
            "player",
            "transport",
            "scrubber",
            "volume",
        ],
        Some("surfaces-feedback"),
    ),
    control_item(
        "sound",
        "Sound (ElementSoundPlayer)",
        "Opt-in Fluent UI interaction sounds and spatial audio configuration.",
        GalleryCategory::Media,
        IconName::Volume,
        "https://learn.microsoft.com/en-us/windows/apps/design/style/sound",
        true,
        false,
        &["audio", "sound", "spatial", "feedback"],
        Some("settings"),
    ),
    // --- Menus & toolbars ---
    control_item(
        "app-bar-button",
        "AppBarButton & AppBarToggleButton",
        "Command bar action and toggle buttons with compact/bottom/right label positioning.",
        GalleryCategory::MenusAndToolbars,
        IconName::Add,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/app-bars",
        false,
        false,
        &["toolbar", "appbar", "toggle", "separator", "command"],
        Some("menus-toolbars"),
    ),
    control_item(
        "command-bar",
        "CommandBar",
        "Horizontal command strip with primary actions and an expandable secondary overflow menu.",
        GalleryCategory::MenusAndToolbars,
        IconName::MoreHorizontal,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/command-bar",
        false,
        true,
        &["toolbar", "overflow", "commands", "actions"],
        Some("menus-toolbars"),
    ),
    control_item(
        "command-bar-flyout",
        "CommandBarFlyout",
        "Floating compact command bar pairing quick icon buttons with a secondary MenuFlyout.",
        GalleryCategory::MenusAndToolbars,
        IconName::MoreVertical,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/command-bar-flyout",
        false,
        false,
        &["floating", "context", "quick actions", "flyout"],
        Some("menus-toolbars"),
    ),
    control_item(
        "menu-bar",
        "MenuBar",
        "Traditional desktop application menu bar with File/Edit/View dropdowns and submenus.",
        GalleryCategory::MenusAndToolbars,
        IconName::Navigation,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/menus",
        false,
        false,
        &["menu", "file", "edit", "view", "desktop"],
        Some("menus-toolbars"),
    ),
    // --- Motion ---
    control_item(
        "connected-animation",
        "ConnectedAnimation",
        "Coordinated element transition interpolating bounds across page navigations.",
        GalleryCategory::Motion,
        IconName::Animation,
        "https://learn.microsoft.com/en-us/windows/apps/design/motion/connected-animation",
        true,
        false,
        &["hero", "shared element", "gravity", "transition"],
        Some("overview"),
    ),
    control_item(
        "page-transitions",
        "PageTransitions",
        "Navigation transition containers supporting DrillIn, Entrance, RTL-aware Slide, and Suppress.",
        GalleryCategory::Motion,
        IconName::Forward,
        "https://learn.microsoft.com/en-us/windows/apps/design/motion/page-transitions",
        true,
        false,
        &["drill in", "entrance", "slide", "navigation transition"],
        Some("overview"),
    ),
    control_item(
        "parallax-view",
        "ParallaxView",
        "Moves background visual content slower than foreground scroll offsets for subtle depth.",
        GalleryCategory::Motion,
        IconName::Layers,
        "https://learn.microsoft.com/en-us/windows/apps/design/motion/parallax",
        true,
        false,
        &["parallax", "scroll", "depth", "header"],
        Some("overview"),
    ),
    control_item(
        "theme-transitions",
        "ThemeTransitions",
        "All five XAML theme transitions: Entrance, Content, Popup, AddDelete, and Reposition.",
        GalleryCategory::Motion,
        IconName::Sparkle,
        "https://learn.microsoft.com/en-us/windows/apps/design/motion/timing-and-easing",
        true,
        false,
        &[
            "entrance",
            "content",
            "popup",
            "add delete",
            "reposition",
            "stagger",
        ],
        Some("overview"),
    ),
    // --- Navigation ---
    control_item(
        "breadcrumb-bar",
        "BreadcrumbBar",
        "Horizontal navigation path trail with RTL-aware chevrons and automatic overflow ellipsis menu.",
        GalleryCategory::Navigation,
        IconName::ChevronRight,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/breadcrumbbar",
        false,
        false,
        &["breadcrumb", "path", "trail", "hierarchy"],
        Some("navigation"),
    ),
    control_item(
        "navigation-view",
        "NavigationView",
        "Adaptive top-level navigation shell with Left, Compact, Minimal, and Top modes, search, and badges.",
        GalleryCategory::Navigation,
        IconName::Navigation,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/navigationview",
        false,
        true,
        &["sidebar", "shell", "hamburger", "pane", "menu"],
        Some("navigation"),
    ),
    control_item(
        "pivot",
        "Pivot",
        "Lightweight horizontal header tab switcher for related content sections.",
        GalleryCategory::Navigation,
        IconName::MoreHorizontal,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/pivot",
        false,
        false,
        &["sections", "switcher", "tabs"],
        Some("navigation"),
    ),
    control_item(
        "selector-bar",
        "SelectorBar",
        "Modern WinUI 3 segmented view selector with animated accent underline indicator.",
        GalleryCategory::Navigation,
        IconName::Filter,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/selectorbar",
        false,
        false,
        &["segmented", "filter", "tabs", "selector"],
        Some("navigation"),
    ),
    control_item(
        "tab-view",
        "TabView",
        "Multi-document browser-style tab strip with closable tabs, add button, and keyboard shortcuts.",
        GalleryCategory::Navigation,
        IconName::Window,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/tab-view",
        false,
        true,
        &["tabs", "documents", "close", "new tab"],
        Some("navigation"),
    ),
    // --- Scrolling ---
    control_item(
        "annotated-scroll-bar",
        "AnnotatedScrollBar",
        "Section-labeled vertical scrollbar for jumping directly to letter or category anchors.",
        GalleryCategory::Scrolling,
        IconName::Sort,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/annotatedscrollbar",
        true,
        false,
        &["scrollbar", "labels", "jump", "index"],
        Some("surfaces-feedback"),
    ),
    control_item(
        "scroll-bar",
        "ScrollBar",
        "Fluent thin-to-expanded overlay scrollbar supporting vertical and horizontal axes.",
        GalleryCategory::Scrolling,
        IconName::Sort,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/scroll-controls",
        false,
        false,
        &["scrollbar", "thumb", "scroll"],
        Some("surfaces-feedback"),
    ),
    control_item(
        "scroll-view",
        "ScrollView",
        "Modern WinUI 3 scrolling and zooming viewport with scroll snap points.",
        GalleryCategory::Scrolling,
        IconName::ZoomIn,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/scrollview",
        true,
        false,
        &["scroll", "zoom", "snap points", "viewport"],
        Some("surfaces-feedback"),
    ),
    control_item(
        "scroll-viewer",
        "ScrollViewer",
        "Classic scrollable container with configurable vertical/horizontal scrollbar visibility.",
        GalleryCategory::Scrolling,
        IconName::List,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/scroll-controls",
        false,
        false,
        &["scroll", "container", "overflow"],
        Some("surfaces-feedback"),
    ),
    // --- Status & info ---
    control_item(
        "info-badge",
        "InfoBadge",
        "Compact Dot, Icon, or numeric Value indicator across five semantic severity styles.",
        GalleryCategory::StatusAndInfo,
        IconName::Bell,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/info-badge",
        false,
        false,
        &["badge", "notification", "count", "dot"],
        Some("surfaces-feedback"),
    ),
    control_item(
        "info-bar",
        "InfoBar",
        "Inline app-wide status banner with Informational, Success, Warning, and Error severities.",
        GalleryCategory::StatusAndInfo,
        IconName::Info,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/infobar",
        false,
        false,
        &[
            "banner",
            "alert",
            "notification",
            "warning",
            "error",
            "success",
        ],
        Some("surfaces-feedback"),
    ),
    control_item(
        "person-picture",
        "PersonPicture",
        "Circular user avatar displaying profile image, initials, or Fluent fallback silhouette.",
        GalleryCategory::StatusAndInfo,
        IconName::Person,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/person-picture",
        false,
        false,
        &["avatar", "profile", "initials", "user"],
        Some("surfaces-feedback"),
    ),
    control_item(
        "progress-bar",
        "ProgressBar",
        "Linear determinate, indeterminate, paused, and error progress indicator.",
        GalleryCategory::StatusAndInfo,
        IconName::Sync,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/progress-controls",
        false,
        false,
        &["progress", "loading", "determinate", "indeterminate"],
        Some("surfaces-feedback"),
    ),
    control_item(
        "progress-ring",
        "ProgressRing",
        "Circular determinate and indeterminate loading spinner.",
        GalleryCategory::StatusAndInfo,
        IconName::Refresh,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/progress-controls",
        false,
        false,
        &["spinner", "loading", "busy", "ring"],
        Some("surfaces-feedback"),
    ),
    control_item(
        "tool-tip",
        "ToolTip",
        "Hover and keyboard-focus contextual description popup with placement options.",
        GalleryCategory::StatusAndInfo,
        IconName::QuestionCircle,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/tooltips",
        false,
        false,
        &["tooltip", "hint", "hover", "help"],
        Some("surfaces-feedback"),
    ),
    // --- Text ---
    control_item(
        "auto-suggest-box",
        "AutoSuggestBox",
        "Search and auto-complete text input with a virtualized suggestion dropdown and query icon.",
        GalleryCategory::Text,
        IconName::Search,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/auto-suggest-box",
        false,
        false,
        &["search", "autocomplete", "suggestions", "filter"],
        Some("text-inputs"),
    ),
    control_item(
        "markdown-view",
        "MarkdownView",
        "Renders CommonMark / GitHub-style Markdown with WinUI 3 typography and color tokens.",
        GalleryCategory::Text,
        IconName::Document,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/rich-text-block",
        false,
        false,
        &["markdown", "docs", "formatted text", "prose"],
        Some("color-rich-text"),
    ),
    control_item(
        "number-box",
        "NumberBox",
        "Formatted numeric input with min/max clamping, step buttons, and expression evaluation.",
        GalleryCategory::Text,
        IconName::Calculator,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/number-box",
        false,
        false,
        &["number", "numeric", "spinner", "calculator", "step"],
        Some("text-inputs"),
    ),
    control_item(
        "password-box",
        "PasswordBox",
        "Masked secret text input supporting Peek, Hidden, and Visible reveal modes.",
        GalleryCategory::Text,
        IconName::Lock,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/password-box",
        false,
        false,
        &["password", "secret", "masked", "peek"],
        Some("text-inputs"),
    ),
    control_item(
        "rich-edit-box",
        "RichEditBox",
        "Interactive rich text editor supporting bold, italic, underline, strikethrough, alignment, and undo/redo.",
        GalleryCategory::Text,
        IconName::Bold,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/rich-edit-box",
        true,
        false,
        &["rich text", "editor", "formatting", "bold", "italic", "rtf"],
        Some("color-rich-text"),
    ),
    control_item(
        "rich-text-block",
        "RichTextBlock",
        "Read-only multi-paragraph styled text display supporting inline spans and hyperlinks.",
        GalleryCategory::Text,
        IconName::Document,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/rich-text-block",
        false,
        false,
        &["rich text", "paragraphs", "spans", "typography"],
        Some("color-rich-text"),
    ),
    control_item(
        "text-block",
        "TextBlock",
        "Non-editable WinUI 3 text display styled with all nine Windows Type Ramp roles and selection.",
        GalleryCategory::Text,
        IconName::Font,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/text-block",
        false,
        false,
        &["text", "label", "typography", "selectable", "ellipsis"],
        Some("text-inputs"),
    ),
    control_item(
        "text-box",
        "TextBox",
        "Single-line and multiline text input with TextControlElevationBorder, header, and clear button.",
        GalleryCategory::Text,
        IconName::Edit,
        "https://learn.microsoft.com/en-us/windows/apps/design/controls/text-box",
        false,
        false,
        &["input", "field", "multiline", "textarea", "validation"],
        Some("text-inputs"),
    ),
    // --- Windowing & Settings ---
    control_item(
        "title-bar",
        "TitleBar",
        "Custom 48/32 epx WinUI 3 window title bar with Mica extension, Back button, drag regions, and slots.",
        GalleryCategory::WindowingAndSettings,
        IconName::Window,
        "https://learn.microsoft.com/en-us/windows/apps/design/basics/titlebar-design",
        false,
        true,
        &["titlebar", "window", "chrome", "mica", "drag"],
        Some("window-chrome"),
    ),
    control_item(
        "caption-buttons",
        "CaptionButtons",
        "Windows 11 Minimize, Maximize/Restore, and red-hover Close caption button cluster.",
        GalleryCategory::WindowingAndSettings,
        IconName::WindowMaximize,
        "https://learn.microsoft.com/en-us/windows/apps/design/basics/titlebar-design",
        false,
        false,
        &["minimize", "maximize", "close", "window buttons"],
        Some("window-chrome"),
    ),
    control_item(
        "settings-card",
        "SettingsCard",
        "Windows 11 Settings row card with icon, header, description, and trailing control or click chevron.",
        GalleryCategory::WindowingAndSettings,
        IconName::Settings,
        "https://learn.microsoft.com/en-us/windows/communitytoolkit/controls/settingscontrols",
        false,
        false,
        &["settings", "preferences", "row", "card"],
        Some("settings"),
    ),
    control_item(
        "settings-expander",
        "SettingsExpander",
        "Expandable Windows 11 Settings group with stacked child SettingsExpanderItems.",
        GalleryCategory::WindowingAndSettings,
        IconName::Settings,
        "https://learn.microsoft.com/en-us/windows/communitytoolkit/controls/settingscontrols",
        false,
        false,
        &["settings", "expander", "group", "nested"],
        Some("settings"),
    ),
    control_item(
        "theme-scope",
        "ThemeScope",
        "Overrides theme mode, direction (RTL), density, or strings for an isolated UI subtree.",
        GalleryCategory::WindowingAndSettings,
        IconName::DarkTheme,
        "https://learn.microsoft.com/en-us/windows/apps/design/style/color",
        false,
        false,
        &["theme", "dark", "light", "rtl", "density", "subtree"],
        Some("overview"),
    ),
];

/// Returns the complete slice of all catalog entries (Design Guidance + all WinUI 3 controls).
pub const fn all_catalog_items() -> &'static [CatalogItem] {
    CATALOG
}

/// Iterates over all control entries (excluding Design Guidance topics).
pub fn control_items() -> impl Iterator<Item = &'static CatalogItem> {
    CATALOG
        .iter()
        .filter(|item| item.category != GalleryCategory::DesignGuidance)
}

/// Returns the count of WinUI 3 controls in the catalog (excluding Design Guidance topics).
pub fn control_count() -> usize {
    control_items().count()
}

/// Iterates over all nine Design Guidance catalog entries.
pub fn design_guidance_items() -> impl Iterator<Item = &'static CatalogItem> {
    CATALOG
        .iter()
        .filter(|item| item.category == GalleryCategory::DesignGuidance)
}

/// Returns all catalog entries belonging to `category`.
pub fn items_in_category(category: GalleryCategory) -> Vec<&'static CatalogItem> {
    CATALOG
        .iter()
        .filter(|item| item.category == category)
        .collect()
}

/// Finds a catalog entry by case-insensitive [`CatalogItem::id`] or exact title match.
pub fn find_catalog_item(id_or_title: &str) -> Option<&'static CatalogItem> {
    CATALOG.iter().find(|item| {
        item.id.eq_ignore_ascii_case(id_or_title) || item.title.eq_ignore_ascii_case(id_or_title)
    })
}

/// Returns newly added controls (`is_new == true`) for the Home page and All Controls filter.
pub fn new_catalog_items() -> Vec<&'static CatalogItem> {
    CATALOG.iter().filter(|item| item.is_new).collect()
}

/// Returns recently updated controls (`is_updated == true`) for the Home page.
pub fn updated_catalog_items() -> Vec<&'static CatalogItem> {
    CATALOG.iter().filter(|item| item.is_updated).collect()
}

/// Returns curated featured items showcased on the Home landing page.
pub fn featured_catalog_items() -> Vec<&'static CatalogItem> {
    const FEATURED_IDS: &[&str] = &[
        "navigation-view",
        "rich-edit-box",
        "media-transport-controls",
        "items-view",
        "color-picker",
        "title-bar",
        "page-transitions",
        "design-color",
    ];
    FEATURED_IDS
        .iter()
        .filter_map(|id| find_catalog_item(id))
        .collect()
}

/// Searches all catalog items (controls and Design Guidance) by case-insensitive query,
/// ranked by relevance (exact/prefix title or ID match first, then substring, keywords,
/// category, and subtitle).
pub fn search_catalog(query: &str) -> Vec<&'static CatalogItem> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return CATALOG.iter().collect();
    }
    let needle = trimmed.to_ascii_lowercase();
    let mut scored: Vec<(u8, usize, &'static CatalogItem)> = CATALOG
        .iter()
        .enumerate()
        .filter_map(|(idx, item)| {
            let title_lower = item.title.to_ascii_lowercase();
            let id_lower = item.id.to_ascii_lowercase();
            let score = if title_lower == needle || id_lower == needle {
                0
            } else if title_lower.starts_with(&needle) || id_lower.starts_with(&needle) {
                1
            } else if title_lower.contains(&needle) || id_lower.contains(&needle) {
                2
            } else if item
                .keywords
                .iter()
                .any(|kw| kw.to_ascii_lowercase().contains(&needle))
            {
                3
            } else if item.category.title().to_ascii_lowercase().contains(&needle) {
                4
            } else if item.subtitle.to_ascii_lowercase().contains(&needle) {
                5
            } else {
                return None;
            };
            Some((score, idx, item))
        })
        .collect();

    scored.sort_by_key(|(score, idx, _)| (*score, *idx));
    scored.into_iter().map(|(_, _, item)| item).collect()
}
