//! Pure-Rust Fluent UI System Icons SVG catalog, WinUI 3 [`Symbol`] mappings,
//! and `Segoe Fluent Icons` Unicode codepoints for GPUI WinUI.
//!
//! This crate has **zero GPUI dependencies**. Every [`IconName`] resolves to
//! clean, embedded 20×20 Fluent-style SVG assets in both [`IconVariant::Regular`]
//! and [`IconVariant::Filled`] styles using `fill="currentColor"`, so GPUI's
//! `resvg` renderer tints them cleanly via `.text_color(...)` on Windows,
//! macOS, and Linux without bundling proprietary Windows fonts.
//!
//! # Asset Provenance
//!
//! - **Embedded SVGs (`src/svg/*.rs`):** Original clean-room 20×20 geometric SVG
//!   paths authored directly in Rust following Microsoft's Fluent UI System Icons
//!   design language (`20 × 20` viewBox, `1.5 epx` Regular stroke geometry,
//!   rounded joins/caps, `fill="currentColor"`), distributed under this
//!   repository's Apache-2.0 license rather than vendoring third-party SVG files
//!   verbatim.
//! - **Segoe Fluent Icons codepoints ([`SegoeGlyph`] / [`segoe_glyph`]):**
//!   Follow Microsoft's official Segoe Fluent Icons specification
//!   (<https://learn.microsoft.com/en-us/windows/apps/design/style/segoe-fluent-icons-font>)
//!   without redistributing proprietary Windows system font binaries.
//! - **WinUI 3 Symbols ([`Symbol`] / [`symbol`]):** Follow
//!   `Microsoft.UI.Xaml.Controls.Symbol`
//!   (<https://learn.microsoft.com/en-us/windows/windows-app-sdk/api/winrt/microsoft.ui.xaml.controls.symbol>)
//!   and resolve to both [`IconName`] SVGs and [`SegoeGlyph`] codepoints.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use core::fmt;
use core::str::FromStr;

pub mod segoe;
mod svg;
pub mod symbol;

pub use segoe as segoe_glyph;
pub use segoe::SegoeGlyph;
pub use symbol::{ParseSymbolError, Symbol};

/// Visual style variant of a Fluent UI System Icon.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum IconVariant {
    /// Outlined regular stroke icon (default WinUI 3 resting state).
    #[default]
    Regular,
    /// Solid or bold filled icon (commonly used for active/selected states).
    Filled,
}

impl IconVariant {
    /// Returns `true` when this variant is [`IconVariant::Filled`].
    #[must_use]
    pub const fn is_filled(self) -> bool {
        matches!(self, Self::Filled)
    }
}

/// Logical grouping of built-in icons for gallery browsing and filtering.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IconCategory {
    /// Navigation controls, chevrons, arrows, and overflow menus.
    Navigation,
    /// Command bar actions, clipboard, editing, text formatting, and document operations.
    Actions,
    /// Input, media playback, status indicators, system, objects, and theme icons.
    MediaAndStatus,
    /// Windows 11 title bar caption icons (minimize, maximize, restore, close).
    WindowChrome,
}

/// Error returned when parsing an unknown icon identifier via [`FromStr`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseIconNameError;

impl fmt::Display for ParseIconNameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("unknown WinUI icon name")
    }
}

impl std::error::Error for ParseIconNameError {}

/// Built-in WinUI 3 Fluent-style icon catalog (20×20 Regular and Filled SVGs).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IconName {
    // --- Navigation & arrows ---
    /// Upward chevron.
    ChevronUp,
    /// Downward chevron.
    ChevronDown,
    /// Leftward chevron (mirrors in RTL).
    ChevronLeft,
    /// Rightward chevron (mirrors in RTL).
    ChevronRight,
    /// Leftward arrow (mirrors in RTL).
    ArrowLeft,
    /// Rightward arrow (mirrors in RTL).
    ArrowRight,
    /// Upward arrow.
    ArrowUp,
    /// Downward arrow.
    ArrowDown,
    /// WinUI navigation back arrow (mirrors in RTL).
    Back,
    /// WinUI navigation forward arrow (mirrors in RTL).
    Forward,
    /// Home / house icon.
    Home,
    /// Global navigation hamburger menu (three horizontal bars).
    Navigation,
    /// Horizontal overflow ellipsis (three dots).
    MoreHorizontal,
    /// Vertical overflow ellipsis (three dots).
    MoreVertical,
    /// Open in new window / external link (mirrors in RTL).
    OpenInNew,
    /// All apps 3×3 launcher grid.
    AllApps,

    // --- Actions, editing & RichEdit formatting ---
    /// Plus / add icon.
    Add,
    /// Minus / subtract icon.
    Subtract,
    /// Close / dismiss cross (`×`).
    Dismiss,
    /// Checkmark glyph (used in checkboxes, menus, and status).
    Checkmark,
    /// Indeterminate checkbox horizontal dash.
    IndeterminateDash,
    /// Magnifying glass search icon.
    Search,
    /// Pencil edit icon.
    Edit,
    /// Trash bin delete icon.
    Delete,
    /// Duplicate / copy document icon.
    Copy,
    /// Scissors cut icon.
    Cut,
    /// Clipboard paste icon.
    Paste,
    /// Floppy disk save icon.
    Save,
    /// Floppy disk save-as icon with pencil.
    SaveAs,
    /// Curved undo arrow (mirrors in RTL).
    Undo,
    /// Curved redo arrow (mirrors in RTL).
    Redo,
    /// Single circular refresh arrow.
    Refresh,
    /// Dual opposing circular sync arrows.
    Sync,
    /// Share / export arrow (mirrors in RTL).
    Share,
    /// Download arrow over tray.
    Download,
    /// Upload arrow over tray.
    Upload,
    /// Stacked filter bars.
    Filter,
    /// Opposing vertical sort arrows.
    Sort,
    /// Gear / settings cogwheel.
    Settings,
    /// Magnifying glass with plus sign.
    ZoomIn,
    /// Magnifying glass with minus sign.
    ZoomOut,
    /// Paper plane send icon (mirrors in RTL).
    Send,
    /// Paperclip attachment icon.
    Attach,
    /// Printer icon.
    Print,
    /// Rename text cursor icon.
    Rename,
    /// Dashed select-all marquee icon.
    SelectAll,
    /// New folder with plus badge.
    NewFolder,
    /// New window with plus badge.
    NewWindow,
    /// Archive box icon.
    Archive,
    /// Bookmark ribbon icon.
    Bookmark,
    /// History clock with counter-clockwise arrow.
    History,
    /// Slashed unpin icon.
    Unpin,
    /// Bold text formatting (`B`).
    Bold,
    /// Italic text formatting (`I`).
    Italic,
    /// Underline text formatting (`U`).
    Underline,
    /// Strikethrough text formatting (`S`).
    Strikethrough,
    /// Align text left.
    AlignLeft,
    /// Align text center.
    AlignCenter,
    /// Align text right.
    AlignRight,
    /// Bulleted list formatting (mirrors in RTL).
    BulletList,
    /// Numbered list formatting (mirrors in RTL).
    NumberedList,
    /// Increase paragraph indent (mirrors in RTL).
    IndentIncrease,
    /// Decrease paragraph indent (mirrors in RTL).
    IndentDecrease,
    /// Font family (`T`) formatting icon.
    Font,
    /// Font size (`T` + small `T`) formatting icon.
    FontSize,
    /// Text highlighter pen icon.
    Highlight,
    /// Font color (`A` over bar) formatting icon.
    FontColor,
    /// Clear text formatting (slashed `T`).
    ClearFormatting,

    // --- Input, media, status & system ---
    /// Eye reveal icon (e.g., `PasswordBox` peek button).
    Eye,
    /// Slashed eye hide icon.
    EyeOff,
    /// Informational circle (`i`).
    Info,
    /// Success checkmark inside a circle.
    CheckmarkCircle,
    /// Warning exclamation triangle.
    Warning,
    /// Error cross inside a circle.
    ErrorCircle,
    /// Help question mark inside a circle (mirrors in RTL).
    QuestionCircle,
    /// Five-point star (e.g., `RatingControl`, favorites).
    Star,
    /// Heart icon.
    Heart,
    /// Flag marker icon.
    Flag,
    /// Pushpin icon.
    Pin,
    /// Closed padlock icon.
    Lock,
    /// Open padlock icon.
    Unlock,
    /// Envelope mail icon.
    Mail,
    /// Notification bell icon.
    Bell,
    /// Calendar page icon.
    Calendar,
    /// Clock face icon.
    Clock,
    /// Artist color palette icon.
    Color,
    /// Single user silhouette (`PersonPicture` fallback).
    Person,
    /// Multiple users / group silhouette.
    People,
    /// Closed folder icon.
    Folder,
    /// Open folder icon.
    FolderOpen,
    /// Folded-corner document icon.
    Document,
    /// Framed picture / image icon.
    Image,
    /// Source code angle brackets (`</>`).
    Code,
    /// Command-line terminal prompt (`>_`).
    Terminal,
    /// Meridians globe / web icon.
    Globe,
    /// Interlocking chain link icon.
    Link,
    /// Price / metadata tag icon.
    Tag,
    /// Closed book icon.
    Book,
    /// Shelf of books / library icon.
    Library,
    /// Four-point sparkle / accent highlight icon.
    Sparkle,
    /// Crescent moon dark theme icon.
    DarkTheme,
    /// Sun light theme icon.
    LightTheme,
    /// Split-circle high contrast icon.
    Contrast,
    /// Media play triangle icon.
    Play,
    /// Media pause double-bar icon.
    Pause,
    /// Media stop square icon.
    Stop,
    /// Media previous track icon (mirrors in RTL).
    Previous,
    /// Media next track icon (mirrors in RTL).
    Next,
    /// Media fast-forward icon (mirrors in RTL).
    FastForward,
    /// Media rewind icon (mirrors in RTL).
    Rewind,
    /// Media shuffle icon.
    Shuffle,
    /// Media repeat-all icon.
    Repeat,
    /// Media repeat-one icon.
    RepeatOne,
    /// Expand to full-screen icon.
    FullScreen,
    /// Exit full-screen / back-to-window icon.
    ExitFullScreen,
    /// Camera icon.
    Camera,
    /// Video camera icon.
    Video,
    /// Microphone icon.
    Microphone,
    /// Speaker volume icon (mirrors in RTL).
    Volume,
    /// Muted speaker icon (mirrors in RTL).
    VolumeMute,
    /// Closed captions (`CC`) icon.
    ClosedCaption,
    /// Headphones audio device icon.
    Headphones,
    /// Bulleted list layout icon (mirrors in RTL).
    List,
    /// Four-tile grid layout icon.
    Grid,
    /// Structured data table icon.
    Table,
    /// Application window frame icon.
    Window,
    /// Design ruler icon.
    Design,
    /// Motion / animation trails icon (mirrors in RTL).
    Animation,
    /// Stacked layers / elevation icon.
    Layers,
    /// Split dashboard / layout panes icon.
    Layout,
    /// Hardware keyboard icon.
    Keyboard,
    /// Cloud storage / sync icon.
    Cloud,
    /// Wi-Fi wireless signal icon.
    Wifi,
    /// Bluetooth wireless icon.
    Bluetooth,
    /// Accessibility / ease-of-access icon.
    Accessibility,
    /// Security shield icon.
    Shield,
    /// Calculator icon.
    Calculator,
    /// Battery status icon.
    Battery,
    /// Map pin / location icon.
    Location,
    /// Telephone handset icon.
    Phone,
    /// Chat / message bubble icon.
    Chat,
    /// Power button icon.
    Power,

    // --- Window chrome caption icons ---
    /// Window minimize caption glyph.
    WindowMinimize,
    /// Window maximize caption glyph.
    WindowMaximize,
    /// Window restore (unmaximize) caption glyph.
    WindowRestore,
    /// Window close caption glyph.
    WindowClose,
}

impl IconName {
    /// Complete ordered list of every built-in icon in the catalog.
    pub const ALL: &'static [Self] = &[
        // Navigation & arrows
        Self::ChevronUp,
        Self::ChevronDown,
        Self::ChevronLeft,
        Self::ChevronRight,
        Self::ArrowLeft,
        Self::ArrowRight,
        Self::ArrowUp,
        Self::ArrowDown,
        Self::Back,
        Self::Forward,
        Self::Home,
        Self::Navigation,
        Self::MoreHorizontal,
        Self::MoreVertical,
        Self::OpenInNew,
        Self::AllApps,
        // Actions, editing & RichEdit formatting
        Self::Add,
        Self::Subtract,
        Self::Dismiss,
        Self::Checkmark,
        Self::IndeterminateDash,
        Self::Search,
        Self::Edit,
        Self::Delete,
        Self::Copy,
        Self::Cut,
        Self::Paste,
        Self::Save,
        Self::SaveAs,
        Self::Undo,
        Self::Redo,
        Self::Refresh,
        Self::Sync,
        Self::Share,
        Self::Download,
        Self::Upload,
        Self::Filter,
        Self::Sort,
        Self::Settings,
        Self::ZoomIn,
        Self::ZoomOut,
        Self::Send,
        Self::Attach,
        Self::Print,
        Self::Rename,
        Self::SelectAll,
        Self::NewFolder,
        Self::NewWindow,
        Self::Archive,
        Self::Bookmark,
        Self::History,
        Self::Unpin,
        Self::Bold,
        Self::Italic,
        Self::Underline,
        Self::Strikethrough,
        Self::AlignLeft,
        Self::AlignCenter,
        Self::AlignRight,
        Self::BulletList,
        Self::NumberedList,
        Self::IndentIncrease,
        Self::IndentDecrease,
        Self::Font,
        Self::FontSize,
        Self::Highlight,
        Self::FontColor,
        Self::ClearFormatting,
        // Input, media, status & system
        Self::Eye,
        Self::EyeOff,
        Self::Info,
        Self::CheckmarkCircle,
        Self::Warning,
        Self::ErrorCircle,
        Self::QuestionCircle,
        Self::Star,
        Self::Heart,
        Self::Flag,
        Self::Pin,
        Self::Lock,
        Self::Unlock,
        Self::Mail,
        Self::Bell,
        Self::Calendar,
        Self::Clock,
        Self::Color,
        Self::Person,
        Self::People,
        Self::Folder,
        Self::FolderOpen,
        Self::Document,
        Self::Image,
        Self::Code,
        Self::Terminal,
        Self::Globe,
        Self::Link,
        Self::Tag,
        Self::Book,
        Self::Library,
        Self::Sparkle,
        Self::DarkTheme,
        Self::LightTheme,
        Self::Contrast,
        Self::Play,
        Self::Pause,
        Self::Stop,
        Self::Previous,
        Self::Next,
        Self::FastForward,
        Self::Rewind,
        Self::Shuffle,
        Self::Repeat,
        Self::RepeatOne,
        Self::FullScreen,
        Self::ExitFullScreen,
        Self::Camera,
        Self::Video,
        Self::Microphone,
        Self::Volume,
        Self::VolumeMute,
        Self::ClosedCaption,
        Self::Headphones,
        Self::List,
        Self::Grid,
        Self::Table,
        Self::Window,
        Self::Design,
        Self::Animation,
        Self::Layers,
        Self::Layout,
        Self::Keyboard,
        Self::Cloud,
        Self::Wifi,
        Self::Bluetooth,
        Self::Accessibility,
        Self::Shield,
        Self::Calculator,
        Self::Battery,
        Self::Location,
        Self::Phone,
        Self::Chat,
        Self::Power,
        // Window chrome caption icons
        Self::WindowMinimize,
        Self::WindowMaximize,
        Self::WindowRestore,
        Self::WindowClose,
    ];

    /// Returns the canonical lowercase kebab-case identifier of this icon.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            Self::ChevronUp => "chevron-up",
            Self::ChevronDown => "chevron-down",
            Self::ChevronLeft => "chevron-left",
            Self::ChevronRight => "chevron-right",
            Self::ArrowLeft => "arrow-left",
            Self::ArrowRight => "arrow-right",
            Self::ArrowUp => "arrow-up",
            Self::ArrowDown => "arrow-down",
            Self::Back => "back",
            Self::Forward => "forward",
            Self::Home => "home",
            Self::Navigation => "navigation",
            Self::MoreHorizontal => "more-horizontal",
            Self::MoreVertical => "more-vertical",
            Self::OpenInNew => "open-in-new",
            Self::AllApps => "all-apps",
            Self::Add => "add",
            Self::Subtract => "subtract",
            Self::Dismiss => "dismiss",
            Self::Checkmark => "checkmark",
            Self::IndeterminateDash => "indeterminate-dash",
            Self::Search => "search",
            Self::Edit => "edit",
            Self::Delete => "delete",
            Self::Copy => "copy",
            Self::Cut => "cut",
            Self::Paste => "paste",
            Self::Save => "save",
            Self::SaveAs => "save-as",
            Self::Undo => "undo",
            Self::Redo => "redo",
            Self::Refresh => "refresh",
            Self::Sync => "sync",
            Self::Share => "share",
            Self::Download => "download",
            Self::Upload => "upload",
            Self::Filter => "filter",
            Self::Sort => "sort",
            Self::Settings => "settings",
            Self::ZoomIn => "zoom-in",
            Self::ZoomOut => "zoom-out",
            Self::Send => "send",
            Self::Attach => "attach",
            Self::Print => "print",
            Self::Rename => "rename",
            Self::SelectAll => "select-all",
            Self::NewFolder => "new-folder",
            Self::NewWindow => "new-window",
            Self::Archive => "archive",
            Self::Bookmark => "bookmark",
            Self::History => "history",
            Self::Unpin => "unpin",
            Self::Bold => "bold",
            Self::Italic => "italic",
            Self::Underline => "underline",
            Self::Strikethrough => "strikethrough",
            Self::AlignLeft => "align-left",
            Self::AlignCenter => "align-center",
            Self::AlignRight => "align-right",
            Self::BulletList => "bullet-list",
            Self::NumberedList => "numbered-list",
            Self::IndentIncrease => "indent-increase",
            Self::IndentDecrease => "indent-decrease",
            Self::Font => "font",
            Self::FontSize => "font-size",
            Self::Highlight => "highlight",
            Self::FontColor => "font-color",
            Self::ClearFormatting => "clear-formatting",
            Self::Eye => "eye",
            Self::EyeOff => "eye-off",
            Self::Info => "info",
            Self::CheckmarkCircle => "checkmark-circle",
            Self::Warning => "warning",
            Self::ErrorCircle => "error-circle",
            Self::QuestionCircle => "question-circle",
            Self::Star => "star",
            Self::Heart => "heart",
            Self::Flag => "flag",
            Self::Pin => "pin",
            Self::Lock => "lock",
            Self::Unlock => "unlock",
            Self::Mail => "mail",
            Self::Bell => "bell",
            Self::Calendar => "calendar",
            Self::Clock => "clock",
            Self::Color => "color",
            Self::Person => "person",
            Self::People => "people",
            Self::Folder => "folder",
            Self::FolderOpen => "folder-open",
            Self::Document => "document",
            Self::Image => "image",
            Self::Code => "code",
            Self::Terminal => "terminal",
            Self::Globe => "globe",
            Self::Link => "link",
            Self::Tag => "tag",
            Self::Book => "book",
            Self::Library => "library",
            Self::Sparkle => "sparkle",
            Self::DarkTheme => "dark-theme",
            Self::LightTheme => "light-theme",
            Self::Contrast => "contrast",
            Self::Play => "play",
            Self::Pause => "pause",
            Self::Stop => "stop",
            Self::Previous => "previous",
            Self::Next => "next",
            Self::FastForward => "fast-forward",
            Self::Rewind => "rewind",
            Self::Shuffle => "shuffle",
            Self::Repeat => "repeat",
            Self::RepeatOne => "repeat-one",
            Self::FullScreen => "full-screen",
            Self::ExitFullScreen => "exit-full-screen",
            Self::Camera => "camera",
            Self::Video => "video",
            Self::Microphone => "microphone",
            Self::Volume => "volume",
            Self::VolumeMute => "volume-mute",
            Self::ClosedCaption => "closed-caption",
            Self::Headphones => "headphones",
            Self::List => "list",
            Self::Grid => "grid",
            Self::Table => "table",
            Self::Window => "window",
            Self::Design => "design",
            Self::Animation => "animation",
            Self::Layers => "layers",
            Self::Layout => "layout",
            Self::Keyboard => "keyboard",
            Self::Cloud => "cloud",
            Self::Wifi => "wifi",
            Self::Bluetooth => "bluetooth",
            Self::Accessibility => "accessibility",
            Self::Shield => "shield",
            Self::Calculator => "calculator",
            Self::Battery => "battery",
            Self::Location => "location",
            Self::Phone => "phone",
            Self::Chat => "chat",
            Self::Power => "power",
            Self::WindowMinimize => "window-minimize",
            Self::WindowMaximize => "window-maximize",
            Self::WindowRestore => "window-restore",
            Self::WindowClose => "window-close",
        }
    }

    /// Parses a canonical kebab-case icon identifier back into an [`IconName`].
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "chevron-up" => Some(Self::ChevronUp),
            "chevron-down" => Some(Self::ChevronDown),
            "chevron-left" => Some(Self::ChevronLeft),
            "chevron-right" => Some(Self::ChevronRight),
            "arrow-left" => Some(Self::ArrowLeft),
            "arrow-right" => Some(Self::ArrowRight),
            "arrow-up" => Some(Self::ArrowUp),
            "arrow-down" => Some(Self::ArrowDown),
            "back" => Some(Self::Back),
            "forward" => Some(Self::Forward),
            "home" => Some(Self::Home),
            "navigation" => Some(Self::Navigation),
            "more-horizontal" => Some(Self::MoreHorizontal),
            "more-vertical" => Some(Self::MoreVertical),
            "open-in-new" => Some(Self::OpenInNew),
            "all-apps" => Some(Self::AllApps),
            "add" => Some(Self::Add),
            "subtract" => Some(Self::Subtract),
            "dismiss" => Some(Self::Dismiss),
            "checkmark" => Some(Self::Checkmark),
            "indeterminate-dash" => Some(Self::IndeterminateDash),
            "search" => Some(Self::Search),
            "edit" => Some(Self::Edit),
            "delete" => Some(Self::Delete),
            "copy" => Some(Self::Copy),
            "cut" => Some(Self::Cut),
            "paste" => Some(Self::Paste),
            "save" => Some(Self::Save),
            "save-as" => Some(Self::SaveAs),
            "undo" => Some(Self::Undo),
            "redo" => Some(Self::Redo),
            "refresh" => Some(Self::Refresh),
            "sync" => Some(Self::Sync),
            "share" => Some(Self::Share),
            "download" => Some(Self::Download),
            "upload" => Some(Self::Upload),
            "filter" => Some(Self::Filter),
            "sort" => Some(Self::Sort),
            "settings" => Some(Self::Settings),
            "zoom-in" => Some(Self::ZoomIn),
            "zoom-out" => Some(Self::ZoomOut),
            "send" => Some(Self::Send),
            "attach" => Some(Self::Attach),
            "print" => Some(Self::Print),
            "rename" => Some(Self::Rename),
            "select-all" => Some(Self::SelectAll),
            "new-folder" => Some(Self::NewFolder),
            "new-window" => Some(Self::NewWindow),
            "archive" => Some(Self::Archive),
            "bookmark" => Some(Self::Bookmark),
            "history" => Some(Self::History),
            "unpin" => Some(Self::Unpin),
            "bold" => Some(Self::Bold),
            "italic" => Some(Self::Italic),
            "underline" => Some(Self::Underline),
            "strikethrough" => Some(Self::Strikethrough),
            "align-left" => Some(Self::AlignLeft),
            "align-center" => Some(Self::AlignCenter),
            "align-right" => Some(Self::AlignRight),
            "bullet-list" => Some(Self::BulletList),
            "numbered-list" => Some(Self::NumberedList),
            "indent-increase" => Some(Self::IndentIncrease),
            "indent-decrease" => Some(Self::IndentDecrease),
            "font" => Some(Self::Font),
            "font-size" => Some(Self::FontSize),
            "highlight" => Some(Self::Highlight),
            "font-color" => Some(Self::FontColor),
            "clear-formatting" => Some(Self::ClearFormatting),
            "eye" => Some(Self::Eye),
            "eye-off" => Some(Self::EyeOff),
            "info" => Some(Self::Info),
            "checkmark-circle" => Some(Self::CheckmarkCircle),
            "warning" => Some(Self::Warning),
            "error-circle" => Some(Self::ErrorCircle),
            "question-circle" => Some(Self::QuestionCircle),
            "star" => Some(Self::Star),
            "heart" => Some(Self::Heart),
            "flag" => Some(Self::Flag),
            "pin" => Some(Self::Pin),
            "lock" => Some(Self::Lock),
            "unlock" => Some(Self::Unlock),
            "mail" => Some(Self::Mail),
            "bell" => Some(Self::Bell),
            "calendar" => Some(Self::Calendar),
            "clock" => Some(Self::Clock),
            "color" => Some(Self::Color),
            "person" => Some(Self::Person),
            "people" => Some(Self::People),
            "folder" => Some(Self::Folder),
            "folder-open" => Some(Self::FolderOpen),
            "document" => Some(Self::Document),
            "image" => Some(Self::Image),
            "code" => Some(Self::Code),
            "terminal" => Some(Self::Terminal),
            "globe" => Some(Self::Globe),
            "link" => Some(Self::Link),
            "tag" => Some(Self::Tag),
            "book" => Some(Self::Book),
            "library" => Some(Self::Library),
            "sparkle" => Some(Self::Sparkle),
            "dark-theme" => Some(Self::DarkTheme),
            "light-theme" => Some(Self::LightTheme),
            "contrast" => Some(Self::Contrast),
            "play" => Some(Self::Play),
            "pause" => Some(Self::Pause),
            "stop" => Some(Self::Stop),
            "previous" => Some(Self::Previous),
            "next" => Some(Self::Next),
            "fast-forward" => Some(Self::FastForward),
            "rewind" => Some(Self::Rewind),
            "shuffle" => Some(Self::Shuffle),
            "repeat" => Some(Self::Repeat),
            "repeat-one" => Some(Self::RepeatOne),
            "full-screen" => Some(Self::FullScreen),
            "exit-full-screen" => Some(Self::ExitFullScreen),
            "camera" => Some(Self::Camera),
            "video" => Some(Self::Video),
            "microphone" => Some(Self::Microphone),
            "volume" => Some(Self::Volume),
            "volume-mute" => Some(Self::VolumeMute),
            "closed-caption" => Some(Self::ClosedCaption),
            "headphones" => Some(Self::Headphones),
            "list" => Some(Self::List),
            "grid" => Some(Self::Grid),
            "table" => Some(Self::Table),
            "window" => Some(Self::Window),
            "design" => Some(Self::Design),
            "animation" => Some(Self::Animation),
            "layers" => Some(Self::Layers),
            "layout" => Some(Self::Layout),
            "keyboard" => Some(Self::Keyboard),
            "cloud" => Some(Self::Cloud),
            "wifi" => Some(Self::Wifi),
            "bluetooth" => Some(Self::Bluetooth),
            "accessibility" => Some(Self::Accessibility),
            "shield" => Some(Self::Shield),
            "calculator" => Some(Self::Calculator),
            "battery" => Some(Self::Battery),
            "location" => Some(Self::Location),
            "phone" => Some(Self::Phone),
            "chat" => Some(Self::Chat),
            "power" => Some(Self::Power),
            "window-minimize" => Some(Self::WindowMinimize),
            "window-maximize" => Some(Self::WindowMaximize),
            "window-restore" => Some(Self::WindowRestore),
            "window-close" => Some(Self::WindowClose),
            _ => None,
        }
    }

    /// Resolves a Windows `Segoe Fluent Icons` Unicode codepoint to a matching
    /// built-in [`IconName`] SVG when one exists.
    #[must_use]
    pub const fn from_segoe_glyph(glyph: char) -> Option<Self> {
        Some(match glyph {
            SegoeGlyph::CHEVRON_UP => Self::ChevronUp,
            SegoeGlyph::CHEVRON_DOWN => Self::ChevronDown,
            SegoeGlyph::CHEVRON_LEFT => Self::ChevronLeft,
            SegoeGlyph::CHEVRON_RIGHT => Self::ChevronRight,
            SegoeGlyph::BACK => Self::Back,
            SegoeGlyph::FORWARD => Self::Forward,
            SegoeGlyph::UP => Self::ArrowUp,
            SegoeGlyph::DOWN => Self::ArrowDown,
            SegoeGlyph::HOME => Self::Home,
            SegoeGlyph::GLOBAL_NAV => Self::Navigation,
            SegoeGlyph::MORE => Self::MoreHorizontal,
            SegoeGlyph::OPEN_IN_NEW => Self::OpenInNew,
            SegoeGlyph::ALL_APPS => Self::AllApps,
            SegoeGlyph::ADD => Self::Add,
            SegoeGlyph::REMOVE => Self::Subtract,
            SegoeGlyph::CANCEL => Self::Dismiss,
            SegoeGlyph::CHECK_MARK => Self::Checkmark,
            SegoeGlyph::CHECKBOX_INDETERMINATE => Self::IndeterminateDash,
            SegoeGlyph::SEARCH => Self::Search,
            SegoeGlyph::EDIT => Self::Edit,
            SegoeGlyph::DELETE => Self::Delete,
            SegoeGlyph::COPY => Self::Copy,
            SegoeGlyph::CUT => Self::Cut,
            SegoeGlyph::PASTE => Self::Paste,
            SegoeGlyph::SAVE => Self::Save,
            SegoeGlyph::SAVE_AS => Self::SaveAs,
            SegoeGlyph::UNDO => Self::Undo,
            SegoeGlyph::REDO => Self::Redo,
            SegoeGlyph::REFRESH => Self::Refresh,
            SegoeGlyph::SYNC => Self::Sync,
            SegoeGlyph::SHARE => Self::Share,
            SegoeGlyph::DOWNLOAD => Self::Download,
            SegoeGlyph::UPLOAD => Self::Upload,
            SegoeGlyph::FILTER => Self::Filter,
            SegoeGlyph::SORT => Self::Sort,
            SegoeGlyph::SETTING => Self::Settings,
            SegoeGlyph::ZOOM_IN => Self::ZoomIn,
            SegoeGlyph::ZOOM_OUT => Self::ZoomOut,
            SegoeGlyph::SEND => Self::Send,
            SegoeGlyph::ATTACH => Self::Attach,
            SegoeGlyph::PRINT => Self::Print,
            SegoeGlyph::RENAME => Self::Rename,
            SegoeGlyph::SELECT_ALL => Self::SelectAll,
            SegoeGlyph::NEW_FOLDER => Self::NewFolder,
            SegoeGlyph::NEW_WINDOW => Self::NewWindow,
            SegoeGlyph::ARCHIVE => Self::Archive,
            SegoeGlyph::BOOKMARKS => Self::Bookmark,
            SegoeGlyph::HISTORY => Self::History,
            SegoeGlyph::UNPIN => Self::Unpin,
            SegoeGlyph::BOLD => Self::Bold,
            SegoeGlyph::ITALIC => Self::Italic,
            SegoeGlyph::UNDERLINE => Self::Underline,
            SegoeGlyph::STRIKETHROUGH => Self::Strikethrough,
            SegoeGlyph::ALIGN_LEFT => Self::AlignLeft,
            SegoeGlyph::ALIGN_CENTER => Self::AlignCenter,
            SegoeGlyph::ALIGN_RIGHT => Self::AlignRight,
            SegoeGlyph::BULLET_LIST => Self::BulletList,
            SegoeGlyph::TEXT_BULLET_LIST_SQUARE => Self::NumberedList,
            SegoeGlyph::DOCK_RIGHT => Self::IndentIncrease,
            SegoeGlyph::DOCK_LEFT => Self::IndentDecrease,
            SegoeGlyph::FONT => Self::Font,
            SegoeGlyph::FONT_SIZE => Self::FontSize,
            SegoeGlyph::HIGHLIGHT => Self::Highlight,
            SegoeGlyph::FONT_COLOR => Self::FontColor,
            SegoeGlyph::CLEAR_SELECTION => Self::ClearFormatting,
            SegoeGlyph::RED_EYE => Self::Eye,
            SegoeGlyph::HIDE => Self::EyeOff,
            SegoeGlyph::INFO => Self::Info,
            SegoeGlyph::COMPLETED => Self::CheckmarkCircle,
            SegoeGlyph::WARNING => Self::Warning,
            SegoeGlyph::ERROR_BADGE => Self::ErrorCircle,
            SegoeGlyph::HELP => Self::QuestionCircle,
            SegoeGlyph::FAVORITE_STAR | SegoeGlyph::FAVORITE_STAR_FILL => Self::Star,
            SegoeGlyph::HEART | SegoeGlyph::HEART_FILL => Self::Heart,
            SegoeGlyph::FLAG => Self::Flag,
            SegoeGlyph::PIN => Self::Pin,
            SegoeGlyph::LOCK => Self::Lock,
            SegoeGlyph::UNLOCK => Self::Unlock,
            SegoeGlyph::MAIL => Self::Mail,
            SegoeGlyph::RINGER => Self::Bell,
            SegoeGlyph::CALENDAR => Self::Calendar,
            SegoeGlyph::CLOCK => Self::Clock,
            SegoeGlyph::COLOR => Self::Color,
            SegoeGlyph::CONTACT => Self::Person,
            SegoeGlyph::PEOPLE => Self::People,
            SegoeGlyph::FOLDER => Self::Folder,
            SegoeGlyph::FOLDER_OPEN => Self::FolderOpen,
            SegoeGlyph::DOCUMENT => Self::Document,
            SegoeGlyph::PHOTO => Self::Image,
            SegoeGlyph::CODE => Self::Code,
            SegoeGlyph::COMMAND_PROMPT => Self::Terminal,
            SegoeGlyph::GLOBE => Self::Globe,
            SegoeGlyph::LINK => Self::Link,
            SegoeGlyph::TAG => Self::Tag,
            SegoeGlyph::BOOK => Self::Book,
            SegoeGlyph::LIBRARY => Self::Library,
            SegoeGlyph::DESIGN => Self::Design,
            SegoeGlyph::QUIET_HOURS => Self::DarkTheme,
            SegoeGlyph::BRIGHTNESS => Self::LightTheme,
            SegoeGlyph::CONTRAST => Self::Contrast,
            SegoeGlyph::PLAY => Self::Play,
            SegoeGlyph::PAUSE => Self::Pause,
            SegoeGlyph::STOP => Self::Stop,
            SegoeGlyph::PREVIOUS => Self::Previous,
            SegoeGlyph::NEXT => Self::Next,
            SegoeGlyph::FAST_FORWARD => Self::FastForward,
            SegoeGlyph::REWIND => Self::Rewind,
            SegoeGlyph::SHUFFLE => Self::Shuffle,
            SegoeGlyph::REPEAT_ALL => Self::Repeat,
            SegoeGlyph::REPEAT_ONE => Self::RepeatOne,
            SegoeGlyph::FULL_SCREEN => Self::FullScreen,
            SegoeGlyph::BACK_TO_WINDOW => Self::ExitFullScreen,
            SegoeGlyph::CAMERA => Self::Camera,
            SegoeGlyph::VIDEO => Self::Video,
            SegoeGlyph::MICROPHONE => Self::Microphone,
            SegoeGlyph::VOLUME => Self::Volume,
            SegoeGlyph::MUTE => Self::VolumeMute,
            SegoeGlyph::CLOSED_CAPTION => Self::ClosedCaption,
            SegoeGlyph::HEADPHONE => Self::Headphones,
            SegoeGlyph::LIST => Self::List,
            SegoeGlyph::GRID_VIEW => Self::Grid,
            SegoeGlyph::VIEW_ALL => Self::Table,
            SegoeGlyph::LIGHTNING_BOLT => Self::Animation,
            SegoeGlyph::MAP_LAYERS => Self::Layers,
            SegoeGlyph::VIEW_DASHBOARD => Self::Layout,
            SegoeGlyph::KEYBOARD_CLASSIC => Self::Keyboard,
            SegoeGlyph::CLOUD => Self::Cloud,
            SegoeGlyph::WIFI => Self::Wifi,
            SegoeGlyph::BLUETOOTH => Self::Bluetooth,
            SegoeGlyph::EASE_OF_ACCESS => Self::Accessibility,
            SegoeGlyph::SHIELD => Self::Shield,
            SegoeGlyph::CALCULATOR => Self::Calculator,
            SegoeGlyph::BATTERY_10 => Self::Battery,
            SegoeGlyph::MAP_PIN => Self::Location,
            SegoeGlyph::PHONE => Self::Phone,
            SegoeGlyph::MESSAGE => Self::Chat,
            SegoeGlyph::POWER_BUTTON => Self::Power,
            SegoeGlyph::CHROME_MINIMIZE => Self::WindowMinimize,
            SegoeGlyph::CHROME_MAXIMIZE => Self::WindowMaximize,
            SegoeGlyph::CHROME_RESTORE => Self::WindowRestore,
            SegoeGlyph::CHROME_CLOSE => Self::WindowClose,
            _ => return None,
        })
    }

    /// Returns the embedded 20×20 Fluent SVG document for this icon.
    ///
    /// Pass `filled = false` for [`IconVariant::Regular`] or `filled = true`
    /// for [`IconVariant::Filled`].
    #[must_use]
    pub const fn svg(&self, filled: bool) -> &'static str {
        use svg::{actions, chrome, formatting, media, media_extended, navigation, system};

        match (self, filled) {
            // Navigation & arrows
            (Self::ChevronUp, false) => navigation::CHEVRON_UP_REGULAR,
            (Self::ChevronUp, true) => navigation::CHEVRON_UP_FILLED,
            (Self::ChevronDown, false) => navigation::CHEVRON_DOWN_REGULAR,
            (Self::ChevronDown, true) => navigation::CHEVRON_DOWN_FILLED,
            (Self::ChevronLeft, false) => navigation::CHEVRON_LEFT_REGULAR,
            (Self::ChevronLeft, true) => navigation::CHEVRON_LEFT_FILLED,
            (Self::ChevronRight, false) => navigation::CHEVRON_RIGHT_REGULAR,
            (Self::ChevronRight, true) => navigation::CHEVRON_RIGHT_FILLED,
            (Self::ArrowLeft, false) => navigation::ARROW_LEFT_REGULAR,
            (Self::ArrowLeft, true) => navigation::ARROW_LEFT_FILLED,
            (Self::ArrowRight, false) => navigation::ARROW_RIGHT_REGULAR,
            (Self::ArrowRight, true) => navigation::ARROW_RIGHT_FILLED,
            (Self::ArrowUp, false) => navigation::ARROW_UP_REGULAR,
            (Self::ArrowUp, true) => navigation::ARROW_UP_FILLED,
            (Self::ArrowDown, false) => navigation::ARROW_DOWN_REGULAR,
            (Self::ArrowDown, true) => navigation::ARROW_DOWN_FILLED,
            (Self::Back, false) => navigation::BACK_REGULAR,
            (Self::Back, true) => navigation::BACK_FILLED,
            (Self::Forward, false) => navigation::FORWARD_REGULAR,
            (Self::Forward, true) => navigation::FORWARD_FILLED,
            (Self::Home, false) => navigation::HOME_REGULAR,
            (Self::Home, true) => navigation::HOME_FILLED,
            (Self::Navigation, false) => navigation::NAVIGATION_REGULAR,
            (Self::Navigation, true) => navigation::NAVIGATION_FILLED,
            (Self::MoreHorizontal, false) => navigation::MORE_HORIZONTAL_REGULAR,
            (Self::MoreHorizontal, true) => navigation::MORE_HORIZONTAL_FILLED,
            (Self::MoreVertical, false) => navigation::MORE_VERTICAL_REGULAR,
            (Self::MoreVertical, true) => navigation::MORE_VERTICAL_FILLED,
            (Self::OpenInNew, false) => navigation::OPEN_IN_NEW_REGULAR,
            (Self::OpenInNew, true) => navigation::OPEN_IN_NEW_FILLED,
            (Self::AllApps, false) => system::ALL_APPS_REGULAR,
            (Self::AllApps, true) => system::ALL_APPS_FILLED,

            // Actions, editing & RichEdit formatting
            (Self::Add, false) => actions::ADD_REGULAR,
            (Self::Add, true) => actions::ADD_FILLED,
            (Self::Subtract, false) => actions::SUBTRACT_REGULAR,
            (Self::Subtract, true) => actions::SUBTRACT_FILLED,
            (Self::Dismiss, false) => actions::DISMISS_REGULAR,
            (Self::Dismiss, true) => actions::DISMISS_FILLED,
            (Self::Checkmark, false) => actions::CHECKMARK_REGULAR,
            (Self::Checkmark, true) => actions::CHECKMARK_FILLED,
            (Self::IndeterminateDash, false) => actions::INDETERMINATE_DASH_REGULAR,
            (Self::IndeterminateDash, true) => actions::INDETERMINATE_DASH_FILLED,
            (Self::Search, false) => actions::SEARCH_REGULAR,
            (Self::Search, true) => actions::SEARCH_FILLED,
            (Self::Edit, false) => actions::EDIT_REGULAR,
            (Self::Edit, true) => actions::EDIT_FILLED,
            (Self::Delete, false) => actions::DELETE_REGULAR,
            (Self::Delete, true) => actions::DELETE_FILLED,
            (Self::Copy, false) => actions::COPY_REGULAR,
            (Self::Copy, true) => actions::COPY_FILLED,
            (Self::Cut, false) => actions::CUT_REGULAR,
            (Self::Cut, true) => actions::CUT_FILLED,
            (Self::Paste, false) => actions::PASTE_REGULAR,
            (Self::Paste, true) => actions::PASTE_FILLED,
            (Self::Save, false) => actions::SAVE_REGULAR,
            (Self::Save, true) => actions::SAVE_FILLED,
            (Self::SaveAs, false) => system::SAVE_AS_REGULAR,
            (Self::SaveAs, true) => system::SAVE_AS_FILLED,
            (Self::Undo, false) => actions::UNDO_REGULAR,
            (Self::Undo, true) => actions::UNDO_FILLED,
            (Self::Redo, false) => actions::REDO_REGULAR,
            (Self::Redo, true) => actions::REDO_FILLED,
            (Self::Refresh, false) => actions::REFRESH_REGULAR,
            (Self::Refresh, true) => actions::REFRESH_FILLED,
            (Self::Sync, false) => actions::SYNC_REGULAR,
            (Self::Sync, true) => actions::SYNC_FILLED,
            (Self::Share, false) => actions::SHARE_REGULAR,
            (Self::Share, true) => actions::SHARE_FILLED,
            (Self::Download, false) => actions::DOWNLOAD_REGULAR,
            (Self::Download, true) => actions::DOWNLOAD_FILLED,
            (Self::Upload, false) => actions::UPLOAD_REGULAR,
            (Self::Upload, true) => actions::UPLOAD_FILLED,
            (Self::Filter, false) => actions::FILTER_REGULAR,
            (Self::Filter, true) => actions::FILTER_FILLED,
            (Self::Sort, false) => actions::SORT_REGULAR,
            (Self::Sort, true) => actions::SORT_FILLED,
            (Self::Settings, false) => actions::SETTINGS_REGULAR,
            (Self::Settings, true) => actions::SETTINGS_FILLED,
            (Self::ZoomIn, false) => actions::ZOOM_IN_REGULAR,
            (Self::ZoomIn, true) => actions::ZOOM_IN_FILLED,
            (Self::ZoomOut, false) => actions::ZOOM_OUT_REGULAR,
            (Self::ZoomOut, true) => actions::ZOOM_OUT_FILLED,
            (Self::Send, false) => actions::SEND_REGULAR,
            (Self::Send, true) => actions::SEND_FILLED,
            (Self::Attach, false) => actions::ATTACH_REGULAR,
            (Self::Attach, true) => actions::ATTACH_FILLED,
            (Self::Print, false) => system::PRINT_REGULAR,
            (Self::Print, true) => system::PRINT_FILLED,
            (Self::Rename, false) => system::RENAME_REGULAR,
            (Self::Rename, true) => system::RENAME_FILLED,
            (Self::SelectAll, false) => system::SELECT_ALL_REGULAR,
            (Self::SelectAll, true) => system::SELECT_ALL_FILLED,
            (Self::NewFolder, false) => system::NEW_FOLDER_REGULAR,
            (Self::NewFolder, true) => system::NEW_FOLDER_FILLED,
            (Self::NewWindow, false) => system::NEW_WINDOW_REGULAR,
            (Self::NewWindow, true) => system::NEW_WINDOW_FILLED,
            (Self::Archive, false) => system::ARCHIVE_REGULAR,
            (Self::Archive, true) => system::ARCHIVE_FILLED,
            (Self::Bookmark, false) => system::BOOKMARK_REGULAR,
            (Self::Bookmark, true) => system::BOOKMARK_FILLED,
            (Self::History, false) => system::HISTORY_REGULAR,
            (Self::History, true) => system::HISTORY_FILLED,
            (Self::Unpin, false) => system::UNPIN_REGULAR,
            (Self::Unpin, true) => system::UNPIN_FILLED,
            (Self::Bold, false) => formatting::BOLD_REGULAR,
            (Self::Bold, true) => formatting::BOLD_FILLED,
            (Self::Italic, false) => formatting::ITALIC_REGULAR,
            (Self::Italic, true) => formatting::ITALIC_FILLED,
            (Self::Underline, false) => formatting::UNDERLINE_REGULAR,
            (Self::Underline, true) => formatting::UNDERLINE_FILLED,
            (Self::Strikethrough, false) => formatting::STRIKETHROUGH_REGULAR,
            (Self::Strikethrough, true) => formatting::STRIKETHROUGH_FILLED,
            (Self::AlignLeft, false) => formatting::ALIGN_LEFT_REGULAR,
            (Self::AlignLeft, true) => formatting::ALIGN_LEFT_FILLED,
            (Self::AlignCenter, false) => formatting::ALIGN_CENTER_REGULAR,
            (Self::AlignCenter, true) => formatting::ALIGN_CENTER_FILLED,
            (Self::AlignRight, false) => formatting::ALIGN_RIGHT_REGULAR,
            (Self::AlignRight, true) => formatting::ALIGN_RIGHT_FILLED,
            (Self::BulletList, false) => formatting::BULLET_LIST_REGULAR,
            (Self::BulletList, true) => formatting::BULLET_LIST_FILLED,
            (Self::NumberedList, false) => formatting::NUMBERED_LIST_REGULAR,
            (Self::NumberedList, true) => formatting::NUMBERED_LIST_FILLED,
            (Self::IndentIncrease, false) => formatting::INDENT_INCREASE_REGULAR,
            (Self::IndentIncrease, true) => formatting::INDENT_INCREASE_FILLED,
            (Self::IndentDecrease, false) => formatting::INDENT_DECREASE_REGULAR,
            (Self::IndentDecrease, true) => formatting::INDENT_DECREASE_FILLED,
            (Self::Font, false) => formatting::FONT_REGULAR,
            (Self::Font, true) => formatting::FONT_FILLED,
            (Self::FontSize, false) => formatting::FONT_SIZE_REGULAR,
            (Self::FontSize, true) => formatting::FONT_SIZE_FILLED,
            (Self::Highlight, false) => formatting::HIGHLIGHT_REGULAR,
            (Self::Highlight, true) => formatting::HIGHLIGHT_FILLED,
            (Self::FontColor, false) => formatting::FONT_COLOR_REGULAR,
            (Self::FontColor, true) => formatting::FONT_COLOR_FILLED,
            (Self::ClearFormatting, false) => formatting::CLEAR_FORMATTING_REGULAR,
            (Self::ClearFormatting, true) => formatting::CLEAR_FORMATTING_FILLED,

            // Input, media, status & system
            (Self::Eye, false) => media::EYE_REGULAR,
            (Self::Eye, true) => media::EYE_FILLED,
            (Self::EyeOff, false) => media::EYE_OFF_REGULAR,
            (Self::EyeOff, true) => media::EYE_OFF_FILLED,
            (Self::Info, false) => media::INFO_REGULAR,
            (Self::Info, true) => media::INFO_FILLED,
            (Self::CheckmarkCircle, false) => media::CHECKMARK_CIRCLE_REGULAR,
            (Self::CheckmarkCircle, true) => media::CHECKMARK_CIRCLE_FILLED,
            (Self::Warning, false) => media::WARNING_REGULAR,
            (Self::Warning, true) => media::WARNING_FILLED,
            (Self::ErrorCircle, false) => media::ERROR_CIRCLE_REGULAR,
            (Self::ErrorCircle, true) => media::ERROR_CIRCLE_FILLED,
            (Self::QuestionCircle, false) => media::QUESTION_CIRCLE_REGULAR,
            (Self::QuestionCircle, true) => media::QUESTION_CIRCLE_FILLED,
            (Self::Star, false) => media::STAR_REGULAR,
            (Self::Star, true) => media::STAR_FILLED,
            (Self::Heart, false) => media::HEART_REGULAR,
            (Self::Heart, true) => media::HEART_FILLED,
            (Self::Flag, false) => media::FLAG_REGULAR,
            (Self::Flag, true) => media::FLAG_FILLED,
            (Self::Pin, false) => media::PIN_REGULAR,
            (Self::Pin, true) => media::PIN_FILLED,
            (Self::Lock, false) => media::LOCK_REGULAR,
            (Self::Lock, true) => media::LOCK_FILLED,
            (Self::Unlock, false) => media::UNLOCK_REGULAR,
            (Self::Unlock, true) => media::UNLOCK_FILLED,
            (Self::Mail, false) => media::MAIL_REGULAR,
            (Self::Mail, true) => media::MAIL_FILLED,
            (Self::Bell, false) => media::BELL_REGULAR,
            (Self::Bell, true) => media::BELL_FILLED,
            (Self::Calendar, false) => media::CALENDAR_REGULAR,
            (Self::Calendar, true) => media::CALENDAR_FILLED,
            (Self::Clock, false) => media::CLOCK_REGULAR,
            (Self::Clock, true) => media::CLOCK_FILLED,
            (Self::Color, false) => media::COLOR_REGULAR,
            (Self::Color, true) => media::COLOR_FILLED,
            (Self::Person, false) => media::PERSON_REGULAR,
            (Self::Person, true) => media::PERSON_FILLED,
            (Self::People, false) => media::PEOPLE_REGULAR,
            (Self::People, true) => media::PEOPLE_FILLED,
            (Self::Folder, false) => media::FOLDER_REGULAR,
            (Self::Folder, true) => media::FOLDER_FILLED,
            (Self::FolderOpen, false) => media::FOLDER_OPEN_REGULAR,
            (Self::FolderOpen, true) => media::FOLDER_OPEN_FILLED,
            (Self::Document, false) => media::DOCUMENT_REGULAR,
            (Self::Document, true) => media::DOCUMENT_FILLED,
            (Self::Image, false) => media::IMAGE_REGULAR,
            (Self::Image, true) => media::IMAGE_FILLED,
            (Self::Code, false) => media::CODE_REGULAR,
            (Self::Code, true) => media::CODE_FILLED,
            (Self::Terminal, false) => system::TERMINAL_REGULAR,
            (Self::Terminal, true) => system::TERMINAL_FILLED,
            (Self::Globe, false) => media::GLOBE_REGULAR,
            (Self::Globe, true) => media::GLOBE_FILLED,
            (Self::Link, false) => media::LINK_REGULAR,
            (Self::Link, true) => media::LINK_FILLED,
            (Self::Tag, false) => media::TAG_REGULAR,
            (Self::Tag, true) => media::TAG_FILLED,
            (Self::Book, false) => media::BOOK_REGULAR,
            (Self::Book, true) => media::BOOK_FILLED,
            (Self::Library, false) => media::LIBRARY_REGULAR,
            (Self::Library, true) => media::LIBRARY_FILLED,
            (Self::Sparkle, false) => media::SPARKLE_REGULAR,
            (Self::Sparkle, true) => media::SPARKLE_FILLED,
            (Self::DarkTheme, false) => media::DARK_THEME_REGULAR,
            (Self::DarkTheme, true) => media::DARK_THEME_FILLED,
            (Self::LightTheme, false) => media::LIGHT_THEME_REGULAR,
            (Self::LightTheme, true) => media::LIGHT_THEME_FILLED,
            (Self::Contrast, false) => media::CONTRAST_REGULAR,
            (Self::Contrast, true) => media::CONTRAST_FILLED,
            (Self::Play, false) => media::PLAY_REGULAR,
            (Self::Play, true) => media::PLAY_FILLED,
            (Self::Pause, false) => media::PAUSE_REGULAR,
            (Self::Pause, true) => media::PAUSE_FILLED,
            (Self::Stop, false) => media_extended::STOP_REGULAR,
            (Self::Stop, true) => media_extended::STOP_FILLED,
            (Self::Previous, false) => media_extended::PREVIOUS_REGULAR,
            (Self::Previous, true) => media_extended::PREVIOUS_FILLED,
            (Self::Next, false) => media_extended::NEXT_REGULAR,
            (Self::Next, true) => media_extended::NEXT_FILLED,
            (Self::FastForward, false) => media_extended::FAST_FORWARD_REGULAR,
            (Self::FastForward, true) => media_extended::FAST_FORWARD_FILLED,
            (Self::Rewind, false) => media_extended::REWIND_REGULAR,
            (Self::Rewind, true) => media_extended::REWIND_FILLED,
            (Self::Shuffle, false) => media_extended::SHUFFLE_REGULAR,
            (Self::Shuffle, true) => media_extended::SHUFFLE_FILLED,
            (Self::Repeat, false) => media_extended::REPEAT_REGULAR,
            (Self::Repeat, true) => media_extended::REPEAT_FILLED,
            (Self::RepeatOne, false) => media_extended::REPEAT_ONE_REGULAR,
            (Self::RepeatOne, true) => media_extended::REPEAT_ONE_FILLED,
            (Self::FullScreen, false) => media_extended::FULL_SCREEN_REGULAR,
            (Self::FullScreen, true) => media_extended::FULL_SCREEN_FILLED,
            (Self::ExitFullScreen, false) => media_extended::EXIT_FULL_SCREEN_REGULAR,
            (Self::ExitFullScreen, true) => media_extended::EXIT_FULL_SCREEN_FILLED,
            (Self::Camera, false) => media_extended::CAMERA_REGULAR,
            (Self::Camera, true) => media_extended::CAMERA_FILLED,
            (Self::Video, false) => media_extended::VIDEO_REGULAR,
            (Self::Video, true) => media_extended::VIDEO_FILLED,
            (Self::Microphone, false) => media_extended::MICROPHONE_REGULAR,
            (Self::Microphone, true) => media_extended::MICROPHONE_FILLED,
            (Self::Volume, false) => media::VOLUME_REGULAR,
            (Self::Volume, true) => media::VOLUME_FILLED,
            (Self::VolumeMute, false) => media::VOLUME_MUTE_REGULAR,
            (Self::VolumeMute, true) => media::VOLUME_MUTE_FILLED,
            (Self::ClosedCaption, false) => media_extended::CLOSED_CAPTION_REGULAR,
            (Self::ClosedCaption, true) => media_extended::CLOSED_CAPTION_FILLED,
            (Self::Headphones, false) => system::HEADPHONES_REGULAR,
            (Self::Headphones, true) => system::HEADPHONES_FILLED,
            (Self::List, false) => media::LIST_REGULAR,
            (Self::List, true) => media::LIST_FILLED,
            (Self::Grid, false) => media::GRID_REGULAR,
            (Self::Grid, true) => media::GRID_FILLED,
            (Self::Table, false) => system::TABLE_REGULAR,
            (Self::Table, true) => system::TABLE_FILLED,
            (Self::Window, false) => system::WINDOW_REGULAR,
            (Self::Window, true) => system::WINDOW_FILLED,
            (Self::Design, false) => system::DESIGN_REGULAR,
            (Self::Design, true) => system::DESIGN_FILLED,
            (Self::Animation, false) => system::ANIMATION_REGULAR,
            (Self::Animation, true) => system::ANIMATION_FILLED,
            (Self::Layers, false) => system::LAYERS_REGULAR,
            (Self::Layers, true) => system::LAYERS_FILLED,
            (Self::Layout, false) => system::LAYOUT_REGULAR,
            (Self::Layout, true) => system::LAYOUT_FILLED,
            (Self::Keyboard, false) => system::KEYBOARD_REGULAR,
            (Self::Keyboard, true) => system::KEYBOARD_FILLED,
            (Self::Cloud, false) => system::CLOUD_REGULAR,
            (Self::Cloud, true) => system::CLOUD_FILLED,
            (Self::Wifi, false) => system::WIFI_REGULAR,
            (Self::Wifi, true) => system::WIFI_FILLED,
            (Self::Bluetooth, false) => system::BLUETOOTH_REGULAR,
            (Self::Bluetooth, true) => system::BLUETOOTH_FILLED,
            (Self::Accessibility, false) => system::ACCESSIBILITY_REGULAR,
            (Self::Accessibility, true) => system::ACCESSIBILITY_FILLED,
            (Self::Shield, false) => system::SHIELD_REGULAR,
            (Self::Shield, true) => system::SHIELD_FILLED,
            (Self::Calculator, false) => system::CALCULATOR_REGULAR,
            (Self::Calculator, true) => system::CALCULATOR_FILLED,
            (Self::Battery, false) => system::BATTERY_REGULAR,
            (Self::Battery, true) => system::BATTERY_FILLED,
            (Self::Location, false) => system::LOCATION_REGULAR,
            (Self::Location, true) => system::LOCATION_FILLED,
            (Self::Phone, false) => system::PHONE_REGULAR,
            (Self::Phone, true) => system::PHONE_FILLED,
            (Self::Chat, false) => system::CHAT_REGULAR,
            (Self::Chat, true) => system::CHAT_FILLED,
            (Self::Power, false) => system::POWER_REGULAR,
            (Self::Power, true) => system::POWER_FILLED,

            // Window chrome caption icons
            (Self::WindowMinimize, false) => chrome::WINDOW_MINIMIZE_REGULAR,
            (Self::WindowMinimize, true) => chrome::WINDOW_MINIMIZE_FILLED,
            (Self::WindowMaximize, false) => chrome::WINDOW_MAXIMIZE_REGULAR,
            (Self::WindowMaximize, true) => chrome::WINDOW_MAXIMIZE_FILLED,
            (Self::WindowRestore, false) => chrome::WINDOW_RESTORE_REGULAR,
            (Self::WindowRestore, true) => chrome::WINDOW_RESTORE_FILLED,
            (Self::WindowClose, false) => chrome::WINDOW_CLOSE_REGULAR,
            (Self::WindowClose, true) => chrome::WINDOW_CLOSE_FILLED,
        }
    }

    /// Returns the embedded SVG document as UTF-8 bytes.
    #[must_use]
    pub const fn svg_bytes(&self, filled: bool) -> &'static [u8] {
        self.svg(filled).as_bytes()
    }

    /// Returns the embedded 20×20 Fluent SVG document for the given [`IconVariant`].
    #[must_use]
    pub const fn svg_for(&self, variant: IconVariant) -> &'static str {
        self.svg(variant.is_filled())
    }

    /// Returns the embedded SVG document bytes for the given [`IconVariant`].
    #[must_use]
    pub const fn svg_bytes_for(&self, variant: IconVariant) -> &'static [u8] {
        self.svg_bytes(variant.is_filled())
    }

    /// Returns `true` if this icon is horizontally directional and should mirror
    /// automatically in right-to-left (RTL) layouts per WinUI 3 bidirectionality
    /// guidelines.
    #[must_use]
    pub const fn default_mirror_in_rtl(&self) -> bool {
        matches!(
            self,
            Self::Back
                | Self::Forward
                | Self::ChevronLeft
                | Self::ChevronRight
                | Self::ArrowLeft
                | Self::ArrowRight
                | Self::Undo
                | Self::Redo
                | Self::OpenInNew
                | Self::Share
                | Self::Send
                | Self::Volume
                | Self::VolumeMute
                | Self::List
                | Self::BulletList
                | Self::NumberedList
                | Self::IndentIncrease
                | Self::IndentDecrease
                | Self::Previous
                | Self::Next
                | Self::FastForward
                | Self::Rewind
                | Self::Animation
        )
    }

    /// Returns the logical [`IconCategory`] for gallery organization.
    #[must_use]
    pub const fn category(&self) -> IconCategory {
        match self {
            Self::ChevronUp
            | Self::ChevronDown
            | Self::ChevronLeft
            | Self::ChevronRight
            | Self::ArrowLeft
            | Self::ArrowRight
            | Self::ArrowUp
            | Self::ArrowDown
            | Self::Back
            | Self::Forward
            | Self::Home
            | Self::Navigation
            | Self::MoreHorizontal
            | Self::MoreVertical
            | Self::OpenInNew
            | Self::AllApps => IconCategory::Navigation,

            Self::Add
            | Self::Subtract
            | Self::Dismiss
            | Self::Checkmark
            | Self::IndeterminateDash
            | Self::Search
            | Self::Edit
            | Self::Delete
            | Self::Copy
            | Self::Cut
            | Self::Paste
            | Self::Save
            | Self::SaveAs
            | Self::Undo
            | Self::Redo
            | Self::Refresh
            | Self::Sync
            | Self::Share
            | Self::Download
            | Self::Upload
            | Self::Filter
            | Self::Sort
            | Self::Settings
            | Self::ZoomIn
            | Self::ZoomOut
            | Self::Send
            | Self::Attach
            | Self::Print
            | Self::Rename
            | Self::SelectAll
            | Self::NewFolder
            | Self::NewWindow
            | Self::Archive
            | Self::Bookmark
            | Self::History
            | Self::Unpin
            | Self::Bold
            | Self::Italic
            | Self::Underline
            | Self::Strikethrough
            | Self::AlignLeft
            | Self::AlignCenter
            | Self::AlignRight
            | Self::BulletList
            | Self::NumberedList
            | Self::IndentIncrease
            | Self::IndentDecrease
            | Self::Font
            | Self::FontSize
            | Self::Highlight
            | Self::FontColor
            | Self::ClearFormatting => IconCategory::Actions,

            Self::Eye
            | Self::EyeOff
            | Self::Info
            | Self::CheckmarkCircle
            | Self::Warning
            | Self::ErrorCircle
            | Self::QuestionCircle
            | Self::Star
            | Self::Heart
            | Self::Flag
            | Self::Pin
            | Self::Lock
            | Self::Unlock
            | Self::Mail
            | Self::Bell
            | Self::Calendar
            | Self::Clock
            | Self::Color
            | Self::Person
            | Self::People
            | Self::Folder
            | Self::FolderOpen
            | Self::Document
            | Self::Image
            | Self::Code
            | Self::Terminal
            | Self::Globe
            | Self::Link
            | Self::Tag
            | Self::Book
            | Self::Library
            | Self::Sparkle
            | Self::DarkTheme
            | Self::LightTheme
            | Self::Contrast
            | Self::Play
            | Self::Pause
            | Self::Stop
            | Self::Previous
            | Self::Next
            | Self::FastForward
            | Self::Rewind
            | Self::Shuffle
            | Self::Repeat
            | Self::RepeatOne
            | Self::FullScreen
            | Self::ExitFullScreen
            | Self::Camera
            | Self::Video
            | Self::Microphone
            | Self::Volume
            | Self::VolumeMute
            | Self::ClosedCaption
            | Self::Headphones
            | Self::List
            | Self::Grid
            | Self::Table
            | Self::Window
            | Self::Design
            | Self::Animation
            | Self::Layers
            | Self::Layout
            | Self::Keyboard
            | Self::Cloud
            | Self::Wifi
            | Self::Bluetooth
            | Self::Accessibility
            | Self::Shield
            | Self::Calculator
            | Self::Battery
            | Self::Location
            | Self::Phone
            | Self::Chat
            | Self::Power => IconCategory::MediaAndStatus,

            Self::WindowMinimize
            | Self::WindowMaximize
            | Self::WindowRestore
            | Self::WindowClose => IconCategory::WindowChrome,
        }
    }

    /// Returns the corresponding Windows `Segoe Fluent Icons` Unicode codepoint
    /// when a direct mapping exists, for optional `FontIcon` or `SymbolIcon`
    /// rendering on Windows.
    #[must_use]
    pub const fn segoe_glyph(&self) -> Option<char> {
        Some(match self {
            Self::ChevronUp => SegoeGlyph::CHEVRON_UP,
            Self::ChevronDown => SegoeGlyph::CHEVRON_DOWN,
            Self::ChevronLeft => SegoeGlyph::CHEVRON_LEFT,
            Self::ChevronRight => SegoeGlyph::CHEVRON_RIGHT,
            Self::ArrowLeft | Self::Back => SegoeGlyph::BACK,
            Self::ArrowRight | Self::Forward => SegoeGlyph::FORWARD,
            Self::ArrowUp => SegoeGlyph::UP,
            Self::ArrowDown => SegoeGlyph::DOWN,
            Self::Home => SegoeGlyph::HOME,
            Self::Navigation => SegoeGlyph::GLOBAL_NAV,
            Self::MoreHorizontal => SegoeGlyph::MORE,
            Self::MoreVertical => SegoeGlyph::MORE_VERTICAL,
            Self::OpenInNew => SegoeGlyph::OPEN_IN_NEW,
            Self::AllApps => SegoeGlyph::ALL_APPS,
            Self::Add => SegoeGlyph::ADD,
            Self::Subtract => SegoeGlyph::REMOVE,
            Self::Dismiss => SegoeGlyph::CANCEL,
            Self::Checkmark => SegoeGlyph::CHECK_MARK,
            Self::IndeterminateDash => SegoeGlyph::CHECKBOX_INDETERMINATE,
            Self::Search => SegoeGlyph::SEARCH,
            Self::Edit => SegoeGlyph::EDIT,
            Self::Delete => SegoeGlyph::DELETE,
            Self::Copy => SegoeGlyph::COPY,
            Self::Cut => SegoeGlyph::CUT,
            Self::Paste => SegoeGlyph::PASTE,
            Self::Save => SegoeGlyph::SAVE,
            Self::SaveAs => SegoeGlyph::SAVE_AS,
            Self::Undo => SegoeGlyph::UNDO,
            Self::Redo => SegoeGlyph::REDO,
            Self::Refresh => SegoeGlyph::REFRESH,
            Self::Sync => SegoeGlyph::SYNC,
            Self::Share => SegoeGlyph::SHARE,
            Self::Download => SegoeGlyph::DOWNLOAD,
            Self::Upload => SegoeGlyph::UPLOAD,
            Self::Filter => SegoeGlyph::FILTER,
            Self::Sort => SegoeGlyph::SORT,
            Self::Settings => SegoeGlyph::SETTING,
            Self::ZoomIn => SegoeGlyph::ZOOM_IN,
            Self::ZoomOut => SegoeGlyph::ZOOM_OUT,
            Self::Send => SegoeGlyph::SEND,
            Self::Attach => SegoeGlyph::ATTACH,
            Self::Print => SegoeGlyph::PRINT,
            Self::Rename => SegoeGlyph::RENAME,
            Self::SelectAll => SegoeGlyph::SELECT_ALL,
            Self::NewFolder => SegoeGlyph::NEW_FOLDER,
            Self::NewWindow => SegoeGlyph::NEW_WINDOW,
            Self::Archive => SegoeGlyph::ARCHIVE,
            Self::Bookmark => SegoeGlyph::BOOKMARKS,
            Self::History => SegoeGlyph::HISTORY,
            Self::Unpin => SegoeGlyph::UNPIN,
            Self::Bold => SegoeGlyph::BOLD,
            Self::Italic => SegoeGlyph::ITALIC,
            Self::Underline => SegoeGlyph::UNDERLINE,
            Self::Strikethrough => SegoeGlyph::STRIKETHROUGH,
            Self::AlignLeft => SegoeGlyph::ALIGN_LEFT,
            Self::AlignCenter => SegoeGlyph::ALIGN_CENTER,
            Self::AlignRight => SegoeGlyph::ALIGN_RIGHT,
            Self::BulletList => SegoeGlyph::BULLET_LIST,
            Self::NumberedList => SegoeGlyph::TEXT_BULLET_LIST_SQUARE,
            Self::IndentIncrease => SegoeGlyph::DOCK_RIGHT,
            Self::IndentDecrease => SegoeGlyph::DOCK_LEFT,
            Self::Font => SegoeGlyph::FONT,
            Self::FontSize => SegoeGlyph::FONT_SIZE,
            Self::Highlight => SegoeGlyph::HIGHLIGHT,
            Self::FontColor => SegoeGlyph::FONT_COLOR,
            Self::ClearFormatting => SegoeGlyph::CLEAR_SELECTION,
            Self::Eye => SegoeGlyph::RED_EYE,
            Self::EyeOff => SegoeGlyph::HIDE,
            Self::Info => SegoeGlyph::INFO,
            Self::CheckmarkCircle => SegoeGlyph::COMPLETED,
            Self::Warning => SegoeGlyph::WARNING,
            Self::ErrorCircle => SegoeGlyph::ERROR_BADGE,
            Self::QuestionCircle => SegoeGlyph::HELP,
            Self::Star => SegoeGlyph::FAVORITE_STAR,
            Self::Heart => SegoeGlyph::HEART,
            Self::Flag => SegoeGlyph::FLAG,
            Self::Pin => SegoeGlyph::PIN,
            Self::Lock => SegoeGlyph::LOCK,
            Self::Unlock => SegoeGlyph::UNLOCK,
            Self::Mail => SegoeGlyph::MAIL,
            Self::Bell => SegoeGlyph::RINGER,
            Self::Calendar => SegoeGlyph::CALENDAR,
            Self::Clock => SegoeGlyph::CLOCK,
            Self::Color => SegoeGlyph::COLOR,
            Self::Person => SegoeGlyph::CONTACT,
            Self::People => SegoeGlyph::PEOPLE,
            Self::Folder => SegoeGlyph::FOLDER,
            Self::FolderOpen => SegoeGlyph::FOLDER_OPEN,
            Self::Document => SegoeGlyph::DOCUMENT,
            Self::Image => SegoeGlyph::PHOTO,
            Self::Code => SegoeGlyph::CODE,
            Self::Terminal => SegoeGlyph::COMMAND_PROMPT,
            Self::Globe => SegoeGlyph::GLOBE,
            Self::Link => SegoeGlyph::LINK,
            Self::Tag => SegoeGlyph::TAG,
            Self::Book => SegoeGlyph::BOOK,
            Self::Library => SegoeGlyph::LIBRARY,
            Self::Sparkle => SegoeGlyph::DESIGN,
            Self::DarkTheme => SegoeGlyph::QUIET_HOURS,
            Self::LightTheme => SegoeGlyph::BRIGHTNESS,
            Self::Contrast => SegoeGlyph::CONTRAST,
            Self::Play => SegoeGlyph::PLAY,
            Self::Pause => SegoeGlyph::PAUSE,
            Self::Stop => SegoeGlyph::STOP,
            Self::Previous => SegoeGlyph::PREVIOUS,
            Self::Next => SegoeGlyph::NEXT,
            Self::FastForward => SegoeGlyph::FAST_FORWARD,
            Self::Rewind => SegoeGlyph::REWIND,
            Self::Shuffle => SegoeGlyph::SHUFFLE,
            Self::Repeat => SegoeGlyph::REPEAT_ALL,
            Self::RepeatOne => SegoeGlyph::REPEAT_ONE,
            Self::FullScreen => SegoeGlyph::FULL_SCREEN,
            Self::ExitFullScreen => SegoeGlyph::BACK_TO_WINDOW,
            Self::Camera => SegoeGlyph::CAMERA,
            Self::Video => SegoeGlyph::VIDEO,
            Self::Microphone => SegoeGlyph::MICROPHONE,
            Self::Volume => SegoeGlyph::VOLUME,
            Self::VolumeMute => SegoeGlyph::MUTE,
            Self::ClosedCaption => SegoeGlyph::CLOSED_CAPTION,
            Self::Headphones => SegoeGlyph::HEADPHONE,
            Self::List => SegoeGlyph::LIST,
            Self::Grid => SegoeGlyph::GRID_VIEW,
            Self::Table => SegoeGlyph::VIEW_ALL,
            Self::Window => SegoeGlyph::NEW_WINDOW,
            Self::Design => SegoeGlyph::DESIGN,
            Self::Animation => SegoeGlyph::LIGHTNING_BOLT,
            Self::Layers => SegoeGlyph::MAP_LAYERS,
            Self::Layout => SegoeGlyph::VIEW_DASHBOARD,
            Self::Keyboard => SegoeGlyph::KEYBOARD_CLASSIC,
            Self::Cloud => SegoeGlyph::CLOUD,
            Self::Wifi => SegoeGlyph::WIFI,
            Self::Bluetooth => SegoeGlyph::BLUETOOTH,
            Self::Accessibility => SegoeGlyph::EASE_OF_ACCESS,
            Self::Shield => SegoeGlyph::SHIELD,
            Self::Calculator => SegoeGlyph::CALCULATOR,
            Self::Battery => SegoeGlyph::BATTERY_10,
            Self::Location => SegoeGlyph::MAP_PIN,
            Self::Phone => SegoeGlyph::PHONE,
            Self::Chat => SegoeGlyph::MESSAGE,
            Self::Power => SegoeGlyph::POWER_BUTTON,
            Self::WindowMinimize => SegoeGlyph::CHROME_MINIMIZE,
            Self::WindowMaximize => SegoeGlyph::CHROME_MAXIMIZE,
            Self::WindowRestore => SegoeGlyph::CHROME_RESTORE,
            Self::WindowClose => SegoeGlyph::CHROME_CLOSE,
        })
    }
}

impl fmt::Display for IconName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl FromStr for IconName {
    type Err = ParseIconNameError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::from_name(s).ok_or(ParseIconNameError)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    /// Minimal SVG path parser that validates command syntax, argument counts,
    /// arc flags, and keeps track of endpoint coordinates to catch geometry typos.
    fn validate_svg_path_data(icon: IconName, filled: bool, d: &str) {
        let bytes = d.as_bytes();
        let mut i = 0usize;
        let len = bytes.len();

        let skip_ws_comma = |idx: &mut usize| {
            while *idx < len && matches!(bytes[*idx], b' ' | b'\t' | b'\r' | b'\n' | b',') {
                *idx += 1;
            }
        };

        let parse_number =
            |idx: &mut usize| -> Option<f64> {
                skip_ws_comma(idx);
                let start = *idx;
                if *idx < len && matches!(bytes[*idx], b'+' | b'-') {
                    *idx += 1;
                }
                let mut has_digits = false;
                while *idx < len && bytes[*idx].is_ascii_digit() {
                    has_digits = true;
                    *idx += 1;
                }
                if *idx < len && bytes[*idx] == b'.' {
                    *idx += 1;
                    while *idx < len && bytes[*idx].is_ascii_digit() {
                        has_digits = true;
                        *idx += 1;
                    }
                }
                if !has_digits {
                    *idx = start;
                    return None;
                }
                if *idx < len && matches!(bytes[*idx], b'e' | b'E') {
                    *idx += 1;
                    if *idx < len && matches!(bytes[*idx], b'+' | b'-') {
                        *idx += 1;
                    }
                    while *idx < len && bytes[*idx].is_ascii_digit() {
                        *idx += 1;
                    }
                }
                let slice = &d[start..*idx];
                Some(slice.parse::<f64>().unwrap_or_else(|e| {
                    panic!("{icon:?} (filled={filled}): bad float `{slice}`: {e}")
                }))
            };

        let parse_flag = |idx: &mut usize| -> u8 {
            skip_ws_comma(idx);
            assert!(
                *idx < len,
                "{icon:?} (filled={filled}): unexpected EOF expecting arc flag in `{d}`"
            );
            let c = bytes[*idx];
            assert!(
                c == b'0' || c == b'1',
                "{icon:?} (filled={filled}): invalid arc flag `{}` at byte {}",
                c as char,
                *idx
            );
            *idx += 1;
            c - b'0'
        };

        let mut errors = Vec::new();
        let mut check_bounds = |x: f64, y: f64, cmd: char| {
            if !x.is_finite() || !y.is_finite() {
                errors.push(format!(
                    "{icon:?} (filled={filled}): non-finite coord ({x}, {y}) in cmd `{cmd}`"
                ));
            } else if !(-0.25..=20.25).contains(&x) || !(-0.25..=20.25).contains(&y) {
                errors.push(format!(
                    "{icon:?} (filled={filled}): coord ({x:.2}, {y:.2}) out of 20x20 viewBox in cmd `{cmd}`"
                ));
            }
        };

        let mut cmd: Option<char> = None;
        let mut cx = 0.0_f64;
        let mut cy = 0.0_f64;
        let mut sx = 0.0_f64;
        let mut sy = 0.0_f64;
        let mut command_count = 0usize;

        loop {
            skip_ws_comma(&mut i);
            if i >= len {
                break;
            }

            if bytes[i].is_ascii_alphabetic() {
                cmd = Some(bytes[i] as char);
                i += 1;
            }
            let current = cmd.unwrap_or_else(|| {
                panic!("{icon:?} (filled={filled}): missing initial path command in `{d}`")
            });
            command_count += 1;

            match current {
                'M' | 'm' => {
                    let x = parse_number(&mut i).expect("M x");
                    let y = parse_number(&mut i).expect("M y");
                    if current == 'M' {
                        cx = x;
                        cy = y;
                    } else {
                        cx += x;
                        cy += y;
                    }
                    sx = cx;
                    sy = cy;
                    check_bounds(cx, cy, current);
                    cmd = Some(if current == 'M' { 'L' } else { 'l' });
                }
                'L' | 'l' | 'T' | 't' => {
                    let x = parse_number(&mut i).expect("L/T x");
                    let y = parse_number(&mut i).expect("L/T y");
                    if current.is_ascii_uppercase() {
                        cx = x;
                        cy = y;
                    } else {
                        cx += x;
                        cy += y;
                    }
                    check_bounds(cx, cy, current);
                }
                'H' | 'h' => {
                    let x = parse_number(&mut i).expect("H x");
                    if current == 'H' {
                        cx = x;
                    } else {
                        cx += x;
                    }
                    check_bounds(cx, cy, current);
                }
                'V' | 'v' => {
                    let y = parse_number(&mut i).expect("V y");
                    if current == 'V' {
                        cy = y;
                    } else {
                        cy += y;
                    }
                    check_bounds(cx, cy, current);
                }
                'C' | 'c' => {
                    let _x1 = parse_number(&mut i).expect("C x1");
                    let _y1 = parse_number(&mut i).expect("C y1");
                    let _x2 = parse_number(&mut i).expect("C x2");
                    let _y2 = parse_number(&mut i).expect("C y2");
                    let x = parse_number(&mut i).expect("C x");
                    let y = parse_number(&mut i).expect("C y");
                    if current == 'C' {
                        cx = x;
                        cy = y;
                    } else {
                        cx += x;
                        cy += y;
                    }
                    check_bounds(cx, cy, current);
                }
                'S' | 's' | 'Q' | 'q' => {
                    let _x1 = parse_number(&mut i).expect("S/Q x1");
                    let _y1 = parse_number(&mut i).expect("S/Q y1");
                    let x = parse_number(&mut i).expect("S/Q x");
                    let y = parse_number(&mut i).expect("S/Q y");
                    if current.is_ascii_uppercase() {
                        cx = x;
                        cy = y;
                    } else {
                        cx += x;
                        cy += y;
                    }
                    check_bounds(cx, cy, current);
                }
                'A' | 'a' => {
                    let rx = parse_number(&mut i).expect("A rx");
                    let ry = parse_number(&mut i).expect("A ry");
                    let _rot = parse_number(&mut i).expect("A rot");
                    let _large = parse_flag(&mut i);
                    let _sweep = parse_flag(&mut i);
                    let x = parse_number(&mut i).expect("A x");
                    let y = parse_number(&mut i).expect("A y");
                    assert!(
                        rx >= 0.0 && ry >= 0.0,
                        "{icon:?} (filled={filled}): negative arc radii ({rx}, {ry})"
                    );
                    if current == 'A' {
                        cx = x;
                        cy = y;
                    } else {
                        cx += x;
                        cy += y;
                    }
                    check_bounds(cx, cy, current);
                }
                'Z' | 'z' => {
                    cx = sx;
                    cy = sy;
                }
                other => {
                    panic!("{icon:?} (filled={filled}): unsupported SVG path command `{other}`");
                }
            }
        }

        assert!(
            command_count > 0,
            "{icon:?} (filled={filled}): SVG path `d` has no commands"
        );
        if !errors.is_empty() {
            panic!("SVG geometry errors:\n{}", errors.join("\n"));
        }
    }

    #[test]
    fn catalog_size_and_unique_names_and_roundtrips() {
        assert!(
            IconName::ALL.len() >= 130,
            "expected at least 130 icons, got {}",
            IconName::ALL.len()
        );

        let mut seen_names = HashSet::new();
        let mut seen_variants = HashSet::new();

        for &icon in IconName::ALL {
            assert!(
                seen_variants.insert(icon),
                "duplicate icon variant in IconName::ALL: {icon:?}"
            );

            let name = icon.name();
            assert!(!name.is_empty(), "empty name for {icon:?}");
            assert!(
                name.bytes()
                    .all(|b| b.is_ascii_lowercase() || b == b'-' || b.is_ascii_digit()),
                "icon name `{name}` must be lowercase ASCII kebab-case"
            );
            assert!(
                seen_names.insert(name),
                "duplicate icon name `{name}` in IconName::ALL"
            );

            assert_eq!(
                IconName::from_name(name),
                Some(icon),
                "from_name roundtrip failed for `{name}`"
            );
            assert_eq!(icon.to_string(), name);
            assert_eq!(name.parse::<IconName>(), Ok(icon));
        }

        assert_eq!(IconName::from_name(""), None);
        assert_eq!(IconName::from_name("nonexistent-icon"), None);
        assert_eq!(IconName::from_name("ChevronUp"), None);
        assert!("unknown".parse::<IconName>().is_err());
    }

    #[test]
    fn all_svgs_are_valid_current_color_20x20_paths() {
        for &icon in IconName::ALL {
            let regular = icon.svg(false);
            let filled = icon.svg(true);

            assert_ne!(
                regular, filled,
                "{icon:?} should have distinct Regular and Filled SVGs"
            );
            assert_eq!(icon.svg_for(IconVariant::Regular), regular);
            assert_eq!(icon.svg_for(IconVariant::Filled), filled);
            assert_eq!(icon.svg_bytes(false), regular.as_bytes());
            assert_eq!(icon.svg_bytes(true), filled.as_bytes());
            assert_eq!(icon.svg_bytes_for(IconVariant::Regular), regular.as_bytes());
            assert_eq!(icon.svg_bytes_for(IconVariant::Filled), filled.as_bytes());

            for (is_filled, svg) in [(false, regular), (true, filled)] {
                assert!(
                    svg.starts_with("<svg "),
                    "{icon:?} (filled={is_filled}) must start with `<svg `"
                );
                assert!(
                    svg.ends_with("</svg>"),
                    "{icon:?} (filled={is_filled}) must end with `</svg>`"
                );
                assert!(
                    svg.contains(r#"xmlns="http://www.w3.org/2000/svg""#),
                    "{icon:?} (filled={is_filled}) missing SVG xmlns"
                );
                assert!(
                    svg.contains(r#"viewBox="0 0 20 20""#),
                    "{icon:?} (filled={is_filled}) missing viewBox=\"0 0 20 20\""
                );
                assert!(
                    svg.contains(r#"fill="currentColor""#),
                    "{icon:?} (filled={is_filled}) missing fill=\"currentColor\""
                );
                assert!(
                    !svg.contains("stroke="),
                    "{icon:?} (filled={is_filled}) must use filled paths rather than stroke="
                );
                assert!(
                    !svg.contains('#'),
                    "{icon:?} (filled={is_filled}) must not hardcode hex colors"
                );

                // Extract every path `d="..."` attribute and validate its geometry.
                let mut rest = svg;
                let mut path_count = 0usize;
                while let Some(pos) = rest.find(" d=\"") {
                    rest = &rest[pos + 4..];
                    let end = rest
                        .find('"')
                        .unwrap_or_else(|| panic!("{icon:?}: unterminated d attribute"));
                    let d = &rest[..end];
                    assert!(!d.is_empty(), "{icon:?} (filled={is_filled}): empty d path");
                    validate_svg_path_data(icon, is_filled, d);
                    path_count += 1;
                    rest = &rest[end + 1..];
                }
                assert!(
                    path_count >= 1,
                    "{icon:?} (filled={is_filled}) must contain at least one <path d=\"...\">"
                );
            }
        }
    }

    #[test]
    fn rtl_mirroring_defaults_match_directional_icons() {
        let must_mirror = [
            IconName::Back,
            IconName::Forward,
            IconName::ChevronLeft,
            IconName::ChevronRight,
            IconName::ArrowLeft,
            IconName::ArrowRight,
            IconName::Undo,
            IconName::Redo,
            IconName::OpenInNew,
            IconName::Share,
            IconName::Send,
            IconName::Volume,
            IconName::VolumeMute,
            IconName::List,
            IconName::BulletList,
            IconName::NumberedList,
            IconName::IndentIncrease,
            IconName::IndentDecrease,
            IconName::Previous,
            IconName::Next,
            IconName::FastForward,
            IconName::Rewind,
            IconName::Animation,
        ];
        for icon in must_mirror {
            assert!(
                icon.default_mirror_in_rtl(),
                "{icon:?} should mirror in RTL"
            );
        }

        let must_not_mirror = [
            IconName::ChevronUp,
            IconName::ChevronDown,
            IconName::ArrowUp,
            IconName::ArrowDown,
            IconName::Home,
            IconName::Navigation,
            IconName::Add,
            IconName::Subtract,
            IconName::Dismiss,
            IconName::Checkmark,
            IconName::Search,
            IconName::Settings,
            IconName::Bold,
            IconName::Italic,
            IconName::Underline,
            IconName::Stop,
            IconName::Cloud,
            IconName::Wifi,
            IconName::Shield,
            IconName::Info,
            IconName::Warning,
            IconName::ErrorCircle,
            IconName::Clock,
            IconName::Calendar,
            IconName::WindowMinimize,
            IconName::WindowMaximize,
            IconName::WindowRestore,
            IconName::WindowClose,
        ];
        for icon in must_not_mirror {
            assert!(
                !icon.default_mirror_in_rtl(),
                "{icon:?} should not mirror in RTL"
            );
        }
    }

    #[test]
    fn segoe_glyph_codepoints_cover_entire_catalog_and_rtl_pairs() {
        assert_eq!(SegoeGlyph::FONT_FAMILY, "Segoe Fluent Icons");
        assert_eq!(SegoeGlyph::GLOBAL_NAV, '\u{E700}');
        assert_eq!(SegoeGlyph::SETTING, '\u{E713}');
        assert_eq!(SegoeGlyph::HOME, '\u{E80F}');
        assert_eq!(SegoeGlyph::BACK, '\u{E72B}');
        assert_eq!(SegoeGlyph::FORWARD, '\u{E72A}');
        assert_eq!(SegoeGlyph::MORE_VERTICAL, '\u{E712}');
        assert_eq!(IconName::MoreVertical.segoe_glyph(), Some('\u{E712}'));
        assert_eq!(SegoeGlyph::BOLD, '\u{E8DD}');
        assert_eq!(SegoeGlyph::ITALIC, '\u{E8DB}');
        assert_eq!(SegoeGlyph::UNDERLINE, '\u{E8DC}');
        assert_eq!(SegoeGlyph::STRIKETHROUGH, '\u{EDE0}');
        assert_eq!(SegoeGlyph::STOP, '\u{E71A}');
        assert_eq!(SegoeGlyph::PREVIOUS, '\u{E892}');
        assert_eq!(SegoeGlyph::NEXT, '\u{E893}');
        assert_eq!(SegoeGlyph::CLOSED_CAPTION, '\u{E7F0}');
        assert_eq!(SegoeGlyph::CLOUD, '\u{E753}');
        assert_eq!(SegoeGlyph::WIFI, '\u{E701}');
        assert_eq!(SegoeGlyph::BLUETOOTH, '\u{E702}');
        assert_eq!(SegoeGlyph::EASE_OF_ACCESS, '\u{E776}');
        assert_eq!(SegoeGlyph::SHIELD, '\u{EA18}');
        assert_eq!(SegoeGlyph::CALCULATOR, '\u{E8EF}');
        assert_eq!(SegoeGlyph::COMMAND_PROMPT, '\u{E756}');
        assert_eq!(SegoeGlyph::CHROME_MINIMIZE, '\u{E921}');
        assert_eq!(SegoeGlyph::CHROME_MAXIMIZE, '\u{E922}');
        assert_eq!(SegoeGlyph::CHROME_RESTORE, '\u{E923}');
        assert_eq!(SegoeGlyph::CHROME_CLOSE, '\u{E8BB}');
        assert_eq!(segoe_glyph::SETTING, SegoeGlyph::SETTING);

        // Every IconName in the catalog must map to a valid PUA Segoe Fluent Icons glyph
        // and reverse-resolve via IconName::from_segoe_glyph.
        for &icon in IconName::ALL {
            let glyph = icon
                .segoe_glyph()
                .unwrap_or_else(|| panic!("{icon:?} missing SegoeGlyph mapping"));
            assert!(
                ('\u{E000}'..='\u{F8FF}').contains(&glyph),
                "{icon:?} mapped to non-PUA codepoint U+{:04X}",
                glyph as u32
            );
            assert!(
                IconName::from_segoe_glyph(glyph).is_some(),
                "from_segoe_glyph returned None for {icon:?} (U+{:04X})",
                glyph as u32
            );
        }

        // Verify bidirectional RTL glyph mirroring is involutive.
        let rtl_pairs = [
            (SegoeGlyph::BACK, SegoeGlyph::FORWARD),
            (SegoeGlyph::CHEVRON_LEFT, SegoeGlyph::CHEVRON_RIGHT),
            (SegoeGlyph::PREVIOUS, SegoeGlyph::NEXT),
            (SegoeGlyph::FAST_FORWARD, SegoeGlyph::REWIND),
            (SegoeGlyph::UNDO, SegoeGlyph::REDO),
            (SegoeGlyph::ALIGN_LEFT, SegoeGlyph::ALIGN_RIGHT),
            (SegoeGlyph::DOCK_LEFT, SegoeGlyph::DOCK_RIGHT),
            (SegoeGlyph::BULLET_LIST, SegoeGlyph::BULLETED_LIST_MIRRORED),
            (SegoeGlyph::LIST, SegoeGlyph::LIST_MIRRORED),
            (SegoeGlyph::SEND, SegoeGlyph::SEND_MIRRORED),
            (SegoeGlyph::HELP, SegoeGlyph::HELP_MIRRORED),
        ];
        for (ltr, rtl) in rtl_pairs {
            assert_eq!(SegoeGlyph::mirrored_rtl(ltr), Some(rtl));
            assert_eq!(SegoeGlyph::mirrored_rtl(rtl), Some(ltr));
        }
        assert_eq!(SegoeGlyph::mirrored_rtl(SegoeGlyph::HOME), None);
    }

    #[test]
    fn symbol_enum_roundtrips_and_maps_to_icons_and_segoe() {
        assert!(
            Symbol::ALL.len() >= 90,
            "expected at least 90 WinUI Symbols, got {}",
            Symbol::ALL.len()
        );
        let mut seen_names = HashSet::new();
        let mut seen_variants = HashSet::new();

        for &sym in Symbol::ALL {
            assert!(seen_variants.insert(sym), "duplicate Symbol {sym:?}");
            let name = sym.name();
            assert!(seen_names.insert(name), "duplicate Symbol name `{name}`");
            assert_eq!(Symbol::from_name(name), Some(sym));
            assert_eq!(sym.to_string(), name);
            assert_eq!(name.parse::<Symbol>(), Ok(sym));

            let icon: IconName = sym.into();
            assert_eq!(icon, sym.icon_name());
            assert_eq!(sym.default_mirror_in_rtl(), icon.default_mirror_in_rtl());
            let glyph = sym.segoe_glyph();
            assert!(('\u{E000}'..='\u{F8FF}').contains(&glyph));
        }

        assert_eq!(Symbol::Setting.icon_name(), IconName::Settings);
        assert_eq!(Symbol::Setting.segoe_glyph(), SegoeGlyph::SETTING);
        assert_eq!(Symbol::Bold.icon_name(), IconName::Bold);
        assert_eq!(Symbol::Stop.icon_name(), IconName::Stop);
        assert!(Symbol::Back.default_mirror_in_rtl());
        assert!(!Symbol::Home.default_mirror_in_rtl());
        assert_eq!(Symbol::from_name("NonExistent"), None);
        assert!("NonExistent".parse::<Symbol>().is_err());
    }

    #[test]
    fn icon_variant_and_categories_cover_catalog() {
        assert_eq!(IconVariant::default(), IconVariant::Regular);
        assert!(!IconVariant::Regular.is_filled());
        assert!(IconVariant::Filled.is_filled());

        let nav_count = IconName::ALL
            .iter()
            .filter(|i| i.category() == IconCategory::Navigation)
            .count();
        let act_count = IconName::ALL
            .iter()
            .filter(|i| i.category() == IconCategory::Actions)
            .count();
        let media_count = IconName::ALL
            .iter()
            .filter(|i| i.category() == IconCategory::MediaAndStatus)
            .count();
        let chrome_count = IconName::ALL
            .iter()
            .filter(|i| i.category() == IconCategory::WindowChrome)
            .count();

        assert_eq!(nav_count, 16);
        assert!(act_count >= 50);
        assert!(media_count >= 70);
        assert_eq!(chrome_count, 4);
        assert_eq!(
            nav_count + act_count + media_count + chrome_count,
            IconName::ALL.len()
        );
    }
}
