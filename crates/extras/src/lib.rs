//! Optional desktop WinUI 3 component families for GPUI.
#![warn(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]

#[cfg(any(
    feature = "collections",
    feature = "color-picker",
    feature = "date-time",
    feature = "media",
    feature = "menus-toolbars",
    feature = "rich-text",
    feature = "settings",
    feature = "window-chrome",
))]
mod support;

#[cfg(feature = "collections")]
pub mod collections;
#[cfg(feature = "color-picker")]
pub mod color_picker;
#[cfg(feature = "date-time")]
pub mod date_time;
#[cfg(feature = "media")]
pub mod media;
#[cfg(feature = "menus-toolbars")]
pub mod menus_toolbars;
#[cfg(feature = "rich-text")]
pub mod rich_text;
#[cfg(feature = "settings")]
pub mod settings;
#[cfg(feature = "window-chrome")]
pub mod window_chrome;

#[cfg(feature = "collections")]
pub use collections::{
    DataGrid, DataGridColumn, DataGridRow, FlipView, GridView, GridViewItem, ItemsRepeater,
    ItemsRepeaterLayout, ItemsView, ItemsViewItem, ItemsViewSelectionMode, LinedFlowLayout,
    ListBox, ListBoxItem, ListBoxSelectionMode, ListSelectionMode, ListView, ListViewItem,
    PipsPager, PullDirection, RefreshContainer, RefreshVisualizer, RefreshVisualizerState,
    SemanticZoom, SemanticZoomGroup, SortDirection, StackLayout, SwipeControl, SwipeItem,
    SwipeMode, TreeEntry, TreeEntryState, TreeEvent, TreeItem, TreeSelectionMode, TreeState,
    TreeView, UniformGridLayout,
};

#[cfg(feature = "menus-toolbars")]
pub use menus_toolbars::{
    AppBarButton, AppBarElementContainer, AppBarSeparator, AppBarToggleButton, CommandBar,
    CommandBarButtonItem, CommandBarFlyout, CommandBarItem, CommandBarToggleItem,
    DefaultLabelPosition, MenuBar, MenuBarAction, MenuBarEntry, MenuBarItem, MenuBarSubMenu,
    StandardUICommand, StandardUICommandKind, XamlUICommand,
};

#[cfg(feature = "settings")]
pub use settings::{SettingsCard, SettingsExpander, SettingsExpanderItem};

#[cfg(feature = "color-picker")]
pub use color_picker::{ColorChannelMode, ColorPicker, ColorSpectrumShape, Hsv};

#[cfg(feature = "date-time")]
pub use date_time::{
    CalendarDatePicker, CalendarSelectionMode, CalendarView, CalendarZoomMode, ClockIdentifier,
    Date, DatePicker, Time, TimePicker, Weekday,
};

#[cfg(feature = "media")]
pub use media::{
    MediaTransportControls, format_media_time, format_playback_rate, format_remaining_time,
};

#[cfg(feature = "rich-text")]
pub use rich_text::{
    MarkdownView, RichEditBox, RichEditBoxState, RichEditDocument, RichEditSpan, RichParagraph,
    RichSpan, RichTextAlignment, RichTextBlock, RichTextFormat, winui_markdown_style,
};

#[cfg(feature = "window-chrome")]
pub use window_chrome::{
    CAPTION_BUTTON_WIDTH, CaptionButtonAction, CaptionButtons, MACOS_TRAFFIC_LIGHT_INSET,
    TITLE_BAR_COMPACT_HEIGHT, TITLE_BAR_STANDARD_HEIGHT, TitleBar, TitleBarHeight,
    title_bar_window_options,
};

#[cfg(any(
    feature = "collections",
    feature = "menus-toolbars",
    feature = "settings",
    feature = "date-time",
    feature = "color-picker",
    feature = "media",
    feature = "rich-text",
))]
#[allow(unused_imports)]
use gpui_winui_components as _;

/// Registers key bindings for enabled optional WinUI 3 component families.
pub fn init(_cx: &mut gpui::App) {}
