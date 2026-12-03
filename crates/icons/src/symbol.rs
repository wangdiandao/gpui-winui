//! WinUI 3 `Microsoft.UI.Xaml.Controls.Symbol` standard icon enumeration.
//!
//! Maps official WinUI 3 `Symbol` names to both cross-platform embedded Fluent
//! SVGs ([`IconName`]) and Windows `Segoe Fluent Icons` Unicode codepoints
//! ([`SegoeGlyph`]).
//!
//! Reference: <https://learn.microsoft.com/en-us/windows/windows-app-sdk/api/winrt/microsoft.ui.xaml.controls.symbol>.

use core::fmt;
use core::str::FromStr;

use crate::{IconName, SegoeGlyph};

/// Error returned when parsing an unknown [`Symbol`] identifier via [`FromStr`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseSymbolError;

impl fmt::Display for ParseSymbolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("unknown WinUI Symbol name")
    }
}

impl std::error::Error for ParseSymbolError {}

/// Standard WinUI 3 symbol names matching `Microsoft.UI.Xaml.Controls.Symbol`.
///
/// Use with `SymbolIcon::new(Symbol::...)` or convert directly to [`IconName`]
/// via [`Symbol::icon_name`] / `IconName::from(symbol)` and to a Windows
/// `Segoe Fluent Icons` codepoint via [`Symbol::segoe_glyph`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Symbol {
    // --- Navigation ---
    /// Global navigation / hamburger menu (`GlobalNavigationButton`).
    GlobalNavigationButton,
    /// Navigation back arrow (`Back`).
    Back,
    /// Navigation forward arrow (`Forward`).
    Forward,
    /// Home (`Home`).
    Home,
    /// Overflow ellipsis (`More`).
    More,
    /// Up arrow (`Up`).
    Up,
    /// Open in new window / pane (`OpenPane`).
    OpenPane,
    /// All apps launcher (`AllApps`).
    AllApps,

    // --- Actions & Editing ---
    /// Add / plus (`Add`).
    Add,
    /// Remove / subtract (`Remove`).
    Remove,
    /// Cancel / dismiss (`Cancel`).
    Cancel,
    /// Accept / checkmark (`Accept`).
    Accept,
    /// Find / search (`Find`).
    Find,
    /// Edit / pencil (`Edit`).
    Edit,
    /// Delete / trash (`Delete`).
    Delete,
    /// Copy (`Copy`).
    Copy,
    /// Cut (`Cut`).
    Cut,
    /// Paste (`Paste`).
    Paste,
    /// Save (`Save`).
    Save,
    /// Save local / Save As (`SaveLocal`).
    SaveLocal,
    /// Undo (`Undo`).
    Undo,
    /// Redo (`Redo`).
    Redo,
    /// Refresh (`Refresh`).
    Refresh,
    /// Sync (`Sync`).
    Sync,
    /// Share (`Share`).
    Share,
    /// Download (`Download`).
    Download,
    /// Upload (`Upload`).
    Upload,
    /// Filter (`Filter`).
    Filter,
    /// Sort (`Sort`).
    Sort,
    /// Settings gear (`Setting`).
    Setting,
    /// Zoom in (`ZoomIn`).
    ZoomIn,
    /// Zoom out (`ZoomOut`).
    ZoomOut,
    /// Send (`Send`).
    Send,
    /// Attach (`Attach`).
    Attach,
    /// Print (`Print`).
    Print,
    /// Rename (`Rename`).
    Rename,
    /// Select all (`SelectAll`).
    SelectAll,
    /// New folder (`NewFolder`).
    NewFolder,
    /// New window (`NewWindow`).
    NewWindow,
    /// Bookmarks (`Bookmarks`).
    Bookmarks,
    /// Pin (`Pin`).
    Pin,
    /// Unpin (`UnPin`).
    UnPin,

    // --- RichEdit & Text Formatting ---
    /// Bold (`Bold`).
    Bold,
    /// Italic (`Italic`).
    Italic,
    /// Underline (`Underline`).
    Underline,
    /// Align left (`AlignLeft`).
    AlignLeft,
    /// Align center (`AlignCenter`).
    AlignCenter,
    /// Align right (`AlignRight`).
    AlignRight,
    /// Bulleted list (`Bullets`).
    Bullets,
    /// Font (`Font`).
    Font,
    /// Font size (`FontSize`).
    FontSize,
    /// Font color (`FontColor`).
    FontColor,
    /// Highlight (`Highlight`).
    Highlight,
    /// Clear selection / formatting (`ClearSelection`).
    ClearSelection,

    // --- Media ---
    /// Play (`Play`).
    Play,
    /// Pause (`Pause`).
    Pause,
    /// Stop (`Stop`).
    Stop,
    /// Previous (`Previous`).
    Previous,
    /// Next (`Next`).
    Next,
    /// Shuffle (`Shuffle`).
    Shuffle,
    /// Repeat all (`RepeatAll`).
    RepeatAll,
    /// Repeat one (`RepeatOne`).
    RepeatOne,
    /// Full screen (`FullScreen`).
    FullScreen,
    /// Exit full screen (`BackToWindow`).
    BackToWindow,
    /// Volume (`Volume`).
    Volume,
    /// Mute (`Mute`).
    Mute,
    /// Camera (`Camera`).
    Camera,
    /// Video (`Video`).
    Video,
    /// Microphone (`Microphone`).
    Microphone,
    /// Closed caption (`ClosedCaption`).
    ClosedCaption,
    /// Audio / headphones (`Audio`).
    Audio,

    // --- Objects, Communication & Status ---
    /// Favorite star (`Favorite`).
    Favorite,
    /// Flag (`Flag`).
    Flag,
    /// Tag (`Tag`).
    Tag,
    /// Protected / locked (`ProtectedDocument`).
    ProtectedDocument,
    /// Permissions / unlocked (`Permissions`).
    Permissions,
    /// Mail (`Mail`).
    Mail,
    /// Calendar (`Calendar`).
    Calendar,
    /// Clock (`Clock`).
    Clock,
    /// Contact / person (`Contact`).
    Contact,
    /// People / group (`People`).
    People,
    /// Folder (`Folder`).
    Folder,
    /// Open folder (`OpenLocal`).
    OpenLocal,
    /// Document (`Document`).
    Document,
    /// Pictures / image (`Pictures`).
    Pictures,
    /// Globe / world (`Globe`).
    Globe,
    /// Link (`Link`).
    Link,
    /// Library (`Library`).
    Library,
    /// List (`List`).
    List,
    /// View all / table (`ViewAll`).
    ViewAll,
    /// Help (`Help`).
    Help,
    /// Important / warning (`Important`).
    Important,
    /// Comment / chat (`Comment`).
    Comment,
    /// Phone (`Phone`).
    Phone,
    /// Map pin / location (`MapPin`).
    MapPin,
    /// Calculator (`Calculator`).
    Calculator,
    /// Keyboard (`Keyboard`).
    Keyboard,
}

impl Symbol {
    /// Complete ordered list of every WinUI 3 [`Symbol`] in the catalog.
    pub const ALL: &'static [Self] = &[
        Self::GlobalNavigationButton,
        Self::Back,
        Self::Forward,
        Self::Home,
        Self::More,
        Self::Up,
        Self::OpenPane,
        Self::AllApps,
        Self::Add,
        Self::Remove,
        Self::Cancel,
        Self::Accept,
        Self::Find,
        Self::Edit,
        Self::Delete,
        Self::Copy,
        Self::Cut,
        Self::Paste,
        Self::Save,
        Self::SaveLocal,
        Self::Undo,
        Self::Redo,
        Self::Refresh,
        Self::Sync,
        Self::Share,
        Self::Download,
        Self::Upload,
        Self::Filter,
        Self::Sort,
        Self::Setting,
        Self::ZoomIn,
        Self::ZoomOut,
        Self::Send,
        Self::Attach,
        Self::Print,
        Self::Rename,
        Self::SelectAll,
        Self::NewFolder,
        Self::NewWindow,
        Self::Bookmarks,
        Self::Pin,
        Self::UnPin,
        Self::Bold,
        Self::Italic,
        Self::Underline,
        Self::AlignLeft,
        Self::AlignCenter,
        Self::AlignRight,
        Self::Bullets,
        Self::Font,
        Self::FontSize,
        Self::FontColor,
        Self::Highlight,
        Self::ClearSelection,
        Self::Play,
        Self::Pause,
        Self::Stop,
        Self::Previous,
        Self::Next,
        Self::Shuffle,
        Self::RepeatAll,
        Self::RepeatOne,
        Self::FullScreen,
        Self::BackToWindow,
        Self::Volume,
        Self::Mute,
        Self::Camera,
        Self::Video,
        Self::Microphone,
        Self::ClosedCaption,
        Self::Audio,
        Self::Favorite,
        Self::Flag,
        Self::Tag,
        Self::ProtectedDocument,
        Self::Permissions,
        Self::Mail,
        Self::Calendar,
        Self::Clock,
        Self::Contact,
        Self::People,
        Self::Folder,
        Self::OpenLocal,
        Self::Document,
        Self::Pictures,
        Self::Globe,
        Self::Link,
        Self::Library,
        Self::List,
        Self::ViewAll,
        Self::Help,
        Self::Important,
        Self::Comment,
        Self::Phone,
        Self::MapPin,
        Self::Calculator,
        Self::Keyboard,
    ];

    /// Maps this WinUI 3 [`Symbol`] to its corresponding built-in [`IconName`] SVG.
    #[must_use]
    pub const fn icon_name(self) -> IconName {
        match self {
            Self::GlobalNavigationButton => IconName::Navigation,
            Self::Back => IconName::Back,
            Self::Forward => IconName::Forward,
            Self::Home => IconName::Home,
            Self::More => IconName::MoreHorizontal,
            Self::Up => IconName::ArrowUp,
            Self::OpenPane => IconName::OpenInNew,
            Self::AllApps => IconName::AllApps,
            Self::Add => IconName::Add,
            Self::Remove => IconName::Subtract,
            Self::Cancel => IconName::Dismiss,
            Self::Accept => IconName::Checkmark,
            Self::Find => IconName::Search,
            Self::Edit => IconName::Edit,
            Self::Delete => IconName::Delete,
            Self::Copy => IconName::Copy,
            Self::Cut => IconName::Cut,
            Self::Paste => IconName::Paste,
            Self::Save => IconName::Save,
            Self::SaveLocal => IconName::SaveAs,
            Self::Undo => IconName::Undo,
            Self::Redo => IconName::Redo,
            Self::Refresh => IconName::Refresh,
            Self::Sync => IconName::Sync,
            Self::Share => IconName::Share,
            Self::Download => IconName::Download,
            Self::Upload => IconName::Upload,
            Self::Filter => IconName::Filter,
            Self::Sort => IconName::Sort,
            Self::Setting => IconName::Settings,
            Self::ZoomIn => IconName::ZoomIn,
            Self::ZoomOut => IconName::ZoomOut,
            Self::Send => IconName::Send,
            Self::Attach => IconName::Attach,
            Self::Print => IconName::Print,
            Self::Rename => IconName::Rename,
            Self::SelectAll => IconName::SelectAll,
            Self::NewFolder => IconName::NewFolder,
            Self::NewWindow => IconName::NewWindow,
            Self::Bookmarks => IconName::Bookmark,
            Self::Pin => IconName::Pin,
            Self::UnPin => IconName::Unpin,
            Self::Bold => IconName::Bold,
            Self::Italic => IconName::Italic,
            Self::Underline => IconName::Underline,
            Self::AlignLeft => IconName::AlignLeft,
            Self::AlignCenter => IconName::AlignCenter,
            Self::AlignRight => IconName::AlignRight,
            Self::Bullets => IconName::BulletList,
            Self::Font => IconName::Font,
            Self::FontSize => IconName::FontSize,
            Self::FontColor => IconName::FontColor,
            Self::Highlight => IconName::Highlight,
            Self::ClearSelection => IconName::ClearFormatting,
            Self::Play => IconName::Play,
            Self::Pause => IconName::Pause,
            Self::Stop => IconName::Stop,
            Self::Previous => IconName::Previous,
            Self::Next => IconName::Next,
            Self::Shuffle => IconName::Shuffle,
            Self::RepeatAll => IconName::Repeat,
            Self::RepeatOne => IconName::RepeatOne,
            Self::FullScreen => IconName::FullScreen,
            Self::BackToWindow => IconName::ExitFullScreen,
            Self::Volume => IconName::Volume,
            Self::Mute => IconName::VolumeMute,
            Self::Camera => IconName::Camera,
            Self::Video => IconName::Video,
            Self::Microphone => IconName::Microphone,
            Self::ClosedCaption => IconName::ClosedCaption,
            Self::Audio => IconName::Headphones,
            Self::Favorite => IconName::Star,
            Self::Flag => IconName::Flag,
            Self::Tag => IconName::Tag,
            Self::ProtectedDocument => IconName::Lock,
            Self::Permissions => IconName::Unlock,
            Self::Mail => IconName::Mail,
            Self::Calendar => IconName::Calendar,
            Self::Clock => IconName::Clock,
            Self::Contact => IconName::Person,
            Self::People => IconName::People,
            Self::Folder => IconName::Folder,
            Self::OpenLocal => IconName::FolderOpen,
            Self::Document => IconName::Document,
            Self::Pictures => IconName::Image,
            Self::Globe => IconName::Globe,
            Self::Link => IconName::Link,
            Self::Library => IconName::Library,
            Self::List => IconName::List,
            Self::ViewAll => IconName::Table,
            Self::Help => IconName::QuestionCircle,
            Self::Important => IconName::Warning,
            Self::Comment => IconName::Chat,
            Self::Phone => IconName::Phone,
            Self::MapPin => IconName::Location,
            Self::Calculator => IconName::Calculator,
            Self::Keyboard => IconName::Keyboard,
        }
    }

    /// Returns the Windows `Segoe Fluent Icons` Unicode codepoint for this symbol.
    #[must_use]
    pub const fn segoe_glyph(self) -> char {
        match self.icon_name().segoe_glyph() {
            Some(ch) => ch,
            None => SegoeGlyph::MORE,
        }
    }

    /// Returns `true` if this symbol should automatically mirror in RTL layouts.
    #[must_use]
    pub const fn default_mirror_in_rtl(self) -> bool {
        self.icon_name().default_mirror_in_rtl()
    }

    /// Returns the official PascalCase WinUI 3 `Symbol` identifier.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::GlobalNavigationButton => "GlobalNavigationButton",
            Self::Back => "Back",
            Self::Forward => "Forward",
            Self::Home => "Home",
            Self::More => "More",
            Self::Up => "Up",
            Self::OpenPane => "OpenPane",
            Self::AllApps => "AllApps",
            Self::Add => "Add",
            Self::Remove => "Remove",
            Self::Cancel => "Cancel",
            Self::Accept => "Accept",
            Self::Find => "Find",
            Self::Edit => "Edit",
            Self::Delete => "Delete",
            Self::Copy => "Copy",
            Self::Cut => "Cut",
            Self::Paste => "Paste",
            Self::Save => "Save",
            Self::SaveLocal => "SaveLocal",
            Self::Undo => "Undo",
            Self::Redo => "Redo",
            Self::Refresh => "Refresh",
            Self::Sync => "Sync",
            Self::Share => "Share",
            Self::Download => "Download",
            Self::Upload => "Upload",
            Self::Filter => "Filter",
            Self::Sort => "Sort",
            Self::Setting => "Setting",
            Self::ZoomIn => "ZoomIn",
            Self::ZoomOut => "ZoomOut",
            Self::Send => "Send",
            Self::Attach => "Attach",
            Self::Print => "Print",
            Self::Rename => "Rename",
            Self::SelectAll => "SelectAll",
            Self::NewFolder => "NewFolder",
            Self::NewWindow => "NewWindow",
            Self::Bookmarks => "Bookmarks",
            Self::Pin => "Pin",
            Self::UnPin => "UnPin",
            Self::Bold => "Bold",
            Self::Italic => "Italic",
            Self::Underline => "Underline",
            Self::AlignLeft => "AlignLeft",
            Self::AlignCenter => "AlignCenter",
            Self::AlignRight => "AlignRight",
            Self::Bullets => "Bullets",
            Self::Font => "Font",
            Self::FontSize => "FontSize",
            Self::FontColor => "FontColor",
            Self::Highlight => "Highlight",
            Self::ClearSelection => "ClearSelection",
            Self::Play => "Play",
            Self::Pause => "Pause",
            Self::Stop => "Stop",
            Self::Previous => "Previous",
            Self::Next => "Next",
            Self::Shuffle => "Shuffle",
            Self::RepeatAll => "RepeatAll",
            Self::RepeatOne => "RepeatOne",
            Self::FullScreen => "FullScreen",
            Self::BackToWindow => "BackToWindow",
            Self::Volume => "Volume",
            Self::Mute => "Mute",
            Self::Camera => "Camera",
            Self::Video => "Video",
            Self::Microphone => "Microphone",
            Self::ClosedCaption => "ClosedCaption",
            Self::Audio => "Audio",
            Self::Favorite => "Favorite",
            Self::Flag => "Flag",
            Self::Tag => "Tag",
            Self::ProtectedDocument => "ProtectedDocument",
            Self::Permissions => "Permissions",
            Self::Mail => "Mail",
            Self::Calendar => "Calendar",
            Self::Clock => "Clock",
            Self::Contact => "Contact",
            Self::People => "People",
            Self::Folder => "Folder",
            Self::OpenLocal => "OpenLocal",
            Self::Document => "Document",
            Self::Pictures => "Pictures",
            Self::Globe => "Globe",
            Self::Link => "Link",
            Self::Library => "Library",
            Self::List => "List",
            Self::ViewAll => "ViewAll",
            Self::Help => "Help",
            Self::Important => "Important",
            Self::Comment => "Comment",
            Self::Phone => "Phone",
            Self::MapPin => "MapPin",
            Self::Calculator => "Calculator",
            Self::Keyboard => "Keyboard",
        }
    }

    /// Parses an official PascalCase WinUI 3 `Symbol` identifier.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "GlobalNavigationButton" => Some(Self::GlobalNavigationButton),
            "Back" => Some(Self::Back),
            "Forward" => Some(Self::Forward),
            "Home" => Some(Self::Home),
            "More" => Some(Self::More),
            "Up" => Some(Self::Up),
            "OpenPane" => Some(Self::OpenPane),
            "AllApps" => Some(Self::AllApps),
            "Add" => Some(Self::Add),
            "Remove" => Some(Self::Remove),
            "Cancel" => Some(Self::Cancel),
            "Accept" => Some(Self::Accept),
            "Find" => Some(Self::Find),
            "Edit" => Some(Self::Edit),
            "Delete" => Some(Self::Delete),
            "Copy" => Some(Self::Copy),
            "Cut" => Some(Self::Cut),
            "Paste" => Some(Self::Paste),
            "Save" => Some(Self::Save),
            "SaveLocal" => Some(Self::SaveLocal),
            "Undo" => Some(Self::Undo),
            "Redo" => Some(Self::Redo),
            "Refresh" => Some(Self::Refresh),
            "Sync" => Some(Self::Sync),
            "Share" => Some(Self::Share),
            "Download" => Some(Self::Download),
            "Upload" => Some(Self::Upload),
            "Filter" => Some(Self::Filter),
            "Sort" => Some(Self::Sort),
            "Setting" => Some(Self::Setting),
            "ZoomIn" => Some(Self::ZoomIn),
            "ZoomOut" => Some(Self::ZoomOut),
            "Send" => Some(Self::Send),
            "Attach" => Some(Self::Attach),
            "Print" => Some(Self::Print),
            "Rename" => Some(Self::Rename),
            "SelectAll" => Some(Self::SelectAll),
            "NewFolder" => Some(Self::NewFolder),
            "NewWindow" => Some(Self::NewWindow),
            "Bookmarks" => Some(Self::Bookmarks),
            "Pin" => Some(Self::Pin),
            "UnPin" => Some(Self::UnPin),
            "Bold" => Some(Self::Bold),
            "Italic" => Some(Self::Italic),
            "Underline" => Some(Self::Underline),
            "AlignLeft" => Some(Self::AlignLeft),
            "AlignCenter" => Some(Self::AlignCenter),
            "AlignRight" => Some(Self::AlignRight),
            "Bullets" => Some(Self::Bullets),
            "Font" => Some(Self::Font),
            "FontSize" => Some(Self::FontSize),
            "FontColor" => Some(Self::FontColor),
            "Highlight" => Some(Self::Highlight),
            "ClearSelection" => Some(Self::ClearSelection),
            "Play" => Some(Self::Play),
            "Pause" => Some(Self::Pause),
            "Stop" => Some(Self::Stop),
            "Previous" => Some(Self::Previous),
            "Next" => Some(Self::Next),
            "Shuffle" => Some(Self::Shuffle),
            "RepeatAll" => Some(Self::RepeatAll),
            "RepeatOne" => Some(Self::RepeatOne),
            "FullScreen" => Some(Self::FullScreen),
            "BackToWindow" => Some(Self::BackToWindow),
            "Volume" => Some(Self::Volume),
            "Mute" => Some(Self::Mute),
            "Camera" => Some(Self::Camera),
            "Video" => Some(Self::Video),
            "Microphone" => Some(Self::Microphone),
            "ClosedCaption" => Some(Self::ClosedCaption),
            "Audio" => Some(Self::Audio),
            "Favorite" => Some(Self::Favorite),
            "Flag" => Some(Self::Flag),
            "Tag" => Some(Self::Tag),
            "ProtectedDocument" => Some(Self::ProtectedDocument),
            "Permissions" => Some(Self::Permissions),
            "Mail" => Some(Self::Mail),
            "Calendar" => Some(Self::Calendar),
            "Clock" => Some(Self::Clock),
            "Contact" => Some(Self::Contact),
            "People" => Some(Self::People),
            "Folder" => Some(Self::Folder),
            "OpenLocal" => Some(Self::OpenLocal),
            "Document" => Some(Self::Document),
            "Pictures" => Some(Self::Pictures),
            "Globe" => Some(Self::Globe),
            "Link" => Some(Self::Link),
            "Library" => Some(Self::Library),
            "List" => Some(Self::List),
            "ViewAll" => Some(Self::ViewAll),
            "Help" => Some(Self::Help),
            "Important" => Some(Self::Important),
            "Comment" => Some(Self::Comment),
            "Phone" => Some(Self::Phone),
            "MapPin" => Some(Self::MapPin),
            "Calculator" => Some(Self::Calculator),
            "Keyboard" => Some(Self::Keyboard),
            _ => None,
        }
    }
}

impl From<Symbol> for IconName {
    fn from(symbol: Symbol) -> Self {
        symbol.icon_name()
    }
}

impl fmt::Display for Symbol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl FromStr for Symbol {
    type Err = ParseSymbolError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::from_name(s).ok_or(ParseSymbolError)
    }
}
