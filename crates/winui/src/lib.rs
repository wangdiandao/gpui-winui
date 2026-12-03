//! WinUI 3 (Fluent Design System) desktop component library for GPUI.
//!
//! Call [`init`] once at application startup before opening windows with [`WinUiRoot::open_window`].
#![warn(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]

pub use gpui_winui_foundation as foundation;
pub use gpui_winui_icons as icons;
pub use gpui_winui_theme as theme;

#[cfg(any(
    feature = "display",
    feature = "actions",
    feature = "selection",
    feature = "inputs",
    feature = "layout",
    feature = "media",
    feature = "surfaces",
    feature = "feedback",
    feature = "overlays",
    feature = "navigation",
))]
pub use gpui_winui_components as components;

#[cfg(any(
    feature = "collections",
    feature = "menus-toolbars",
    feature = "settings",
    feature = "date-time",
    feature = "color-picker",
    feature = "rich-text",
    feature = "media-controls",
    feature = "window-chrome",
))]
pub use gpui_winui_extras as extras;

#[cfg(feature = "test-support")]
pub use gpui_winui_foundation::test;

pub use gpui_winui_foundation::{
    AccentPalette, AddDeleteKind, AddDeleteThemeTransition, AddDeleteTransitionElement, Argb,
    Backdrop, CheckboxState, ColorRole, ColorScheme, ColorSpec, ConnectedAnimationConfig,
    ConnectedAnimationFrame, ConnectedAnimationService, ContentThemeTransition,
    ContentTransitionElement, ControlBorder, ControlColors, ControlElevations, CornerRadiusRole,
    CornerShape, CubicBezier, Density, DensityMetrics, Direction, DragCapture, EasingCurve,
    ElementSoundKind, ElementSoundPlayer, ElementSoundPlayerState, ElementSpatialAudioMode,
    ElevationBorder, ElevationBorderRole, ElevationBorderSpec, ElevationLevel,
    EntranceThemeTransition, EntranceTransitionElement, FocusVisual, HighContrastPalette,
    InteractionSource, InteractionState, KeyframeTrack, LayoutPolicy, LogicalEdges, LoopClock,
    MaterialBackdrop, MaterialContext, MaterialFallback, MaterialSurface, MotionDuration,
    MotionKeyframe, MotionPolicy, MotionSample, MotionSpec, MotionStatus, PageTransition,
    PageTransitionContainer, PageTransitionFrame, PageTransitionKind, PopupThemeTransition,
    PopupTransitionElement, ReduceMotionPreference, RepositionThemeTransition,
    RepositionTransitionElement, RepositionTransitionState, RetargetTransition, Scrim,
    ShadowLayerSpec, SoundPlaybackEvent, SoundSettings, SoundSink, SpringSpec, SpringTransition,
    TextStyleSpec, ThemeMode, ThemeScope, ThemeTransitionFrame, ThemeTransitionKind,
    TooltipPlacement, TypeRole, Typography, WinUiRoot, WinUiStrings, WinUiTheme, WindowWidthClass,
    animate, animate_spring, animate_spring_with_status, animate_with_status,
    apply_window_backdrop, argb_to_hsla, current_base_theme, current_winui_strings,
    current_winui_theme, elevation_shadows, hsla_to_argb, observe_system_theme,
    observe_window_system_theme, project_base_theme, resolve_color_role, resolve_color_spec,
    sample_easing, sample_page_transition, sample_reposition_transition,
    set_reduce_motion_preference, set_window_winui_theme, set_winui_strings, set_winui_theme,
    sync_system_reduce_motion, system_accent_palette, system_high_contrast, system_theme_mode,
    window_winui_theme, winui_strings, winui_theme, with_add_delete_transition,
    with_content_transition, with_entrance_transition, with_page_transition, with_popup_transition,
    with_reposition_transition,
};
pub use gpui_winui_icons::{IconCategory, IconName, IconVariant, SegoeGlyph, Symbol};

#[cfg(feature = "actions")]
pub use gpui_winui_components::actions::{
    Button, ButtonStyle, DEFAULT_REPEAT_DELAY, DEFAULT_REPEAT_INTERVAL, DropDownButton,
    HyperlinkButton, RepeatButton, SplitButton, ToggleButton, ToggleSplitButton,
};

#[cfg(feature = "display")]
pub use gpui_winui_components::display::{
    BitmapIcon, FontIcon, Icon, PathIcon, Surface, SurfaceKind, SymbolIcon, TextBlock, TextTrimming,
};

#[cfg(feature = "selection")]
pub use gpui_winui_components::selection::{
    CheckBox, ComboBox, ComboBoxItem, RadioButton, RadioButtonOption, RadioButtons, RatingControl,
    Slider, SliderEvent, SliderState, SliderValue, TickPlacement, ToggleSwitch,
};

#[cfg(feature = "inputs")]
pub use gpui_winui_components::inputs::{
    AutoSuggestBox, AutoSuggestItem, AutoSuggestReason, MultiLineTextBoxState, NumberBox,
    PasswordBox, PasswordRevealMode, SpinButtonPlacementMode, TextBox, TextBoxEvent, TextBoxState,
    TextMaskPattern,
};

#[cfg(feature = "layout")]
pub use gpui_winui_components::layout::{
    Canvas, CanvasItem, ColumnDefinition, Grid, GridItem, GridLength, GridSplitter, Orientation,
    RelativePanel, RelativePanelItem, RowDefinition, StackPanel, Stretch, StretchDirection,
    TwoPaneView, TwoPaneViewMode, TwoPaneViewPriority, TwoPaneViewTallModeConfiguration,
    TwoPaneViewWideModeConfiguration, UniformGrid, VariableSizedWrapGrid,
    VariableSizedWrapGridItem, Viewbox, WrapPanel,
};

#[cfg(feature = "media")]
pub use gpui_winui_components::media::{
    AnimatedIcon, AnimatedIconSource, AnimatedIconState, AnimatedIconVisual, AnimatedVisualPlayer,
    AnimatedVisualPlayerState, AnimatedVisualSource, ClosureAnimatedVisualSource, Image,
    ImageLoadState, ImageStretch, ParallaxView, compute_parallax_offset,
};

#[cfg(feature = "surfaces")]
pub use gpui_winui_components::surfaces::{
    AnnotatedScrollBar, AnnotatedScrollBarLabel, Border, Card, Divider, DividerOrientation,
    ExpandDirection, Expander, ScrollBar, ScrollSnapPoint, ScrollSnapPointAlignment, ScrollView,
    ScrollViewer, ScrollbarAxis, ScrollbarHandle, ScrollbarMode, ScrollbarPlacement,
    ScrollingContentOrientation, ScrollingScrollBarVisibility, SplitView, SplitViewDisplayMode,
    SplitViewPanePlacement, ZoomMode, active_annotated_label, clamp_zoom_factor,
    snap_scroll_offset,
};

#[cfg(feature = "feedback")]
pub use gpui_winui_components::feedback::{
    InfoBadge, InfoBadgeContent, InfoBadgeSeverity, InfoBar, InfoBarSeverity, PersonPicture,
    ProgressBar, ProgressRing, ProgressState, ToolTip,
};

#[cfg(feature = "overlays")]
pub use gpui_winui_components::overlays::{
    ContentDialog, ContentDialogButton, Flyout, FlyoutPlacement, MenuFlyout, MenuFlyoutEntry,
    MenuFlyoutItem, MenuFlyoutSeparator, MenuFlyoutSubItem, RadioMenuFlyoutItem, TeachingTip,
    TeachingTipPlacement, ToggleMenuFlyoutItem,
};

#[cfg(feature = "navigation")]
pub use gpui_winui_components::navigation::{
    BreadcrumbBar, BreadcrumbItem, NavigationView, NavigationViewBadge, NavigationViewEntry,
    NavigationViewItem, NavigationViewItemHeader, NavigationViewItemSeparator,
    NavigationViewPaneDisplayMode, Pivot, PivotItem, SelectorBar, SelectorBarItem, TabView,
    TabViewItem, TabWidthMode,
};

#[cfg(feature = "collections")]
pub use gpui_winui_extras::collections::{
    DataGrid, DataGridColumn, DataGridRow, FlipView, GridView, GridViewItem, ItemsRepeater,
    ItemsRepeaterLayout, ItemsView, ItemsViewItem, ItemsViewSelectionMode, LinedFlowLayout,
    ListBox, ListBoxItem, ListBoxSelectionMode, ListSelectionMode, ListView, ListViewItem,
    PipsPager, PullDirection, RefreshContainer, RefreshVisualizer, RefreshVisualizerState,
    SemanticZoom, SemanticZoomGroup, SortDirection, StackLayout, SwipeControl, SwipeItem,
    SwipeMode, TreeEntry, TreeEntryState, TreeEvent, TreeItem, TreeSelectionMode, TreeState,
    TreeView, UniformGridLayout,
};

#[cfg(feature = "menus-toolbars")]
pub use gpui_winui_extras::menus_toolbars::{
    AppBarButton, AppBarElementContainer, AppBarSeparator, AppBarToggleButton, CommandBar,
    CommandBarButtonItem, CommandBarFlyout, CommandBarItem, CommandBarToggleItem,
    DefaultLabelPosition, MenuBar, MenuBarAction, MenuBarEntry, MenuBarItem, MenuBarSubMenu,
    StandardUICommand, StandardUICommandKind, XamlUICommand,
};

#[cfg(feature = "settings")]
pub use gpui_winui_extras::settings::{SettingsCard, SettingsExpander, SettingsExpanderItem};

#[cfg(feature = "color-picker")]
pub use gpui_winui_extras::color_picker::{ColorChannelMode, ColorPicker, ColorSpectrumShape, Hsv};
#[cfg(feature = "date-time")]
pub use gpui_winui_extras::date_time::{
    CalendarDatePicker, CalendarSelectionMode, CalendarView, CalendarZoomMode, ClockIdentifier,
    Date, DatePicker, Time, TimePicker, Weekday,
};
#[cfg(feature = "media-controls")]
pub use gpui_winui_extras::media::{
    MediaTransportControls, format_media_time, format_playback_rate, format_remaining_time,
};
#[cfg(feature = "rich-text")]
pub use gpui_winui_extras::rich_text::{
    MarkdownView, RichEditBox, RichEditBoxState, RichEditDocument, RichEditSpan, RichParagraph,
    RichSpan, RichTextAlignment, RichTextBlock, RichTextFormat, winui_markdown_style,
};
#[cfg(feature = "window-chrome")]
pub use gpui_winui_extras::window_chrome::{
    CAPTION_BUTTON_WIDTH, CaptionButtonAction, CaptionButtons, MACOS_TRAFFIC_LIGHT_INSET,
    TITLE_BAR_COMPACT_HEIGHT, TITLE_BAR_STANDARD_HEIGHT, TitleBar, TitleBarHeight,
    title_bar_window_options,
};

/// Initializes `gpui-base`, WinUI 3 theming, installed font caches, and key bindings
/// for all enabled component families.
pub fn init(theme: WinUiTheme, cx: &mut gpui::App) {
    WinUiRoot::init(theme, cx);

    #[cfg(any(
        feature = "display",
        feature = "actions",
        feature = "selection",
        feature = "inputs",
        feature = "layout",
        feature = "media",
        feature = "surfaces",
        feature = "feedback",
        feature = "overlays",
        feature = "navigation",
    ))]
    gpui_winui_components::init(cx);

    #[cfg(any(
        feature = "collections",
        feature = "menus-toolbars",
        feature = "settings",
        feature = "date-time",
        feature = "color-picker",
        feature = "rich-text",
        feature = "media-controls",
        feature = "window-chrome",
    ))]
    gpui_winui_extras::init(cx);
}
