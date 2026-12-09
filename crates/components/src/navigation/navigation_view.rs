use std::{
    collections::{HashMap, HashSet},
    rc::Rc,
};

use gpui::{
    AccessibleAction, AnyElement, App, Axis, BorderStyle, Bounds, Corners, Edges, ElementId,
    FocusHandle, InteractiveElement as _, IntoElement, KeyDownEvent, ParentElement as _, Pixels,
    RenderOnce, Role, ScrollHandle, SharedString, StatefulInteractiveElement as _, Styled, Window,
    canvas, div, point, prelude::FluentBuilder as _, px, quad, size, transparent_black,
};
use gpui_base::{Button as BaseButton, LogicalStyledExt as _, TestSupportExt as _};
#[cfg(feature = "feedback")]
use gpui_winui_foundation::TooltipPlacement;
use gpui_winui_foundation::{
    ColorRole, ControlColors, CornerRadiusRole, Density, Direction, EasingCurve, ElevationLevel,
    FocusVisual, MaterialSurface, MotionDuration, MotionSpec, RetargetTransition, Scrim, ThemeMode,
    TypeRole, WinUiTheme, WindowWidthClass, a11y::A11yDisabledExt as _, animate,
    animate_with_status, current_winui_strings, current_winui_theme, elevation_shadows,
    isolated_scroll, move_roving_focus, resolve_color_role, text_style,
};
use gpui_winui_icons::IconName;

#[cfg(feature = "feedback")]
use crate::feedback::ToolTip;
use crate::{
    chrome::{
        PointerState, animated_control_colors, attach_pointer_tracking, faster_motion_spec,
        lerp_hsla,
    },
    display::Icon,
    overlays::focus_visual_overlay,
    popup_scope::NavSearchFocusScope,
};

type NavSelectCallback = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
type NavVoidCallback = Rc<dyn Fn(&mut Window, &mut App)>;
type NavBoolCallback = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// Pane layout mode for [`NavigationView`], following WinUI 3 responsive breakpoints (`641` / `1008 epx`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum NavigationViewPaneDisplayMode {
    /// Automatically chooses `LeftMinimal` (`<= 640 epx`), `LeftCompact` (`641..=1007 epx`),
    /// or `Left` (`>= 1008 epx`) from the available width.
    #[default]
    Auto,
    /// Expanded inline left pane (collapsible to compact rail via pane toggle).
    Left,
    /// Compact `48 epx` icon-only rail that expands to a full pane on toggle.
    LeftCompact,
    /// Minimal hidden pane toggled via a top hamburger button and displayed as an overlay.
    LeftMinimal,
    /// Horizontal top navigation bar with horizontal accent selection pills.
    Top,
}

impl NavigationViewPaneDisplayMode {
    /// Resolves [`Self::Auto`] against `available_width` using WinUI 3's official `641` / `1008 epx`
    /// responsive breakpoints.
    pub fn resolve_for_width(self, available_width: f32) -> Self {
        match self {
            Self::Auto => match WindowWidthClass::from_width(available_width) {
                WindowWidthClass::Small => Self::LeftMinimal,
                WindowWidthClass::Medium => Self::LeftCompact,
                WindowWidthClass::Large => Self::Left,
            },
            explicit => explicit,
        }
    }
}

/// Optional notification badge rendered on a [`NavigationViewItem`].
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum NavigationViewBadge {
    /// Small attention dot.
    Dot,
    /// Numeric count pill (values > 99 display as `"99+"`).
    Count(i32),
    /// Short custom text badge (e.g. `"New"`).
    Text(SharedString),
}

/// A selectable navigation destination inside a [`NavigationView`], optionally containing
/// hierarchical child items and an [`NavigationViewBadge`].
pub struct NavigationViewItem {
    key: SharedString,
    label: SharedString,
    icon: Option<IconName>,
    badge: Option<NavigationViewBadge>,
    children: Vec<NavigationViewItem>,
    expanded: Option<bool>,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
}

impl NavigationViewItem {
    /// Creates a new [`NavigationViewItem`] identified by `key` with display `label`.
    pub fn new(key: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            icon: None,
            badge: None,
            children: Vec::new(),
            expanded: None,
            disabled: false,
            accessibility_label: None,
            accessibility_id: None,
        }
    }

    /// Sets the leading Fluent [`IconName`].
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Attaches a text `InfoBadge` (e.g. `"New"`, `"Beta"`).
    pub fn info_badge(mut self, text: impl Into<SharedString>) -> Self {
        self.badge = Some(NavigationViewBadge::Text(text.into()));
        self
    }

    /// Attaches a numeric count `InfoBadge`.
    pub fn info_badge_count(mut self, count: i32) -> Self {
        self.badge = Some(NavigationViewBadge::Count(count));
        self
    }

    /// Attaches a small dot `InfoBadge`.
    pub fn info_badge_dot(mut self) -> Self {
        self.badge = Some(NavigationViewBadge::Dot);
        self
    }

    /// Attaches an explicit [`NavigationViewBadge`].
    pub fn badge(mut self, badge: NavigationViewBadge) -> Self {
        self.badge = Some(badge);
        self
    }

    /// Appends a hierarchical child item beneath this navigation item.
    pub fn child(mut self, child: NavigationViewItem) -> Self {
        self.children.push(child);
        self
    }

    /// Appends multiple hierarchical child items beneath this navigation item.
    pub fn children(mut self, children: impl IntoIterator<Item = NavigationViewItem>) -> Self {
        self.children.extend(children);
        self
    }

    /// Controls whether this hierarchical item's children are initially/currently expanded.
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }

    /// Disables or enables selection of this item.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Overrides the accessible name exposed to assistive technology.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` for this navigation item.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    fn contains_key(&self, target: &str) -> bool {
        self.key.as_ref() == target || self.children.iter().any(|c| c.contains_key(target))
    }
}

/// Section header label rendered inside a [`NavigationView`] pane.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NavigationViewItemHeader {
    title: SharedString,
}

impl NavigationViewItemHeader {
    /// Creates a new section header with `title`.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
        }
    }
}

/// Hairline horizontal (or vertical in `Top` mode) divider between [`NavigationView`] groups.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NavigationViewItemSeparator;

impl NavigationViewItemSeparator {
    /// Creates a new navigation separator.
    pub const fn new() -> Self {
        Self
    }
}

/// An entry in a [`NavigationView`] primary or footer menu list.
pub enum NavigationViewEntry {
    /// Selectable (and optionally expandable) navigation item.
    Item(NavigationViewItem),
    /// Non-interactive section header.
    Header(NavigationViewItemHeader),
    /// Hairline separator line.
    Separator(NavigationViewItemSeparator),
}

impl From<NavigationViewItem> for NavigationViewEntry {
    fn from(value: NavigationViewItem) -> Self {
        Self::Item(value)
    }
}

impl From<NavigationViewItemHeader> for NavigationViewEntry {
    fn from(value: NavigationViewItemHeader) -> Self {
        Self::Header(value)
    }
}

impl From<NavigationViewItemSeparator> for NavigationViewEntry {
    fn from(value: NavigationViewItemSeparator) -> Self {
        Self::Separator(value)
    }
}

struct NavViewState {
    measured_width: Option<f32>,
    pane_open: Option<bool>,
    pending_search_focus: bool,
    expanded_keys: HashSet<SharedString>,
    pane_scroll: ScrollHandle,
    item_bounds: HashMap<SharedString, Bounds<Pixels>>,
    active_pill_key: Option<SharedString>,
    last_is_top: bool,
    pill_pos: RetargetTransition,
    pill_initialized: bool,
}

impl Default for NavViewState {
    fn default() -> Self {
        Self {
            measured_width: None,
            pane_open: None,
            pending_search_focus: false,
            expanded_keys: HashSet::new(),
            pane_scroll: ScrollHandle::new(),
            item_bounds: HashMap::new(),
            active_pill_key: None,
            last_is_top: false,
            pill_pos: RetargetTransition::settled(0.0),
            pill_initialized: false,
        }
    }
}

/// Adaptive WinUI 3 application navigation shell supporting `Auto`, `Left`, `LeftCompact`,
/// `LeftMinimal`, and `Top` pane display modes (`641` / `1008 epx` breakpoints), optional back
/// and pane-toggle buttons, search slot, hierarchical expandable items, headers, separators,
/// footer items, `InfoBadge` indicators, animated Accent selection pill, and roving keyboard focus.
#[derive(IntoElement)]
pub struct NavigationView {
    id: ElementId,
    pane_display_mode: NavigationViewPaneDisplayMode,
    is_pane_open: Option<bool>,
    open_pane_length: Pixels,
    compact_pane_length: Pixels,
    is_back_button_visible: bool,
    is_back_enabled: bool,
    is_pane_toggle_visible: bool,
    is_settings_visible: bool,
    pane_title: Option<SharedString>,
    selected_key: Option<SharedString>,
    items: Vec<NavigationViewEntry>,
    footer_items: Vec<NavigationViewEntry>,
    search_box: Option<AnyElement>,
    header: Option<AnyElement>,
    content: Option<AnyElement>,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    back_button_accessibility_label: Option<SharedString>,
    back_button_accessibility_id: Option<SharedString>,
    pane_toggle_accessibility_label: Option<SharedString>,
    pane_toggle_accessibility_id: Option<SharedString>,
    on_select: Option<NavSelectCallback>,
    on_back_requested: Option<NavVoidCallback>,
    on_pane_open_change: Option<NavBoolCallback>,
}

impl NavigationView {
    /// Creates a new [`NavigationView`] identified by `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            pane_display_mode: NavigationViewPaneDisplayMode::Auto,
            is_pane_open: None,
            open_pane_length: px(320.0),
            compact_pane_length: px(48.0),
            is_back_button_visible: false,
            is_back_enabled: false,
            is_pane_toggle_visible: true,
            is_settings_visible: false,
            pane_title: None,
            selected_key: None,
            items: Vec::new(),
            footer_items: Vec::new(),
            search_box: None,
            header: None,
            content: None,
            accessibility_label: None,
            accessibility_id: None,
            back_button_accessibility_label: None,
            back_button_accessibility_id: None,
            pane_toggle_accessibility_label: None,
            pane_toggle_accessibility_id: None,
            on_select: None,
            on_back_requested: None,
            on_pane_open_change: None,
        }
    }

    /// Sets the [`NavigationViewPaneDisplayMode`] (defaults to `Auto`).
    pub fn pane_display_mode(mut self, mode: NavigationViewPaneDisplayMode) -> Self {
        self.pane_display_mode = mode;
        self
    }

    /// Controls whether the navigation pane is open (controlled mode).
    pub fn is_pane_open(mut self, open: bool) -> Self {
        self.is_pane_open = Some(open);
        self
    }

    /// Overrides the expanded left pane width (defaults to `320 epx`).
    pub fn open_pane_length(mut self, width: impl Into<Pixels>) -> Self {
        self.open_pane_length = width.into();
        self
    }

    /// Overrides the compact left icon rail width (defaults to `48 epx`).
    pub fn compact_pane_length(mut self, width: impl Into<Pixels>) -> Self {
        self.compact_pane_length = width.into();
        self
    }

    /// Controls whether the back navigation button is shown.
    pub fn is_back_button_visible(mut self, visible: bool) -> Self {
        self.is_back_button_visible = visible;
        self
    }

    /// Controls whether the back navigation button is enabled.
    pub fn is_back_enabled(mut self, enabled: bool) -> Self {
        self.is_back_enabled = enabled;
        self
    }

    /// Controls whether the hamburger pane toggle button is shown (defaults to `true`).
    pub fn is_pane_toggle_visible(mut self, visible: bool) -> Self {
        self.is_pane_toggle_visible = visible;
        self
    }

    /// Controls whether the built-in localized `Settings` footer item (key `"settings"`,
    /// label from [`gpui_winui_foundation::WinUiStrings::settings`]) is appended automatically.
    pub fn is_settings_visible(mut self, visible: bool) -> Self {
        self.is_settings_visible = visible;
        self
    }

    /// Sets an optional title displayed inside the top of the navigation pane.
    pub fn pane_title(mut self, title: impl Into<SharedString>) -> Self {
        self.pane_title = Some(title.into());
        self
    }

    /// Sets the currently selected item key.
    pub fn selected_key(mut self, key: impl Into<SharedString>) -> Self {
        self.selected_key = Some(key.into());
        self
    }

    /// Appends a primary [`NavigationViewItem`].
    pub fn item(mut self, item: NavigationViewItem) -> Self {
        self.items.push(NavigationViewEntry::Item(item));
        self
    }

    /// Appends a primary [`NavigationViewItemHeader`].
    pub fn item_header(mut self, title: impl Into<SharedString>) -> Self {
        self.items
            .push(NavigationViewEntry::Header(NavigationViewItemHeader::new(
                title,
            )));
        self
    }

    /// Appends a primary [`NavigationViewItemSeparator`].
    pub fn item_separator(mut self) -> Self {
        self.items.push(NavigationViewEntry::Separator(
            NavigationViewItemSeparator::new(),
        ));
        self
    }

    /// Appends multiple primary [`NavigationViewEntry`] items.
    pub fn items(mut self, items: impl IntoIterator<Item = NavigationViewEntry>) -> Self {
        self.items.extend(items);
        self
    }

    /// Appends a footer [`NavigationViewItem`] (e.g. Settings).
    pub fn footer_item(mut self, item: NavigationViewItem) -> Self {
        self.footer_items.push(NavigationViewEntry::Item(item));
        self
    }

    /// Appends multiple footer [`NavigationViewEntry`] items.
    pub fn footer_items(mut self, items: impl IntoIterator<Item = NavigationViewEntry>) -> Self {
        self.footer_items.extend(items);
        self
    }

    /// Sets an optional search control slot (e.g. `AutoSuggestBox`) inside the pane.
    pub fn search_box(mut self, search: impl IntoElement) -> Self {
        self.search_box = Some(search.into_any_element());
        self
    }

    /// Sets an optional page header rendered above the main content area.
    pub fn header(mut self, header: impl IntoElement) -> Self {
        self.header = Some(header.into_any_element());
        self
    }

    /// Sets the main content view displayed alongside (or below in `Top` mode) the navigation pane.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// Sets the accessible name exposed on the `Role::Navigation` pane landmark.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` exposed on the `NavigationView` root.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Overrides the accessible label of the back button.
    pub fn back_button_accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.back_button_accessibility_label = Some(label.into());
        self
    }

    /// Overrides the Windows UIA `AutomationId` of the back button.
    pub fn back_button_accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.back_button_accessibility_id = Some(id.into());
        self
    }

    /// Overrides the accessible label of the pane toggle button.
    pub fn pane_toggle_accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.pane_toggle_accessibility_label = Some(label.into());
        self
    }

    /// Overrides the Windows UIA `AutomationId` of the pane toggle button.
    pub fn pane_toggle_accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.pane_toggle_accessibility_id = Some(id.into());
        self
    }

    /// Registers a callback invoked with the selected item's key.
    pub fn on_select(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    /// Registers a callback invoked when the back button is activated.
    pub fn on_back_requested(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_back_requested = Some(Rc::new(handler));
        self
    }

    /// Registers a callback invoked when the user toggles the navigation pane open or closed.
    pub fn on_pane_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_pane_open_change = Some(Rc::new(handler));
        self
    }

    fn derived_id(base: Option<&SharedString>, suffix: &str) -> Option<SharedString> {
        base.map(|root| SharedString::from(format!("{root}.{suffix}")))
    }
}

fn render_badge(
    badge: &NavigationViewBadge,
    theme: &WinUiTheme,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let bg = resolve_color_role(ColorRole::AccentFillDefault, theme);
    let fg = resolve_color_role(ColorRole::TextOnAccentFillPrimary, theme);
    match badge {
        NavigationViewBadge::Dot => div()
            .size(px(8.0))
            .rounded(px(4.0))
            .bg(bg)
            .flex_shrink_0()
            .into_any_element(),
        NavigationViewBadge::Count(count) => {
            let text = if *count > 99 {
                SharedString::from("99+")
            } else {
                SharedString::from(count.to_string())
            };
            div()
                .min_w(px(18.0))
                .h(px(16.0))
                .px(px(5.0))
                .rounded(px(8.0))
                .bg(bg)
                .flex()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .child(
                    text_style(div(), TypeRole::Caption, window, cx)
                        .text_color(fg)
                        .child(text),
                )
                .into_any_element()
        }
        NavigationViewBadge::Text(label) => div()
            .h(px(18.0))
            .px(px(6.0))
            .rounded(px(9.0))
            .bg(bg)
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .child(
                text_style(div(), TypeRole::Caption, window, cx)
                    .text_color(fg)
                    .child(label.clone()),
            )
            .into_any_element(),
    }
}

struct NavRenderCtx<'a> {
    root_id: &'a ElementId,
    selected_key: Option<&'a SharedString>,
    effective_pill_key: Option<SharedString>,
    is_top: bool,
    is_compact_rail: bool,
    on_select: Option<NavSelectCallback>,
    state: gpui::Entity<NavViewState>,
    focus_items: &'a mut Vec<(FocusHandle, bool)>,
    theme: &'a WinUiTheme,
}

#[allow(clippy::too_many_arguments)]
fn render_nav_item(
    item: NavigationViewItem,
    depth: usize,
    ctx: &mut NavRenderCtx<'_>,
    window: &mut Window,
    cx: &mut App,
) -> Vec<AnyElement> {
    let key = item.key.clone();
    let is_selected = ctx
        .selected_key
        .is_some_and(|sel| sel.as_ref() == key.as_ref());
    let has_children = !item.children.is_empty();
    let is_expanded = item.expanded.unwrap_or_else(|| {
        ctx.state.read(cx).expanded_keys.contains(&key)
            || ctx
                .selected_key
                .is_some_and(|sel| sel != &key && item.contains_key(sel))
    });
    let show_selected_on_parent = is_selected
        || (!is_expanded
            && has_children
            && ctx.selected_key.is_some_and(|sel| item.contains_key(sel)));
    if show_selected_on_parent {
        ctx.effective_pill_key = Some(key.clone());
    }

    let focus_handle = window
        .use_keyed_state(
            (
                ElementId::from((ctx.root_id.clone(), "nav-item-focus")),
                key.clone(),
            ),
            cx,
            |_, cx| cx.focus_handle(),
        )
        .read(cx)
        .clone();
    ctx.focus_items.push((focus_handle.clone(), !item.disabled));

    let theme = ctx.theme;
    let metrics = theme.layout.metrics();
    let row_height = px(metrics.nav_item_height);
    let is_rtl = theme.layout.direction == Direction::Rtl;
    let disabled = item.disabled;

    let accent = resolve_color_role(ColorRole::AccentFillDefault, theme);
    let bg = if ctx.is_top {
        resolve_color_role(ColorRole::SubtleFillTransparent, theme)
    } else if show_selected_on_parent {
        resolve_color_role(ColorRole::SubtleFillSecondary, theme)
    } else {
        resolve_color_role(ColorRole::SubtleFillTransparent, theme)
    };
    let hover_bg = if !ctx.is_top && show_selected_on_parent {
        resolve_color_role(ColorRole::SubtleFillTertiary, theme)
    } else {
        resolve_color_role(ColorRole::SubtleFillSecondary, theme)
    };
    let pressed_bg = if !ctx.is_top && show_selected_on_parent {
        resolve_color_role(ColorRole::SubtleFillSecondary, theme)
    } else {
        resolve_color_role(ColorRole::SubtleFillTertiary, theme)
    };
    let fg = if disabled {
        resolve_color_role(ColorRole::TextFillDisabled, theme)
    } else {
        resolve_color_role(ColorRole::TextFillPrimary, theme)
    };
    let secondary_fg = if disabled {
        resolve_color_role(ColorRole::TextFillDisabled, theme)
    } else {
        resolve_color_role(ColorRole::TextFillSecondary, theme)
    };
    let hc_border = (theme.mode() == ThemeMode::HighContrast && show_selected_on_parent)
        .then(|| resolve_color_role(ColorRole::ControlStrokeDefault, theme));

    let control_radius = MaterialSurface::corner_radius_pixels(CornerRadiusRole::Control);
    let a11y_label = item
        .accessibility_label
        .unwrap_or_else(|| item.label.clone());
    #[cfg(feature = "feedback")]
    let tooltip_label = item.label.clone();
    let on_select = ctx.on_select.clone();
    let state_for_toggle = ctx.state.clone();
    let key_for_click = key.clone();
    let key_for_key = key.clone();

    let activate: NavVoidCallback = Rc::new(move |window, cx| {
        if disabled {
            return;
        }
        if has_children {
            state_for_toggle.update(cx, |s, cx| {
                if !s.expanded_keys.remove(&key_for_click) {
                    s.expanded_keys.insert(key_for_click.clone());
                }
                cx.notify();
            });
        }
        if let Some(cb) = on_select.as_ref() {
            cb(&key_for_click, window, cx);
        }
    });
    let activate_click = activate.clone();
    let activate_key = activate.clone();
    let activate_a11y = activate;

    let state_expand_key = ctx.state.clone();
    let state_expand_a11y = ctx.state.clone();
    let state_collapse_a11y = ctx.state.clone();
    let state_bounds = ctx.state.clone();
    let key_for_expand = key.clone();
    let key_for_collapse = key.clone();
    let key_for_bounds = key.clone();
    let focus_visual = FocusVisual::from_theme(theme);
    let corners = Corners::all(control_radius);
    let indent = if ctx.is_top || ctx.is_compact_rail {
        px(0.0)
    } else {
        px((depth as f32) * 32.0)
    };

    let item_id: ElementId = (
        ElementId::from((ctx.root_id.clone(), "nav-item")),
        key.clone(),
    )
        .into();
    let pointer_state = PointerState::use_state(&item_id, window, cx);
    let (hovered, pressed) = PointerState::snapshot(&pointer_state, disabled, cx);
    let motion_spec = if disabled {
        MotionSpec::Instant
    } else {
        faster_motion_spec(theme)
    };
    let hover_t = animate(
        ElementId::NamedChild(item_id.clone().into(), "hover-mix".into()),
        if !disabled && (hovered || pressed) {
            1.0
        } else {
            0.0
        },
        motion_spec,
        window,
        cx,
    );
    let press_t = animate(
        ElementId::NamedChild(item_id.clone().into(), "press-mix".into()),
        if !disabled && pressed { 1.0 } else { 0.0 },
        motion_spec,
        window,
        cx,
    );
    let animated_bg = if disabled {
        bg
    } else {
        lerp_hsla(lerp_hsla(bg, hover_bg, hover_t), pressed_bg, press_t)
    };

    let mut row = div()
        .id(item_id)
        .test_support()
        .relative()
        .role(Role::Tab)
        .aria_label(a11y_label)
        .aria_selected(show_selected_on_parent)
        .track_focus(&focus_handle)
        .h(row_height)
        .min_h(row_height)
        .flex_shrink_0()
        .rounded(control_radius)
        .bg(animated_bg)
        .text_color(fg)
        .flex()
        .items_center()
        .gap(px(10.0));

    if ctx.is_top {
        row = row.px(px(12.0));
    } else if ctx.is_compact_rail {
        row = row.w_full().justify_center().px(px(4.0));
    } else {
        row = row.w_full().ps(px(12.0) + indent, cx).pe(px(8.0), cx);
    }

    if is_rtl {
        row = row.flex_row_reverse();
    } else {
        row = row.flex_row_dir(cx);
    }

    if has_children {
        row = row.aria_expanded(is_expanded);
    }
    if let Some(a11y_id) = item.accessibility_id {
        row = row.accessibility_id(a11y_id);
    }
    if let Some(border) = hc_border {
        row = row.border_1().border_color(border);
    }

    let is_top = ctx.is_top;
    let is_compact_rail = ctx.is_compact_rail;
    if !disabled {
        row = attach_pointer_tracking(row, pointer_state, false)
            .on_click(move |_, window, cx| {
                cx.stop_propagation();
                activate_click(window, cx);
            })
            .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                activate_a11y(window, cx);
                window.refresh();
            })
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                let k = event.keystroke.key.as_str();
                if matches!(k, "enter" | "space") {
                    cx.stop_propagation();
                    activate_key(window, cx);
                } else if has_children && !is_top {
                    let expand_key = if is_rtl { "left" } else { "right" };
                    let collapse_key = if is_rtl { "right" } else { "left" };
                    if k == expand_key {
                        cx.stop_propagation();
                        state_expand_key.update(cx, |s, cx| {
                            if s.expanded_keys.insert(key_for_key.clone()) {
                                cx.notify();
                            }
                        });
                    } else if k == collapse_key {
                        cx.stop_propagation();
                        state_expand_key.update(cx, |s, cx| {
                            if s.expanded_keys.remove(&key_for_key) {
                                cx.notify();
                            }
                        });
                    }
                }
            });
        if has_children {
            row = row
                .on_a11y_action(AccessibleAction::Expand, move |_, window, cx| {
                    state_expand_a11y.update(cx, |s, cx| {
                        if s.expanded_keys.insert(key_for_expand.clone()) {
                            cx.notify();
                        }
                    });
                    window.refresh();
                })
                .on_a11y_action(AccessibleAction::Collapse, move |_, window, cx| {
                    state_collapse_a11y.update(cx, |s, cx| {
                        if s.expanded_keys.remove(&key_for_collapse) {
                            cx.notify();
                        }
                    });
                    window.refresh();
                });
        }
    }

    // Record laid-out item bounds during prepaint so the pane-level connected Accent pill
    // can glide smoothly between items along WinUI 3's PointToPoint curve.
    row = row.child(
        canvas(
            move |bounds, _, cx| {
                state_bounds.update(cx, |s, _| {
                    s.item_bounds.insert(key_for_bounds.clone(), bounds);
                });
            },
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0(),
    );

    if let Some(icon) = item.icon {
        row = row.child(
            Icon::new(icon)
                .filled(show_selected_on_parent)
                .size(px(16.0))
                .color(fg),
        );
    }

    if !ctx.is_compact_rail {
        row = row.child(
            text_style(
                div().flex_1().min_w_0(),
                if show_selected_on_parent {
                    TypeRole::BodyStrong
                } else {
                    TypeRole::Body
                },
                window,
                cx,
            )
            .truncate()
            .child(item.label),
        );

        if let Some(badge) = item.badge.as_ref() {
            row = row.child(render_badge(badge, theme, window, cx));
        }

        if has_children {
            let chevron = if is_expanded {
                IconName::ChevronUp
            } else {
                IconName::ChevronDown
            };
            row = row.child(Icon::new(chevron).size(px(10.0)).color(secondary_fg));
        }
    } else if let Some(badge) = item.badge.as_ref() {
        // In compact rail, pin a compact badge dot at top-end corner (RTL-aware).
        let _ = badge;
        row = row.child(
            div()
                .absolute()
                .top(px(6.0))
                .when(is_rtl, |this| this.left(px(6.0)))
                .when(!is_rtl, |this| this.right(px(6.0)))
                .size(px(6.0))
                .rounded(px(3.0))
                .bg(accent),
        );
    }

    row = row.child(focus_visual_overlay(
        focus_handle.clone(),
        corners,
        focus_visual,
        disabled,
    ));

    #[cfg(feature = "feedback")]
    let item_el = if ctx.is_compact_rail {
        ToolTip::new(
            (
                ElementId::from((ctx.root_id.clone(), "nav-item-tooltip")),
                key.clone(),
            ),
            row.a11y_disabled(disabled),
        )
        .text(tooltip_label)
        .placement(TooltipPlacement::End)
        .track_focus(&focus_handle)
        .into_any_element()
    } else {
        row.a11y_disabled(disabled).into_any_element()
    };
    #[cfg(not(feature = "feedback"))]
    let item_el = row.a11y_disabled(disabled).into_any_element();

    let mut out = vec![item_el];

    if has_children && is_expanded && !is_compact_rail && !is_top {
        for child in item.children {
            out.extend(render_nav_item(child, depth + 1, ctx, window, cx));
        }
    }

    out
}

fn render_nav_entries(
    entries: Vec<NavigationViewEntry>,
    ctx: &mut NavRenderCtx<'_>,
    window: &mut Window,
    cx: &mut App,
) -> Vec<AnyElement> {
    let divider_color = resolve_color_role(ColorRole::DividerStrokeDefault, ctx.theme);
    let secondary_fg = resolve_color_role(ColorRole::TextFillSecondary, ctx.theme);
    let mut out = Vec::new();
    for entry in entries {
        match entry {
            NavigationViewEntry::Item(item) => {
                out.extend(render_nav_item(item, 0, ctx, window, cx));
            }
            NavigationViewEntry::Header(header) => {
                if !ctx.is_compact_rail && !ctx.is_top {
                    out.push(
                        div()
                            .w_full()
                            .min_h(px(36.0))
                            .flex_shrink_0()
                            .px(px(12.0))
                            .pt(px(10.0))
                            .pb(px(4.0))
                            .flex()
                            .items_center()
                            .child(
                                text_style(div(), TypeRole::BodyStrong, window, cx)
                                    .text_color(secondary_fg)
                                    .child(header.title),
                            )
                            .into_any_element(),
                    );
                }
            }
            NavigationViewEntry::Separator(_) => {
                if ctx.is_top {
                    out.push(
                        div()
                            .w(px(1.0))
                            .h(px(20.0))
                            .flex_shrink_0()
                            .mx(px(4.0))
                            .bg(divider_color)
                            .into_any_element(),
                    );
                } else {
                    out.push(
                        div()
                            .w_full()
                            .h(px(1.0))
                            .flex_shrink_0()
                            .my(px(4.0))
                            .bg(divider_color)
                            .into_any_element(),
                    );
                }
            }
        }
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn nav_chrome_icon_button(
    id: ElementId,
    icon: IconName,
    label: SharedString,
    a11y_id: Option<SharedString>,
    disabled: bool,
    theme: &WinUiTheme,
    window: &mut Window,
    cx: &mut App,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> AnyElement {
    let focus = window
        .use_keyed_state((id.clone(), "focus"), cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone();
    let pointer_state = PointerState::use_state(&id, window, cx);
    let (hovered, pressed) = PointerState::snapshot(&pointer_state, disabled, cx);
    let rest = ControlColors::subtle(theme, false, false, false);
    let hover = ControlColors::subtle(theme, true, false, false);
    let press = ControlColors::subtle(theme, false, true, false);
    let disabled_colors = ControlColors::subtle(theme, false, false, true);
    let colors = animated_control_colors(
        &id,
        rest,
        hover,
        press,
        disabled_colors,
        hovered,
        pressed,
        disabled,
        theme,
        window,
        cx,
    );
    let height = px(if theme.layout.density == Density::Compact {
        28.0
    } else {
        36.0
    });
    let width = px(40.0);
    let control_radius = MaterialSurface::corner_radius_pixels(CornerRadiusRole::Control);
    let corners = Corners::all(control_radius);
    let focus_visual = FocusVisual::from_theme(theme);

    let on_click = Rc::new(on_click);
    let on_click_mouse = on_click.clone();
    let on_click_a11y = on_click;

    let mut btn = BaseButton::new(id)
        .disabled(disabled)
        .track_focus(&focus)
        .accessibility_label(label)
        .relative()
        .w(width)
        .h(height)
        .rounded(control_radius)
        .bg(colors.background)
        .text_color(colors.foreground)
        .when(!disabled, |this| {
            this.on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                on_click_a11y(window, cx);
                window.refresh();
            })
        })
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            on_click_mouse(window, cx);
        })
        .child(Icon::new(icon).size(px(16.0)).color(colors.foreground))
        .child(focus_visual_overlay(focus, corners, focus_visual, disabled));
    btn = attach_pointer_tracking(btn, pointer_state, disabled);

    if let Some(a11y_id) = a11y_id {
        btn = btn.accessibility_id(a11y_id);
    }

    btn.into_any_element()
}

impl RenderOnce for NavigationView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = (*current_winui_theme(window, cx)).clone();
        let strings = (*current_winui_strings(window, cx)).clone();
        let state = window.use_keyed_state((self.id.clone(), "winui-nav-view"), cx, |_, _| {
            NavViewState::default()
        });

        let available_width = state
            .read(cx)
            .measured_width
            .unwrap_or_else(|| f32::from(window.viewport_size().width));
        let effective_mode = self.pane_display_mode.resolve_for_width(available_width);

        let default_open = matches!(effective_mode, NavigationViewPaneDisplayMode::Left);
        let is_pane_open = self
            .is_pane_open
            .or_else(|| state.read(cx).pane_open)
            .unwrap_or(default_open);

        let is_top = effective_mode == NavigationViewPaneDisplayMode::Top;
        let is_minimal = effective_mode == NavigationViewPaneDisplayMode::LeftMinimal;
        let is_compact_rail = !is_top && !is_pane_open && !is_minimal;
        let is_rtl = theme.layout.direction == Direction::Rtl;
        let reduced_motion = cx.reduce_motion() || theme.motion.reduced_motion;
        let overlay_radius = MaterialSurface::corner_radius_pixels(CornerRadiusRole::Overlay);

        let divider = resolve_color_role(ColorRole::DividerStrokeDefault, &theme);
        let layer_bg = resolve_color_role(ColorRole::LayerFillDefault, &theme);
        let fg = resolve_color_role(ColorRole::TextFillPrimary, &theme);
        let card_stroke = resolve_color_role(ColorRole::CardStrokeDefault, &theme);
        let accent = resolve_color_role(ColorRole::AccentFillDefault, &theme);

        let nav_label = self
            .accessibility_label
            .unwrap_or_else(|| SharedString::from(strings.navigation.as_ref().to_owned()));
        let back_label = self
            .back_button_accessibility_label
            .unwrap_or_else(|| SharedString::from(strings.back.as_ref().to_owned()));
        let toggle_label = self.pane_toggle_accessibility_label.unwrap_or_else(|| {
            SharedString::from(
                if is_pane_open {
                    strings.close_navigation.as_ref()
                } else {
                    strings.open_navigation.as_ref()
                }
                .to_owned(),
            )
        });
        let back_a11y_id = self
            .back_button_accessibility_id
            .or_else(|| Self::derived_id(self.accessibility_id.as_ref(), "back"));
        let toggle_a11y_id = self
            .pane_toggle_accessibility_id
            .or_else(|| Self::derived_id(self.accessibility_id.as_ref(), "pane-toggle"));

        let on_back = self.on_back_requested;
        let back_btn = self.is_back_button_visible.then(|| {
            nav_chrome_icon_button(
                (self.id.clone(), "back").into(),
                IconName::Back,
                back_label,
                back_a11y_id,
                !self.is_back_enabled,
                &theme,
                window,
                cx,
                move |window, cx| {
                    if let Some(cb) = on_back.as_ref() {
                        cb(window, cx);
                    }
                },
            )
        });

        let state_toggle = state.clone();
        let on_pane_change = self.on_pane_open_change.clone();
        let toggle_btn = (self.is_pane_toggle_visible && !is_top).then(|| {
            nav_chrome_icon_button(
                (self.id.clone(), "pane-toggle").into(),
                IconName::Navigation,
                toggle_label,
                toggle_a11y_id,
                false,
                &theme,
                window,
                cx,
                move |window, cx| {
                    let next = !is_pane_open;
                    state_toggle.update(cx, |s, cx| {
                        s.pane_open = Some(next);
                        cx.notify();
                    });
                    if let Some(cb) = on_pane_change.as_ref() {
                        cb(next, window, cx);
                    }
                },
            )
        });

        let mut footer_entries = self.footer_items;
        if self.is_settings_visible {
            let settings_label = SharedString::from(strings.settings.as_ref().to_owned());
            let mut settings_item =
                NavigationViewItem::new("settings", settings_label).icon(IconName::Settings);
            if let Some(settings_a11y_id) =
                Self::derived_id(self.accessibility_id.as_ref(), "settings")
            {
                settings_item = settings_item.accessibility_id(settings_a11y_id);
            }
            footer_entries.push(NavigationViewEntry::Item(settings_item));
        }

        let mut focus_items: Vec<(FocusHandle, bool)> = Vec::new();
        let mut render_ctx = NavRenderCtx {
            root_id: &self.id,
            selected_key: self.selected_key.as_ref(),
            effective_pill_key: None,
            is_top,
            is_compact_rail,
            on_select: self.on_select,
            state: state.clone(),
            focus_items: &mut focus_items,
            theme: &theme,
        };

        let primary_elements = render_nav_entries(self.items, &mut render_ctx, window, cx);
        let footer_elements = render_nav_entries(footer_entries, &mut render_ctx, window, cx);
        let effective_pill_key = render_ctx.effective_pill_key;
        let has_footer = !footer_elements.is_empty();
        let direction = theme.layout.direction;
        let axis = if is_top {
            Axis::Horizontal
        } else {
            Axis::Vertical
        };

        // Pane-level connected Accent indicator pill gliding smoothly along WinUI 3's
        // PointToPoint curve between the previously selected and newly selected items.
        let pill_overlay = {
            let state_pill = state.clone();
            let active_key = effective_pill_key.clone();
            canvas(
                |bounds, _, _| bounds,
                move |container_bounds, _, window, cx| {
                    let Some(active_key) = active_key.as_ref() else {
                        return;
                    };
                    let now = cx.background_executor().now();
                    let paint_rect = state_pill.update(cx, |s, _| {
                        let target_bounds = *s.item_bounds.get(active_key)?;
                        let target_center = if is_top {
                            f32::from(target_bounds.origin.x + target_bounds.size.width * 0.5)
                        } else {
                            f32::from(target_bounds.origin.y + target_bounds.size.height * 0.5)
                        };

                        if !s.pill_initialized || s.last_is_top != is_top {
                            s.pill_initialized = true;
                            s.last_is_top = is_top;
                            s.active_pill_key = Some(active_key.clone());
                            s.pill_pos.snap_to(target_center);
                        } else if s.active_pill_key.as_ref() != Some(active_key) {
                            s.active_pill_key = Some(active_key.clone());
                            s.pill_pos.animate_curve(
                                target_center,
                                MotionDuration::Normal,
                                EasingCurve::PointToPoint,
                                now,
                                reduced_motion,
                            );
                        } else if !s.pill_pos.is_animating() {
                            // Track scroll or layout resizes immediately when not transitioning.
                            s.pill_pos.snap_to(target_center);
                        } else if (s.pill_pos.target() - target_center).abs() > 0.5 {
                            s.pill_pos.animate_curve(
                                target_center,
                                MotionDuration::Normal,
                                EasingCurve::PointToPoint,
                                now,
                                reduced_motion,
                            );
                        }

                        let (current_center, animating) = s.pill_pos.sample(now, reduced_motion);
                        let rect = if is_top {
                            Bounds::new(
                                point(
                                    px(current_center - 8.0),
                                    target_bounds.origin.y + target_bounds.size.height - px(3.0),
                                ),
                                size(px(16.0), px(3.0)),
                            )
                        } else {
                            let x = if is_rtl {
                                target_bounds.origin.x + target_bounds.size.width - px(7.0)
                            } else {
                                target_bounds.origin.x + px(4.0)
                            };
                            Bounds::new(point(x, px(current_center - 8.0)), size(px(3.0), px(16.0)))
                        };
                        Some((rect, animating))
                    });

                    if let Some((rect, animating)) = paint_rect {
                        if animating && window.is_visible() {
                            window.request_animation_frame();
                        }
                        let clipped = rect.intersect(&container_bounds);
                        if clipped.size.width > px(0.0) && clipped.size.height > px(0.0) {
                            window.paint_quad(quad(
                                clipped,
                                Corners::all(px(1.5)),
                                accent,
                                Edges::all(px(0.0)),
                                transparent_black(),
                                BorderStyle::Solid,
                            ));
                        }
                    }
                },
            )
            .absolute()
            .inset_0()
        };

        let pane_scroll = state.read(cx).pane_scroll.clone();
        let content_has_start_chrome = !is_top && !is_minimal;
        let content_area = div()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .bg(layer_bg)
            .border_t_1()
            .when(content_has_start_chrome && !is_rtl, |this| {
                this.border_l_1().rounded_tl(overlay_radius)
            })
            .when(content_has_start_chrome && is_rtl, |this| {
                this.border_r_1().rounded_tr(overlay_radius)
            })
            .border_color(card_stroke)
            .flex()
            .flex_col()
            .overflow_hidden()
            .children(self.header.map(|hdr| {
                div()
                    .w_full()
                    .px(px(16.0))
                    .py(px(12.0))
                    .border_b_1()
                    .border_color(divider)
                    .child(hdr)
            }))
            .children(
                self.content
                    .map(|body| div().flex_1().min_h_0().p(px(16.0)).child(body)),
            );

        // Width observer for responsive `Auto` breakpoints.
        let state_measure = state.clone();
        let width_observer = canvas(
            move |bounds, window, cx| {
                let width = f32::from(bounds.size.width);
                if width > 0.0 {
                    let prev = state_measure.read(cx).measured_width;
                    if prev.is_none_or(|p| (p - width).abs() > 1.0) {
                        let prev_class = prev.map(WindowWidthClass::from_width);
                        let next_class = WindowWidthClass::from_width(width);
                        state_measure.update(cx, |s, _| {
                            s.measured_width = Some(width);
                        });
                        if prev_class != Some(next_class) {
                            window.request_animation_frame();
                        }
                    }
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0();

        let mut root = div()
            .id(self.id.clone())
            .test_support()
            .relative()
            .w_full()
            .h_full()
            .min_h_0()
            .text_color(fg)
            .child(width_observer);

        if let Some(a11y_id) = self.accessibility_id.clone() {
            root = root.accessibility_id(a11y_id);
        }

        if is_top {
            let mut top_bar = div()
                .id((self.id.clone(), "pane"))
                .test_support()
                .relative()
                .role(Role::Navigation)
                .aria_label(nav_label)
                .w_full()
                .px(px(8.0))
                .py(px(6.0))
                .border_b_1()
                .border_color(divider)
                .flex()
                .items_center()
                .gap(px(4.0))
                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                    let pairs: Vec<(&FocusHandle, bool)> =
                        focus_items.iter().map(|(h, e)| (h, *e)).collect();
                    if move_roving_focus(
                        &pairs,
                        event.keystroke.key.as_str(),
                        axis,
                        direction,
                        window,
                        cx,
                    )
                    .is_some()
                    {
                        cx.stop_propagation();
                    }
                })
                .children(back_btn)
                .children(self.pane_title.map(|title| {
                    div().px(px(8.0)).child(
                        text_style(div(), TypeRole::BodyStrong, window, cx)
                            .text_color(fg)
                            .child(title),
                    )
                }))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(px(4.0))
                        .children(primary_elements),
                )
                .children(self.search_box)
                .children(has_footer.then(|| {
                    div()
                        .flex()
                        .items_center()
                        .gap(px(4.0))
                        .children(footer_elements)
                }))
                .child(pill_overlay);

            if is_rtl {
                top_bar = top_bar.flex_row_reverse();
            } else {
                top_bar = top_bar.flex_row_dir(cx);
            }

            root.flex()
                .flex_col()
                .child(top_bar)
                .child(content_area)
                .into_any_element()
        } else {
            let pane_motion_spec = MotionSpec::resolve(
                MotionDuration::Normal,
                EasingCurve::FastOutSlowIn,
                reduced_motion,
            );
            let target_pane_width = if is_pane_open {
                f32::from(self.open_pane_length)
            } else {
                f32::from(self.compact_pane_length)
            };
            let animated_pane_width = if is_minimal {
                f32::from(self.open_pane_length)
            } else {
                animate(
                    (self.id.clone(), "winui-nav-pane-width"),
                    target_pane_width,
                    pane_motion_spec,
                    window,
                    cx,
                )
            };
            let minimal_progress = if is_minimal {
                animate_with_status(
                    (self.id.clone(), "winui-nav-minimal-open"),
                    if is_pane_open { 1.0 } else { 0.0 },
                    pane_motion_spec,
                    window,
                    cx,
                )
            } else {
                gpui_winui_foundation::MotionSample {
                    value: 0.0,
                    status: gpui_winui_foundation::MotionStatus::Idle,
                }
            };

            let mut pane_top = div()
                .flex_shrink_0()
                .flex()
                .items_center()
                .gap(px(4.0))
                .px(px(4.0));
            if is_rtl {
                pane_top = pane_top.flex_row_reverse();
            } else {
                pane_top = pane_top.flex_row_dir(cx);
            }
            pane_top = pane_top.children(back_btn).children(toggle_btn).children(
                (!is_compact_rail)
                    .then_some(self.pane_title)
                    .flatten()
                    .map(|title| {
                        text_style(
                            div().flex_1().min_w_0().px(px(4.0)),
                            TypeRole::BodyStrong,
                            window,
                            cx,
                        )
                        .truncate()
                        .child(title)
                    }),
            );

            if is_minimal && !is_pane_open && !minimal_progress.is_running() {
                // Minimal collapsed: render compact header strip with back + toggle above content.
                return root
                    .flex()
                    .flex_col()
                    .child(pane_top)
                    .child(content_area)
                    .into_any_element();
            }

            let compact_search_btn = (is_compact_rail && self.search_box.is_some()).then(|| {
                let search_label = SharedString::from(strings.search.as_ref().to_owned());
                let search_a11y_id =
                    Self::derived_id(self.accessibility_id.as_ref(), "search-button");
                let state_search = state.clone();
                let on_pane_change_search = self.on_pane_open_change.clone();
                let btn = nav_chrome_icon_button(
                    (self.id.clone(), "search-button").into(),
                    IconName::Search,
                    search_label.clone(),
                    search_a11y_id,
                    false,
                    &theme,
                    window,
                    cx,
                    move |window, cx| {
                        state_search.update(cx, |s, cx| {
                            s.pane_open = Some(true);
                            s.pending_search_focus = true;
                            cx.notify();
                        });
                        if let Some(cb) = on_pane_change_search.as_ref() {
                            cb(true, window, cx);
                        }
                        window.refresh();
                    },
                );
                #[cfg(feature = "feedback")]
                let btn = ToolTip::new((self.id.clone(), "search-button-tooltip"), btn)
                    .text(search_label)
                    .placement(TooltipPlacement::End)
                    .into_any_element();
                div()
                    .w_full()
                    .flex_shrink_0()
                    .flex()
                    .justify_center()
                    .py(px(2.0))
                    .child(btn)
            });

            let expanded_search_slot =
                (!is_compact_rail)
                    .then_some(self.search_box)
                    .flatten()
                    .map(|search| {
                        let should_focus =
                            state.update(cx, |s, _| std::mem::take(&mut s.pending_search_focus));
                        div()
                            .w_full()
                            .flex_shrink_0()
                            .px(px(4.0))
                            .py(px(4.0))
                            .child(NavSearchFocusScope::new(should_focus, search))
                    });

            let state_escape = state.clone();
            let on_pane_change_escape = self.on_pane_open_change.clone();
            let pane_body = div()
                .id((self.id.clone(), "pane"))
                .test_support()
                .relative()
                .role(Role::Navigation)
                .aria_label(nav_label)
                .w(px(animated_pane_width))
                .h_full()
                .flex_shrink_0()
                .overflow_hidden()
                .p(px(4.0))
                .flex()
                .flex_col()
                .gap(px(4.0))
                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                    let key = event.keystroke.key.as_str();
                    if is_minimal && is_pane_open && key == "escape" {
                        cx.stop_propagation();
                        state_escape.update(cx, |s, cx| {
                            s.pane_open = Some(false);
                            cx.notify();
                        });
                        if let Some(cb) = on_pane_change_escape.as_ref() {
                            cb(false, window, cx);
                        }
                        return;
                    }
                    let pairs: Vec<(&FocusHandle, bool)> =
                        focus_items.iter().map(|(h, e)| (h, *e)).collect();
                    if move_roving_focus(&pairs, key, axis, direction, window, cx).is_some() {
                        cx.stop_propagation();
                    }
                })
                .child(pane_top)
                .children(compact_search_btn)
                .children(expanded_search_slot)
                .child(
                    isolated_scroll((self.id.clone(), "pane-scroll"), &pane_scroll)
                        .flex_1()
                        .min_h_0()
                        .w_full()
                        .overflow_y_scroll()
                        .child(
                            div()
                                .w_full()
                                .flex()
                                .flex_col()
                                .gap(px(2.0))
                                .children(primary_elements),
                        ),
                )
                .children(has_footer.then(|| {
                    div()
                        .w_full()
                        .flex_shrink_0()
                        .pt(px(4.0))
                        .pb(px(4.0))
                        .border_t_1()
                        .border_color(divider)
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .children(footer_elements)
                }))
                .child(pill_overlay);

            if is_minimal {
                // Minimal open (or closing animation): Smoke modal backdrop scrim + sliding Acrylic overlay pane.
                let slide_offset =
                    self.open_pane_length * (1.0 - minimal_progress.value.clamp(0.0, 1.0));
                let state_scrim = state.clone();
                let on_pane_change_scrim = self.on_pane_open_change;
                let mut scrim = Scrim::new((self.id.clone(), "minimal-scrim"))
                    .opacity(minimal_progress.value.clamp(0.0, 1.0))
                    .accessibility_label(SharedString::from(
                        strings.close_navigation.as_ref().to_owned(),
                    ));
                if let Some(scrim_a11y_id) =
                    Self::derived_id(self.accessibility_id.as_ref(), "scrim")
                {
                    scrim = scrim.accessibility_id(scrim_a11y_id);
                }
                if is_pane_open {
                    scrim = scrim.on_click(move |window, cx| {
                        state_scrim.update(cx, |s, cx| {
                            s.pane_open = Some(false);
                            cx.notify();
                        });
                        if let Some(cb) = on_pane_change_scrim.as_ref() {
                            cb(false, window, cx);
                        }
                    });
                }

                let overlay_pane = MaterialSurface::in_app_acrylic(pane_body, &theme, window)
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .when(is_rtl, |this| this.right(-slide_offset))
                    .when(!is_rtl, |this| this.left(-slide_offset))
                    .rounded(overlay_radius)
                    .shadow(elevation_shadows(ElevationLevel::Flyout, theme.mode()))
                    .occlude();
                root.overflow_hidden()
                    .flex()
                    .flex_col()
                    .child(content_area)
                    .child(scrim)
                    .child(overlay_pane)
                    .into_any_element()
            } else {
                let mut layout = root.flex();
                if is_rtl {
                    layout = layout.flex_row_reverse();
                } else {
                    layout = layout.flex_row_dir(cx);
                }
                layout
                    .child(pane_body)
                    .child(content_area)
                    .into_any_element()
            }
        }
    }
}
