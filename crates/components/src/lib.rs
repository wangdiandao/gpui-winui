//! Core WinUI 3 (Fluent Design System) control families for GPUI.
#![warn(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]

#[cfg(any(feature = "actions", feature = "selection"))]
pub(crate) mod chrome;

#[cfg(feature = "actions")]
pub mod actions;
#[cfg(feature = "display")]
pub mod display;
#[cfg(feature = "feedback")]
pub mod feedback;
#[cfg(feature = "inputs")]
pub mod inputs;
#[cfg(feature = "layout")]
pub mod layout;
#[cfg(feature = "navigation")]
pub mod navigation;
#[cfg(feature = "overlays")]
pub mod overlays;
#[cfg(feature = "selection")]
pub mod selection;
#[cfg(feature = "surfaces")]
pub mod surfaces;

#[cfg(feature = "actions")]
pub use actions::{
    Button, ButtonStyle, DEFAULT_REPEAT_DELAY, DEFAULT_REPEAT_INTERVAL, DropDownButton,
    HyperlinkButton, RepeatButton, SplitButton, ToggleButton, ToggleSplitButton,
};

#[cfg(feature = "display")]
pub use display::{
    BitmapIcon, FontIcon, Icon, PathIcon, Surface, SurfaceKind, SymbolIcon, TextBlock, TextTrimming,
};

#[cfg(feature = "selection")]
pub use selection::{
    CheckBox, ComboBox, ComboBoxItem, RadioButton, RadioButtonOption, RadioButtons, RatingControl,
    Slider, SliderEvent, SliderState, SliderValue, TickPlacement, ToggleSwitch,
};

#[cfg(feature = "inputs")]
pub use inputs::{
    AutoSuggestBox, AutoSuggestItem, AutoSuggestReason, MultiLineTextBoxState, NumberBox,
    PasswordBox, PasswordRevealMode, SpinButtonPlacementMode, TextBox, TextBoxEvent, TextBoxState,
    TextMaskPattern,
};

#[cfg(feature = "layout")]
pub use layout::{
    Canvas, CanvasItem, ColumnDefinition, Grid, GridItem, GridLength, GridSplitter, Orientation,
    RelativePanel, RelativePanelItem, RowDefinition, StackPanel, Stretch, StretchDirection,
    TwoPaneView, TwoPaneViewMode, TwoPaneViewPriority, TwoPaneViewTallModeConfiguration,
    TwoPaneViewWideModeConfiguration, UniformGrid, VariableSizedWrapGrid,
    VariableSizedWrapGridItem, Viewbox, WrapPanel,
};

#[cfg(feature = "surfaces")]
pub use surfaces::{
    Border, Card, Divider, DividerOrientation, ExpandDirection, Expander, ScrollBar, ScrollViewer,
    ScrollbarAxis, ScrollbarHandle, ScrollbarMode, ScrollbarPlacement, SplitView,
    SplitViewDisplayMode, SplitViewPanePlacement,
};

#[cfg(feature = "feedback")]
pub use feedback::{
    InfoBadge, InfoBadgeContent, InfoBadgeSeverity, InfoBar, InfoBarSeverity, PersonPicture,
    ProgressBar, ProgressRing, ProgressState, ToolTip,
};

#[cfg(feature = "overlays")]
pub use overlays::{
    ContentDialog, ContentDialogButton, Flyout, FlyoutPlacement, MenuFlyout, MenuFlyoutEntry,
    MenuFlyoutItem, MenuFlyoutSeparator, MenuFlyoutSubItem, RadioMenuFlyoutItem, TeachingTip,
    TeachingTipPlacement, ToggleMenuFlyoutItem,
};

#[cfg(feature = "navigation")]
pub use navigation::{
    BreadcrumbBar, BreadcrumbItem, NavigationView, NavigationViewBadge, NavigationViewEntry,
    NavigationViewItem, NavigationViewItemHeader, NavigationViewItemSeparator,
    NavigationViewPaneDisplayMode, Pivot, PivotItem, SelectorBar, SelectorBarItem, TabView,
    TabViewItem, TabWidthMode,
};

/// Registers component-level key bindings for enabled WinUI 3 control families.
pub fn init(_cx: &mut gpui::App) {}
