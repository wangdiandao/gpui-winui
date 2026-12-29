//! `NavigationView`, `NavigationViewItem`, `NavigationViewItemHeader`, and
//! `NavigationViewItemSeparator`.
//!
//! Port of the default `NavigationView` style in
//! `controls/dev/NavigationView/NavigationView.xaml` with
//! `NavigationView_themeresources.xaml`, `NavigationBackButton.xaml`, and the
//! `SplitView` style in `dxaml/xcp/dxaml/themes/generic.xaml`
//! (microsoft-ui-xaml `winui3/release/2.5.4-experimental`).
//!
//! The template is a `SplitView` (`RootSplitView`) whose pane hosts the menu items,
//! the footer items, and the settings item, plus a `TopNavArea` used when
//! `PaneDisplayMode` is `Top`. The back and pane toggle buttons live in
//! `PaneToggleButtonGrid` above both. `ContentGrid` draws the content area with
//! `NavigationViewContentBackground` and its top-left `NavigationViewContentGridCornerRadius`.
//!
//! Behavior follows `NavigationView.cpp`: the display mode follows the control's
//! width when `PaneDisplayMode` is `Auto`, `Expanded` maps the split view to
//! `CompactInline`, `Compact` to `CompactOverlay`, and `Minimal` to `Overlay`; an
//! overlaying pane is light-dismissed; items with children expand inline on the
//! left pane and in a flyout when the pane is closed compact or on top; the
//! selection indicator stretches between items over 600 ms
//! (`NavigationView::PlayIndicatorAnimations`), clipped to the items it leaves and
//! enters. The settings gear, the back and pane toggle buttons, and the expand
//! chevrons are `AnimatedIcon`s. Items slide to a new position
//! (`NavigationView::CreateAndAttachHeaderAnimation`), while children show and hide at once.

use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet},
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{
    Anchor, AnyElement, App, AppContext as _, Bounds, ContentMask, Element, ElementId, Entity,
    FocusHandle, GlobalElementId, HitboxBehavior, Hsla, InspectorElementId, InteractiveElement,
    IntoElement, KeyDownEvent, LayoutId, MouseButton, ParentElement, PathBuilder, Pixels,
    RenderOnce, Role, SharedString, StatefulInteractiveElement, Styled, Window, anchored, canvas,
    deferred, div, point, prelude::FluentBuilder as _, px, quad, size, transparent_black,
};
use gpui_base::motion::Easing;
use gpui_winui_core::{
    focus::paint_focus_visual,
    paint::{BackgroundSizing, Chrome, corners, hsla},
    text::TextSpec,
    theme,
    visual_state::CommonState,
};
use gpui_winui_icons::{Glyph, glyphs};
use gpui_winui_theme::{
    Brush, Color, CornerRadius, ResourceKey, ResourceValue, Theme, Thickness, keys, styles,
};

use crate::common::{
    animated_visual::{icon, state_name},
    animated_visuals,
    bring_into_view::{focus_into_view_probes, revealing_offset},
    notify_after_draw,
    pane_focus::pane_focus,
    pointer::{expand_actions, keyboard_focused, pointer_state, retained_focus, track_pointer},
    presenter::Content,
    style::StyleExt,
    wheel::contain_wheel,
};
use crate::styles::AnimatedVisualSource;

/// The key of the settings item in selection events.
pub const SETTINGS_ITEM_KEY: &str = "Settings";

/// The key of the overflow button's flyout in [`NavState::flyout`].
const OVERFLOW_KEY: &str = "\u{0}overflow";

/// `NavigationView.OpenPaneLength` default (`NavigationView.idl`).
const DEFAULT_OPEN_PANE_LENGTH: f32 = 320.0;
/// `NavigationView.CompactModeThresholdWidth` default (`NavigationView.idl`).
const DEFAULT_COMPACT_MODE_THRESHOLD_WIDTH: f32 = 641.0;
/// `NavigationView.ExpandedModeThresholdWidth` default (`NavigationView.idl`).
const DEFAULT_EXPANDED_MODE_THRESHOLD_WIDTH: f32 = 1008.0;
/// `c_backButtonHeight` in `NavigationView.cpp`: the back button row of the pane.
const BACK_BUTTON_ROW_HEIGHT: f32 = 40.0;
/// `c_itemIndentation` in `NavigationViewItemBase.h`.
const ITEM_INDENTATION: f32 = 31.0;
/// `TemplateSettings.SmallerIconWidth` / `SmallerPaneToggleButtonWidth` are
/// `CompactPaneLength - 8` (`NavigationViewItemPresenter::UpdateCompactPaneLength`).
const SMALLER_WIDTH_DELTA: f32 = 8.0;
/// `PaneToggleButtonStyle` / `NavigationBackButtonNormalStyle` `FontSize="16"`.
const BUTTON_GLYPH_SIZE: f32 = 16.0;
/// `PaneToggleButtonStyle` `ContentPresenter Padding="4,0,0,0"`.
const TOGGLE_CONTENT_PADDING: f32 = 4.0;
/// `PaneTitleTextBlock Margin="0,-2,0,0"`.
const PANE_TITLE_TOP_MARGIN: f32 = -2.0;
/// `AutoSuggestArea Margin="0,0,0,8"`.
const AUTO_SUGGEST_AREA_BOTTOM_MARGIN: f32 = 8.0;
/// `VisualItemsSeparator Margin="0,0,0,2"`.
const VISUAL_SEPARATOR_BOTTOM_MARGIN: f32 = 2.0;
/// `FooterContentBorder Margin="0,0,0,4"`.
const PANE_FOOTER_BOTTOM_MARGIN: f32 = 4.0;
/// `ContentGrid Margin="0,0,14,0"` of the left item presenter.
const LEFT_CONTENT_RIGHT_MARGIN: f32 = 14.0;
/// `ExpandCollapseChevron Width="40"`.
const CHEVRON_WIDTH: f32 = 40.0;
/// `ExpandCollapseChevronIcon` (`Width="12" Height="12"`).
const CHEVRON_ICON_SIZE: f32 = 12.0;
/// `InnerHeaderGrid Height="40"` of `NavigationViewItemHeader`.
const ITEM_HEADER_HEIGHT: f32 = 40.0;
/// `SeparatorLine.Height` in the `VerticalLine` state.
const TOP_SEPARATOR_HEIGHT: f32 = 24.0;
/// The top item presenter's `IconBox` (`Height="16" Width="16" Margin="12,0,0,0"`).
const TOP_ICON_SIZE: f32 = 16.0;
const TOP_ICON_LEFT_MARGIN: f32 = 12.0;
/// The top `SelectionIndicator` (`Height="3" Width="16" RadiusX="2"`) and its grid
/// margins (`16,0,16,4`; `12,0,12,4` in `ContentOnly`).
const TOP_INDICATOR_WIDTH: f32 = 16.0;
const TOP_INDICATOR_HEIGHT: f32 = 3.0;
const TOP_INDICATOR_RADIUS: f32 = 2.0;
const TOP_INDICATOR_BOTTOM_MARGIN: f32 = 4.0;
/// The children flyout's `FlyoutPresenter Margin="0,-4,0,0"`.
const FLYOUT_TOP_OFFSET: f32 = -4.0;
/// `TopPaneAutoSuggestBoxPresenter MinWidth="216"`.
const TOP_AUTO_SUGGEST_MIN_WIDTH: f32 = 216.0;

/// The duration of the selection indicator animation (`NavigationView::PlayIndicatorAnimations`).
const INDICATOR_DURATION: Duration = Duration::from_millis(600);
/// The key frame at which the indicator stops stretching and starts shrinking.
const INDICATOR_SPLIT: f32 = 0.333;
/// `c_frame1point1`/`c_frame1point2` in `NavigationView.cpp`.
const INDICATOR_FRAME1: (f32, f32, f32, f32) = (0.9, 0.1, 1.0, 0.2);
/// `c_frame2point1`/`c_frame2point2` in `NavigationView.cpp`.
const INDICATOR_FRAME2: (f32, f32, f32, f32) = (0.1, 0.9, 0.2, 1.0);
/// The easing Composition gives key frames without one, as in
/// `PlayIndicatorNonSameLevelAnimations`.
const INDICATOR_DEFAULT_EASING: (f32, f32, f32, f32) = (0.41, 0.52, 0.0, 0.94);
/// The implicit `Offset` animation of an item (`NavigationView::CreateAndAttachHeaderAnimation`).
const OFFSET_DURATION: Duration = Duration::from_millis(200);
const OFFSET_SPLINE: (f32, f32, f32, f32) = (0.0, 0.35, 0.15, 1.0);
/// `SplitView` overlay transitions: `KeySpline="0.1,0.9 0.2,1.0"`, 0:0:0.35 to open
/// and 0:0:0.12 to close.
const OVERLAY_SPLINE: (f32, f32, f32, f32) = (0.1, 0.9, 0.2, 1.0);
const OVERLAY_OPEN_DURATION: Duration = Duration::from_millis(350);
const OVERLAY_CLOSE_DURATION: Duration = Duration::from_millis(120);
/// `SplitView` inline transitions: `KeySpline="0.0,0.35 0.15,1.0"` over
/// `SplitViewPaneAnimationOpenDuration` / `SplitViewPaneAnimationCloseDuration`.
const INLINE_SPLINE: (f32, f32, f32, f32) = (0.0, 0.35, 0.15, 1.0);

/// `NavigationViewPaneDisplayMode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum NavigationViewPaneDisplayMode {
    /// Chooses `LeftMinimal`, `LeftCompact`, or `Left` from the control's width.
    #[default]
    Auto,
    /// The pane is on the left and open.
    Left,
    /// The pane is a bar on top.
    Top,
    /// The pane shows icons until it is opened.
    LeftCompact,
    /// Only the pane toggle button shows until the pane is opened.
    LeftMinimal,
}

impl NavigationViewPaneDisplayMode {
    /// The `DisplayMode` for this pane display mode at `width`
    /// (`NavigationView::UpdateAdaptiveLayout`).
    pub fn display_mode(
        self,
        width: f32,
        compact_threshold: f32,
        expanded_threshold: f32,
    ) -> NavigationViewDisplayMode {
        match self {
            Self::Auto if width >= expanded_threshold => NavigationViewDisplayMode::Expanded,
            Self::Auto if width > 0.0 && width < compact_threshold => {
                NavigationViewDisplayMode::Minimal
            }
            Self::Auto => NavigationViewDisplayMode::Compact,
            Self::Left => NavigationViewDisplayMode::Expanded,
            Self::LeftCompact => NavigationViewDisplayMode::Compact,
            Self::LeftMinimal | Self::Top => NavigationViewDisplayMode::Minimal,
        }
    }
}

/// `NavigationViewDisplayMode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NavigationViewDisplayMode {
    /// Only the pane toggle button is shown; the pane overlays the content.
    Minimal,
    /// A narrow pane of icons; the open pane overlays the content.
    Compact,
    /// The pane is shown next to the content.
    Expanded,
}

/// `NavigationViewBackButtonVisible`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum NavigationViewBackButtonVisible {
    /// Hidden.
    Collapsed,
    /// Shown.
    Visible,
    /// Shown on desktop devices.
    #[default]
    Auto,
}

/// `NavigationViewItem.InfoBadge`: the `InfoBadge` shown by the item's
/// `InfoBadgePresenter`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NavigationViewItemInfoBadge {
    /// `InfoBadge.Value` (`None` is `-1`: a dot).
    pub value: Option<u32>,
    /// The badge style.
    pub severity: crate::status_info::InfoBadgeSeverity,
    /// `Opacity`.
    pub opacity: f32,
}

impl NavigationViewItemInfoBadge {
    /// A default-style badge showing `value`.
    pub fn new(value: Option<u32>) -> Self {
        Self {
            value,
            severity: Default::default(),
            opacity: 1.0,
        }
    }

    /// Sets `Opacity`.
    pub fn opacity(mut self, opacity: f32) -> Self {
        self.opacity = opacity;
        self
    }

    /// Sets the badge style.
    pub fn severity(mut self, severity: crate::status_info::InfoBadgeSeverity) -> Self {
        self.severity = severity;
        self
    }
}

/// A `NavigationViewItem`.
#[derive(Clone, Debug, PartialEq)]
pub struct NavigationViewItem {
    key: SharedString,
    content: Option<SharedString>,
    icon: Option<Glyph>,
    animated_icon: Option<AnimatedVisualSource>,
    info_badge: Option<NavigationViewItemInfoBadge>,
    selects_on_invoked: bool,
    disabled: bool,
    expanded: bool,
    children: Vec<NavigationViewMenuItem>,
    accessibility_label: Option<SharedString>,
    tooltip: Option<SharedString>,
}

impl NavigationViewItem {
    /// An item identified by `key` with a text `Content`.
    pub fn new(key: impl Into<SharedString>, content: impl Into<SharedString>) -> Self {
        Self {
            content: Some(content.into()),
            ..Self::icon_only(key)
        }
    }

    /// An item without content, such as an icon-only item.
    pub fn icon_only(key: impl Into<SharedString>) -> Self {
        Self {
            key: key.into(),
            content: None,
            icon: None,
            animated_icon: None,
            info_badge: None,
            selects_on_invoked: true,
            disabled: false,
            expanded: false,
            children: Vec::new(),
            accessibility_label: None,
            tooltip: None,
        }
    }

    /// The item's key.
    pub fn key(&self) -> &SharedString {
        &self.key
    }

    /// Sets `Icon` to a symbol glyph.
    pub fn icon(mut self, glyph: Glyph) -> Self {
        self.icon = Some(glyph);
        self
    }

    /// Sets `Icon` to an `AnimatedIcon` of `source`; the item sets its
    /// `AnimatedIcon.State` (`Normal`, `PointerOver`, and `Pressed`).
    pub fn animated_icon(mut self, source: AnimatedVisualSource) -> Self {
        self.animated_icon = Some(source);
        self
    }

    /// Sets `InfoBadge`.
    pub fn info_badge(mut self, badge: NavigationViewItemInfoBadge) -> Self {
        self.info_badge = Some(badge);
        self
    }

    /// Sets `SelectsOnInvoked` (default `true`).
    pub fn selects_on_invoked(mut self, selects: bool) -> Self {
        self.selects_on_invoked = selects;
        self
    }

    /// Sets `IsEnabled` to the opposite of `disabled`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets `IsExpanded`. The value is applied when it changes from the value
    /// passed in the previous frame, as setting the property does; the user can
    /// still expand and collapse the item in between.
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }

    /// Sets `MenuItems`, the child items.
    pub fn children(mut self, children: impl IntoIterator<Item = NavigationViewMenuItem>) -> Self {
        self.children = children.into_iter().collect();
        self
    }

    /// Sets the accessible name (`AutomationProperties.Name`); defaults to the content.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets `ToolTipService.ToolTip`.
    pub fn tool_tip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    fn has_children(&self) -> bool {
        self.children
            .iter()
            .any(|child| matches!(child, NavigationViewMenuItem::Item(_)))
    }

    fn label(&self) -> Option<SharedString> {
        self.accessibility_label
            .clone()
            .or_else(|| self.content.clone())
    }
}

/// An entry of `MenuItems` or `FooterMenuItems`.
#[derive(Clone, Debug, PartialEq)]
pub enum NavigationViewMenuItem {
    /// A `NavigationViewItem`.
    Item(NavigationViewItem),
    /// A `NavigationViewItemHeader` with a text.
    Header(SharedString),
    /// A `NavigationViewItemSeparator`.
    Separator,
}

impl NavigationViewMenuItem {
    /// A `NavigationViewItemHeader`.
    pub fn header(text: impl Into<SharedString>) -> Self {
        Self::Header(text.into())
    }

    /// A `NavigationViewItemSeparator`.
    pub fn separator() -> Self {
        Self::Separator
    }
}

impl From<NavigationViewItem> for NavigationViewMenuItem {
    fn from(item: NavigationViewItem) -> Self {
        Self::Item(item)
    }
}

/// `NavigationView.SelectionChanged` arguments.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NavigationViewSelectionChanged {
    /// The key of the newly selected item.
    pub selected_key: SharedString,
    /// Whether the settings item was selected (`IsSettingsSelected`).
    pub is_settings_selected: bool,
}

/// `NavigationView.ItemInvoked` arguments.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NavigationViewItemInvoked {
    /// The key of the invoked item.
    pub key: SharedString,
    /// Whether the settings item was invoked (`IsSettingsInvoked`).
    pub is_settings_invoked: bool,
}

type SelectionHandler = Rc<dyn Fn(&NavigationViewSelectionChanged, &mut Window, &mut App)>;
type InvokedHandler = Rc<dyn Fn(&NavigationViewItemInvoked, &mut Window, &mut App)>;
type ExpandedHandler = Rc<dyn Fn(&SharedString, bool, &mut Window, &mut App)>;
type BoolHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type ActionHandler = Rc<dyn Fn(&mut Window, &mut App)>;
type DisplayModeHandler = Rc<dyn Fn(NavigationViewDisplayMode, &mut Window, &mut App)>;

/// One focusable item in visual order.
#[derive(Clone)]
struct FocusEntry {
    key: SharedString,
    focus: FocusHandle,
    /// The item if it is enabled.
    item: Option<NavigationViewItem>,
    /// Whether it is a footer item.
    footer: bool,
    /// Whether it is in a flyout.
    in_flyout: bool,
}

/// A WinUI `NavigationView`: a pane or a top row of destinations beside the content.
///
/// Selection is controlled: pass [`NavigationView::selected`] and update it from
/// [`NavigationView::on_selection_changed`]. `IsPaneOpen` is kept by the control
/// unless [`NavigationView::pane_open`] is set.
///
/// # Examples
///
/// ```
/// use gpui_winui_controls::navigation::{NavigationView, NavigationViewItem};
///
/// fn shell(selected: &str, on_select: impl Fn(&str) + 'static) -> NavigationView {
///     NavigationView::new("shell")
///         .menu_items([
///             NavigationViewItem::new("home", "Home"),
///             NavigationViewItem::new("library", "Library"),
///         ])
///         .selected(Some(selected.to_owned()))
///         .on_selection_changed(move |change, _window, _cx| on_select(&change.selected_key))
///         .content("The selected page")
/// }
/// ```
#[derive(IntoElement)]
pub struct NavigationView {
    id: ElementId,
    pane_display_mode: NavigationViewPaneDisplayMode,
    menu_items: Vec<NavigationViewMenuItem>,
    footer_menu_items: Vec<NavigationViewMenuItem>,
    selected: Option<SharedString>,
    header: Option<Content>,
    always_show_header: bool,
    pane_title: Option<SharedString>,
    settings_visible: bool,
    back_button_visible: NavigationViewBackButtonVisible,
    back_enabled: bool,
    pane_toggle_button_visible: bool,
    pane_visible: bool,
    pane_open: Option<bool>,
    open_pane_length: f32,
    compact_mode_threshold_width: f32,
    expanded_mode_threshold_width: f32,
    selection_follows_focus: bool,
    auto_suggest_box: Option<AnyElement>,
    pane_header: Option<AnyElement>,
    pane_custom_content: Option<AnyElement>,
    pane_footer: Option<AnyElement>,
    content: Option<AnyElement>,
    on_selection_changed: Option<SelectionHandler>,
    on_item_invoked: Option<InvokedHandler>,
    on_pane_open_change: Option<BoolHandler>,
    on_back_requested: Option<ActionHandler>,
    on_display_mode_changed: Option<DisplayModeHandler>,
    on_expanded_change: Option<ExpandedHandler>,
}

impl NavigationView {
    /// Creates a navigation view.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            pane_display_mode: NavigationViewPaneDisplayMode::Auto,
            menu_items: Vec::new(),
            footer_menu_items: Vec::new(),
            selected: None,
            header: None,
            always_show_header: true,
            pane_title: None,
            settings_visible: true,
            back_button_visible: NavigationViewBackButtonVisible::Auto,
            back_enabled: false,
            pane_toggle_button_visible: true,
            pane_visible: true,
            pane_open: None,
            open_pane_length: DEFAULT_OPEN_PANE_LENGTH,
            compact_mode_threshold_width: DEFAULT_COMPACT_MODE_THRESHOLD_WIDTH,
            expanded_mode_threshold_width: DEFAULT_EXPANDED_MODE_THRESHOLD_WIDTH,
            selection_follows_focus: false,
            auto_suggest_box: None,
            pane_header: None,
            pane_custom_content: None,
            pane_footer: None,
            content: None,
            on_selection_changed: None,
            on_item_invoked: None,
            on_pane_open_change: None,
            on_back_requested: None,
            on_display_mode_changed: None,
            on_expanded_change: None,
        }
    }

    /// Sets `PaneDisplayMode`.
    pub fn pane_display_mode(mut self, mode: NavigationViewPaneDisplayMode) -> Self {
        self.pane_display_mode = mode;
        self
    }

    /// Sets `MenuItems`.
    pub fn menu_items(
        mut self,
        items: impl IntoIterator<Item = impl Into<NavigationViewMenuItem>>,
    ) -> Self {
        self.menu_items = items.into_iter().map(Into::into).collect();
        self
    }

    /// Sets `FooterMenuItems`.
    pub fn footer_menu_items(
        mut self,
        items: impl IntoIterator<Item = impl Into<NavigationViewMenuItem>>,
    ) -> Self {
        self.footer_menu_items = items.into_iter().map(Into::into).collect();
        self
    }

    /// Sets `SelectedItem` by key; [`SETTINGS_ITEM_KEY`] selects the settings item.
    pub fn selected(mut self, key: Option<impl Into<SharedString>>) -> Self {
        self.selected = key.map(Into::into);
        self
    }

    /// Sets `Header`.
    pub fn header(mut self, header: impl Into<Content>) -> Self {
        self.header = Some(header.into());
        self
    }

    /// Sets `AlwaysShowHeader` (default `true`).
    pub fn always_show_header(mut self, always: bool) -> Self {
        self.always_show_header = always;
        self
    }

    /// Sets `PaneTitle`.
    pub fn pane_title(mut self, title: impl Into<SharedString>) -> Self {
        let title = title.into();
        self.pane_title = (!title.is_empty()).then_some(title);
        self
    }

    /// Sets `IsSettingsVisible` (default `true`).
    pub fn settings_visible(mut self, visible: bool) -> Self {
        self.settings_visible = visible;
        self
    }

    /// Sets `IsBackButtonVisible`.
    pub fn back_button_visible(mut self, visible: NavigationViewBackButtonVisible) -> Self {
        self.back_button_visible = visible;
        self
    }

    /// Sets `IsBackEnabled` (default `false`).
    pub fn back_enabled(mut self, enabled: bool) -> Self {
        self.back_enabled = enabled;
        self
    }

    /// Sets `IsPaneToggleButtonVisible` (default `true`).
    pub fn pane_toggle_button_visible(mut self, visible: bool) -> Self {
        self.pane_toggle_button_visible = visible;
        self
    }

    /// Sets `IsPaneVisible` (default `true`).
    pub fn pane_visible(mut self, visible: bool) -> Self {
        self.pane_visible = visible;
        self
    }

    /// Controls `IsPaneOpen`. Without it the control keeps the pane state itself.
    pub fn pane_open(mut self, open: bool) -> Self {
        self.pane_open = Some(open);
        self
    }

    /// Sets `OpenPaneLength`.
    pub fn open_pane_length(mut self, length: f32) -> Self {
        self.open_pane_length = length;
        self
    }

    /// Sets `CompactModeThresholdWidth`.
    pub fn compact_mode_threshold_width(mut self, width: f32) -> Self {
        self.compact_mode_threshold_width = width;
        self
    }

    /// Sets `ExpandedModeThresholdWidth`.
    pub fn expanded_mode_threshold_width(mut self, width: f32) -> Self {
        self.expanded_mode_threshold_width = width;
        self
    }

    /// Sets `SelectionFollowsFocus` to `Enabled`.
    pub fn selection_follows_focus(mut self, follows: bool) -> Self {
        self.selection_follows_focus = follows;
        self
    }

    /// Sets `AutoSuggestBox`.
    pub fn auto_suggest_box(mut self, element: impl IntoElement) -> Self {
        self.auto_suggest_box = Some(element.into_any_element());
        self
    }

    /// Sets `PaneHeader`.
    pub fn pane_header(mut self, element: impl IntoElement) -> Self {
        self.pane_header = Some(element.into_any_element());
        self
    }

    /// Sets `PaneCustomContent`.
    pub fn pane_custom_content(mut self, element: impl IntoElement) -> Self {
        self.pane_custom_content = Some(element.into_any_element());
        self
    }

    /// Sets `PaneFooter`.
    pub fn pane_footer(mut self, element: impl IntoElement) -> Self {
        self.pane_footer = Some(element.into_any_element());
        self
    }

    /// Sets `Content`.
    pub fn content(mut self, element: impl IntoElement) -> Self {
        self.content = Some(element.into_any_element());
        self
    }

    /// Handles `SelectionChanged`.
    pub fn on_selection_changed(
        mut self,
        handler: impl Fn(&NavigationViewSelectionChanged, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_selection_changed = Some(Rc::new(handler));
        self
    }

    /// Handles `ItemInvoked`.
    pub fn on_item_invoked(
        mut self,
        handler: impl Fn(&NavigationViewItemInvoked, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_item_invoked = Some(Rc::new(handler));
        self
    }

    /// Handles `PaneOpening`/`PaneClosing`: receives the requested `IsPaneOpen`.
    pub fn on_pane_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_pane_open_change = Some(Rc::new(handler));
        self
    }

    /// Handles `BackRequested`.
    pub fn on_back_requested(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_back_requested = Some(Rc::new(handler));
        self
    }

    /// Handles `DisplayModeChanged`.
    pub fn on_display_mode_changed(
        mut self,
        handler: impl Fn(NavigationViewDisplayMode, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_display_mode_changed = Some(Rc::new(handler));
        self
    }

    /// Handles `Expanding` and `Collapsed`: receives the key of the item the user
    /// expanded or collapsed and its new `IsExpanded`.
    pub fn on_expanded_change(
        mut self,
        handler: impl Fn(&SharedString, bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_expanded_change = Some(Rc::new(handler));
        self
    }
}

/// Where items are laid out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Placement {
    /// `OnLeftNavigation`, with the pane open.
    Left,
    /// `OnLeftNavigation` in a closed compact pane (`ClosedCompactAndTopLevelItem`).
    LeftCompact,
    /// `OnTopNavigationPrimary`.
    Top,
}

/// A selection indicator animation in flight.
#[derive(Clone, Debug)]
struct IndicatorAnimation {
    from: Bounds<Pixels>,
    /// `LayoutRoot` of the item being left.
    from_item: Bounds<Pixels>,
    from_key: SharedString,
    to: SharedString,
    start: Instant,
}

#[derive(Default)]
struct Animation {
    progress: f32,
    from: f32,
    target: f32,
    start: Option<Instant>,
}

/// The position of an item in its list, and where it slides from.
struct ItemOffset {
    y: f32,
    from: f32,
    start: Option<Instant>,
}

impl ItemOffset {
    fn new(y: f32) -> Self {
        Self {
            y,
            from: y,
            start: None,
        }
    }

    /// The distance from `y`, now the position in the layout, at which to draw the item.
    fn advance(&mut self, y: f32, animated: bool, now: Instant) -> f32 {
        let left = |offset: &Self| {
            let elapsed = now.duration_since(offset.start?);
            let t = elapsed.as_secs_f32() / OFFSET_DURATION.as_secs_f32();
            (t < 1.0).then(|| (offset.from - offset.y) * (1.0 - spline(OFFSET_SPLINE, t)))
        };
        if (self.y - y).abs() > 0.5 {
            let from = self.y + left(self).unwrap_or(0.0);
            (self.y, self.from, self.start) = (y, from, Some(now));
        }
        let left = left(self).filter(|_| animated);
        if left.is_none() {
            self.start = None;
        }
        left.unwrap_or(0.0)
    }
}

type ItemOffsets = Rc<RefCell<HashMap<SharedString, ItemOffset>>>;

/// An item that slides when its position in the list changes.
struct SlidingItem {
    child: AnyElement,
    key: SharedString,
    offsets: ItemOffsets,
    /// The top of the list, which scrolls with the items.
    list: Rc<Cell<Pixels>>,
}

impl Element for SlidingItem {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        // The item is laid out as if it were not wrapped.
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let y = f32::from(bounds.origin.y - self.list.get());
        let left = {
            let mut offsets = self.offsets.borrow_mut();
            let offset = offsets
                .entry(self.key.clone())
                .or_insert_with(|| ItemOffset::new(y));
            let left = offset.advance(y, !cx.reduce_motion(), Instant::now());
            if offset.start.is_some() {
                window.request_animation_frame();
            }
            left
        };
        let offset = point(px(0.0), px(left));
        if left != 0.0 {
            // It may pass over other items, which must not get its clicks.
            let place = Bounds::new(bounds.origin + offset, bounds.size);
            window.insert_hitbox(place, HitboxBehavior::BlockMouseExceptScroll);
        }
        window.with_element_offset(offset, |window| {
            self.child.prepaint(window, cx);
        });
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}

/// State the control keeps between frames.
struct NavState {
    width: f32,
    pane_open: Option<bool>,
    display_mode: Option<NavigationViewDisplayMode>,
    expanded: HashSet<SharedString>,
    declared: HashMap<SharedString, bool>,
    offsets: ItemOffsets,
    /// The item whose children flyout is open, or [`OVERFLOW_KEY`].
    flyout: Option<SharedString>,
    /// The element that opened the flyout; focus returns to it.
    flyout_owner: Option<FocusHandle>,
    /// Focus moves to the first item of the flyout when it is rendered.
    focus_flyout: bool,
    /// The selection that top navigation keeps out of the overflow flyout. It does not
    /// change while that flyout is open (`m_moveTopNavOverflowItemOnFlyoutClose`).
    top_selected: Option<SharedString>,
    /// Indices of the menu items in the overflow flyout.
    overflow: Rc<RefCell<Vec<usize>>>,
    /// The indicator moved to an item that may be scrolled out of the pane.
    reveal_selected: bool,
    indicator: Option<SharedString>,
    animation: Option<IndicatorAnimation>,
    pane: Animation,
    rects: Rc<RefCell<HashMap<SharedString, Bounds<Pixels>>>>,
}

impl NavState {
    fn new() -> Self {
        Self {
            width: 0.0,
            pane_open: None,
            display_mode: None,
            expanded: HashSet::new(),
            declared: HashMap::new(),
            offsets: Rc::default(),
            flyout: None,
            flyout_owner: None,
            focus_flyout: false,
            top_selected: None,
            overflow: Rc::default(),
            reveal_selected: false,
            indicator: None,
            animation: None,
            pane: Animation {
                progress: 1.0,
                from: 1.0,
                target: 1.0,
                start: None,
            },
            rects: Rc::default(),
        }
    }

    fn open_flyout(&mut self, key: SharedString, owner: Option<FocusHandle>) {
        self.flyout = Some(key);
        self.flyout_owner = owner;
        self.focus_flyout = true;
    }

    /// Closes the flyout and returns the element that opened it.
    fn close_flyout(&mut self) -> Option<FocusHandle> {
        self.flyout = None;
        self.focus_flyout = false;
        self.flyout_owner.take()
    }
}

/// Resource values read once per frame.
struct Metrics {
    compact_pane_length: f32,
    toggle_height: f32,
    back_width: f32,
    back_height: f32,
    button_holder_margin: Thickness,
    pane_content_margin: Thickness,
    pane_header_row_min_height: f32,
    inner_header_margin: Thickness,
    auto_suggest_area_height: f32,
    auto_suggest_margin: Thickness,
    top_auto_suggest_margin: Thickness,
    item_min_height: f32,
    item_button_margin: Thickness,
    item_icon_box_height: f32,
    item_content_margin: Thickness,
    item_chevron_margin: Thickness,
    item_corner_radius: CornerRadius,
    item_disabled_opacity: f32,
    indicator_width: f32,
    indicator_height: f32,
    indicator_radius: f32,
    separator_height: f32,
    separator_margin: Thickness,
    compact_separator_margin: Thickness,
    top_separator_width: f32,
    top_separator_margin: Thickness,
    content_margin_left: Thickness,
    header_margin: Thickness,
    minimal_header_margin: Thickness,
    top_pane_height: f32,
    top_nav_grid_margin: Thickness,
    top_content_margin: Thickness,
    top_content_only_margin: Thickness,
    top_inner_header_margin: Thickness,
    top_custom_content_min_width: f32,
    top_settings_size: f32,
    top_chevron_margin: Thickness,
    top_content_only_chevron_margin: Thickness,
    border_thickness: Thickness,
    overlay_radius: f32,
    flyout_padding: Thickness,
    overflow_button_width: f32,
    overflow_menu_padding: Thickness,
    inline_open: Duration,
    inline_close: Duration,
}

impl Metrics {
    fn new(theme: &Theme) -> Self {
        let double = |key| theme.double(key) as f32;
        let item_style = theme.control_style("NavigationViewItem", None);
        Self {
            compact_pane_length: double(keys::NAVIGATION_VIEW_COMPACT_PANE_LENGTH),
            toggle_height: double(keys::PANE_TOGGLE_BUTTON_HEIGHT),
            back_width: double(keys::NAVIGATION_BACK_BUTTON_WIDTH),
            back_height: double(keys::NAVIGATION_BACK_BUTTON_HEIGHT),
            button_holder_margin: theme.thickness(keys::NAVIGATION_VIEW_BUTTON_HOLDER_GRID_MARGIN),
            pane_content_margin: theme.thickness(keys::NAVIGATION_VIEW_PANE_CONTENT_GRID_MARGIN),
            pane_header_row_min_height: double(keys::NAVIGATION_VIEW_PANE_HEADER_ROW_MIN_HEIGHT),
            inner_header_margin: theme.thickness(keys::NAVIGATION_VIEW_ITEM_INNER_HEADER_MARGIN),
            auto_suggest_area_height: double(keys::NAVIGATION_VIEW_AUTO_SUGGEST_AREA_HEIGHT),
            auto_suggest_margin: theme.thickness(keys::NAVIGATION_VIEW_AUTO_SUGGEST_BOX_MARGIN),
            top_auto_suggest_margin: theme
                .thickness(keys::TOP_NAVIGATION_VIEW_AUTO_SUGGEST_BOX_MARGIN),
            item_min_height: double(keys::NAVIGATION_VIEW_ITEM_ON_LEFT_MIN_HEIGHT),
            item_button_margin: theme.thickness(keys::NAVIGATION_VIEW_ITEM_BUTTON_MARGIN),
            item_icon_box_height: double(keys::NAVIGATION_VIEW_ITEM_ON_LEFT_ICON_BOX_HEIGHT),
            item_content_margin: theme
                .thickness(keys::NAVIGATION_VIEW_ITEM_CONTENT_PRESENTER_MARGIN),
            item_chevron_margin: theme.thickness(keys::NAVIGATION_VIEW_ITEM_EXPAND_CHEVRON_MARGIN),
            item_corner_radius: item_style
                .corner_radius("CornerRadius")
                .unwrap_or_else(|| theme.corner_radius(keys::CONTROL_CORNER_RADIUS)),
            item_disabled_opacity: double(keys::LIST_VIEW_ITEM_DISABLED_THEME_OPACITY),
            indicator_width: double(keys::NAVIGATION_VIEW_SELECTION_INDICATOR_WIDTH),
            indicator_height: double(keys::NAVIGATION_VIEW_SELECTION_INDICATOR_HEIGHT),
            indicator_radius: double(keys::NAVIGATION_VIEW_SELECTION_INDICATOR_RADIUS),
            separator_height: double(keys::NAVIGATION_VIEW_ITEM_SEPARATOR_HEIGHT),
            separator_margin: theme.thickness(keys::NAVIGATION_VIEW_ITEM_SEPARATOR_MARGIN),
            compact_separator_margin: theme
                .thickness(keys::NAVIGATION_VIEW_COMPACT_ITEM_SEPARATOR_MARGIN),
            top_separator_width: double(keys::TOP_NAVIGATION_VIEW_ITEM_SEPARATOR_WIDTH),
            top_separator_margin: theme.thickness(keys::TOP_NAVIGATION_VIEW_ITEM_SEPARATOR_MARGIN),
            content_margin_left: theme.thickness(keys::NAVIGATION_VIEW_CONTENT_PRESENTER_MARGIN),
            header_margin: theme.thickness(keys::NAVIGATION_VIEW_HEADER_MARGIN),
            minimal_header_margin: theme.thickness(keys::NAVIGATION_VIEW_MINIMAL_HEADER_MARGIN),
            top_pane_height: double(keys::NAVIGATION_VIEW_TOP_PANE_HEIGHT),
            top_nav_grid_margin: theme.thickness(keys::TOP_NAVIGATION_VIEW_TOP_NAV_GRID_MARGIN),
            top_content_margin: theme
                .thickness(keys::TOP_NAVIGATION_VIEW_ITEM_CONTENT_PRESENTER_MARGIN),
            top_content_only_margin: theme
                .thickness(keys::TOP_NAVIGATION_VIEW_ITEM_CONTENT_ONLY_CONTENT_PRESENTER_MARGIN),
            top_inner_header_margin: theme
                .thickness(keys::TOP_NAVIGATION_VIEW_ITEM_INNER_HEADER_MARGIN),
            top_custom_content_min_width: double(
                keys::TOP_NAVIGATION_VIEW_PANE_CUSTOM_CONTENT_MIN_WIDTH,
            ),
            top_settings_size: double(keys::TOP_NAVIGATION_VIEW_SETTINGS_BUTTON_HEIGHT),
            top_chevron_margin: theme
                .thickness(keys::TOP_NAVIGATION_VIEW_ITEM_EXPAND_CHEVRON_MARGIN),
            top_content_only_chevron_margin: theme
                .thickness(keys::TOP_NAVIGATION_VIEW_ITEM_CONTENT_ONLY_EXPAND_CHEVRON_MARGIN),
            border_thickness: theme.thickness(keys::NAVIGATION_VIEW_BORDER_THICKNESS),
            overlay_radius: theme.corner_radius(keys::OVERLAY_CORNER_RADIUS).top_left,
            flyout_padding: theme
                .thickness(keys::NAVIGATION_VIEW_ITEM_CHILDREN_MENU_FLYOUT_PADDING),
            overflow_button_width: double(keys::TOP_NAVIGATION_VIEW_OVERFLOW_BUTTON_WIDTH),
            overflow_menu_padding: theme.thickness(keys::TOP_NAVIGATION_VIEW_OVERFLOW_MENU_PADDING),
            inline_open: time_span(theme, keys::SPLIT_VIEW_PANE_ANIMATION_OPEN_DURATION),
            inline_close: time_span(theme, keys::SPLIT_VIEW_PANE_ANIMATION_CLOSE_DURATION),
        }
    }

    fn smaller_width(&self) -> f32 {
        (self.compact_pane_length - SMALLER_WIDTH_DELTA).max(0.0)
    }
}

/// Reads a XAML `TimeSpan` string resource such as `00:00:00.2`.
fn time_span(theme: &Theme, key: ResourceKey) -> Duration {
    let ResourceValue::String(text) = theme.resolve(key) else {
        return Duration::ZERO;
    };
    let seconds = text
        .split(':')
        .try_fold(0.0_f64, |total, part| {
            Some(total * 60.0 + part.parse::<f64>().ok()?)
        })
        .unwrap_or(0.0);
    Duration::from_secs_f64(seconds)
}

fn spline(curve: (f32, f32, f32, f32), t: f32) -> f32 {
    Easing::cubic_bezier(curve.0, curve.1, curve.2, curve.3)
        .map(|easing| easing.sample(t.clamp(0.0, 1.0)))
        .unwrap_or(t)
}

/// The item states of the presenter's `PointerStates` and `DisabledStates` groups.
fn item_keys(top: bool, selected: bool, state: CommonState) -> (ResourceKey, ResourceKey) {
    use CommonState::*;
    if top {
        match (state, selected) {
            (Disabled, _) => (
                keys::NAVIGATION_VIEW_ITEM_BACKGROUND,
                keys::TOP_NAVIGATION_VIEW_ITEM_FOREGROUND_DISABLED,
            ),
            (Normal, false) => (
                keys::NAVIGATION_VIEW_ITEM_BACKGROUND,
                keys::TOP_NAVIGATION_VIEW_ITEM_FOREGROUND,
            ),
            (PointerOver, false) => (
                keys::TOP_NAVIGATION_VIEW_ITEM_BACKGROUND_POINTER_OVER,
                keys::TOP_NAVIGATION_VIEW_ITEM_FOREGROUND_POINTER_OVER,
            ),
            (Pressed, false) => (
                keys::TOP_NAVIGATION_VIEW_ITEM_BACKGROUND_PRESSED,
                keys::TOP_NAVIGATION_VIEW_ITEM_FOREGROUND_PRESSED,
            ),
            (Normal, true) => (
                keys::TOP_NAVIGATION_VIEW_ITEM_BACKGROUND_SELECTED,
                keys::TOP_NAVIGATION_VIEW_ITEM_FOREGROUND_SELECTED,
            ),
            (PointerOver, true) => (
                keys::TOP_NAVIGATION_VIEW_ITEM_BACKGROUND_SELECTED_POINTER_OVER,
                keys::TOP_NAVIGATION_VIEW_ITEM_FOREGROUND_SELECTED_POINTER_OVER,
            ),
            (Pressed, true) => (
                keys::TOP_NAVIGATION_VIEW_ITEM_BACKGROUND_SELECTED_PRESSED,
                keys::TOP_NAVIGATION_VIEW_ITEM_FOREGROUND_SELECTED_PRESSED,
            ),
        }
    } else {
        match (state, selected) {
            // `DisabledStates` only lowers the opacity of `LayoutRoot`.
            (Disabled, false) | (Normal, false) => (
                keys::NAVIGATION_VIEW_ITEM_BACKGROUND,
                keys::NAVIGATION_VIEW_ITEM_FOREGROUND,
            ),
            (PointerOver, false) => (
                keys::NAVIGATION_VIEW_ITEM_BACKGROUND_POINTER_OVER,
                keys::NAVIGATION_VIEW_ITEM_FOREGROUND_POINTER_OVER,
            ),
            (Pressed, false) => (
                keys::NAVIGATION_VIEW_ITEM_BACKGROUND_PRESSED,
                keys::NAVIGATION_VIEW_ITEM_FOREGROUND_PRESSED,
            ),
            (Disabled, true) | (Normal, true) => (
                keys::NAVIGATION_VIEW_ITEM_BACKGROUND_SELECTED,
                keys::NAVIGATION_VIEW_ITEM_FOREGROUND_SELECTED,
            ),
            (PointerOver, true) => (
                keys::NAVIGATION_VIEW_ITEM_BACKGROUND_SELECTED_POINTER_OVER,
                keys::NAVIGATION_VIEW_ITEM_FOREGROUND_SELECTED_POINTER_OVER,
            ),
            (Pressed, true) => (
                keys::NAVIGATION_VIEW_ITEM_BACKGROUND_SELECTED_PRESSED,
                keys::NAVIGATION_VIEW_ITEM_FOREGROUND_SELECTED_PRESSED,
            ),
        }
    }
}

/// `CommonStates` of `PaneToggleButtonStyle` and `NavigationBackButtonNormalStyle`.
fn button_keys(state: CommonState, back: bool) -> (ResourceKey, ResourceKey) {
    match state {
        CommonState::Normal if back => (
            keys::NAVIGATION_VIEW_BACK_BUTTON_BACKGROUND,
            keys::NAVIGATION_VIEW_ITEM_FOREGROUND,
        ),
        CommonState::Normal => (
            keys::NAVIGATION_VIEW_ITEM_BACKGROUND,
            keys::NAVIGATION_VIEW_ITEM_FOREGROUND,
        ),
        CommonState::PointerOver => (
            keys::NAVIGATION_VIEW_BUTTON_BACKGROUND_POINTER_OVER,
            keys::NAVIGATION_VIEW_BUTTON_FOREGROUND_POINTER_OVER,
        ),
        CommonState::Pressed => (
            keys::NAVIGATION_VIEW_BUTTON_BACKGROUND_PRESSED,
            keys::NAVIGATION_VIEW_BUTTON_FOREGROUND_PRESSED,
        ),
        // The back button's `Disabled` state only changes the foreground.
        CommonState::Disabled if back => (
            keys::NAVIGATION_VIEW_BACK_BUTTON_BACKGROUND,
            keys::NAVIGATION_VIEW_BUTTON_FOREGROUND_DISABLED,
        ),
        CommonState::Disabled => (
            keys::NAVIGATION_VIEW_BUTTON_BACKGROUND_DISABLED,
            keys::NAVIGATION_VIEW_BUTTON_FOREGROUND_DISABLED,
        ),
    }
}

/// Everything the item renderers share during one frame.
struct Frame {
    id: ElementId,
    theme: Theme,
    metrics: Metrics,
    state: Entity<NavState>,
    rects: Rc<RefCell<HashMap<SharedString, Bounds<Pixels>>>>,
    selected: Option<SharedString>,
    indicator: Option<SharedString>,
    animating: bool,
    expanded: HashSet<SharedString>,
    /// The pane is closed, or closing, to icons: children are hidden.
    closed_compact: bool,
    offsets: ItemOffsets,
    /// The tops of the menu and of the footer.
    lists: [Rc<Cell<Pixels>>; 2],
    flyout: Option<SharedString>,
    overlay_open: bool,
    top: bool,
    /// Keys of the top-level menu items, `None` for headers and separators.
    top_keys: Vec<Option<SharedString>>,
    selection_follows_focus: bool,
    order: Rc<RefCell<Vec<FocusEntry>>>,
    on_selection_changed: Option<SelectionHandler>,
    on_item_invoked: Option<InvokedHandler>,
    on_expanded_change: Option<ExpandedHandler>,
    set_pane_open: BoolHandler,
}

impl Frame {
    /// Lets an item of the pane slide when its position changes.
    fn sliding(&self, key: &SharedString, footer: bool, child: AnyElement) -> AnyElement {
        SlidingItem {
            child,
            key: key.clone(),
            offsets: self.offsets.clone(),
            list: self.lists[usize::from(footer)].clone(),
        }
        .into_any_element()
    }

    /// Finds the top of a list. It goes before the items.
    fn list_top(&self, footer: bool) -> impl IntoElement + use<> {
        let top = self.lists[usize::from(footer)].clone();
        canvas(
            move |bounds, _, _| top.set(bounds.origin.y),
            |_, _, _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_0()
    }

    fn text(&self) -> TextSpec {
        TextSpec::control(&self.theme)
    }

    fn header_text(&self) -> TextSpec {
        style_text(&self.theme, styles::NAVIGATION_VIEW_ITEM_HEADER_TEXT_STYLE)
    }
}

/// The font of a `TextBlock` style.
fn style_text(theme: &Theme, key: gpui_winui_theme::StyleKey) -> TextSpec {
    let style = theme.style(key);
    let base = TextSpec::control(theme);
    let size = style
        .and_then(|s| s.get("FontSize"))
        .and_then(|v| v.double())
        .map_or(f32::from(base.size), |v| v as f32);
    let weight = style
        .and_then(|s| s.get("FontWeight"))
        .and_then(|v| v.font_weight())
        .map_or(base.weight.0, |w| f32::from(w.0));
    let family = style
        .and_then(|s| s.get("FontFamily"))
        .and_then(|v| v.literal())
        .unwrap_or("XamlAutoFontFamily");
    TextSpec::new(family, size, weight)
}

/// `NavigationView::ToggleIsExpandedNavigationViewItem`.
fn toggle_expanded(frame: &Rc<Frame>, key: &SharedString, window: &mut Window, cx: &mut App) {
    let expanded = frame.state.update(cx, |state, cx| {
        cx.notify();
        if state.expanded.remove(key) {
            false
        } else {
            state.expanded.insert(key.clone())
        }
    });
    if let Some(handler) = &frame.on_expanded_change {
        handler(key, expanded, window, cx);
    }
}

/// Invokes an item (`NavigationView::OnNavigationViewItemInvoked`).
fn invoke(
    frame: &Rc<Frame>,
    item: &NavigationViewItem,
    placement: Placement,
    in_flyout: bool,
    window: &mut Window,
    cx: &mut App,
) {
    let key = item.key.clone();
    let is_settings = key.as_ref() == SETTINGS_ITEM_KEY;
    if let Some(handler) = &frame.on_item_invoked {
        handler(
            &NavigationViewItemInvoked {
                key: key.clone(),
                is_settings_invoked: is_settings,
            },
            window,
            cx,
        );
    }
    if item.selects_on_invoked
        && frame.selected.as_ref() != Some(&key)
        && let Some(handler) = &frame.on_selection_changed
    {
        handler(
            &NavigationViewSelectionChanged {
                selected_key: key.clone(),
                is_settings_selected: is_settings,
            },
            window,
            cx,
        );
    }
    let has_children = item.has_children();
    if has_children {
        toggle_children(frame, item, placement, in_flyout, window, cx);
        return;
    }
    if !item.selects_on_invoked {
        frame.state.update(cx, |_, cx| cx.notify());
        return;
    }
    // `CloseFlyoutIfRequired`.
    let refocus = frame.state.update(cx, |state, cx| {
        cx.notify();
        state
            .flyout
            .is_some()
            .then(|| state.close_flyout())
            .flatten()
    });
    if let Some(focus) = refocus {
        focus.focus(window, cx);
    }
    // `ClosePaneIfNeccessaryAfterItemIsClicked`: a light-dismiss pane closes after a leaf is invoked.
    if frame.overlay_open {
        (frame.set_pane_open)(false, window, cx);
    }
}

/// `ToggleIsExpandedNavigationViewItem`: shows or hides an item's children, inline on
/// an open left pane and in the children flyout otherwise.
fn toggle_children(
    frame: &Rc<Frame>,
    item: &NavigationViewItem,
    placement: Placement,
    in_flyout: bool,
    window: &mut Window,
    cx: &mut App,
) {
    let key = item.key.clone();
    if placement == Placement::Left || in_flyout {
        toggle_expanded(frame, &key, window, cx);
        return;
    }
    let owner = frame
        .order
        .borrow()
        .iter()
        .find(|entry| entry.key == key && !entry.in_flyout)
        .map(|entry| entry.focus.clone());
    let refocus = frame.state.update(cx, |state, cx| {
        cx.notify();
        if state.flyout.as_ref() == Some(&key) {
            return state.close_flyout();
        }
        state.open_flyout(key.clone(), owner);
        None
    });
    if let Some(focus) = refocus {
        focus.focus(window, cx);
    }
}

/// Moves keyboard focus for Up/Down/Home/End (and Left/Right on top).
fn move_focus(
    frame: &Rc<Frame>,
    key: &SharedString,
    event: &KeyDownEvent,
    top: bool,
    in_flyout: bool,
    window: &mut Window,
    cx: &mut App,
) -> bool {
    let hidden: HashSet<SharedString> = if frame.top {
        let overflow = frame.state.read(cx).overflow.clone();
        let overflow = overflow.borrow();
        overflow
            .iter()
            .filter_map(|index| frame.top_keys.get(*index).cloned().flatten())
            .collect()
    } else {
        HashSet::new()
    };
    // Flyout items and the items under the flyout are separate focus scopes, and items
    // that moved to the overflow flyout are not in the bar.
    let order: Vec<FocusEntry> = frame
        .order
        .borrow()
        .iter()
        .filter(|entry| entry.in_flyout == in_flyout && (in_flyout || !hidden.contains(&entry.key)))
        .cloned()
        .collect();
    let Some(current) = order.iter().position(|entry| entry.key == *key) else {
        return false;
    };
    let footer = order[current].footer;
    let (prev, next) = if top {
        ("left", "right")
    } else {
        ("up", "down")
    };
    let target = match event.keystroke.key.as_str() {
        k if k == prev => order[..current]
            .iter()
            .rposition(|entry| entry.item.is_some()),
        k if k == next => order[current + 1..]
            .iter()
            .position(|entry| entry.item.is_some())
            .map(|i| i + current + 1),
        // `KeyboardFocusFirstItemFromItem`/`KeyboardFocusLastItemFromItem` stay in the root repeater.
        "home" => order
            .iter()
            .position(|entry| entry.footer == footer && entry.item.is_some()),
        "end" => order
            .iter()
            .rposition(|entry| entry.footer == footer && entry.item.is_some()),
        _ => return false,
    };
    let Some(target) = target else {
        return true;
    };
    let FocusEntry {
        key: target_key,
        focus,
        item,
        ..
    } = &order[target];
    focus.focus(window, cx);
    if frame.selection_follows_focus
        && let Some(item) = item
        && item.selects_on_invoked
        && frame.selected.as_ref() != Some(target_key)
        && let Some(handler) = &frame.on_selection_changed
    {
        handler(
            &NavigationViewSelectionChanged {
                selected_key: target_key.clone(),
                is_settings_selected: target_key.as_ref() == SETTINGS_ITEM_KEY,
            },
            window,
            cx,
        );
    }
    window.refresh();
    true
}

/// The key that shows the selection indicator: the selected item, or its
/// nearest ancestor that is visible (`IsChildSelected`).
fn indicator_key(
    items: &[NavigationViewMenuItem],
    selected: &SharedString,
    expanded: &HashSet<SharedString>,
    inline_children: bool,
) -> Option<SharedString> {
    for entry in items {
        let NavigationViewMenuItem::Item(item) = entry else {
            continue;
        };
        if &item.key == selected {
            return Some(item.key.clone());
        }
        if let Some(found) = indicator_key(&item.children, selected, expanded, inline_children) {
            let child_visible = inline_children && expanded.contains(&item.key);
            return Some(if child_visible {
                found
            } else {
                item.key.clone()
            });
        }
    }
    None
}

fn collect_initial_expanded(items: &[NavigationViewMenuItem], out: &mut Vec<(SharedString, bool)>) {
    for entry in items {
        if let NavigationViewMenuItem::Item(item) = entry {
            if item.has_children() {
                out.push((item.key.clone(), item.expanded));
            }
            collect_initial_expanded(&item.children, out);
        }
    }
}

fn padded<E: Styled>(element: E, t: Thickness) -> E {
    element
        .pl(px(t.left))
        .pt(px(t.top))
        .pr(px(t.right))
        .pb(px(t.bottom))
}

fn margined<E: Styled>(element: E, t: Thickness) -> E {
    element
        .ml(px(t.left))
        .mt(px(t.top))
        .mr(px(t.right))
        .mb(px(t.bottom))
}

/// The key of an item's `LayoutRoot` bounds in `NavState::rects`.
fn layout_root_key(key: &SharedString) -> SharedString {
    format!("{key}\u{0}item").into()
}

fn glyph_box(glyph: Glyph, spec: &TextSpec, box_size: f32) -> gpui::Div {
    div()
        .flex_none()
        .size(px(box_size))
        .flex()
        .items_center()
        .justify_center()
        .font(spec.font())
        .text_size(spec.size)
        .line_height(px(box_size))
        .child(glyph.char().to_string())
}

/// Paints a selection indicator scaled by `stretch` along its length, which stretches
/// its rounded ends too.
fn paint_indicator(
    bounds: Bounds<Pixels>,
    color: Hsla,
    radius: f32,
    top: bool,
    stretch: f32,
    window: &mut Window,
) {
    let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    if width <= 0.0 || height <= 0.0 {
        return;
    }
    let (across, along) = if top {
        (height, width)
    } else {
        (width, height)
    };
    let radius = radius.min(across / 2.0);
    if (stretch - 1.0).abs() < 1e-3 {
        window.paint_quad(quad(
            bounds,
            corners(CornerRadius::uniform(radius)),
            color,
            gpui::Edges::default(),
            transparent_black(),
            Default::default(),
        ));
        return;
    }
    let end = (radius * stretch).min(along / 2.0);
    let (rx, ry) = if top { (end, radius) } else { (radius, end) };
    let (x0, y0) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
    let (x1, y1) = (x0 + width, y0 + height);
    let at = |x: f32, y: f32| point(px(x), px(y));
    let mut path = PathBuilder::fill();
    let arc = |path: &mut PathBuilder, x, y| {
        path.arc_to(at(rx, ry), px(0.0), false, true, at(x, y));
    };
    path.move_to(at(x0 + rx, y0));
    path.line_to(at(x1 - rx, y0));
    arc(&mut path, x1, y0 + ry);
    path.line_to(at(x1, y1 - ry));
    arc(&mut path, x1 - rx, y1);
    path.line_to(at(x0 + rx, y1));
    arc(&mut path, x0, y1 - ry);
    path.line_to(at(x0, y0 + ry));
    arc(&mut path, x0 + rx, y0);
    path.close();
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

/// One of the two selection indicators of an animation.
#[derive(Clone, Copy, Debug, PartialEq)]
struct IndicatorFrame {
    bounds: Bounds<Pixels>,
    /// The scale along the indicator's length.
    stretch: f32,
    opacity: f32,
}

/// The indicators of the item being left and of the item being selected, `t` into an
/// animation from `from` to `to` (`NavigationView::PlayIndicatorAnimations` and
/// `PlayIndicatorNonSameLevelAnimations`). Each is visible only inside its own item:
/// the `CornerRadius` of the item's `LayoutRoot` clips it.
fn indicator_frames(
    from: Bounds<Pixels>,
    to: Bounds<Pixels>,
    top: bool,
    t: f32,
) -> [IndicatorFrame; 2] {
    let (fx, fy, tx, ty) = (
        f32::from(from.origin.x),
        f32::from(from.origin.y),
        f32::from(to.origin.x),
        f32::from(to.origin.y),
    );
    let same_level = if top { fy == ty } else { fx == tx };
    if !same_level {
        // The outgoing indicator scales to 0 and the incoming one scales from 0,
        // along the item axis, toward/away from the other item.
        let t = spline(INDICATOR_DEFAULT_EASING, t);
        let below = ty > fy;
        let scale = |bounds: Bounds<Pixels>, s: f32, from_top: bool| {
            let h = f32::from(bounds.size.height) * s;
            let y = if from_top {
                f32::from(bounds.origin.y)
            } else {
                f32::from(bounds.origin.y) + f32::from(bounds.size.height) - h
            };
            IndicatorFrame {
                bounds: Bounds {
                    origin: point(bounds.origin.x, px(y)),
                    size: size(bounds.size.width, px(h)),
                },
                stretch: s,
                opacity: 1.0,
            }
        };
        return [scale(from, 1.0 - t, !below), scale(to, t, below)];
    }
    let (p, n, len, cross) = if top {
        (fx, tx, f32::from(to.size.width), to.origin.y)
    } else {
        (fy, ty, f32::from(to.size.height), to.origin.x)
    };
    let (start, end, opacity) = if t < INDICATOR_SPLIT {
        let e = spline(INDICATOR_FRAME1, t / INDICATOR_SPLIT);
        if n > p {
            (p, p + len + (n - p) * e, 1.0)
        } else {
            (p - (p - n) * e, p + len, 1.0)
        }
    } else {
        let e = spline(
            INDICATOR_FRAME2,
            (t - INDICATOR_SPLIT) / (1.0 - INDICATOR_SPLIT),
        );
        if n > p {
            (p + (n - p) * e, n + len, 1.0 - e)
        } else {
            (n, p + len - (p - n) * e, 1.0 - e)
        }
    };
    let bounds = if top {
        Bounds {
            origin: point(px(start), cross),
            size: size(px(end - start), to.size.height),
        }
    } else {
        Bounds {
            origin: point(cross, px(start)),
            size: size(to.size.width, px(end - start)),
        }
    };
    let frame = |opacity| IndicatorFrame {
        bounds,
        stretch: (end - start) / len,
        opacity,
    };
    [frame(opacity), frame(1.0)]
}

/// Renders one menu entry (and its expanded children) into `out`.
#[allow(clippy::too_many_arguments)]
fn render_entry(
    frame: &Rc<Frame>,
    entry: &NavigationViewMenuItem,
    placement: Placement,
    depth: usize,
    footer: bool,
    in_flyout: bool,
    out: &mut Vec<AnyElement>,
    window: &mut Window,
    cx: &mut App,
) {
    let m = &frame.metrics;
    match entry {
        NavigationViewMenuItem::Header(text) => {
            let spec = frame.header_text();
            let foreground = hsla(
                frame
                    .theme
                    .color(keys::NAVIGATION_VIEW_ITEM_HEADER_FOREGROUND),
            );
            match placement {
                // `HeaderTextCollapsed`: `InnerHeaderGrid.Height` 0.
                Placement::LeftCompact => out.push(div().h(px(0.0)).into_any_element()),
                Placement::Left => out.push(
                    margined(
                        div()
                            .h(px(ITEM_HEADER_HEIGHT))
                            .ml(px(depth as f32 * ITEM_INDENTATION))
                            .flex()
                            .items_center(),
                        m.inner_header_margin,
                    )
                    .font(spec.font())
                    .text_size(spec.size)
                    .line_height(spec.line_height(window))
                    .text_color(foreground)
                    .whitespace_nowrap()
                    .child(text.clone())
                    .into_any_element(),
                ),
                Placement::Top => out.push(
                    margined(
                        div().h_full().flex().items_center(),
                        m.top_inner_header_margin,
                    )
                    .font(spec.font())
                    .text_size(spec.size)
                    .line_height(spec.line_height(window))
                    .text_color(foreground)
                    .whitespace_nowrap()
                    .child(text.clone())
                    .into_any_element(),
                ),
            }
        }
        NavigationViewMenuItem::Separator => {
            let color = frame.theme.color(if placement == Placement::Top {
                keys::TOP_NAVIGATION_VIEW_ITEM_SEPARATOR_FOREGROUND
            } else {
                keys::NAVIGATION_VIEW_ITEM_SEPARATOR_FOREGROUND
            });
            let line = match placement {
                Placement::Top => margined(
                    div()
                        .w(px(m.top_separator_width))
                        .h(px(TOP_SEPARATOR_HEIGHT))
                        .flex_none()
                        .self_center(),
                    m.top_separator_margin,
                ),
                Placement::Left => margined(div().h(px(m.separator_height)), m.separator_margin),
                Placement::LeftCompact => {
                    margined(div().h(px(m.separator_height)), m.compact_separator_margin)
                }
            };
            out.push(line.bg(hsla(color)).into_any_element());
        }
        NavigationViewMenuItem::Item(item) => {
            let element = render_item(frame, item, placement, depth, footer, in_flyout, window, cx);
            out.push(if placement == Placement::Top || in_flyout {
                element
            } else {
                frame.sliding(&item.key, footer, element)
            });
            if placement == Placement::Left
                && frame.expanded.contains(&item.key)
                && (in_flyout || !frame.closed_compact)
            {
                for child in &item.children {
                    render_entry(
                        frame,
                        child,
                        placement,
                        depth + 1,
                        footer,
                        in_flyout,
                        out,
                        window,
                        cx,
                    );
                }
            }
        }
    }
}

/// Renders a `NavigationViewItem` with its `NavigationViewItemPresenter`.
#[allow(clippy::too_many_arguments)]
fn render_item(
    frame: &Rc<Frame>,
    item: &NavigationViewItem,
    placement: Placement,
    depth: usize,
    footer: bool,
    in_flyout: bool,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let m = &frame.metrics;
    let theme = &frame.theme;
    let top = placement == Placement::Top;
    let compact = placement == Placement::LeftCompact;
    let item_id = ElementId::from((
        frame.id.clone(),
        SharedString::from(format!(
            "{}{}",
            if in_flyout { "flyout:" } else { "" },
            item.key
        )),
    ));
    let pointer = pointer_state((item_id.clone(), "pointer"), window, cx);
    let state = pointer.read(cx).common_state(item.disabled);
    let focus = retained_focus((item_id.clone(), "focus"), window, cx);
    let focused = keyboard_focused(&focus, window);
    let selected = frame.selected.as_ref() == Some(&item.key);
    let shows_selection = selected || frame.indicator.as_ref() == Some(&item.key);
    let (background_key, foreground_key) = item_keys(top, selected, state);
    let background = theme.brush(background_key);
    let foreground = hsla(theme.color(foreground_key));
    let has_children = item.has_children();
    // Items that show their children in a flyout are expanded while it is open.
    let expanded = if placement == Placement::Left {
        frame.expanded.contains(&item.key)
    } else {
        frame.flyout.as_ref() == Some(&item.key)
    };
    let text = frame.text();
    let line_height = text.line_height(window);
    let indicator_color = theme.color(keys::NAVIGATION_VIEW_SELECTION_INDICATOR_FOREGROUND);
    let draw_indicator = shows_selection && !frame.animating && !in_flyout;
    let rect_key = (!in_flyout).then(|| item.key.clone());

    frame.order.borrow_mut().push(FocusEntry {
        key: item.key.clone(),
        focus: focus.clone(),
        item: (!item.disabled).then(|| item.clone()),
        footer,
        in_flyout,
    });

    let is_settings = item.key.as_ref() == SETTINGS_ITEM_KEY;
    let has_icon = item.icon.is_some() || item.animated_icon.is_some();
    let content_only = !has_icon;
    let icon_only = item.content.is_none() || (top && is_settings);

    // `LayoutRoot`: background, corner radius, focus visual, and the indicator.
    let radius = m.item_corner_radius;
    let chrome_bg = background.clone();
    let focus_theme = theme.clone();
    let rects = frame.rects.clone();
    let indicator_rect = {
        let (w, h, r) = if top {
            (
                TOP_INDICATOR_WIDTH,
                TOP_INDICATOR_HEIGHT,
                TOP_INDICATOR_RADIUS,
            )
        } else {
            (m.indicator_width, m.indicator_height, m.indicator_radius)
        };
        let indent = depth as f32 * ITEM_INDENTATION;
        move |bounds: Bounds<Pixels>| -> (Bounds<Pixels>, f32) {
            if top {
                let x = bounds.origin.x + (bounds.size.width - px(w)) / 2.0;
                let y = bounds.origin.y + bounds.size.height - px(TOP_INDICATOR_BOTTOM_MARGIN + h);
                (
                    Bounds {
                        origin: point(x, y),
                        size: size(px(w), px(h)),
                    },
                    r,
                )
            } else {
                let y = bounds.origin.y + (bounds.size.height - px(h)) / 2.0;
                (
                    Bounds {
                        origin: point(bounds.origin.x + px(indent), y),
                        size: size(px(w), px(h)),
                    },
                    r,
                )
            }
        }
    };
    let chrome = canvas(
        move |bounds, _, _| {
            if let Some(key) = &rect_key {
                rects
                    .borrow_mut()
                    .insert(key.clone(), indicator_rect(bounds).0);
                rects.borrow_mut().insert(layout_root_key(key), bounds);
            }
            bounds
        },
        move |_, bounds: Bounds<Pixels>, window, _| {
            Chrome {
                background: chrome_bg.clone(),
                background_sizing: BackgroundSizing::InnerBorderEdge,
                border_brush: Brush::Solid(Color::TRANSPARENT),
                border_thickness: Thickness::default(),
                corner_radius: radius,
            }
            .paint(bounds, window);
            if draw_indicator {
                let (rect, r) = indicator_rect(bounds);
                paint_indicator(rect, hsla(indicator_color), r, top, 1.0, window);
            }
            if focused {
                paint_focus_visual(bounds, radius, Thickness::default(), &focus_theme, window);
            }
        },
    )
    .absolute()
    .inset_0()
    .size_full();

    let symbol = TextSpec::symbol(
        theme,
        if top {
            TOP_ICON_SIZE
        } else {
            m.item_icon_box_height
        },
    );
    // `ExpandCollapseChevronIcon`: the `PointerChevronStates` set `AnimatedIcon.State`.
    let chevron = has_children.then(|| {
        icon(
            (item_id.clone(), "chevron-icon"),
            &animated_visuals::CHEVRON_UP_DOWN_SMALL,
            &format!(
                "{}{}",
                state_name(state),
                if expanded { "On" } else { "Off" }
            ),
            CHEVRON_ICON_SIZE,
            window,
            cx,
        )
    });
    let chevron_color = hsla(theme.color(match state {
        CommonState::PointerOver => keys::NAVIGATION_VIEW_ITEM_FOREGROUND_POINTER_OVER,
        CommonState::Pressed => keys::NAVIGATION_VIEW_ITEM_FOREGROUND_PRESSED,
        _ => keys::NAVIGATION_VIEW_ITEM_FOREGROUND,
    }));

    // `InfoBadgePresenter`.
    let badge = item.info_badge.map(|badge| {
        crate::status_info::InfoBadge::new((item_id.clone(), "InfoBadge"))
            .severity(badge.severity)
            .value(badge.value)
            .opacity(badge.opacity)
    });
    let icon_size = if top {
        TOP_ICON_SIZE
    } else {
        m.item_icon_box_height
    };
    let item_icon = match (item.animated_icon, item.icon) {
        (Some(source), _) => Some(icon(
            (item_id.clone(), "icon"),
            source.visual(),
            state_name(state),
            icon_size,
            window,
            cx,
        )),
        (None, Some(glyph)) => Some(glyph_box(glyph, &symbol, icon_size)),
        (None, None) => None,
    };
    let mut row = div().relative().flex().flex_row().items_center();
    if top {
        row = row.h_full();
        if let Some(item_icon) = item_icon {
            row = row.child(item_icon.ml(px(if icon_only {
                // `IconOnly`: `IconBox.Margin="10,0"`.
                10.0
            } else {
                TOP_ICON_LEFT_MARGIN
            })));
            if icon_only {
                row = row.mr(px(10.0));
            }
        }
        if !icon_only && let Some(content) = item.content.clone() {
            let margin = if content_only {
                m.top_content_only_margin
            } else {
                m.top_content_margin
            };
            row = row.child(margined(div().whitespace_nowrap(), margin).child(content));
        }
        if let Some(chevron) = chevron {
            let margin = if content_only {
                m.top_content_only_chevron_margin
            } else {
                m.top_chevron_margin
            };
            row = row.child(margined(
                div()
                    .flex_none()
                    .w(px(CHEVRON_WIDTH))
                    .flex()
                    .justify_center()
                    .text_color(chevron_color)
                    .child(chevron),
                margin,
            ));
        }
        if let Some(badge) = badge {
            // Grid.Column="3" Margin="-16,0,2,13", centered.
            row = row.child(
                div()
                    .flex_none()
                    .ml(px(-16.0))
                    .mr(px(2.0))
                    .mb(px(13.0))
                    .child(badge),
            );
        }
    } else {
        // `ContentGrid`: indentation on the left, 14 px on the right.
        row = row
            .w_full()
            .min_h(px(m.item_min_height))
            .pl(px(depth as f32 * ITEM_INDENTATION))
            .pr(px(if compact {
                0.0
            } else {
                LEFT_CONTENT_RIGHT_MARGIN
            }));
        let icon_column = m.smaller_width();
        if let Some(item_icon) = item_icon {
            row = row.child(
                div()
                    .flex_none()
                    .w(px(icon_column))
                    .flex()
                    .justify_center()
                    .child(item_icon),
            );
        } else {
            // `IconCollapsed`: `IconColumn.Width` 8.
            row = row.child(div().flex_none().w(px(8.0)));
        }
        if !compact {
            let mut content = margined(div().flex_1().min_w_0().truncate(), m.item_content_margin);
            if let Some(text) = item.content.clone() {
                content = content.child(text);
            }
            row = row.child(content);
            if let Some(badge) = badge {
                // Grid.Column="2", VerticalAlignment="Center".
                row = row.child(div().flex_none().child(badge));
            }
            if let Some(chevron) = chevron {
                let frame_for_chevron = frame.clone();
                let key = item.key.clone();
                row = row.child(margined(
                    div()
                        .id((item_id.clone(), "chevron"))
                        .flex_none()
                        .w(px(CHEVRON_WIDTH))
                        .h(px(m.item_min_height))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_color(chevron_color)
                        .child(chevron)
                        // `OnExpandCollapseChevronPointerReleased` toggles without selecting.
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .on_click(move |_, window, cx| {
                            cx.stop_propagation();
                            toggle_expanded(&frame_for_chevron, &key, window, cx);
                        }),
                    m.item_chevron_margin,
                ));
            }
        } else if let Some(badge) = badge {
            // ClosedCompactAndTopLevelItem: the badge spans the ContentGrid at its
            // top-right corner, Margin="0,2,2,0".
            row = row.child(div().absolute().top(px(2.0)).right(px(2.0)).child(badge));
        }
    }

    let mut button = gpui_base::Button::new(item_id.clone())
        .role(if top { Role::Tab } else { Role::ListItem })
        .track_focus(&focus)
        .disabled(item.disabled);
    if let Some(label) = item.label() {
        button = button.accessibility_label(label);
    }
    {
        let frame = frame.clone();
        let item = item.clone();
        button = button.on_click(move |_, window, cx| {
            invoke(&frame, &item, placement, in_flyout, window, cx);
        });
    }
    let button = track_pointer(button, &pointer)
        .aria_selected(selected)
        .when(has_children, |b| {
            let b = b.aria_expanded(expanded);
            if item.disabled {
                return b;
            }
            let (frame, item) = (frame.clone(), item.clone());
            expand_actions(b, move |expand, window, cx| {
                if expand != expanded {
                    toggle_children(&frame, &item, placement, in_flyout, window, cx);
                }
            })
        })
        .when_some(item.tooltip.clone(), |b, tip| {
            b.tooltip(move |_, cx| cx.new(|_| tooltip::Tip(tip.clone())).into())
        });
    let key = item.key.clone();
    let key_frame = frame.clone();
    let button = button.on_key_down(move |event: &KeyDownEvent, window, cx| {
        if move_focus(&key_frame, &key, event, top, in_flyout, window, cx) {
            cx.stop_propagation();
        }
    });

    let mut layout = button
        .relative()
        .flex()
        .flex_row()
        .items_stretch()
        .justify_start()
        .font(text.font())
        .text_size(text.size)
        .line_height(line_height)
        .text_color(foreground)
        .child(chrome)
        .child(row);
    if top {
        layout = margined(layout.flex_none(), m.item_button_margin);
        if icon_only {
            // `IconOnly`: 36 x 36 with `Margin="2"`; the settings item uses
            // `TopNavigationViewSettingsButtonHeight` with `NavigationViewItemButtonMargin`.
            layout = if is_settings {
                margined(
                    layout
                        .w(px(m.top_settings_size))
                        .h(px(m.top_settings_size))
                        .self_center()
                        .justify_center(),
                    m.item_button_margin,
                )
            } else {
                layout.self_center().justify_center()
            };
        }
    } else {
        layout = margined(layout.min_h(px(m.item_min_height)), m.item_button_margin);
        if item.disabled {
            layout = layout.opacity(m.item_disabled_opacity);
        }
    }
    let mut container = div().flex().flex_col().child(layout);
    if top {
        container = container.h_full().flex_none().flex_row();
    }
    // The children flyout (`ChildrenFlyout`) of a closed compact or top item.
    if has_children && !in_flyout && frame.flyout.as_ref() == Some(&item.key) {
        container = container.child(children_flyout(frame, item, placement, window, cx));
    }
    container.into_any_element()
}

mod tooltip {
    use gpui::{
        Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div, px,
    };
    use gpui_winui_core::{paint::hsla, text::TextSpec, theme};
    use gpui_winui_theme::keys;

    use crate::common::style::StyleExt;

    /// A `ToolTip` with a text (`ToolTipService.ToolTip`).
    pub struct Tip(pub SharedString);

    impl Render for Tip {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let theme = theme(cx).clone();
            let style = theme.control_style("ToolTip", None);
            let pad = style.thickness("Padding").unwrap_or_default();
            let text = TextSpec::control(&theme)
                .with_size(theme.double(keys::TOOL_TIP_CONTENT_THEME_FONT_SIZE) as f32);
            div()
                .pl(px(pad.left))
                .pt(px(pad.top))
                .pr(px(pad.right))
                .pb(px(pad.bottom))
                .bg(hsla(theme.color(keys::TOOL_TIP_BACKGROUND)))
                .border_1()
                .border_color(hsla(theme.color(keys::TOOL_TIP_BORDER_BRUSH)))
                .rounded(px(theme
                    .corner_radius(keys::OVERLAY_CORNER_RADIUS)
                    .top_left))
                .font(text.font())
                .text_size(text.size)
                .line_height(text.line_height(window))
                .text_color(hsla(theme.color(keys::TOOL_TIP_FOREGROUND)))
                .child(self.0.clone())
        }
    }
}

/// The `ChildrenFlyout` of `item`.
fn children_flyout(
    frame: &Rc<Frame>,
    item: &NavigationViewItem,
    placement: Placement,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let place = if placement == Placement::Top {
        FlyoutPlace::BottomLeft
    } else {
        FlyoutPlace::RightTop
    };
    items_flyout(
        frame,
        &item.key,
        &item.children.iter().collect::<Vec<_>>(),
        place,
        frame.metrics.flyout_padding,
        window,
        cx,
    )
}

/// `FlyoutPlacementMode` of the flyouts `NavigationView` opens.
#[derive(Clone, Copy)]
enum FlyoutPlace {
    /// `BottomEdgeAlignedLeft`: a top item's children.
    BottomLeft,
    /// `BottomEdgeAlignedRight`: the overflow menu.
    BottomRight,
    /// `RightEdgeAlignedTop`: a compact pane item's children.
    RightTop,
}

/// A flyout listing `entries` next to the element recorded as `owner`.
fn items_flyout(
    frame: &Rc<Frame>,
    owner: &SharedString,
    entries: &[&NavigationViewMenuItem],
    place: FlyoutPlace,
    padding: Thickness,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let theme = &frame.theme;
    let style = theme.control_style("FlyoutPresenter", None);
    let background = style
        .brush("Background")
        .unwrap_or_else(|| theme.brush(keys::FLYOUT_PRESENTER_BACKGROUND));
    let border = style
        .brush("BorderBrush")
        .unwrap_or_else(|| theme.brush(keys::FLYOUT_BORDER_THEME_BRUSH));
    let border_thickness = style.thickness("BorderThickness").unwrap_or_default();
    let min_width = style.number("MinWidth").unwrap_or_default() as f32;
    let max_height = style.number("MaxHeight").map_or(f32::MAX, |h| h as f32);
    let radius = CornerRadius::uniform(frame.metrics.overlay_radius);
    let first = frame.order.borrow().len();
    let mut rows = Vec::new();
    for entry in entries {
        render_entry(
            frame,
            entry,
            Placement::Left,
            0,
            false,
            true,
            &mut rows,
            window,
            cx,
        );
    }
    let anchor = frame
        .rects
        .borrow()
        .get(&SharedString::from(format!("{owner}\u{0}item")))
        .copied();
    let Some(anchor) = anchor else {
        // The anchor is known after the first frame.
        window.request_animation_frame();
        return div().into_any_element();
    };
    // `Flyout` moves focus to its first focusable item when it opens.
    if frame.state.read(cx).focus_flyout {
        frame
            .state
            .update(cx, |state, _| state.focus_flyout = false);
        let target = frame.order.borrow()[first..]
            .iter()
            .find(|entry| entry.item.is_some())
            .map(|entry| entry.focus.clone());
        if let Some(focus) = target {
            window.defer(cx, move |window, cx| focus.focus(window, cx));
        }
    }
    let window_height = f32::from(window.viewport_size().height);
    let (corner, position, available) = match place {
        FlyoutPlace::BottomLeft => (
            Anchor::TopLeft,
            point(anchor.left(), anchor.bottom()),
            window_height - f32::from(anchor.bottom()),
        ),
        FlyoutPlace::BottomRight => (
            Anchor::TopRight,
            point(anchor.right(), anchor.bottom()),
            window_height - f32::from(anchor.bottom()),
        ),
        FlyoutPlace::RightTop => (
            Anchor::TopLeft,
            point(anchor.right(), anchor.top() + px(FLYOUT_TOP_OFFSET)),
            window_height,
        ),
    };
    let state = frame.state.clone();
    let chrome = Chrome {
        background,
        background_sizing: BackgroundSizing::InnerBorderEdge,
        border_brush: border,
        border_thickness,
        corner_radius: radius,
    };
    let scroll = window
        .use_keyed_state((frame.id.clone(), "flyout-scroll"), cx, |_, _| {
            gpui::ScrollHandle::new()
        })
        .read(cx)
        .clone();
    let (before_rows, after_rows) = focus_into_view_probes(
        (frame.id.clone(), "flyout-bring-into-view"),
        &scroll,
        point(false, true),
        window,
        cx,
    );
    let content = div()
        .id((frame.id.clone(), "children-flyout"))
        .relative()
        .min_w(px(min_width))
        .max_h(px(available.min(max_height)))
        .flex()
        .flex_col()
        .occlude()
        .child(
            canvas(
                |_, _, _| {},
                move |bounds, _, window, _| chrome.paint(bounds, window),
            )
            .absolute()
            .inset_0()
            .size_full(),
        )
        .child(before_rows)
        .child(padded(
            div()
                .id((frame.id.clone(), "flyout-items"))
                .flex_initial()
                .min_h_0()
                .flex()
                .flex_col()
                .overflow_y_scroll()
                .track_scroll(&scroll)
                // The rows keep their height and scroll.
                .child(div().flex_none().flex().flex_col().children(rows)),
            padding,
        ))
        .child(after_rows)
        .on_mouse_down_out(move |event, _, cx| {
            // A press on the owner toggles the flyout when it is released.
            if anchor.contains(&event.position) {
                return;
            }
            state.update(cx, |state, cx| {
                state.close_flyout();
                cx.notify();
            })
        });
    deferred(
        anchored()
            .anchor(corner)
            .position(position)
            .snap_to_window()
            .child(content),
    )
    .with_priority(gpui_base::POPUP_PRIORITY)
    .into_any_element()
}

/// `TopNavMenuItemsHost` followed by `TopNavOverflowButton`: menu items that do not fit
/// move to the overflow flyout (`NavigationView::ArrangeTopNavItems`).
struct TopNavItems {
    items: Vec<AnyElement>,
    /// `TopNavOverflowButton`, absolutely positioned so that it takes no space while
    /// everything fits.
    overflow_button: AnyElement,
    overflow_button_width: f32,
    /// The item that stays in the bar: the selected one or the ancestor of it.
    selected: Option<usize>,
    state: Entity<NavState>,
}

/// The items that stay in a bar of `available` width: those before the first that does
/// not fit, and the selected one (`NavigationView::ShrinkTopNavigationSize`).
fn primary_items(widths: &[f32], available: f32, selected: Option<usize>) -> Vec<bool> {
    let mut left = available - selected.map_or(0.0, |index| widths[index]);
    let mut full = false;
    let mut primary: Vec<bool> = widths
        .iter()
        .enumerate()
        .map(|(index, width)| {
            if selected == Some(index) {
                return true;
            }
            full = full || *width > left + 0.5;
            if !full {
                left -= width;
            }
            !full
        })
        .collect();
    // `KeepAtLeastOneItemInPrimaryList`.
    if let Some(first) = primary.first_mut()
        && selected.is_none()
    {
        *first = true;
    }
    primary
}

impl gpui::Element for TopNavItems {
    type RequestLayoutState = Vec<LayoutId>;
    type PrepaintState = Vec<bool>;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let items: Vec<LayoutId> = self
            .items
            .iter_mut()
            .map(|item| item.request_layout(window, cx))
            .collect();
        let button = self.overflow_button.request_layout(window, cx);
        let mut style = gpui::Style {
            display: gpui::Display::Flex,
            flex_shrink: 1.0,
            ..Default::default()
        };
        style.min_size.width = px(0.0).into();
        let layout = window.request_layout(style, items.iter().copied().chain([button]), cx);
        (layout, items)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        items: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<bool> {
        let bars: Vec<Bounds<Pixels>> = items.iter().map(|id| window.layout_bounds(*id)).collect();
        let widths: Vec<f32> = bars.iter().map(|b| f32::from(b.size.width)).collect();
        let width = f32::from(bounds.size.width);
        let fits = widths.iter().sum::<f32>() <= width + 0.5;
        let primary = if fits {
            vec![true; widths.len()]
        } else {
            primary_items(&widths, width - self.overflow_button_width, self.selected)
        };
        let mut x = bounds.left();
        for ((item, bar), shown) in self.items.iter_mut().zip(&bars).zip(&primary) {
            if *shown {
                let shift = point(x - bar.left(), px(0.0));
                window.with_element_offset(shift, |window| item.prepaint(window, cx));
                x += bar.size.width;
            }
        }
        if !fits {
            window.with_element_offset(point(x - bounds.left(), px(0.0)), |window| {
                self.overflow_button.prepaint(window, cx)
            });
        }
        let hidden: Vec<usize> = (0..primary.len()).filter(|i| !primary[*i]).collect();
        let overflow = self.state.read(cx).overflow.clone();
        if *overflow.borrow() != hidden {
            *overflow.borrow_mut() = hidden;
            notify_after_draw(&self.state, window, cx);
        }
        primary
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        primary: &mut Vec<bool>,
        window: &mut Window,
        cx: &mut App,
    ) {
        for (item, shown) in self.items.iter_mut().zip(&*primary) {
            if *shown {
                item.paint(window, cx);
            }
        }
        if primary.contains(&false) {
            self.overflow_button.paint(window, cx);
        }
    }
}

/// A pane button: `TogglePaneButton` or `NavigationViewBackButton`.
#[allow(clippy::too_many_arguments)]
fn pane_button(
    id: ElementId,
    glyph: Glyph,
    back: bool,
    disabled: bool,
    width: f32,
    height: f32,
    label: SharedString,
    title: Option<(SharedString, TextSpec)>,
    icon_column: Option<f32>,
    on_click: ActionHandler,
    window: &mut Window,
    cx: &mut App,
) -> gpui_base::Button {
    let theme = theme(cx).clone();
    let pointer = pointer_state((id.clone(), "pointer"), window, cx);
    let state = pointer.read(cx).common_state(disabled);
    let focus = retained_focus((id.clone(), "focus"), window, cx);
    let focused = keyboard_focused(&focus, window);
    let (bg, fg) = button_keys(state, back);
    let background = theme.brush(bg);
    let radius = theme.corner_radius(keys::CONTROL_CORNER_RADIUS);
    // `NavigationBackButtonNormalStyle` and `PaneToggleButtonStyle` animate their icons.
    let animated = if back {
        Some(&animated_visuals::BACK)
    } else if glyph == glyphs::GLOBAL_NAV_BUTTON {
        Some(&animated_visuals::GLOBAL_NAVIGATION_BUTTON)
    } else {
        None
    };
    let glyph = match animated {
        Some(visual) => icon(
            (id.clone(), "icon"),
            visual,
            state_name(state),
            BUTTON_GLYPH_SIZE,
            window,
            cx,
        ),
        None => glyph_box(
            glyph,
            &TextSpec::symbol(&theme, BUTTON_GLYPH_SIZE),
            BUTTON_GLYPH_SIZE,
        ),
    };
    let focus_theme = theme.clone();
    let chrome = canvas(
        |bounds, _, _| bounds,
        move |_, bounds: Bounds<Pixels>, window, _| {
            Chrome {
                background: background.clone(),
                background_sizing: BackgroundSizing::InnerBorderEdge,
                border_brush: Brush::Solid(Color::TRANSPARENT),
                border_thickness: Thickness::default(),
                corner_radius: radius,
            }
            .paint(bounds, window);
            if focused {
                // `FocusVisualMargin="0"` on the toggle button; the back button uses the default.
                paint_focus_visual(bounds, radius, Thickness::default(), &focus_theme, window);
            }
        },
    )
    .absolute()
    .inset_0()
    .size_full();
    let button = gpui_base::Button::new(id)
        .track_focus(&focus)
        .disabled(disabled)
        .accessibility_label(label)
        .on_click(move |_, window, cx| on_click(window, cx));
    // The toggle's icon `Border` is `MinWidth` (`SmallerPaneToggleButtonWidth`) wide.
    let icon_column = icon_column.unwrap_or(width);
    let mut inner = div()
        .relative()
        .h(px(height))
        .w(px(width))
        .flex()
        .flex_row()
        .items_center()
        .text_color(hsla(theme.color(fg)))
        .child(chrome)
        .child(
            div()
                .flex_none()
                .w(px(icon_column))
                .flex()
                .justify_center()
                .child(glyph),
        );
    if let Some((title, spec)) = title {
        inner = inner.child(
            div()
                .pl(px(TOGGLE_CONTENT_PADDING))
                .mt(px(PANE_TITLE_TOP_MARGIN))
                .flex_1()
                .min_w_0()
                .truncate()
                .font(spec.font())
                .text_size(spec.size)
                .line_height(spec.line_height(window))
                .child(title),
        );
    }
    track_pointer(button, &pointer)
        .flex_none()
        .items_start()
        .justify_start()
        .child(inner)
}

/// `TopNavOverflowButton` and its flyout.
fn overflow_button(
    frame: &Rc<Frame>,
    entries: &[NavigationViewMenuItem],
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let m = &frame.metrics;
    let key = SharedString::new_static(OVERFLOW_KEY);
    let id: ElementId = (frame.id.clone(), "overflow").into();
    let focus = retained_focus((id.clone(), "focus"), window, cx);
    let open = frame.flyout.as_ref() == Some(&key);
    let state = frame.state.clone();
    let toggle_key = key.clone();
    let toggle: ActionHandler = Rc::new(move |_, cx| {
        state.update(cx, |state, cx| {
            if state.flyout.as_ref() == Some(&toggle_key) {
                state.close_flyout();
            } else {
                state.open_flyout(toggle_key.clone(), Some(focus.clone()));
            }
            cx.notify();
        })
    });
    let button = pane_button(
        id,
        glyphs::MORE,
        false,
        false,
        m.overflow_button_width,
        m.overflow_button_width,
        "More".into(),
        None,
        None,
        toggle.clone(),
        window,
        cx,
    )
    .aria_expanded(open);
    let button = expand_actions(button, move |expand, window, cx| {
        if expand != open {
            toggle(window, cx);
        }
    });
    let flyout = open.then(|| {
        let overflow = frame.state.read(cx).overflow.clone();
        let hidden: Vec<&NavigationViewMenuItem> = overflow
            .borrow()
            .iter()
            .filter_map(|index| entries.get(*index))
            .collect();
        items_flyout(
            frame,
            &key,
            &hidden,
            FlyoutPlace::BottomRight,
            m.overflow_menu_padding,
            window,
            cx,
        )
    });
    let rects = frame.rects.clone();
    div()
        .absolute()
        .top_0()
        .left_0()
        .h_full()
        .flex()
        .items_center()
        .child(button)
        .child(
            canvas(
                move |bounds, _, _| {
                    rects
                        .borrow_mut()
                        .insert(format!("{OVERFLOW_KEY}\u{0}item").into(), bounds);
                },
                |_, _, _, _| {},
            )
            .absolute()
            .inset_0()
            .size_full(),
        )
        .children(flyout)
}

impl RenderOnce for NavigationView {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx).clone();
        let metrics = Metrics::new(&theme);
        let state = window.use_keyed_state((self.id.clone(), "state"), cx, |_, _| NavState::new());

        // Adaptive layout from the measured width (`OnSizeChanged`).
        let measured = state.read(cx).width;
        let width = if measured > 0.0 {
            measured
        } else {
            f32::from(window.viewport_size().width)
        };
        let display_mode = self.pane_display_mode.display_mode(
            width,
            self.compact_mode_threshold_width,
            self.expanded_mode_threshold_width,
        );
        let top = self.pane_display_mode == NavigationViewPaneDisplayMode::Top;
        let reduce_motion = cx.reduce_motion();

        // Initial `IsExpanded` values and display-mode changes.
        let mut initial = Vec::new();
        collect_initial_expanded(&self.menu_items, &mut initial);
        collect_initial_expanded(&self.footer_menu_items, &mut initial);
        let previous_mode = state.update(cx, |state, _| {
            for (key, expanded) in initial {
                let previous = state.declared.insert(key.clone(), expanded);
                if previous != Some(expanded) {
                    if expanded {
                        state.expanded.insert(key);
                    } else if previous.is_some() {
                        state.expanded.remove(&key);
                    }
                }
            }
            let previous = state.display_mode;
            if previous != Some(display_mode) {
                state.display_mode = Some(display_mode);
                // `UpdatePaneDisplayMode`: the pane opens in Expanded and closes otherwise.
                state.pane_open = Some(display_mode == NavigationViewDisplayMode::Expanded);
                state.pane.progress = if display_mode == NavigationViewDisplayMode::Expanded {
                    1.0
                } else {
                    0.0
                };
                state.pane.target = state.pane.progress;
                state.pane.start = None;
                state.close_flyout();
            }
            if state.flyout.as_deref() != Some(OVERFLOW_KEY) {
                state.top_selected = self.selected.clone();
            }
            previous
        });
        let mode_changed = previous_mode.is_some() && previous_mode != Some(display_mode);
        if mode_changed && let Some(handler) = self.on_display_mode_changed.clone() {
            window.defer(cx, move |window, cx| handler(display_mode, window, cx));
        }
        // The new mode opened or closed the pane: an application that stores
        // `IsPaneOpen` has to follow, and its old value does not apply to this frame.
        if mode_changed
            && !top
            && let Some(stored) = self.pane_open
        {
            let open = display_mode == NavigationViewDisplayMode::Expanded;
            if stored != open {
                self.pane_open = Some(open);
                if let Some(handler) = self.on_pane_open_change.clone() {
                    window.defer(cx, move |window, cx| handler(open, window, cx));
                }
            }
        }

        let pane_open = !top
            && self.pane_visible
            && self
                .pane_open
                .unwrap_or_else(|| state.read(cx).pane_open.unwrap_or(true));
        let overlay = !top && display_mode != NavigationViewDisplayMode::Expanded;
        let overlay_open = overlay && pane_open;
        let pane_focus = {
            let toggle = ElementId::from((self.id.clone(), "toggle"));
            let toggle = self
                .pane_toggle_button_visible
                .then(|| retained_focus((toggle, "focus"), window, cx));
            pane_focus(
                (self.id.clone(), "pane-focus"),
                overlay_open,
                toggle,
                window,
                cx,
            )
        };
        let closed_compact =
            !top && !pane_open && display_mode != NavigationViewDisplayMode::Minimal;

        // Pane open/close animation (`SplitView` `DisplayModeStates` transitions).
        let pane_progress = state.update(cx, |state, _| {
            let target = if pane_open { 1.0 } else { 0.0 };
            let now = Instant::now();
            let anim = &mut state.pane;
            if anim.target != target {
                anim.from = anim.progress;
                anim.target = target;
                anim.start = Some(now);
            }
            let (duration, curve) = match (overlay, pane_open) {
                (true, true) => (OVERLAY_OPEN_DURATION, OVERLAY_SPLINE),
                (true, false) => (OVERLAY_CLOSE_DURATION, OVERLAY_SPLINE),
                (false, true) => (metrics.inline_open, INLINE_SPLINE),
                (false, false) => (metrics.inline_close, INLINE_SPLINE),
            };
            anim.progress = match anim.start {
                Some(start) if !reduce_motion && !duration.is_zero() => {
                    let t = now.duration_since(start).as_secs_f32() / duration.as_secs_f32();
                    if t >= 1.0 {
                        anim.start = None;
                        target
                    } else {
                        anim.from + (target - anim.from) * spline(curve, t)
                    }
                }
                _ => target,
            };
            anim.progress
        });
        if pane_progress != if pane_open { 1.0 } else { 0.0 } {
            window.request_animation_frame();
        }

        // Pane open requests (`IsPaneOpen` two-way binding).
        let set_pane_open: BoolHandler = {
            let state = state.clone();
            let handler = self.on_pane_open_change.clone();
            let controlled = self.pane_open.is_some();
            Rc::new(move |open, window, cx| {
                if !controlled {
                    state.update(cx, |state, cx| {
                        state.pane_open = Some(open);
                        state.close_flyout();
                        cx.notify();
                    });
                }
                if let Some(handler) = &handler {
                    handler(open, window, cx);
                }
            })
        };

        // Selection indicator: the visible item for the selection, and its animation.
        let expanded_set = state.read(cx).expanded.clone();
        let inline_children = !top && !closed_compact;
        let indicator = self.selected.as_ref().and_then(|selected| {
            if selected.as_ref() == SETTINGS_ITEM_KEY && self.settings_visible {
                return Some(selected.clone());
            }
            indicator_key(&self.menu_items, selected, &expanded_set, inline_children).or_else(
                || {
                    indicator_key(
                        &self.footer_menu_items,
                        selected,
                        &expanded_set,
                        inline_children,
                    )
                },
            )
        });
        // Footer items and the settings item do not scroll.
        let indicator_in_menu = self.selected.as_ref().is_some_and(|selected| {
            indicator_key(&self.menu_items, selected, &expanded_set, inline_children).is_some()
        });
        let animation = state.update(cx, |state, _| {
            if state.indicator != indicator {
                let from = state.indicator.as_ref().and_then(|key| {
                    let rects = state.rects.borrow();
                    let from = *rects.get(key)?;
                    Some((from, *rects.get(&layout_root_key(key))?, key.clone()))
                });
                state.animation = match (from, &indicator) {
                    (Some((from, from_item, from_key)), Some(to)) if !reduce_motion => {
                        Some(IndicatorAnimation {
                            from,
                            from_item,
                            from_key,
                            to: to.clone(),
                            start: Instant::now(),
                        })
                    }
                    _ => None,
                };
                state.indicator = indicator.clone();
                state.reveal_selected = true;
            }
            if state
                .animation
                .as_ref()
                .is_some_and(|animation| animation.start.elapsed() >= INDICATOR_DURATION)
            {
                state.animation = None;
            }
            state.animation.clone()
        });
        if animation.is_some() {
            window.request_animation_frame();
        }

        let rects = state.read(cx).rects.clone();
        let frame = Rc::new(Frame {
            id: self.id.clone(),
            theme: theme.clone(),
            metrics,
            state: state.clone(),
            rects: rects.clone(),
            selected: self.selected.clone(),
            indicator: indicator.clone(),
            animating: animation.is_some(),
            expanded: expanded_set,
            closed_compact,
            offsets: state.read(cx).offsets.clone(),
            lists: Default::default(),
            flyout: state.read(cx).flyout.clone(),
            overlay_open,
            top,
            top_keys: self
                .menu_items
                .iter()
                .map(|entry| match entry {
                    NavigationViewMenuItem::Item(item) => Some(item.key.clone()),
                    _ => None,
                })
                .collect(),
            selection_follows_focus: self.selection_follows_focus,
            order: Rc::default(),
            on_selection_changed: self.on_selection_changed.clone(),
            on_item_invoked: self.on_item_invoked.clone(),
            on_expanded_change: self.on_expanded_change.clone(),
            set_pane_open: set_pane_open.clone(),
        });
        let m = &frame.metrics;

        let should_show_back = match self.back_button_visible {
            NavigationViewBackButtonVisible::Collapsed => false,
            _ => !(display_mode == NavigationViewDisplayMode::Minimal && pane_open && !top),
        };
        let back_click: ActionHandler = {
            let handler = self.on_back_requested.clone();
            Rc::new(move |window, cx| {
                if let Some(handler) = &handler {
                    handler(window, cx);
                }
            })
        };

        let settings_item = self.settings_visible.then(|| {
            NavigationViewItem::new(SETTINGS_ITEM_KEY, "Settings")
                // `CreateAndHookEventsToSettings`.
                .animated_icon(AnimatedVisualSource::Settings)
                .accessibility_label("Settings")
        });

        // Root: measures the width and hosts the layout.
        let measure_state = state.clone();
        let measure = canvas(
            move |bounds, window, cx| {
                let width = f32::from(bounds.size.width);
                if (measure_state.read(cx).width - width).abs() > 0.5 {
                    measure_state.update(cx, |state, _| state.width = width);
                    notify_after_draw(&measure_state, window, cx);
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0()
        .size_full();

        let (content_border_thickness, content_radius) = if top {
            (
                theme.thickness(keys::TOP_NAVIGATION_VIEW_CONTENT_GRID_BORDER_THICKNESS),
                theme.corner_radius(keys::TOP_NAVIGATION_VIEW_CONTENT_GRID_CORNER_RADIUS),
            )
        } else if display_mode == NavigationViewDisplayMode::Minimal {
            (
                theme.thickness(keys::NAVIGATION_VIEW_MINIMAL_CONTENT_GRID_BORDER_THICKNESS),
                theme.corner_radius(keys::NAVIGATION_VIEW_MINIMAL_CONTENT_GRID_CORNER_RADIUS),
            )
        } else {
            (
                theme.thickness(keys::NAVIGATION_VIEW_CONTENT_GRID_BORDER_THICKNESS),
                theme.corner_radius(keys::NAVIGATION_VIEW_CONTENT_GRID_CORNER_RADIUS),
            )
        };

        // `HeaderContent` (`UpdateHeaderVisibility`).
        let show_header = self.header.is_some()
            && (self.always_show_header
                || (!top && display_mode == NavigationViewDisplayMode::Minimal));
        let minimal_left = !top && display_mode == NavigationViewDisplayMode::Minimal;
        let header_margin = if minimal_left {
            m.minimal_header_margin
        } else {
            m.header_margin
        };
        // `ContentLeftPadding`: the toggle and back buttons in minimal mode.
        let content_left_padding = if minimal_left {
            let mut padding = 0.0;
            if self.pane_toggle_button_visible {
                padding += m.compact_pane_length;
            }
            if should_show_back {
                padding += m.smaller_width();
            }
            padding
        } else {
            0.0
        };
        let header_spec = style_text(
            &theme,
            styles::NAVIGATION_VIEW_TITLE_HEADER_CONTENT_CONTROL_TEXT_STYLE,
        );
        let header = show_header.then(|| {
            margined(
                div()
                    .min_h(px(m.toggle_height))
                    .font(header_spec.font())
                    .text_size(header_spec.size)
                    .line_height(header_spec.line_height(window)),
                Thickness::new(
                    header_margin.left + content_left_padding,
                    header_margin.top,
                    header_margin.right,
                    header_margin.bottom,
                ),
            )
            .children(self.header.map(Content::into_any))
        });
        let content_chrome = Chrome {
            background: theme.brush(keys::NAVIGATION_VIEW_CONTENT_BACKGROUND),
            background_sizing: BackgroundSizing::InnerBorderEdge,
            border_brush: theme.brush(keys::NAVIGATION_VIEW_CONTENT_GRID_BORDER_BRUSH),
            border_thickness: content_border_thickness,
            corner_radius: content_radius,
        };
        let content_grid = padded(
            div()
                .relative()
                .flex_1()
                .min_w_0()
                .min_h_0()
                .flex()
                .flex_col()
                .child(
                    canvas(
                        |_, _, _| {},
                        move |bounds, _, window, _| content_chrome.paint(bounds, window),
                    )
                    .absolute()
                    .inset_0()
                    .size_full(),
                ),
            content_border_thickness,
        )
        .children(header)
        .child(
            margined(
                div()
                    .id((self.id.clone(), "content"))
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .role(Role::Main),
                m.content_margin_left,
            )
            .children(self.content),
        );

        let escape_state = state.clone();
        let mut root = div()
            .id(self.id.clone())
            .relative()
            .size_full()
            .flex()
            .overflow_hidden()
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                // Light dismiss: Escape closes the children and overflow flyouts.
                if event.keystroke.key != "escape" || escape_state.read(cx).flyout.is_none() {
                    return;
                }
                cx.stop_propagation();
                let owner = escape_state.update(cx, |state, cx| {
                    cx.notify();
                    state.close_flyout()
                });
                if let Some(owner) = owner {
                    owner.focus(window, cx);
                }
            })
            .child(measure);

        if top {
            // `TopNavArea` above the content.
            let mut primary = Vec::new();
            for entry in &self.menu_items {
                render_entry(
                    &frame,
                    entry,
                    Placement::Top,
                    0,
                    false,
                    false,
                    &mut primary,
                    window,
                    cx,
                );
            }
            let selected = state.read(cx).top_selected.as_ref().and_then(|selected| {
                self.menu_items.iter().position(|entry| {
                    indicator_key(
                        std::slice::from_ref(entry),
                        selected,
                        &HashSet::new(),
                        false,
                    )
                    .is_some()
                })
            });
            let overflow_button = overflow_button(&frame, &self.menu_items, window, cx);
            let mut footer = Vec::new();
            for entry in &self.footer_menu_items {
                render_entry(
                    &frame,
                    entry,
                    Placement::Top,
                    0,
                    true,
                    false,
                    &mut footer,
                    window,
                    cx,
                );
            }
            if let Some(settings) = &settings_item {
                footer.push(render_item(
                    &frame,
                    settings,
                    Placement::Top,
                    0,
                    true,
                    false,
                    window,
                    cx,
                ));
            }
            let back = should_show_back.then(|| {
                pane_button(
                    (self.id.clone(), "back").into(),
                    glyphs::BACK,
                    true,
                    !self.back_enabled,
                    m.smaller_width(),
                    m.back_height,
                    "Back".into(),
                    None,
                    None,
                    back_click.clone(),
                    window,
                    cx,
                )
                .mx(px(4.0))
                .my(px(2.0))
            });
            let back_placeholder = if should_show_back { m.back_width } else { 0.0 };
            let top_rects = rects.clone();
            let grid = margined(
                div()
                    .id((self.id.clone(), "top-nav"))
                    .h(px(m.top_pane_height))
                    .flex()
                    .flex_row()
                    .items_stretch()
                    .bg(hsla(theme.color(keys::NAVIGATION_VIEW_TOP_PANE_BACKGROUND)))
                    .child(
                        div()
                            .flex_none()
                            .w(px(back_placeholder))
                            .flex()
                            .items_center()
                            .children(back),
                    )
                    .children(self.pane_header)
                    .child(TopNavItems {
                        items: primary,
                        overflow_button: overflow_button.into_any_element(),
                        overflow_button_width: m.overflow_button_width,
                        selected,
                        state: state.clone(),
                    })
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(m.top_custom_content_min_width))
                            .flex()
                            .items_center()
                            .children(self.pane_custom_content),
                    )
                    .children(self.auto_suggest_box.map(|asb| {
                        margined(
                            div()
                                .h(px(m.top_pane_height))
                                .min_w(px(TOP_AUTO_SUGGEST_MIN_WIDTH))
                                .flex()
                                .items_center(),
                            m.top_auto_suggest_margin,
                        )
                        .child(asb)
                    }))
                    .children(self.pane_footer)
                    .child(div().flex().flex_row().items_stretch().children(footer))
                    .child(
                        canvas(
                            move |bounds, _, _| {
                                top_rects.borrow_mut().insert("\u{0}clip".into(), bounds);
                            },
                            |_, _, _, _| {},
                        )
                        .absolute()
                        .inset_0()
                        .size_full(),
                    ),
                m.top_nav_grid_margin,
            )
            .relative();
            root = root
                .flex_col()
                .child(grid)
                .child(div().flex_1().min_h_0().flex().child(content_grid));
        } else {
            let open_length = self.open_pane_length.min(width).max(0.0);
            let compact_length = if self.pane_visible {
                m.compact_pane_length
            } else {
                0.0
            };
            // Width the pane takes in the layout (`ColumnDefinition1`).
            let inline_width = match display_mode {
                NavigationViewDisplayMode::Expanded => {
                    compact_length + (open_length - compact_length) * pane_progress
                }
                NavigationViewDisplayMode::Compact => compact_length,
                NavigationViewDisplayMode::Minimal => 0.0,
            };
            // Width the pane is drawn at (`PaneClipRectangle`).
            let visible_width = match display_mode {
                NavigationViewDisplayMode::Expanded => inline_width,
                NavigationViewDisplayMode::Compact => {
                    compact_length + (open_length - compact_length) * pane_progress
                }
                NavigationViewDisplayMode::Minimal => open_length * pane_progress,
            };
            let overlaying = overlay && pane_progress > 0.0;
            let list_compact = closed_compact && pane_progress == 0.0;
            let placement = if list_compact {
                Placement::LeftCompact
            } else {
                Placement::Left
            };

            let pane = (self.pane_visible && visible_width > 0.0).then(|| {
                let mut items = Vec::new();
                for entry in &self.menu_items {
                    render_entry(
                        &frame, entry, placement, 0, false, false, &mut items, window, cx,
                    );
                }
                let mut footer_items = Vec::new();
                for entry in &self.footer_menu_items {
                    render_entry(
                        &frame,
                        entry,
                        placement,
                        0,
                        true,
                        false,
                        &mut footer_items,
                        window,
                        cx,
                    );
                }
                if let Some(settings) = &settings_item {
                    let element =
                        render_item(&frame, settings, placement, 0, true, false, window, cx);
                    footer_items.push(frame.sliding(&settings.key, true, element));
                }
                // An item that was hidden appears in its place.
                let shown: HashSet<SharedString> = (frame.order.borrow().iter())
                    .filter(|entry| !entry.in_flyout)
                    .map(|entry| entry.key.clone())
                    .collect();
                (frame.offsets.borrow_mut()).retain(|key, _| shown.contains(key));
                let scroll = window
                    .use_keyed_state((self.id.clone(), "menu-scroll"), cx, |_, _| {
                        gpui::ScrollHandle::new()
                    })
                    .read(cx)
                    .clone();
                let (before_items, after_items) = focus_into_view_probes(
                    (self.id.clone(), "bring-into-view"),
                    &scroll,
                    point(false, true),
                    window,
                    cx,
                );
                // Scrolls the selected menu item into view when the selection changes.
                let reveal = state.read(cx).reveal_selected.then(|| {
                    let state = state.clone();
                    let scroll = scroll.clone();
                    let rects = rects.clone();
                    let target = indicator.clone().filter(|_| indicator_in_menu);
                    canvas(
                        move |_, window, cx| {
                            state.update(cx, |state, _| state.reveal_selected = false);
                            let bounds = target.and_then(|key| {
                                let key = SharedString::from(format!("{key}\u{0}item"));
                                rects.borrow().get(&key).copied()
                            });
                            if let Some(bounds) = bounds
                                && let Some(offset) =
                                    revealing_offset(scroll.bounds(), bounds, scroll.offset())
                            {
                                scroll.set_offset(point(scroll.offset().x, offset.y));
                                notify_after_draw(&state, window, cx);
                            }
                        },
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .size_0()
                });
                // `SeparatorVisible` when the menu items overflow next to footer items.
                let separator =
                    (!footer_items.is_empty() && scroll.max_offset().y > px(0.0)).then(|| {
                        div().mb(px(VISUAL_SEPARATOR_BOTTOM_MARGIN)).child(margined(
                            div().h(px(m.separator_height)).bg(hsla(
                                theme.color(keys::NAVIGATION_VIEW_ITEM_SEPARATOR_FOREGROUND),
                            )),
                            if list_compact {
                                m.compact_separator_margin
                            } else {
                                m.separator_margin
                            },
                        ))
                    });
                // Rows above the items: back button row, toggle row, auto-suggest.
                let back_row =
                    if should_show_back && !(display_mode == NavigationViewDisplayMode::Minimal) {
                        BACK_BUTTON_ROW_HEIGHT
                    } else {
                        0.0
                    };
                let toggle_row = if self.pane_toggle_button_visible {
                    m.pane_header_row_min_height.max(m.toggle_height)
                } else {
                    0.0
                };
                let header_left = if self.pane_toggle_button_visible {
                    m.compact_pane_length
                } else {
                    0.0
                };
                let pane_rects = rects.clone();
                let pane_width = if list_compact {
                    compact_length
                } else {
                    open_length
                };
                let background = if overlaying {
                    theme.brush(keys::NAVIGATION_VIEW_DEFAULT_PANE_BACKGROUND)
                } else {
                    theme.brush(keys::NAVIGATION_VIEW_EXPANDED_PANE_BACKGROUND)
                };
                let border = if overlaying {
                    theme.brush(keys::NAVIGATION_VIEW_ITEM_SEPARATOR_FOREGROUND)
                } else {
                    Brush::Solid(Color::TRANSPARENT)
                };
                // `RightCornerRadiusFilterConverter` of `OverlayCornerRadius`.
                let r = m.overlay_radius;
                let pane_chrome = Chrome {
                    background,
                    background_sizing: BackgroundSizing::InnerBorderEdge,
                    border_brush: border,
                    border_thickness: if overlaying {
                        m.border_thickness
                    } else {
                        Thickness::default()
                    },
                    corner_radius: CornerRadius::new(0.0, r, r, 0.0),
                };
                let state_for_dismiss = set_pane_open.clone();
                div()
                    .id((self.id.clone(), "pane"))
                    .track_focus(&pane_focus)
                    .relative()
                    .h_full()
                    .w(px(visible_width))
                    .flex_none()
                    .overflow_hidden()
                    .child(
                        canvas(
                            move |bounds, _, _| {
                                pane_rects.borrow_mut().insert("\u{0}clip".into(), bounds);
                            },
                            move |bounds, _, window, _| pane_chrome.paint(bounds, window),
                        )
                        .absolute()
                        .inset_0()
                        .size_full(),
                    )
                    .child(margined(
                        div()
                            .w(px(pane_width
                                - m.pane_content_margin.left
                                - m.pane_content_margin.right))
                            .h_full()
                            .flex()
                            .flex_col()
                            .min_h_0()
                            .child(div().flex_none().h(px(back_row)))
                            .child(
                                div()
                                    .flex_none()
                                    .min_h(px(toggle_row))
                                    .pl(px(header_left))
                                    .when(!list_compact, |row| row.children(self.pane_header)),
                            )
                            .children(self.auto_suggest_box.filter(|_| !list_compact).map(|asb| {
                                margined(
                                    div()
                                        .min_h(px(m.auto_suggest_area_height))
                                        .mb(px(AUTO_SUGGEST_AREA_BOTTOM_MARGIN))
                                        .flex()
                                        .flex_col()
                                        .justify_center(),
                                    m.auto_suggest_margin,
                                )
                                .child(asb)
                            }))
                            .when(!list_compact, |pane| {
                                pane.children(self.pane_custom_content)
                            })
                            .child(before_items)
                            .child(
                                div()
                                    .id((self.id.clone(), "menu-items"))
                                    .flex_1()
                                    .min_h_0()
                                    .overflow_y_scroll()
                                    .track_scroll(&scroll)
                                    .map(|pane| contain_wheel(pane, &scroll))
                                    .role(Role::List)
                                    .child(frame.list_top(false))
                                    .children(items),
                            )
                            .child(after_items)
                            .children(reveal)
                            .children(separator)
                            .children(self.pane_footer.map(|footer| {
                                div().mb(px(PANE_FOOTER_BOTTOM_MARGIN)).child(footer)
                            }))
                            .child(
                                div()
                                    .id((self.id.clone(), "footer-items"))
                                    .flex_none()
                                    .role(Role::List)
                                    .child(frame.list_top(true))
                                    .children(footer_items),
                            ),
                        m.pane_content_margin,
                    ))
                    .on_key_down(move |event: &KeyDownEvent, window, cx| {
                        // Light dismiss: Escape closes an overlaying pane.
                        if overlay_open && event.keystroke.key == "escape" {
                            cx.stop_propagation();
                            state_for_dismiss(false, window, cx);
                        }
                    })
            });

            // The pane column in the layout, then the content.
            let split = div().flex_1().min_w_0().h_full().flex().flex_row();
            match pane {
                Some(pane) if overlaying => {
                    // Light-dismiss layer, then the pane above the content.
                    let dismiss = set_pane_open.clone();
                    root = root
                        .child(
                            split
                                .child(div().flex_none().w(px(inline_width)))
                                .child(content_grid),
                        )
                        .child(
                            div()
                                .id((self.id.clone(), "light-dismiss"))
                                .absolute()
                                .inset_0()
                                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                    cx.stop_propagation();
                                    dismiss(false, window, cx);
                                }),
                        )
                        .child(
                            div()
                                .absolute()
                                .top_0()
                                .left_0()
                                .bottom_0()
                                .occlude()
                                .child(pane),
                        );
                }
                Some(pane) => root = root.child(split.child(pane).child(content_grid)),
                None => {
                    root = root.child(
                        split
                            .child(div().flex_none().w(px(inline_width)))
                            .child(content_grid),
                    )
                }
            }
        }

        finish(
            root,
            &frame,
            animation,
            top,
            should_show_back,
            self.pane_toggle_button_visible,
            self.back_enabled,
            display_mode,
            pane_open,
            self.pane_title,
            self.open_pane_length.min(width),
            back_click,
            set_pane_open,
            window,
            cx,
        )
    }
}

/// Adds the button grid and the animated selection indicator.
#[allow(clippy::too_many_arguments)]
fn finish(
    mut root: gpui::Stateful<gpui::Div>,
    frame: &Rc<Frame>,
    animation: Option<IndicatorAnimation>,
    top: bool,
    should_show_back: bool,
    toggle_visible: bool,
    back_enabled: bool,
    display_mode: NavigationViewDisplayMode,
    pane_open: bool,
    pane_title: Option<SharedString>,
    open_length: f32,
    back_click: ActionHandler,
    set_pane_open: BoolHandler,
    window: &mut Window,
    cx: &mut App,
) -> gpui::Stateful<gpui::Div> {
    let m = &frame.metrics;
    if !top {
        // `PaneToggleButtonGrid` > `ButtonHolderGrid`.
        let minimal = display_mode == NavigationViewDisplayMode::Minimal;
        let mut holder = div()
            .absolute()
            .top(px(m.button_holder_margin.top))
            .left(px(m.button_holder_margin.left))
            .flex();
        holder = if minimal {
            holder.flex_row()
        } else {
            holder.flex_col()
        };
        if should_show_back {
            holder = holder.child(
                pane_button(
                    (frame.id.clone(), "back").into(),
                    glyphs::BACK,
                    true,
                    !back_enabled,
                    m.smaller_width(),
                    m.back_height,
                    "Back".into(),
                    None,
                    None,
                    back_click,
                    window,
                    cx,
                )
                // `NavigationBackButtonNormalStyle` `Margin="4,2"`; `SmallStyle` `4,2,0,2`.
                .ml(px(4.0))
                .mr(px(if minimal { 0.0 } else { 4.0 }))
                .my(px(2.0)),
            );
        }
        if toggle_visible {
            let toggle_open = set_pane_open.clone();
            let title = pane_title.filter(|_| pane_open).map(|title| {
                (
                    title,
                    style_text(&frame.theme, styles::NAVIGATION_VIEW_ITEM_HEADER_TEXT_STYLE),
                )
            });
            // `UpdatePaneToggleSize`: with a pane title the button spans the open pane.
            let mut width = m.smaller_width();
            if title.is_some() {
                width = open_length
                    - m.item_button_margin.left
                    - m.item_button_margin.right
                    - if should_show_back && minimal {
                        m.back_width
                    } else {
                        0.0
                    };
            }
            holder = holder.child(
                pane_button(
                    (frame.id.clone(), "toggle").into(),
                    glyphs::GLOBAL_NAV_BUTTON,
                    false,
                    false,
                    width,
                    m.toggle_height,
                    if pane_open {
                        "Close Navigation".into()
                    } else {
                        "Open Navigation".into()
                    },
                    title,
                    Some(m.smaller_width()),
                    Rc::new(move |window, cx| toggle_open(!pane_open, window, cx)),
                    window,
                    cx,
                )
                .aria_expanded(pane_open)
                .map(|button| {
                    expand_actions(button, move |open, window, cx| {
                        if open != pane_open {
                            set_pane_open(open, window, cx);
                        }
                    })
                })
                // `PaneToggleButtonStyle` `Padding` is `LayoutRoot.Margin` (4,2).
                .ml(px(m.item_button_margin.left))
                .mr(px(m.item_button_margin.right))
                .my(px(m.item_button_margin.top)),
            );
        }
        root = root.child(holder);
    }

    // The selection indicator while it animates between items.
    if let Some(animation) = animation {
        let rects = frame.rects.clone();
        let color = frame
            .theme
            .color(keys::NAVIGATION_VIEW_SELECTION_INDICATOR_FOREGROUND);
        let radius = if top {
            TOP_INDICATOR_RADIUS
        } else {
            m.indicator_radius
        };
        // The indicator of an item that was hidden goes with it.
        let left_shown = (frame.order.borrow().iter()).any(|entry| entry.key == animation.from_key);
        root = root.child(
            canvas(
                |_, _, _| {},
                move |_, _, window, _| {
                    let rects = rects.borrow();
                    let (Some(to), Some(to_item)) = (
                        rects.get(&animation.to).copied(),
                        rects.get(&layout_root_key(&animation.to)).copied(),
                    ) else {
                        return;
                    };
                    let clip = rects.get("\u{0}clip").copied();
                    let t = (animation.start.elapsed().as_secs_f32()
                        / INDICATOR_DURATION.as_secs_f32())
                    .min(1.0);
                    let mut frames = indicator_frames(animation.from, to, top, t);
                    if !left_shown {
                        frames[0].opacity = 0.0;
                    }
                    for (frame, item) in frames.into_iter().zip([animation.from_item, to_item]) {
                        let bounds = clip.map_or(item, |clip| clip.intersect(&item));
                        window.with_content_mask(Some(ContentMask { bounds }), |window| {
                            let color = hsla(color).opacity(frame.opacity);
                            paint_indicator(
                                frame.bounds,
                                color,
                                radius,
                                top,
                                frame.stretch,
                                window,
                            );
                        });
                    }
                },
            )
            .absolute()
            .inset_0()
            .size_full(),
        );
    }
    root
}

#[cfg(test)]
mod tests {
    use gpui::{Bounds, point, px, size};

    use super::*;

    #[test]
    fn items_slide_and_turn_back_without_a_jump() {
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        let mut item = ItemOffset::new(40.0);
        assert_eq!(item.advance(40.0, true, at(0)), 0.0);
        // It is drawn where it was, then goes to its new place.
        assert_eq!(item.advance(120.0, true, at(0)), -80.0);
        let left = item.advance(120.0, true, at(40));
        assert!(left > -80.0 && left < 0.0, "{left}");
        assert!((item.advance(40.0, true, at(40)) - (80.0 + left)).abs() < 0.01);
        assert_eq!(item.advance(40.0, true, at(240)), 0.0);
        assert!(item.start.is_none());
        assert_eq!(item.advance(120.0, false, at(241)), 0.0);
    }

    fn rect(y: f32) -> Bounds<Pixels> {
        Bounds {
            origin: point(px(4.0), px(y)),
            size: size(px(3.0), px(16.0)),
        }
    }

    #[test]
    fn auto_mode_follows_thresholds() {
        let mode = NavigationViewPaneDisplayMode::Auto;
        assert_eq!(
            mode.display_mode(1008.0, 641.0, 1008.0),
            NavigationViewDisplayMode::Expanded
        );
        assert_eq!(
            mode.display_mode(800.0, 641.0, 1008.0),
            NavigationViewDisplayMode::Compact
        );
        assert_eq!(
            mode.display_mode(640.0, 641.0, 1008.0),
            NavigationViewDisplayMode::Minimal
        );
        assert_eq!(
            NavigationViewPaneDisplayMode::Top.display_mode(2000.0, 641.0, 1008.0),
            NavigationViewDisplayMode::Minimal
        );
    }

    #[test]
    fn indicator_stretches_then_shrinks() {
        let from = rect(10.0);
        let to = rect(110.0);
        // At the split key frame both indicators span both items.
        let [outgoing, incoming] = indicator_frames(from, to, false, INDICATOR_SPLIT);
        assert_eq!(outgoing, incoming);
        assert_eq!(incoming.bounds.origin.y, px(10.0));
        assert_eq!(incoming.bounds.bottom(), px(126.0));
        assert_eq!(incoming.stretch, 116.0 / 16.0);
        // At the end the incoming one is at rest and the outgoing one has faded out.
        let [outgoing, incoming] = indicator_frames(from, to, false, 1.0);
        assert_eq!((incoming.bounds, incoming.stretch), (to, 1.0));
        assert_eq!((incoming.opacity, outgoing.opacity), (1.0, 0.0));
    }

    #[test]
    fn indicator_moves_up() {
        let [_, incoming] = indicator_frames(rect(110.0), rect(10.0), false, 1.0);
        assert_eq!(incoming.bounds, rect(10.0));
    }

    #[test]
    fn indicators_of_different_depths_stay_in_place() {
        let mut child = rect(110.0);
        child.origin.x = px(35.0);
        let [outgoing, incoming] = indicator_frames(rect(10.0), child, false, 0.0);
        assert_eq!((outgoing.stretch, incoming.stretch), (1.0, 0.0));
        // Moving down, the outgoing one shrinks to its bottom and the incoming one
        // grows from its top, fast at first.
        let [outgoing, incoming] = indicator_frames(rect(10.0), child, false, 0.4);
        assert_eq!(outgoing.bounds.bottom(), px(26.0));
        assert_eq!(incoming.bounds.origin, child.origin);
        assert!(incoming.stretch > 0.7);
    }

    #[test]
    fn top_items_that_do_not_fit_overflow() {
        let widths = [100.0, 80.0, 60.0, 120.0];
        let shown = |available, selected| primary_items(&widths, available, selected);
        assert_eq!(shown(240.0, None), [true, true, true, false]);
        // Items after the first that does not fit overflow even when they would fit.
        assert_eq!(shown(170.0, None), [true, false, false, false]);
        // The selected item stays, at the expense of others.
        assert_eq!(shown(240.0, Some(3)), [true, false, false, true]);
        assert_eq!(shown(10.0, None), [true, false, false, false]);
        assert_eq!(shown(10.0, Some(2)), [false, false, true, false]);
    }

    #[test]
    fn hidden_child_selection_shows_on_parent() {
        let items = vec![NavigationViewMenuItem::from(
            NavigationViewItem::new("account", "Account")
                .children([NavigationViewItem::new("mail", "Mail").into()]),
        )];
        let selected: SharedString = "mail".into();
        let mut expanded = HashSet::new();
        assert_eq!(
            indicator_key(&items, &selected, &expanded, true).as_deref(),
            Some("account")
        );
        expanded.insert("account".into());
        assert_eq!(
            indicator_key(&items, &selected, &expanded, true).as_deref(),
            Some("mail")
        );
        assert_eq!(
            indicator_key(&items, &selected, &expanded, false).as_deref(),
            Some("account")
        );
    }

    #[test]
    fn pane_animation_durations_come_from_split_view() {
        let theme = Theme::new(gpui_winui_theme::ThemeVariant::Light);
        assert_eq!(
            time_span(&theme, keys::SPLIT_VIEW_PANE_ANIMATION_OPEN_DURATION),
            Duration::from_millis(200)
        );
    }
}
