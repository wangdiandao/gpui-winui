use std::rc::Rc;

use gpui::{
    AccessibleAction, Anchor, AnyElement, App, Axis, Corners, ElementId, Entity, FocusHandle,
    InteractiveElement as _, IntoElement, KeyDownEvent, MouseButton, ParentElement as _, Pixels,
    RenderOnce, Role, SharedString, StatefulInteractiveElement, Styled, Toggled, Window, div, px,
    transparent_black,
};
use gpui_base::{
    DeferredPopover, GlobalState, LogicalStyledExt as _, Popover, PopoverState, Popup,
    TestSupportExt as _,
};
use gpui_winui_foundation::{
    ColorRole, CornerRadiusRole, Density, Direction, FocusVisual, MaterialSurface, MotionSpec,
    PopupThemeTransition, ThemeMode, ThemeScope, TooltipPlacement, TypeRole, WinUiTheme,
    a11y::A11yDisabledExt as _, animate, current_winui_strings, current_winui_theme,
    move_roving_focus, resolve_color_role, text_style, with_popup_transition,
};
use gpui_winui_icons::IconName;

use crate::{
    chrome::{PointerState, faster_motion_spec, lerp_hsla},
    display::Icon,
};

use super::{
    FlyoutPlacement, flyout_to_tooltip_placement, focus_visual_overlay, resolve_popup_anchor,
};

type MenuClickCallback = Rc<dyn Fn(&mut Window, &mut App)>;
type MenuToggleCallback = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type OpenChangeCallback = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type MenuTriggerBuilder = Box<dyn FnOnce(bool, OpenChangeCallback, &Window, &App) -> AnyElement>;

/// A standard command entry inside a [`MenuFlyout`].
pub struct MenuFlyoutItem {
    id: ElementId,
    label: SharedString,
    icon: Option<IconName>,
    accelerator: Option<SharedString>,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    on_click: Option<MenuClickCallback>,
}

impl MenuFlyoutItem {
    /// Creates a new command menu item with `id` and display `label`.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            accelerator: None,
            disabled: false,
            accessibility_label: None,
            accessibility_id: None,
            on_click: None,
        }
    }

    /// Adds a leading Fluent [`IconName`].
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Displays a trailing keyboard accelerator hint (e.g. `"Ctrl+S"`) and exposes `aria_keyshortcuts`.
    pub fn accelerator(mut self, shortcut: impl Into<SharedString>) -> Self {
        self.accelerator = Some(shortcut.into());
        self
    }

    /// Disables or enables this menu item.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Overrides the accessible name exposed to assistive technology.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` for this menu item.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Registers a click/activation handler invoked when the user activates this item.
    pub fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

/// A checkable boolean toggle entry inside a [`MenuFlyout`].
pub struct ToggleMenuFlyoutItem {
    id: ElementId,
    label: SharedString,
    checked: bool,
    accelerator: Option<SharedString>,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    on_change: Option<MenuToggleCallback>,
}

impl ToggleMenuFlyoutItem {
    /// Creates a new toggle menu item with `id`, display `label`, and controlled `checked` state.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, checked: bool) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            checked,
            accelerator: None,
            disabled: false,
            accessibility_label: None,
            accessibility_id: None,
            on_change: None,
        }
    }

    /// Displays a trailing keyboard accelerator hint (e.g. `"Ctrl+Shift+W"`).
    pub fn accelerator(mut self, shortcut: impl Into<SharedString>) -> Self {
        self.accelerator = Some(shortcut.into());
        self
    }

    /// Disables or enables this toggle menu item.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Overrides the accessible name exposed to assistive technology.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` for this toggle menu item.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Registers a handler invoked with the toggled boolean value.
    pub fn on_change(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

/// A mutually exclusive radio selection entry inside a [`MenuFlyout`].
pub struct RadioMenuFlyoutItem {
    id: ElementId,
    label: SharedString,
    group_name: SharedString,
    selected: bool,
    accelerator: Option<SharedString>,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    on_select: Option<MenuClickCallback>,
}

impl RadioMenuFlyoutItem {
    /// Creates a new radio menu item belonging to `group_name`.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        group_name: impl Into<SharedString>,
        selected: bool,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            group_name: group_name.into(),
            selected,
            accelerator: None,
            disabled: false,
            accessibility_label: None,
            accessibility_id: None,
            on_select: None,
        }
    }

    /// Displays a trailing keyboard accelerator hint.
    pub fn accelerator(mut self, shortcut: impl Into<SharedString>) -> Self {
        self.accelerator = Some(shortcut.into());
        self
    }

    /// Disables or enables this radio menu item.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Overrides the accessible name exposed to assistive technology.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` for this radio menu item.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Registers a handler invoked when this radio option is selected.
    pub fn on_select(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    /// Returns the radio group name for this item.
    pub fn group_name(&self) -> &SharedString {
        &self.group_name
    }
}

/// A cascading submenu entry inside a [`MenuFlyout`].
pub struct MenuFlyoutSubItem {
    id: ElementId,
    label: SharedString,
    icon: Option<IconName>,
    items: Vec<MenuFlyoutEntry>,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
}

impl MenuFlyoutSubItem {
    /// Creates a new cascading submenu item with `id` and display `label`.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            items: Vec::new(),
            disabled: false,
            accessibility_label: None,
            accessibility_id: None,
        }
    }

    /// Adds a leading Fluent [`IconName`].
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Appends a command item to this submenu.
    pub fn item(mut self, item: MenuFlyoutItem) -> Self {
        self.items.push(MenuFlyoutEntry::Item(item));
        self
    }

    /// Appends a toggle item to this submenu.
    pub fn toggle_item(mut self, item: ToggleMenuFlyoutItem) -> Self {
        self.items.push(MenuFlyoutEntry::Toggle(item));
        self
    }

    /// Appends a radio item to this submenu.
    pub fn radio_item(mut self, item: RadioMenuFlyoutItem) -> Self {
        self.items.push(MenuFlyoutEntry::Radio(item));
        self
    }

    /// Appends a nested cascading submenu item.
    pub fn sub_item(mut self, item: MenuFlyoutSubItem) -> Self {
        self.items.push(MenuFlyoutEntry::SubItem(item));
        self
    }

    /// Appends a horizontal divider separator to this submenu.
    pub fn separator(mut self) -> Self {
        self.items
            .push(MenuFlyoutEntry::Separator(MenuFlyoutSeparator::new()));
        self
    }

    /// Appends multiple [`MenuFlyoutEntry`] items.
    pub fn entries(mut self, entries: impl IntoIterator<Item = MenuFlyoutEntry>) -> Self {
        self.items.extend(entries);
        self
    }

    /// Disables or enables this submenu trigger item.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Overrides the accessible name exposed to assistive technology.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` for this submenu item.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }
}

/// A horizontal divider line rendered between [`MenuFlyout`] item groups.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MenuFlyoutSeparator;

impl MenuFlyoutSeparator {
    /// Creates a new menu separator.
    pub const fn new() -> Self {
        Self
    }
}

/// An entry rendered inside a [`MenuFlyout`] or [`MenuFlyoutSubItem`].
pub enum MenuFlyoutEntry {
    /// Standard command item.
    Item(MenuFlyoutItem),
    /// Checkable toggle item.
    Toggle(ToggleMenuFlyoutItem),
    /// Mutually exclusive radio item.
    Radio(RadioMenuFlyoutItem),
    /// Cascading submenu trigger.
    SubItem(MenuFlyoutSubItem),
    /// Horizontal divider line.
    Separator(MenuFlyoutSeparator),
}

impl From<MenuFlyoutItem> for MenuFlyoutEntry {
    fn from(value: MenuFlyoutItem) -> Self {
        Self::Item(value)
    }
}

impl From<ToggleMenuFlyoutItem> for MenuFlyoutEntry {
    fn from(value: ToggleMenuFlyoutItem) -> Self {
        Self::Toggle(value)
    }
}

impl From<RadioMenuFlyoutItem> for MenuFlyoutEntry {
    fn from(value: RadioMenuFlyoutItem) -> Self {
        Self::Radio(value)
    }
}

impl From<MenuFlyoutSubItem> for MenuFlyoutEntry {
    fn from(value: MenuFlyoutSubItem) -> Self {
        Self::SubItem(value)
    }
}

impl From<MenuFlyoutSeparator> for MenuFlyoutEntry {
    fn from(value: MenuFlyoutSeparator) -> Self {
        Self::Separator(value)
    }
}

struct MenuNavState {
    menu_focus: FocusHandle,
    open_submenu_path: Vec<ElementId>,
    nested_guard: Option<DeferredPopover>,
}

impl MenuNavState {
    fn new(cx: &mut App) -> Self {
        Self {
            menu_focus: cx.focus_handle(),
            open_submenu_path: Vec::new(),
            nested_guard: None,
        }
    }
    fn sync_guard(&mut self, cx: &mut App) {
        if self.open_submenu_path.is_empty() {
            self.nested_guard = None;
        } else if self.nested_guard.is_none() {
            self.nested_guard = Some(GlobalState::register_deferred_popover(cx));
        }
    }

    fn clear(&mut self) {
        self.open_submenu_path.clear();
        self.nested_guard = None;
    }

    fn truncate(&mut self, depth: usize, cx: &mut App) -> bool {
        if self.open_submenu_path.len() > depth {
            self.open_submenu_path.truncate(depth);
            self.sync_guard(cx);
            true
        } else {
            false
        }
    }

    fn open_at(&mut self, depth: usize, id: ElementId, cx: &mut App) -> bool {
        if self.open_submenu_path.get(depth) == Some(&id)
            && self.open_submenu_path.len() == depth + 1
        {
            return false;
        }
        self.open_submenu_path.truncate(depth);
        self.open_submenu_path.push(id);
        self.sync_guard(cx);
        true
    }
}

/// WinUI 3 contextual command menu supporting [`MenuFlyoutItem`], [`ToggleMenuFlyoutItem`],
/// [`RadioMenuFlyoutItem`], cascading [`MenuFlyoutSubItem`] submenus, [`MenuFlyoutSeparator`],
/// leading icons, trailing keyboard accelerator labels, and `Up`/`Down`/`Left`/`Right`/`Home`/`End`
/// roving keyboard navigation.
#[derive(IntoElement)]
pub struct MenuFlyout {
    id: ElementId,
    placement: FlyoutPlacement,
    offset: Pixels,
    open: Option<bool>,
    default_open: bool,
    disabled: bool,
    min_width: Pixels,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    trigger: Option<MenuTriggerBuilder>,
    entries: Vec<MenuFlyoutEntry>,
    on_open_change: Option<OpenChangeCallback>,
}

impl MenuFlyout {
    /// Creates a new [`MenuFlyout`] identified by `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            placement: FlyoutPlacement::BottomStart,
            offset: px(4.0),
            open: None,
            default_open: false,
            disabled: false,
            min_width: px(180.0),
            accessibility_label: None,
            accessibility_id: None,
            trigger: None,
            entries: Vec::new(),
            on_open_change: None,
        }
    }

    /// Sets the logical [`FlyoutPlacement`] relative to the trigger (defaults to `BottomStart`).
    pub fn placement(mut self, placement: FlyoutPlacement) -> Self {
        self.placement = placement;
        self
    }

    /// Sets the gap between the trigger and the menu panel (defaults to `4 epx`).
    pub fn offset(mut self, offset: impl Into<Pixels>) -> Self {
        self.offset = offset.into();
        self
    }

    /// Controls whether the menu flyout is open (controlled mode).
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Sets the initial open state for uncontrolled menu flyouts.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Disables opening the menu from its trigger.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Overrides the minimum menu panel width (defaults to `180 epx`).
    pub fn min_width(mut self, width: impl Into<Pixels>) -> Self {
        self.min_width = width.into();
        self
    }

    /// Sets the accessible name exposed on the root `Role::Menu` surface.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` exposed on the root `Role::Menu` surface.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Sets the trigger element anchored to this menu flyout.
    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
        let trigger = trigger.into_any_element();
        self.trigger = Some(Box::new(move |_, _, _, _| trigger));
        self
    }

    /// Sets an interactive trigger element and automatically wires `aria_expanded` plus
    /// `AccessibleAction::{Click, Expand, Collapse}` so headless UIA clients can open this menu.
    pub fn trigger_interactive<T>(mut self, trigger: T) -> Self
    where
        T: StatefulInteractiveElement + IntoElement + 'static,
    {
        self.trigger = Some(Box::new(move |is_open, set_open, _, _| {
            let on_click = set_open.clone();
            let on_expand = set_open.clone();
            let on_collapse = set_open;
            trigger
                .aria_expanded(is_open)
                .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                    on_click(!is_open, window, cx);
                })
                .on_a11y_action(AccessibleAction::Expand, move |_, window, cx| {
                    if !is_open {
                        on_expand(true, window, cx);
                    }
                })
                .on_a11y_action(AccessibleAction::Collapse, move |_, window, cx| {
                    if is_open {
                        on_collapse(false, window, cx);
                    }
                })
                .into_any_element()
        }));
        self
    }

    /// Sets a dynamic trigger builder receiving `(is_open, window, cx)`.
    pub fn trigger_with(
        mut self,
        trigger: impl FnOnce(bool, &Window, &App) -> AnyElement + 'static,
    ) -> Self {
        self.trigger = Some(Box::new(move |is_open, _, window, cx| {
            trigger(is_open, window, cx)
        }));
        self
    }

    /// Appends a [`MenuFlyoutItem`] command entry.
    pub fn item(mut self, item: MenuFlyoutItem) -> Self {
        self.entries.push(MenuFlyoutEntry::Item(item));
        self
    }

    /// Appends a [`ToggleMenuFlyoutItem`] entry.
    pub fn toggle_item(mut self, item: ToggleMenuFlyoutItem) -> Self {
        self.entries.push(MenuFlyoutEntry::Toggle(item));
        self
    }

    /// Appends a [`RadioMenuFlyoutItem`] entry.
    pub fn radio_item(mut self, item: RadioMenuFlyoutItem) -> Self {
        self.entries.push(MenuFlyoutEntry::Radio(item));
        self
    }

    /// Appends a cascading [`MenuFlyoutSubItem`] entry.
    pub fn sub_item(mut self, item: MenuFlyoutSubItem) -> Self {
        self.entries.push(MenuFlyoutEntry::SubItem(item));
        self
    }

    /// Appends a [`MenuFlyoutSeparator`] divider.
    pub fn separator(mut self) -> Self {
        self.entries
            .push(MenuFlyoutEntry::Separator(MenuFlyoutSeparator::new()));
        self
    }

    /// Appends multiple [`MenuFlyoutEntry`] items.
    pub fn entries(mut self, entries: impl IntoIterator<Item = MenuFlyoutEntry>) -> Self {
        self.entries.extend(entries);
        self
    }

    /// Registers a callback invoked whenever the menu opens or closes.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }
}

#[allow(clippy::too_many_arguments)]
fn render_menu_list(
    menu_id: ElementId,
    menu_label: SharedString,
    menu_a11y_id: Option<SharedString>,
    entries: Vec<MenuFlyoutEntry>,
    depth: usize,
    min_width: Pixels,
    nav_state: Entity<MenuNavState>,
    parent_focus_to_restore: Option<FocusHandle>,
    dismiss_all: MenuClickCallback,
    theme: &WinUiTheme,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let item_height = match theme.layout.density {
        Density::Compact => px(28.0),
        Density::Standard => px(32.0),
    };
    let is_rtl = theme.layout.direction == Direction::Rtl;
    let divider_color = resolve_color_role(ColorRole::DividerStrokeDefault, theme);
    let hover_bg = resolve_color_role(ColorRole::SubtleFillSecondary, theme);
    let pressed_bg = resolve_color_role(ColorRole::SubtleFillTertiary, theme);
    let fg = resolve_color_role(ColorRole::TextFillPrimary, theme);
    let secondary_fg = resolve_color_role(ColorRole::TextFillSecondary, theme);
    let disabled_fg = resolve_color_role(ColorRole::TextFillDisabled, theme);
    let hc_border = (theme.mode() == ThemeMode::HighContrast)
        .then(|| resolve_color_role(ColorRole::ControlStrokeDefault, theme));
    let focus_visual = FocusVisual::from_theme(theme);
    let item_radius = MaterialSurface::corner_radius_pixels(CornerRadiusRole::Control);
    let item_corners = Corners::all(item_radius);

    let has_leading_column = entries.iter().any(|entry| {
        matches!(
            entry,
            MenuFlyoutEntry::Toggle(_) | MenuFlyoutEntry::Radio(_)
        ) || matches!(entry, MenuFlyoutEntry::Item(i) if i.icon.is_some())
            || matches!(entry, MenuFlyoutEntry::SubItem(s) if s.icon.is_some())
    });

    // Allocate stable focus handles for each interactive item in this menu level.
    let mut focus_entries: Vec<(FocusHandle, bool, Option<ElementId>)> = Vec::new();
    let mut item_handles: Vec<Option<FocusHandle>> = Vec::with_capacity(entries.len());

    for (entry_ix, entry) in entries.iter().enumerate() {
        let focus_key: ElementId = (
            menu_id.clone(),
            SharedString::from(format!("entry-focus-{entry_ix}")),
        )
            .into();
        match entry {
            MenuFlyoutEntry::Item(item) => {
                let handle = window
                    .use_keyed_state(focus_key, cx, |_, cx| cx.focus_handle())
                    .read(cx)
                    .clone();
                focus_entries.push((handle.clone(), !item.disabled, None));
                item_handles.push(Some(handle));
            }
            MenuFlyoutEntry::Toggle(item) => {
                let handle = window
                    .use_keyed_state(focus_key, cx, |_, cx| cx.focus_handle())
                    .read(cx)
                    .clone();
                focus_entries.push((handle.clone(), !item.disabled, None));
                item_handles.push(Some(handle));
            }
            MenuFlyoutEntry::Radio(item) => {
                let handle = window
                    .use_keyed_state(focus_key, cx, |_, cx| cx.focus_handle())
                    .read(cx)
                    .clone();
                focus_entries.push((handle.clone(), !item.disabled, None));
                item_handles.push(Some(handle));
            }
            MenuFlyoutEntry::SubItem(sub) => {
                let handle = window
                    .use_keyed_state(focus_key, cx, |_, cx| cx.focus_handle())
                    .read(cx)
                    .clone();
                focus_entries.push((handle.clone(), !sub.disabled, Some(sub.id.clone())));
                item_handles.push(Some(handle));
            }
            MenuFlyoutEntry::Separator(_) => {
                item_handles.push(None);
            }
        }
    }

    let open_submenu_at_depth = nav_state.read(cx).open_submenu_path.get(depth).cloned();
    let mut rows: Vec<AnyElement> = Vec::with_capacity(entries.len());

    for (entry, maybe_handle) in entries.into_iter().zip(item_handles) {
        match entry {
            MenuFlyoutEntry::Separator(_) => {
                rows.push(
                    div()
                        .w_full()
                        .h(px(1.0))
                        .my(px(4.0))
                        .bg(divider_color)
                        .into_any_element(),
                );
            }
            MenuFlyoutEntry::Item(item) => {
                let focus_handle = maybe_handle.expect("focus handle for item");
                let disabled = item.disabled;
                let a11y_label = item
                    .accessibility_label
                    .unwrap_or_else(|| item.label.clone());
                let on_click = item.on_click;
                let dismiss = dismiss_all.clone();
                let activate: MenuClickCallback = Rc::new(move |window, cx| {
                    if !disabled {
                        if let Some(cb) = on_click.as_ref() {
                            cb(window, cx);
                        }
                        dismiss(window, cx);
                    }
                });
                let activate_click = activate.clone();
                let activate_key = activate.clone();
                let activate_a11y = activate;
                let nav_hover = nav_state.clone();
                let pointer_state = PointerState::use_state(&item.id, window, cx);
                let (hovered, pressed) = PointerState::snapshot(&pointer_state, disabled, cx);
                let motion_spec = if disabled {
                    MotionSpec::Instant
                } else {
                    faster_motion_spec(theme)
                };
                let hover_t = animate(
                    ElementId::NamedChild(item.id.clone().into(), "hover-mix".into()),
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
                    ElementId::NamedChild(item.id.clone().into(), "press-mix".into()),
                    if !disabled && pressed { 1.0 } else { 0.0 },
                    motion_spec,
                    window,
                    cx,
                );
                let row_bg = if disabled {
                    transparent_black()
                } else {
                    lerp_hsla(
                        lerp_hsla(transparent_black(), hover_bg, hover_t),
                        pressed_bg,
                        press_t,
                    )
                };

                let mut row = div()
                    .id(item.id)
                    .test_support()
                    .relative()
                    .role(Role::MenuItem)
                    .aria_label(a11y_label)
                    .track_focus(&focus_handle)
                    .h(item_height)
                    .w_full()
                    .px(px(11.0))
                    .rounded(item_radius)
                    .bg(row_bg)
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .text_color(if disabled { disabled_fg } else { fg });

                if let Some(border) = hc_border
                    && !disabled
                    && (hovered || pressed)
                {
                    row = row.border_1().border_color(border);
                }
                if is_rtl {
                    row = row.flex_row_reverse();
                } else {
                    row = row.flex_row_dir(cx);
                }
                if let Some(a11y_id) = item.accessibility_id {
                    row = row.accessibility_id(a11y_id);
                }
                if let Some(shortcut) = item.accelerator.as_ref() {
                    row = row.aria_keyshortcuts(shortcut.clone());
                }
                if !disabled {
                    let hover_ptr = pointer_state.clone();
                    let down_ptr = pointer_state.clone();
                    let up_ptr = pointer_state.clone();
                    let up_out_ptr = pointer_state;
                    row = row
                        .on_hover(move |hovered, window, cx| {
                            let changed = hover_ptr.update(cx, |s, _| {
                                let changed = s.hovered != *hovered || (!*hovered && s.pressed);
                                s.hovered = *hovered;
                                if !*hovered {
                                    s.pressed = false;
                                }
                                changed
                            });
                            if changed {
                                window.refresh();
                            }
                            if *hovered {
                                nav_hover.update(cx, |state, cx| {
                                    if state.truncate(depth, cx) {
                                        cx.notify();
                                    }
                                });
                            }
                        })
                        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                            let changed = down_ptr.update(cx, |s, _| {
                                let changed = !s.pressed;
                                s.pressed = true;
                                changed
                            });
                            if changed {
                                window.refresh();
                            }
                        })
                        .on_mouse_up(MouseButton::Left, move |_, window, cx| {
                            let changed = up_ptr.update(cx, |s, _| {
                                let changed = s.pressed;
                                s.pressed = false;
                                changed
                            });
                            if changed {
                                window.refresh();
                            }
                        })
                        .on_mouse_up_out(MouseButton::Left, move |_, window, cx| {
                            let changed = up_out_ptr.update(cx, |s, _| {
                                let changed = s.pressed;
                                s.pressed = false;
                                changed
                            });
                            if changed {
                                window.refresh();
                            }
                        })
                        .on_click(move |_, window, cx| {
                            cx.stop_propagation();
                            activate_click(window, cx);
                        })
                        .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                            activate_a11y(window, cx);
                        })
                        .on_key_down(move |event: &KeyDownEvent, window, cx| {
                            if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                                cx.stop_propagation();
                                activate_key(window, cx);
                            }
                        });
                }

                if has_leading_column {
                    let leading = div()
                        .w(px(16.0))
                        .h(px(16.0))
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .children(item.icon.map(|icon| Icon::new(icon).size(px(16.0))));
                    row = row.child(leading);
                }

                row = row.child(
                    text_style(div().flex_1().min_w_0(), TypeRole::Body, window, cx)
                        .child(item.label),
                );
                if let Some(shortcut) = item.accelerator {
                    row = row.child(
                        text_style(div().flex_shrink_0(), TypeRole::Caption, window, cx)
                            .text_color(if disabled { disabled_fg } else { secondary_fg })
                            .child(shortcut),
                    );
                }
                row = row.child(focus_visual_overlay(
                    focus_handle,
                    item_corners,
                    focus_visual,
                    disabled,
                ));
                rows.push(row.a11y_disabled(disabled).into_any_element());
            }
            MenuFlyoutEntry::Toggle(item) => {
                let focus_handle = maybe_handle.expect("focus handle for toggle item");
                let disabled = item.disabled;
                let checked = item.checked;
                let a11y_label = item
                    .accessibility_label
                    .unwrap_or_else(|| item.label.clone());
                let on_change = item.on_change;
                let dismiss = dismiss_all.clone();
                let activate: MenuClickCallback = Rc::new(move |window, cx| {
                    if !disabled {
                        if let Some(cb) = on_change.as_ref() {
                            cb(!checked, window, cx);
                        }
                        dismiss(window, cx);
                    }
                });
                let activate_click = activate.clone();
                let activate_key = activate.clone();
                let activate_a11y = activate;
                let nav_hover = nav_state.clone();
                let pointer_state = PointerState::use_state(&item.id, window, cx);
                let (hovered, pressed) = PointerState::snapshot(&pointer_state, disabled, cx);
                let motion_spec = if disabled {
                    MotionSpec::Instant
                } else {
                    faster_motion_spec(theme)
                };
                let hover_t = animate(
                    ElementId::NamedChild(item.id.clone().into(), "hover-mix".into()),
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
                    ElementId::NamedChild(item.id.clone().into(), "press-mix".into()),
                    if !disabled && pressed { 1.0 } else { 0.0 },
                    motion_spec,
                    window,
                    cx,
                );
                let row_bg = if disabled {
                    transparent_black()
                } else {
                    lerp_hsla(
                        lerp_hsla(transparent_black(), hover_bg, hover_t),
                        pressed_bg,
                        press_t,
                    )
                };

                let mut row = div()
                    .id(item.id)
                    .test_support()
                    .relative()
                    .role(Role::MenuItemCheckBox)
                    .aria_label(a11y_label)
                    .aria_toggled(if checked {
                        Toggled::True
                    } else {
                        Toggled::False
                    })
                    .track_focus(&focus_handle)
                    .h(item_height)
                    .w_full()
                    .px(px(11.0))
                    .rounded(item_radius)
                    .bg(row_bg)
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .text_color(if disabled { disabled_fg } else { fg });

                if is_rtl {
                    row = row.flex_row_reverse();
                } else {
                    row = row.flex_row_dir(cx);
                }
                if let Some(a11y_id) = item.accessibility_id {
                    row = row.accessibility_id(a11y_id);
                }
                if let Some(shortcut) = item.accelerator.as_ref() {
                    row = row.aria_keyshortcuts(shortcut.clone());
                }
                if !disabled {
                    let hover_ptr = pointer_state.clone();
                    let down_ptr = pointer_state.clone();
                    let up_ptr = pointer_state.clone();
                    let up_out_ptr = pointer_state;
                    row = row
                        .on_hover(move |hovered, window, cx| {
                            let changed = hover_ptr.update(cx, |s, _| {
                                let changed = s.hovered != *hovered || (!*hovered && s.pressed);
                                s.hovered = *hovered;
                                if !*hovered {
                                    s.pressed = false;
                                }
                                changed
                            });
                            if changed {
                                window.refresh();
                            }
                            if *hovered {
                                nav_hover.update(cx, |state, cx| {
                                    if state.truncate(depth, cx) {
                                        cx.notify();
                                    }
                                });
                            }
                        })
                        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                            let changed = down_ptr.update(cx, |s, _| {
                                let changed = !s.pressed;
                                s.pressed = true;
                                changed
                            });
                            if changed {
                                window.refresh();
                            }
                        })
                        .on_mouse_up(MouseButton::Left, move |_, window, cx| {
                            let changed = up_ptr.update(cx, |s, _| {
                                let changed = s.pressed;
                                s.pressed = false;
                                changed
                            });
                            if changed {
                                window.refresh();
                            }
                        })
                        .on_mouse_up_out(MouseButton::Left, move |_, window, cx| {
                            let changed = up_out_ptr.update(cx, |s, _| {
                                let changed = s.pressed;
                                s.pressed = false;
                                changed
                            });
                            if changed {
                                window.refresh();
                            }
                        })
                        .on_click(move |_, window, cx| {
                            cx.stop_propagation();
                            activate_click(window, cx);
                        })
                        .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                            activate_a11y(window, cx);
                        })
                        .on_key_down(move |event: &KeyDownEvent, window, cx| {
                            if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                                cx.stop_propagation();
                                activate_key(window, cx);
                            }
                        });
                }

                let leading = div()
                    .w(px(16.0))
                    .h(px(16.0))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .children(checked.then(|| Icon::new(IconName::Checkmark).size(px(14.0))));

                row = row.child(leading).child(
                    text_style(div().flex_1().min_w_0(), TypeRole::Body, window, cx)
                        .child(item.label),
                );
                if let Some(shortcut) = item.accelerator {
                    row = row.child(
                        text_style(div().flex_shrink_0(), TypeRole::Caption, window, cx)
                            .text_color(if disabled { disabled_fg } else { secondary_fg })
                            .child(shortcut),
                    );
                }
                row = row.child(focus_visual_overlay(
                    focus_handle,
                    item_corners,
                    focus_visual,
                    disabled,
                ));
                rows.push(row.a11y_disabled(disabled).into_any_element());
            }
            MenuFlyoutEntry::Radio(item) => {
                let focus_handle = maybe_handle.expect("focus handle for radio item");
                let disabled = item.disabled;
                let selected = item.selected;
                let a11y_label = item
                    .accessibility_label
                    .unwrap_or_else(|| item.label.clone());
                let on_select = item.on_select;
                let dismiss = dismiss_all.clone();
                let activate: MenuClickCallback = Rc::new(move |window, cx| {
                    if !disabled {
                        if let Some(cb) = on_select.as_ref() {
                            cb(window, cx);
                        }
                        dismiss(window, cx);
                    }
                });
                let activate_click = activate.clone();
                let activate_key = activate.clone();
                let activate_a11y = activate;
                let nav_hover = nav_state.clone();
                let dot_color = if disabled { disabled_fg } else { fg };
                let pointer_state = PointerState::use_state(&item.id, window, cx);
                let (hovered, pressed) = PointerState::snapshot(&pointer_state, disabled, cx);
                let motion_spec = if disabled {
                    MotionSpec::Instant
                } else {
                    faster_motion_spec(theme)
                };
                let hover_t = animate(
                    ElementId::NamedChild(item.id.clone().into(), "hover-mix".into()),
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
                    ElementId::NamedChild(item.id.clone().into(), "press-mix".into()),
                    if !disabled && pressed { 1.0 } else { 0.0 },
                    motion_spec,
                    window,
                    cx,
                );
                let row_bg = if disabled {
                    transparent_black()
                } else {
                    lerp_hsla(
                        lerp_hsla(transparent_black(), hover_bg, hover_t),
                        pressed_bg,
                        press_t,
                    )
                };

                let mut row = div()
                    .id(item.id)
                    .test_support()
                    .relative()
                    .role(Role::MenuItemRadio)
                    .aria_label(a11y_label)
                    .aria_toggled(if selected {
                        Toggled::True
                    } else {
                        Toggled::False
                    })
                    .track_focus(&focus_handle)
                    .h(item_height)
                    .w_full()
                    .px(px(11.0))
                    .rounded(item_radius)
                    .bg(row_bg)
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .text_color(if disabled { disabled_fg } else { fg });

                if is_rtl {
                    row = row.flex_row_reverse();
                } else {
                    row = row.flex_row_dir(cx);
                }
                if let Some(a11y_id) = item.accessibility_id {
                    row = row.accessibility_id(a11y_id);
                }
                if let Some(shortcut) = item.accelerator.as_ref() {
                    row = row.aria_keyshortcuts(shortcut.clone());
                }
                if !disabled {
                    let hover_ptr = pointer_state.clone();
                    let down_ptr = pointer_state.clone();
                    let up_ptr = pointer_state.clone();
                    let up_out_ptr = pointer_state;
                    row = row
                        .on_hover(move |hovered, window, cx| {
                            let changed = hover_ptr.update(cx, |s, _| {
                                let changed = s.hovered != *hovered || (!*hovered && s.pressed);
                                s.hovered = *hovered;
                                if !*hovered {
                                    s.pressed = false;
                                }
                                changed
                            });
                            if changed {
                                window.refresh();
                            }
                            if *hovered {
                                nav_hover.update(cx, |state, cx| {
                                    if state.truncate(depth, cx) {
                                        cx.notify();
                                    }
                                });
                            }
                        })
                        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                            let changed = down_ptr.update(cx, |s, _| {
                                let changed = !s.pressed;
                                s.pressed = true;
                                changed
                            });
                            if changed {
                                window.refresh();
                            }
                        })
                        .on_mouse_up(MouseButton::Left, move |_, window, cx| {
                            let changed = up_ptr.update(cx, |s, _| {
                                let changed = s.pressed;
                                s.pressed = false;
                                changed
                            });
                            if changed {
                                window.refresh();
                            }
                        })
                        .on_mouse_up_out(MouseButton::Left, move |_, window, cx| {
                            let changed = up_out_ptr.update(cx, |s, _| {
                                let changed = s.pressed;
                                s.pressed = false;
                                changed
                            });
                            if changed {
                                window.refresh();
                            }
                        })
                        .on_click(move |_, window, cx| {
                            cx.stop_propagation();
                            activate_click(window, cx);
                        })
                        .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                            activate_a11y(window, cx);
                        })
                        .on_key_down(move |event: &KeyDownEvent, window, cx| {
                            if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                                cx.stop_propagation();
                                activate_key(window, cx);
                            }
                        });
                }

                let leading = div()
                    .w(px(16.0))
                    .h(px(16.0))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .children(selected.then(|| div().size(px(6.0)).rounded(px(3.0)).bg(dot_color)));

                row = row.child(leading).child(
                    text_style(div().flex_1().min_w_0(), TypeRole::Body, window, cx)
                        .child(item.label),
                );
                if let Some(shortcut) = item.accelerator {
                    row = row.child(
                        text_style(div().flex_shrink_0(), TypeRole::Caption, window, cx)
                            .text_color(if disabled { disabled_fg } else { secondary_fg })
                            .child(shortcut),
                    );
                }
                row = row.child(focus_visual_overlay(
                    focus_handle,
                    item_corners,
                    focus_visual,
                    disabled,
                ));
                rows.push(row.a11y_disabled(disabled).into_any_element());
            }
            MenuFlyoutEntry::SubItem(sub) => {
                let focus_handle = maybe_handle.expect("focus handle for subitem");
                let disabled = sub.disabled;
                let sub_id = sub.id.clone();
                let is_sub_open = !disabled && open_submenu_at_depth.as_ref() == Some(&sub_id);
                let a11y_label = sub.accessibility_label.unwrap_or_else(|| sub.label.clone());
                let submenu_label = SharedString::from(format!("{} submenu", sub.label));
                let submenu_a11y_id = sub
                    .accessibility_id
                    .as_ref()
                    .map(|id| SharedString::from(format!("{id}.submenu")));

                let nav_open_click = nav_state.clone();
                let nav_open_hover = nav_state.clone();
                let nav_open_key = nav_state.clone();
                let nav_open_a11y = nav_state.clone();
                let nav_expand_a11y = nav_state.clone();
                let nav_collapse_a11y = nav_state.clone();
                let sub_id_click = sub_id.clone();
                let sub_id_hover = sub_id.clone();
                let sub_id_key = sub_id.clone();
                let sub_id_a11y = sub_id.clone();
                let sub_id_expand = sub_id.clone();

                let pointer_state = PointerState::use_state(&sub.id, window, cx);
                let (hovered, pressed) = PointerState::snapshot(&pointer_state, disabled, cx);
                let motion_spec = if disabled {
                    MotionSpec::Instant
                } else {
                    faster_motion_spec(theme)
                };
                let hover_t = animate(
                    ElementId::NamedChild(sub.id.clone().into(), "hover-mix".into()),
                    if !disabled && (hovered || pressed || is_sub_open) {
                        1.0
                    } else {
                        0.0
                    },
                    motion_spec,
                    window,
                    cx,
                );
                let press_t = animate(
                    ElementId::NamedChild(sub.id.clone().into(), "press-mix".into()),
                    if !disabled && pressed { 1.0 } else { 0.0 },
                    motion_spec,
                    window,
                    cx,
                );
                let row_bg = if disabled {
                    transparent_black()
                } else {
                    lerp_hsla(
                        lerp_hsla(transparent_black(), hover_bg, hover_t),
                        pressed_bg,
                        press_t,
                    )
                };

                let mut trigger_row = div()
                    .id(sub.id.clone())
                    .test_support()
                    .relative()
                    .role(Role::MenuItem)
                    .aria_label(a11y_label)
                    .aria_expanded(is_sub_open)
                    .track_focus(&focus_handle)
                    .h(item_height)
                    .w_full()
                    .px(px(11.0))
                    .rounded(item_radius)
                    .bg(row_bg)
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .text_color(if disabled { disabled_fg } else { fg });

                if is_rtl {
                    trigger_row = trigger_row.flex_row_reverse();
                } else {
                    trigger_row = trigger_row.flex_row_dir(cx);
                }
                if let Some(a11y_id) = sub.accessibility_id {
                    trigger_row = trigger_row.accessibility_id(a11y_id);
                }
                if !disabled {
                    let hover_ptr = pointer_state.clone();
                    let down_ptr = pointer_state.clone();
                    let up_ptr = pointer_state.clone();
                    let up_out_ptr = pointer_state;
                    trigger_row = trigger_row
                        .on_hover(move |hovered, window, cx| {
                            let changed = hover_ptr.update(cx, |s, _| {
                                let changed = s.hovered != *hovered || (!*hovered && s.pressed);
                                s.hovered = *hovered;
                                if !*hovered {
                                    s.pressed = false;
                                }
                                changed
                            });
                            if changed {
                                window.refresh();
                            }
                            if *hovered {
                                nav_open_hover.update(cx, |state, cx| {
                                    if state.open_at(depth, sub_id_hover.clone(), cx) {
                                        cx.notify();
                                    }
                                });
                            }
                        })
                        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                            let changed = down_ptr.update(cx, |s, _| {
                                let changed = !s.pressed;
                                s.pressed = true;
                                changed
                            });
                            if changed {
                                window.refresh();
                            }
                        })
                        .on_mouse_up(MouseButton::Left, move |_, window, cx| {
                            let changed = up_ptr.update(cx, |s, _| {
                                let changed = s.pressed;
                                s.pressed = false;
                                changed
                            });
                            if changed {
                                window.refresh();
                            }
                        })
                        .on_mouse_up_out(MouseButton::Left, move |_, window, cx| {
                            let changed = up_out_ptr.update(cx, |s, _| {
                                let changed = s.pressed;
                                s.pressed = false;
                                changed
                            });
                            if changed {
                                window.refresh();
                            }
                        })
                        .on_click(move |_, _, cx| {
                            cx.stop_propagation();
                            nav_open_click.update(cx, |state, cx| {
                                if state.open_at(depth, sub_id_click.clone(), cx) {
                                    cx.notify();
                                }
                            });
                        })
                        .on_a11y_action(AccessibleAction::Click, move |_, _, cx| {
                            nav_open_a11y.update(cx, |state, cx| {
                                if state.open_at(depth, sub_id_a11y.clone(), cx) {
                                    cx.notify();
                                }
                            });
                        })
                        .on_a11y_action(AccessibleAction::Expand, move |_, _, cx| {
                            nav_expand_a11y.update(cx, |state, cx| {
                                if state.open_at(depth, sub_id_expand.clone(), cx) {
                                    cx.notify();
                                }
                            });
                        })
                        .on_a11y_action(AccessibleAction::Collapse, move |_, _, cx| {
                            nav_collapse_a11y.update(cx, |state, cx| {
                                if state.truncate(depth, cx) {
                                    cx.notify();
                                }
                            });
                        })
                        .on_key_down(move |event: &KeyDownEvent, _, cx| {
                            let open_key = if is_rtl { "left" } else { "right" };
                            let key = event.keystroke.key.as_str();
                            if key == open_key || matches!(key, "enter" | "space") {
                                cx.stop_propagation();
                                nav_open_key.update(cx, |state, cx| {
                                    if state.open_at(depth, sub_id_key.clone(), cx) {
                                        cx.notify();
                                    }
                                });
                            }
                        });
                }

                if has_leading_column {
                    let leading = div()
                        .w(px(16.0))
                        .h(px(16.0))
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .children(sub.icon.map(|icon| Icon::new(icon).size(px(16.0))));
                    trigger_row = trigger_row.child(leading);
                }

                trigger_row = trigger_row
                    .child(
                        text_style(div().flex_1().min_w_0(), TypeRole::Body, window, cx)
                            .child(sub.label),
                    )
                    .child(
                        Icon::new(IconName::ChevronRight)
                            .size(px(12.0))
                            .color(if disabled { disabled_fg } else { secondary_fg }),
                    )
                    .child(focus_visual_overlay(
                        focus_handle.clone(),
                        item_corners,
                        focus_visual,
                        disabled,
                    ));

                let sub_tag = SharedString::from(format!("sub-{sub_id:?}"));
                let mut popup = Popup::new(
                    (ElementId::from((menu_id.clone(), sub_tag.clone())), "popup"),
                    trigger_row.a11y_disabled(disabled),
                )
                .anchor(resolve_popup_anchor(Anchor::LeftCenter, theme, cx))
                .offset(px(2.0));

                if is_sub_open {
                    let sub_panel = render_menu_list(
                        (
                            ElementId::from((menu_id.clone(), sub_tag.clone())),
                            "submenu",
                        )
                            .into(),
                        submenu_label,
                        submenu_a11y_id,
                        sub.items,
                        depth + 1,
                        min_width,
                        nav_state.clone(),
                        Some(focus_handle),
                        dismiss_all.clone(),
                        theme,
                        window,
                        cx,
                    );
                    let animated_sub = with_popup_transition(
                        (
                            ElementId::from((menu_id.clone(), sub_tag)),
                            "submenu-transition",
                        ),
                        PopupThemeTransition::from_placement(TooltipPlacement::End),
                        sub_panel,
                    );
                    popup = popup.content(ThemeScope::inherit(animated_sub, window, cx));
                }

                rows.push(popup.into_any_element());
            }
        }
    }

    let direction = theme.layout.direction;
    let nav_keys = nav_state.clone();
    let dismiss_on_escape = dismiss_all.clone();

    let menu_focus = (depth == 0).then(|| nav_state.read(cx).menu_focus.clone());
    let mut panel = MaterialSurface::flyout(
        div()
            .id(menu_id)
            .test_support()
            .role(Role::Menu)
            .aria_label(menu_label),
        theme,
        window,
    )
    .min_w(min_width)
    .p(px(4.0))
    .flex()
    .flex_col()
    .gap(px(2.0));
    if let Some(focus) = menu_focus {
        panel = panel.track_focus(&focus);
    }
    panel = panel
        .on_key_down(move |event: &KeyDownEvent, window, cx| {
            let key = event.keystroke.key.as_str();
            let close_sub_key = if direction == Direction::Rtl {
                "right"
            } else {
                "left"
            };
            let open_sub_key = if direction == Direction::Rtl {
                "left"
            } else {
                "right"
            };

            if matches!(key, "up" | "down" | "home" | "end") {
                let pairs: Vec<(&FocusHandle, bool)> = focus_entries
                    .iter()
                    .map(|(h, enabled, _)| (h, *enabled))
                    .collect();
                if move_roving_focus(&pairs, key, Axis::Vertical, direction, window, cx).is_some() {
                    cx.stop_propagation();
                }
                return;
            }

            if key == open_sub_key
                && let Some((_, true, Some(sub_id))) =
                    focus_entries.iter().find(|(h, _, _)| h.is_focused(window))
            {
                cx.stop_propagation();
                let sub_id = sub_id.clone();
                nav_keys.update(cx, |state, cx| {
                    if state.open_at(depth, sub_id, cx) {
                        cx.notify();
                    }
                });
                return;
            }

            if (key == close_sub_key || key == "escape") && depth > 0 {
                cx.stop_propagation();
                nav_keys.update(cx, |state, cx| {
                    if state.truncate(depth.saturating_sub(1), cx) {
                        cx.notify();
                    }
                });
                if let Some(parent_focus) = parent_focus_to_restore.as_ref() {
                    parent_focus.focus(window, cx);
                }
                return;
            }

            if key == "escape" {
                cx.stop_propagation();
                nav_keys.update(cx, |state, cx| {
                    state.clear();
                    cx.notify();
                });
                dismiss_on_escape(window, cx);
            }
        })
        .children(rows);

    if let Some(a11y_id) = menu_a11y_id {
        panel = panel.accessibility_id(a11y_id);
    }

    panel.into_any_element()
}

impl RenderOnce for MenuFlyout {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = (*current_winui_theme(window, cx)).clone();
        let strings = (*current_winui_strings(window, cx)).clone();
        let Some(trigger) = self.trigger else {
            return div().id(self.id).into_any_element();
        };

        let noop_open: OpenChangeCallback = Rc::new(|_, _, _| {});
        if self.disabled {
            return div()
                .id(self.id)
                .test_support()
                .child(trigger(false, noop_open, window, cx))
                .a11y_disabled(true)
                .into_any_element();
        }

        let nav_state = window.use_keyed_state((self.id.clone(), "menu-nav"), cx, |_, cx| {
            MenuNavState::new(cx)
        });
        let open_state =
            window.use_keyed_state((self.id.clone(), "winui-menu-open"), cx, |_, _| {
                self.default_open
            });
        let controlled_open = self.open;
        let effective_open = controlled_open.unwrap_or_else(|| *open_state.read(cx));

        let popup_owner = ElementId::NamedChild(self.id.clone().into(), "transient-popup".into());
        let dismiss_self: crate::popup_scope::PopupDismissCallback = Rc::new({
            let open_state = open_state.clone();
            let nav_clear = nav_state.clone();
            let on_open_change = self.on_open_change.clone();
            let popup_owner = popup_owner.clone();
            move |window, cx| {
                crate::popup_scope::clear_active_transient_popup(&popup_owner, window, cx);
                nav_clear.update(cx, |state, _| state.clear());
                let was_open = controlled_open.unwrap_or_else(|| *open_state.read(cx));
                if controlled_open.is_none() {
                    open_state.update(cx, |open, _| *open = false);
                }
                if was_open && let Some(cb) = &on_open_change {
                    cb(false, window, cx);
                }
                window.refresh();
            }
        });
        crate::popup_scope::sync_active_transient_popup(
            popup_owner.clone(),
            effective_open,
            dismiss_self.clone(),
            window,
            cx,
        );

        let set_open: OpenChangeCallback = Rc::new({
            let open_state = open_state.clone();
            let nav_clear = nav_state.clone();
            let on_open_change = self.on_open_change;
            let popup_owner = popup_owner.clone();
            let dismiss_self = dismiss_self.clone();
            move |next_open, window, cx| {
                if next_open {
                    crate::popup_scope::register_active_transient_popup(
                        popup_owner.clone(),
                        dismiss_self.clone(),
                        window,
                        cx,
                    );
                } else {
                    crate::popup_scope::clear_active_transient_popup(&popup_owner, window, cx);
                    nav_clear.update(cx, |state, _| state.clear());
                }
                if controlled_open.is_none() {
                    open_state.update(cx, |open, _| *open = next_open);
                }
                if let Some(cb) = &on_open_change {
                    cb(next_open, window, cx);
                }
                window.refresh();
            }
        });

        let menu_focus = nav_state.read(cx).menu_focus.clone();
        let anchor = resolve_popup_anchor(self.placement.to_anchor(), &theme, cx);
        let menu_id: ElementId = (self.id.clone(), "menu").into();
        let popup_transition_id: ElementId = (self.id.clone(), "popup-transition").into();
        let popup_transition =
            PopupThemeTransition::from_placement(flyout_to_tooltip_placement(self.placement));
        let menu_label = self
            .accessibility_label
            .unwrap_or_else(|| SharedString::from("Menu"));
        let menu_a11y_id = self.accessibility_id;
        let min_width = self.min_width;
        let entries = self.entries;

        let trigger_set_open = set_open.clone();
        let popover_set_open = set_open;
        let popover = Popover::new(self.id)
            .anchor(anchor)
            .offset(self.offset)
            .open(effective_open)
            .overlay_closable(true)
            .track_focus(&menu_focus)
            .trigger_with(move |is_open, window, cx| {
                let scope_open = trigger_set_open.clone();
                let child = trigger(is_open, trigger_set_open, window, cx);
                crate::popup_scope::FlyoutTriggerScope::new(is_open, scope_open, child)
                    .into_any_element()
            })
            .on_open_change(move |open, window, cx| {
                popover_set_open(*open, window, cx);
            });

        popover
            .content(
                move |state: &mut PopoverState,
                      window: &mut Window,
                      cx: &mut gpui::Context<PopoverState>| {
                    let popover_entity = cx.entity().downgrade();
                    let nav_dismiss = nav_state.clone();
                    let dismiss_all: MenuClickCallback = Rc::new(move |window, cx| {
                        nav_dismiss.update(cx, |s, _| s.clear());
                        let _ = popover_entity.update(cx, |pop, cx| pop.dismiss(window, cx));
                    });
                    let _ = state;
                    let menu = render_menu_list(
                        menu_id,
                        menu_label,
                        menu_a11y_id,
                        entries,
                        0,
                        min_width,
                        nav_state,
                        None,
                        dismiss_all,
                        &theme,
                        window,
                        cx,
                    );
                    let animated =
                        with_popup_transition(popup_transition_id, popup_transition, menu);
                    ThemeScope::new(animated)
                        .theme(theme.clone())
                        .strings(strings.clone())
                },
            )
            .into_any_element()
    }
}
