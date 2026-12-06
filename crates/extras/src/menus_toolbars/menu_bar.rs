//! WinUI 3 `MenuBar` with top-level `MenuBarItem` triggers, cascading Acrylic menu popovers,
//! hover-switching while open, and Left/Right/Up/Down/Escape keyboard navigation.

use std::rc::Rc;

use gpui::{
    AccessibleAction, Anchor, AnyElement, App, Axis, Bounds, ElementId, FocusHandle,
    InteractiveElement, IntoElement, KeyDownEvent, ParentElement, Pixels, RenderOnce, Role,
    SharedString, StatefulInteractiveElement, Styled, Toggled, Window, canvas, div, px,
};
use gpui_base::{Popup, TestSupportExt as _};
use gpui_winui_components::display::{Icon, TextBlock};
use gpui_winui_foundation::{
    A11yDisabledExt as _, ColorRole, Density, Direction, ThemeScope, TypeRole, WinUiTheme,
    current_winui_theme, logical_anchor, move_roving_focus, resolve_color_role,
};
use gpui_winui_icons::IconName;

use crate::support::{
    PointerState, animated_hsla, apply_a11y, attach_press_tracking, fluent_menu_surface,
    focus_visual_overlay, is_activation_key, is_keyboard_focused, row_for_direction,
};

type ActionHandler = Rc<dyn Fn(&(), &mut Window, &mut App)>;
type OpenMenuHandler = Rc<dyn Fn(&Option<SharedString>, &mut Window, &mut App)>;
type ActivateHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
type WindowCallback = Rc<dyn Fn(&mut Window, &mut App)>;
type MenuIdSetter = Rc<dyn Fn(Option<SharedString>, &mut Window, &mut App)>;
type BoundsReporter = Rc<dyn Fn(Bounds<Pixels>, &mut App)>;

/// Actionable entry inside a [`MenuBar`] popover menu.
#[derive(Clone)]
pub struct MenuBarAction {
    /// Stable identifier reported in [`MenuBar::on_item_activate`].
    pub id: SharedString,
    /// Visible menu item label.
    pub label: SharedString,
    /// Optional leading Fluent icon.
    pub icon: Option<IconName>,
    /// Optional trailing keyboard accelerator hint (e.g. `"Ctrl+S"`).
    pub shortcut: Option<SharedString>,
    /// Optional toggle checkmark state.
    pub checked: Option<bool>,
    /// Disables activation of this menu item.
    pub disabled: bool,
    /// Optional accessible label override.
    pub accessibility_label: Option<SharedString>,
    /// Optional Windows UIA `AutomationId`.
    pub accessibility_id: Option<SharedString>,
    on_click: Option<ActionHandler>,
}

impl MenuBarAction {
    /// Creates a new enabled [`MenuBarAction`].
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            shortcut: None,
            checked: None,
            disabled: false,
            accessibility_label: None,
            accessibility_id: None,
            on_click: None,
        }
    }

    /// Sets a leading Fluent icon.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Sets a trailing keyboard shortcut label (e.g. `"Ctrl+O"`).
    pub fn shortcut(mut self, shortcut: impl Into<SharedString>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    /// Marks this item as a checkable menu item with controlled `checked` state.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    /// Disables this menu item.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Overrides the accessible label exposed to Windows UIA.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` for this menu item.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Registers a per-item activation callback.
    pub fn on_click(mut self, callback: impl Fn(&(), &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(callback));
        self
    }
}

/// Nested cascading submenu inside a [`MenuBar`] popover.
#[derive(Clone)]
pub struct MenuBarSubMenu {
    /// Stable identifier for this submenu.
    pub id: SharedString,
    /// Visible submenu trigger label.
    pub label: SharedString,
    /// Optional leading Fluent icon.
    pub icon: Option<IconName>,
    /// Disables opening this submenu.
    pub disabled: bool,
    /// Child entries shown in the cascading flyout.
    pub items: Vec<MenuBarEntry>,
    /// Optional accessible label override.
    pub accessibility_label: Option<SharedString>,
    /// Optional Windows UIA `AutomationId`.
    pub accessibility_id: Option<SharedString>,
}

impl MenuBarSubMenu {
    /// Creates a new [`MenuBarSubMenu`].
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            disabled: false,
            items: Vec::new(),
            accessibility_label: None,
            accessibility_id: None,
        }
    }

    /// Sets a leading Fluent icon.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Disables this submenu trigger.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Appends a child [`MenuBarEntry`].
    pub fn entry(mut self, entry: MenuBarEntry) -> Self {
        self.items.push(entry);
        self
    }

    /// Appends multiple child [`MenuBarEntry`] items.
    pub fn entries(mut self, entries: impl IntoIterator<Item = MenuBarEntry>) -> Self {
        self.items.extend(entries);
        self
    }

    /// Overrides the accessible label.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId`.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }
}

/// Entry inside a [`MenuBarItem`] dropdown or [`MenuBarSubMenu`].
#[derive(Clone)]
pub enum MenuBarEntry {
    /// Clickable or checkable menu action.
    Action(MenuBarAction),
    /// Horizontal hairline menu separator.
    Separator,
    /// Cascading submenu.
    SubMenu(MenuBarSubMenu),
}

impl MenuBarEntry {
    /// Shorthand for [`MenuBarEntry::Action`].
    pub fn action(action: MenuBarAction) -> Self {
        Self::Action(action)
    }

    /// Shorthand for [`MenuBarEntry::Separator`].
    pub fn separator() -> Self {
        Self::Separator
    }

    /// Shorthand for [`MenuBarEntry::SubMenu`].
    pub fn sub_menu(sub: MenuBarSubMenu) -> Self {
        Self::SubMenu(sub)
    }
}

/// One top-level trigger in a [`MenuBar`] (e.g., `File`, `Edit`, `View`).
#[derive(Clone)]
pub struct MenuBarItem {
    /// Stable unique menu identifier.
    pub id: SharedString,
    /// Visible top-level bar title.
    pub title: SharedString,
    /// Disables opening this top-level menu.
    pub disabled: bool,
    /// Menu entries displayed when open.
    pub items: Vec<MenuBarEntry>,
    /// Optional accessible label override.
    pub accessibility_label: Option<SharedString>,
    /// Optional Windows UIA `AutomationId`.
    pub accessibility_id: Option<SharedString>,
}

impl MenuBarItem {
    /// Creates a new [`MenuBarItem`].
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            disabled: false,
            items: Vec::new(),
            accessibility_label: None,
            accessibility_id: None,
        }
    }

    /// Disables this top-level menu item.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Appends a [`MenuBarEntry`].
    pub fn entry(mut self, entry: MenuBarEntry) -> Self {
        self.items.push(entry);
        self
    }

    /// Appends multiple [`MenuBarEntry`] items.
    pub fn entries(mut self, entries: impl IntoIterator<Item = MenuBarEntry>) -> Self {
        self.items.extend(entries);
        self
    }

    /// Overrides the accessible label for the top-level menu button.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` for the top-level menu button.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }
}

#[derive(Default)]
struct MenuBarInternalState {
    open_menu_id: Option<SharedString>,
    open_submenu_id: Option<SharedString>,
    submenu_bounds: Option<Bounds<Pixels>>,
    trigger_handles: Vec<FocusHandle>,
}

/// WinUI 3 horizontal `MenuBar` with cascading Acrylic menu popovers, hover-switch while open,
/// and Left/Right/Up/Down/Escape keyboard navigation.
#[derive(IntoElement)]
pub struct MenuBar {
    id: ElementId,
    items: Vec<MenuBarItem>,
    open_menu_id: Option<Option<SharedString>>,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    on_open_change: Option<OpenMenuHandler>,
    on_item_activate: Option<ActivateHandler>,
}

impl MenuBar {
    /// Creates a new [`MenuBar`].
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            open_menu_id: None,
            disabled: false,
            accessibility_label: None,
            accessibility_id: None,
            on_open_change: None,
            on_item_activate: None,
        }
    }

    /// Appends a top-level [`MenuBarItem`].
    pub fn item(mut self, item: MenuBarItem) -> Self {
        self.items.push(item);
        self
    }

    /// Appends multiple top-level [`MenuBarItem`]s.
    pub fn items(mut self, items: impl IntoIterator<Item = MenuBarItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Sets controlled open menu state (`Some(menu_id)` to open, `None` to close).
    /// When omitted, [`MenuBar`] manages open state internally.
    pub fn open_menu_id(mut self, id: Option<impl Into<SharedString>>) -> Self {
        self.open_menu_id = Some(id.map(Into::into));
        self
    }

    /// Disables all menus in the bar.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the accessible label for the menu bar.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` for the menu bar.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Registers a callback invoked when the open top-level menu changes.
    pub fn on_open_change(
        mut self,
        callback: impl Fn(&Option<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(callback));
        self
    }

    /// Registers a callback invoked whenever any menu action is activated.
    pub fn on_item_activate(
        mut self,
        callback: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_item_activate = Some(Rc::new(callback));
        self
    }
}

#[allow(clippy::too_many_arguments)]
fn render_menu_entries(
    menu_prefix: &str,
    a11y_prefix: &str,
    menu_title: &str,
    entries: &[MenuBarEntry],
    open_submenu_id: Option<&SharedString>,
    theme: &WinUiTheme,
    direction: Direction,
    close_all: WindowCallback,
    set_submenu: MenuIdSetter,
    on_submenu_bounds: Option<BoundsReporter>,
    on_item_activate: Option<ActivateHandler>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let divider = resolve_color_role(ColorRole::DividerStrokeDefault, theme);
    let hover_bg = resolve_color_role(ColorRole::SubtleFillSecondary, theme);
    let active_bg = resolve_color_role(ColorRole::SubtleFillTertiary, theme);
    let row_h = px(if theme.layout.density == Density::Compact {
        28.0
    } else {
        32.0
    });

    // Collect focus handles for interactive entries in this menu list
    let interactive_count = entries
        .iter()
        .filter(|e| !matches!(e, MenuBarEntry::Separator))
        .count();
    let handles_entity = window.use_keyed_state(
        ElementId::Name(format!("{menu_prefix}-item-handles").into()),
        cx,
        |_, _| Vec::<FocusHandle>::new(),
    );
    handles_entity.update(cx, |handles, cx| {
        while handles.len() < interactive_count {
            handles.push(cx.focus_handle());
        }
        handles.truncate(interactive_count);
    });
    let item_handles = handles_entity.read(cx).clone();
    let item_enabled: Vec<bool> = entries
        .iter()
        .filter_map(|e| match e {
            MenuBarEntry::Action(a) => Some(!a.disabled),
            MenuBarEntry::SubMenu(s) => Some(!s.disabled),
            MenuBarEntry::Separator => None,
        })
        .collect();

    let mut list = apply_a11y(
        div()
            .id(ElementId::Name(format!("{menu_prefix}-menu").into()))
            .test_support(),
        Role::Menu,
        // Name the popup menu after its visible title (e.g. "File menu") instead of leaking the
        // internal GPUI element-id prefix (e.g. "story-menubar-file menu").
        Some(SharedString::from(format!("{menu_title} menu"))),
        None,
        Some(SharedString::from(format!("{a11y_prefix}.menu"))),
    )
    .min_w(px(188.0))
    .flex()
    .flex_col()
    .gap(px(2.0));

    list = fluent_menu_surface(list, theme, window);

    let mut handle_ix = 0usize;
    for (entry_ix, entry) in entries.iter().enumerate() {
        match entry {
            MenuBarEntry::Separator => {
                list = list.child(
                    div()
                        .id(ElementId::Name(
                            format!("{menu_prefix}-sep-{entry_ix}").into(),
                        ))
                        .w_full()
                        .h(px(1.0))
                        .my(px(3.0))
                        .bg(divider),
                );
            }
            MenuBarEntry::Action(action) => {
                let handle = item_handles[handle_ix].clone();
                handle_ix += 1;
                let disabled = action.disabled;
                let focus_visible = !disabled && is_keyboard_focused(&handle, window);
                let fg_role = if disabled {
                    ColorRole::TextFillDisabled
                } else {
                    ColorRole::TextFillPrimary
                };
                let label = action
                    .accessibility_label
                    .clone()
                    .unwrap_or_else(|| action.label.clone());
                let a11y_id = action
                    .accessibility_id
                    .clone()
                    .unwrap_or_else(|| SharedString::from(format!("{a11y_prefix}.{}", action.id)));

                let row_id = ElementId::Name(format!("{menu_prefix}-act-{}", action.id).into());
                let row_pointer = PointerState::use_state(&row_id, window, cx);
                let (hovered, pressed) = PointerState::snapshot(&row_pointer, disabled, cx);
                let row_bg = animated_hsla(
                    &row_id,
                    gpui::transparent_black(),
                    hover_bg,
                    active_bg,
                    gpui::transparent_black(),
                    hovered,
                    pressed,
                    disabled,
                    theme,
                    window,
                    cx,
                );

                let mut row = apply_a11y(
                    div().id(row_id).test_support(),
                    Role::MenuItem,
                    Some(label),
                    None,
                    Some(a11y_id),
                )
                .relative()
                .w_full()
                .h(row_h)
                .px(px(10.0))
                .rounded(px(4.0))
                .bg(row_bg)
                .items_center()
                .justify_between()
                .gap(px(12.0));

                if let Some(checked) = action.checked {
                    row = row.aria_toggled(if checked {
                        Toggled::True
                    } else {
                        Toggled::False
                    });
                }
                if let Some(shortcut) = &action.shortcut {
                    row = row.aria_keyshortcuts(shortcut.clone());
                }

                row = row_for_direction(row, direction);

                let mut leading = row_for_direction(div().items_center().gap(px(8.0)), direction);
                if let Some(checked) = action.checked {
                    leading = leading.child(if checked {
                        Icon::new(IconName::Checkmark)
                            .size(px(14.0))
                            .color_spec(fg_role)
                            .into_any_element()
                    } else {
                        div().size(px(14.0)).into_any_element()
                    });
                } else if let Some(icon) = action.icon {
                    leading = leading.child(Icon::new(icon).size(px(14.0)).color_spec(fg_role));
                }
                leading = leading.child(
                    TextBlock::new(action.label.clone())
                        .type_role(TypeRole::Body)
                        .color(fg_role),
                );
                row = row.child(leading);

                if let Some(shortcut) = &action.shortcut {
                    row = row.child(
                        TextBlock::new(shortcut.clone())
                            .type_role(TypeRole::Caption)
                            .color(if disabled {
                                ColorRole::TextFillDisabled
                            } else {
                                ColorRole::TextFillSecondary
                            }),
                    );
                }

                if !disabled {
                    let act_id = action.id.clone();
                    let per_item = action.on_click.clone();
                    let on_activate = on_item_activate.clone();
                    let close = close_all.clone();
                    let trigger_action = Rc::new(move |window: &mut Window, cx: &mut App| {
                        if let Some(cb) = per_item.as_ref() {
                            cb(&(), window, cx);
                        }
                        if let Some(cb) = on_activate.as_ref() {
                            cb(&act_id, window, cx);
                        }
                        close(window, cx);
                    });
                    let trigger_click = trigger_action.clone();
                    let trigger_a11y = trigger_action.clone();
                    let close_esc = close_all.clone();
                    let handles = item_handles.clone();
                    let enabled_list = item_enabled.clone();
                    let clear_sub = on_submenu_bounds.is_some().then(|| set_submenu.clone());

                    let hover_pointer = row_pointer.clone();
                    row = attach_press_tracking(row, row_pointer, false)
                        .track_focus(&handle)
                        .on_hover(move |hovered, window, cx| {
                            PointerState::set_hovered(&hover_pointer, *hovered, window, cx);
                            if *hovered && let Some(clear_sub) = clear_sub.as_ref() {
                                clear_sub(None, window, cx);
                            }
                        })
                        .on_click(move |_, window, cx| {
                            cx.stop_propagation();
                            trigger_click(window, cx);
                        })
                        .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                            trigger_a11y(window, cx);
                        })
                        .on_key_down(move |event: &KeyDownEvent, window, cx| {
                            let key = event.keystroke.key.as_str();
                            if key == "escape" {
                                close_esc(window, cx);
                                cx.stop_propagation();
                                return;
                            }
                            if is_activation_key(key) {
                                trigger_action(window, cx);
                                cx.stop_propagation();
                                return;
                            }
                            let pairs: Vec<(&FocusHandle, bool)> =
                                handles.iter().zip(enabled_list.iter().copied()).collect();
                            if move_roving_focus(&pairs, key, Axis::Vertical, direction, window, cx)
                                .is_some()
                            {
                                cx.stop_propagation();
                            }
                        });
                }

                if let Some(overlay) = focus_visual_overlay(focus_visible, px(4.0), theme) {
                    row = row.child(overlay);
                }

                list = list.child(row.a11y_disabled(disabled));
            }
            MenuBarEntry::SubMenu(sub) => {
                let handle = item_handles[handle_ix].clone();
                handle_ix += 1;
                let disabled = sub.disabled;
                let is_sub_open = open_submenu_id.is_some_and(|id| id == &sub.id);
                let focus_visible = !disabled && is_keyboard_focused(&handle, window);
                let fg_role = if disabled {
                    ColorRole::TextFillDisabled
                } else {
                    ColorRole::TextFillPrimary
                };
                let label = sub
                    .accessibility_label
                    .clone()
                    .unwrap_or_else(|| sub.label.clone());
                let a11y_id = sub
                    .accessibility_id
                    .clone()
                    .unwrap_or_else(|| SharedString::from(format!("{a11y_prefix}.{}", sub.id)));

                let sub_row_id = ElementId::Name(format!("{menu_prefix}-sub-{}", sub.id).into());
                let sub_pointer = PointerState::use_state(&sub_row_id, window, cx);
                let (hovered, pressed) = PointerState::snapshot(&sub_pointer, disabled, cx);
                let sub_bg = animated_hsla(
                    &sub_row_id,
                    if is_sub_open {
                        hover_bg
                    } else {
                        gpui::transparent_black()
                    },
                    hover_bg,
                    active_bg,
                    gpui::transparent_black(),
                    hovered,
                    pressed,
                    disabled,
                    theme,
                    window,
                    cx,
                );

                let mut sub_trigger = apply_a11y(
                    div().id(sub_row_id).test_support(),
                    Role::MenuItem,
                    Some(label),
                    None,
                    Some(a11y_id),
                )
                .aria_expanded(is_sub_open)
                .relative()
                .w_full()
                .h(row_h)
                .px(px(10.0))
                .rounded(px(4.0))
                .bg(sub_bg)
                .items_center()
                .justify_between()
                .gap(px(12.0));

                sub_trigger = row_for_direction(sub_trigger, direction);

                let mut leading = row_for_direction(div().items_center().gap(px(8.0)), direction);
                if let Some(icon) = sub.icon {
                    leading = leading.child(Icon::new(icon).size(px(14.0)).color_spec(fg_role));
                }
                leading = leading.child(
                    TextBlock::new(sub.label.clone())
                        .type_role(TypeRole::Body)
                        .color(fg_role),
                );
                sub_trigger = sub_trigger.child(leading).child(
                    Icon::new(IconName::ChevronRight)
                        .size(px(12.0))
                        .color_spec(fg_role),
                );

                if !disabled {
                    let sub_id = sub.id.clone();
                    let sub_id_click = sub.id.clone();
                    let sub_id_a11y = sub.id.clone();
                    let sub_id_expand = sub.id.clone();
                    let sub_id_key = sub.id.clone();
                    let set_sub_hover = set_submenu.clone();
                    let set_sub_click = set_submenu.clone();
                    let set_sub_a11y = set_submenu.clone();
                    let set_sub_expand = set_submenu.clone();
                    let set_sub_collapse = set_submenu.clone();
                    let set_sub_key = set_submenu.clone();
                    let close_esc = close_all.clone();
                    let handles = item_handles.clone();
                    let enabled_list = item_enabled.clone();

                    let hover_pointer = sub_pointer.clone();
                    sub_trigger = attach_press_tracking(sub_trigger, sub_pointer, false)
                        .track_focus(&handle)
                        .on_hover(move |hovered, window, cx| {
                            PointerState::set_hovered(&hover_pointer, *hovered, window, cx);
                            if *hovered {
                                set_sub_hover(Some(sub_id.clone()), window, cx);
                            }
                        })
                        .on_click(move |_, window, cx| {
                            cx.stop_propagation();
                            set_sub_click(Some(sub_id_click.clone()), window, cx);
                        })
                        .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                            set_sub_a11y(
                                if is_sub_open {
                                    None
                                } else {
                                    Some(sub_id_a11y.clone())
                                },
                                window,
                                cx,
                            );
                        })
                        .on_a11y_action(AccessibleAction::Expand, move |_, window, cx| {
                            set_sub_expand(Some(sub_id_expand.clone()), window, cx);
                        })
                        .on_a11y_action(AccessibleAction::Collapse, move |_, window, cx| {
                            set_sub_collapse(None, window, cx);
                        })
                        .on_key_down(move |event: &KeyDownEvent, window, cx| {
                            let key = event.keystroke.key.as_str();
                            if key == "escape" {
                                close_esc(window, cx);
                                cx.stop_propagation();
                                return;
                            }
                            let open_key = match direction {
                                Direction::Ltr => "right",
                                Direction::Rtl => "left",
                            };
                            if is_activation_key(key) || key == open_key {
                                set_sub_key(Some(sub_id_key.clone()), window, cx);
                                cx.stop_propagation();
                                return;
                            }
                            let pairs: Vec<(&FocusHandle, bool)> =
                                handles.iter().zip(enabled_list.iter().copied()).collect();
                            if move_roving_focus(&pairs, key, Axis::Vertical, direction, window, cx)
                                .is_some()
                            {
                                cx.stop_propagation();
                            }
                        });
                }

                if let Some(overlay) = focus_visual_overlay(focus_visible, px(4.0), theme) {
                    sub_trigger = sub_trigger.child(overlay);
                }

                let mut sub_popup = Popup::new(
                    ElementId::Name(format!("{menu_prefix}-subpopup-{}", sub.id).into()),
                    sub_trigger.a11y_disabled(disabled),
                )
                .w_full()
                .anchor(logical_anchor(Anchor::LeftCenter, direction))
                .offset(px(2.0));

                if is_sub_open && !disabled {
                    let sub_content = render_menu_entries(
                        &format!("{menu_prefix}-{}", sub.id),
                        &format!("{a11y_prefix}.{}", sub.id),
                        &sub.label,
                        &sub.items,
                        None,
                        theme,
                        direction,
                        close_all.clone(),
                        set_submenu.clone(),
                        None,
                        on_item_activate.clone(),
                        window,
                        cx,
                    );
                    let mut sub_host = div().relative().occlude().child(sub_content);
                    if let Some(report_bounds) = on_submenu_bounds.clone() {
                        sub_host = sub_host.child(
                            div().absolute().inset_0().child(
                                canvas(
                                    move |bounds, _, cx| {
                                        report_bounds(bounds, cx);
                                    },
                                    |_, _, _, _| {},
                                )
                                .size_full(),
                            ),
                        );
                    }
                    sub_popup = sub_popup.content(ThemeScope::inherit(sub_host, window, cx));
                }

                list = list.child(sub_popup);
            }
        }
    }

    list.into_any_element()
}

impl RenderOnce for MenuBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = (*current_winui_theme(window, cx)).clone();
        let direction = theme.layout.direction;
        // WinUI 3 MenuBar_themeresources.xaml: MenuBarHeight = 40, MenuBarItemMargin = 4,4,4,4
        // yielding 32px MenuBarItem triggers.
        let bar_height = px(if theme.layout.density == Density::Compact {
            32.0
        } else {
            40.0
        });
        let hover_bg = resolve_color_role(ColorRole::SubtleFillSecondary, &theme);
        let active_bg = resolve_color_role(ColorRole::SubtleFillTertiary, &theme);
        let card_bg = resolve_color_role(ColorRole::CardBackgroundFillDefault, &theme);
        let card_border = resolve_color_role(ColorRole::CardStrokeDefault, &theme);

        let state = window.use_keyed_state(
            ElementId::Name(format!("{}-mb-state", self.id).into()),
            cx,
            |_, _| MenuBarInternalState::default(),
        );
        let item_count = self.items.len();
        state.update(cx, |s, cx| {
            while s.trigger_handles.len() < item_count {
                s.trigger_handles.push(cx.focus_handle());
            }
            s.trigger_handles.truncate(item_count);
        });
        let (internal_open, open_submenu_id, trigger_handles) = {
            let s = state.read(cx);
            (
                s.open_menu_id.clone(),
                s.open_submenu_id.clone(),
                s.trigger_handles.clone(),
            )
        };

        let controlled = self.open_menu_id.is_some();
        let active_open_id: Option<SharedString> = self.open_menu_id.unwrap_or(internal_open);
        let any_open = active_open_id.is_some();

        let id_prefix = self
            .accessibility_id
            .clone()
            .unwrap_or_else(|| SharedString::from(format!("{}", self.id)));

        let set_open: MenuIdSetter = {
            let state = state.clone();
            let on_open_change = self.on_open_change.clone();
            Rc::new(move |next, window, cx| {
                state.update(cx, |s, cx| {
                    if !controlled {
                        s.open_menu_id = next.clone();
                    }
                    s.open_submenu_id = None;
                    s.submenu_bounds = None;
                    cx.notify();
                });
                if let Some(cb) = on_open_change.as_ref() {
                    cb(&next, window, cx);
                }
                window.refresh();
            })
        };

        let set_submenu: MenuIdSetter = {
            let state = state.clone();
            Rc::new(move |next, window, cx| {
                state.update(cx, |s, cx| {
                    if s.open_submenu_id != next {
                        s.open_submenu_id = next;
                        if s.open_submenu_id.is_none() {
                            s.submenu_bounds = None;
                        }
                        cx.notify();
                    }
                });
                window.refresh();
            })
        };

        let report_submenu_bounds: BoundsReporter = {
            let state = state.clone();
            Rc::new(move |bounds, cx| {
                state.update(cx, |s, _| {
                    s.submenu_bounds = Some(bounds);
                });
            })
        };

        let enabled_flags: Vec<bool> = self
            .items
            .iter()
            .map(|i| !self.disabled && !i.disabled)
            .collect();
        let menu_ids: Vec<SharedString> = self.items.iter().map(|i| i.id.clone()).collect();

        let mut bar = apply_a11y(
            div().id(self.id.clone()).test_support(),
            Role::MenuBar,
            self.accessibility_label
                .or_else(|| Some(SharedString::from("Menu bar"))),
            None,
            self.accessibility_id,
        )
        .w_full()
        .h(bar_height)
        .px(px(6.0))
        .rounded(px(4.0))
        .bg(card_bg)
        .border_1()
        .border_color(card_border)
        .items_center()
        .gap(px(4.0));

        bar = row_for_direction(bar, direction);

        for (ix, item) in self.items.into_iter().enumerate() {
            let disabled = self.disabled || item.disabled;
            let is_open = !disabled && active_open_id.as_ref() == Some(&item.id);
            let handle = trigger_handles[ix].clone();
            let focus_visible = !disabled && is_keyboard_focused(&handle, window);
            let fg_role = if disabled {
                ColorRole::TextFillDisabled
            } else {
                ColorRole::TextFillPrimary
            };

            let label = item
                .accessibility_label
                .clone()
                .unwrap_or_else(|| item.title.clone());
            let item_a11y_id = item
                .accessibility_id
                .clone()
                .unwrap_or_else(|| SharedString::from(format!("{id_prefix}.{}", item.id)));

            let trigger_id = ElementId::Name(format!("{}-trigger-{}", self.id, item.id).into());
            let trigger_pointer = PointerState::use_state(&trigger_id, window, cx);
            let (hovered, pressed) = PointerState::snapshot(&trigger_pointer, disabled, cx);
            let trigger_bg = animated_hsla(
                &trigger_id,
                if is_open {
                    active_bg
                } else {
                    gpui::transparent_black()
                },
                hover_bg,
                active_bg,
                gpui::transparent_black(),
                hovered,
                pressed,
                disabled,
                &theme,
                window,
                cx,
            );

            let mut trigger = apply_a11y(
                div().id(trigger_id).test_support(),
                Role::MenuItem,
                Some(label),
                None,
                Some(item_a11y_id.clone()),
            )
            .aria_expanded(is_open)
            .relative()
            .h(bar_height - px(8.0))
            .px(px(10.0))
            .rounded(px(4.0))
            .bg(trigger_bg)
            .flex()
            .items_center()
            .justify_center()
            .child(
                TextBlock::new(item.title.clone())
                    .type_role(TypeRole::Body)
                    .color(fg_role),
            );

            if !disabled {
                let item_id = item.id.clone();
                let item_id_a11y = item.id.clone();
                let item_id_expand = item.id.clone();
                let item_id_hover = item.id.clone();
                let item_id_key = item.id.clone();
                let set_open_click = set_open.clone();
                let set_open_a11y = set_open.clone();
                let set_open_expand = set_open.clone();
                let set_open_collapse = set_open.clone();
                let set_open_hover = set_open.clone();
                let set_open_key = set_open.clone();
                let handles = trigger_handles.clone();
                let flags = enabled_flags.clone();
                let ids = menu_ids.clone();

                let hover_pointer = trigger_pointer.clone();
                trigger = attach_press_tracking(trigger, trigger_pointer, false)
                    .track_focus(&handle)
                    .on_hover(move |hovered, window, cx| {
                        PointerState::set_hovered(&hover_pointer, *hovered, window, cx);
                        if *hovered && any_open && !is_open {
                            set_open_hover(Some(item_id_hover.clone()), window, cx);
                        }
                    })
                    .on_click(move |_, window, cx| {
                        cx.stop_propagation();
                        set_open_click(
                            if is_open { None } else { Some(item_id.clone()) },
                            window,
                            cx,
                        );
                    })
                    .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                        set_open_a11y(
                            if is_open {
                                None
                            } else {
                                Some(item_id_a11y.clone())
                            },
                            window,
                            cx,
                        );
                    })
                    .on_a11y_action(AccessibleAction::Expand, move |_, window, cx| {
                        set_open_expand(Some(item_id_expand.clone()), window, cx);
                    })
                    .on_a11y_action(AccessibleAction::Collapse, move |_, window, cx| {
                        set_open_collapse(None, window, cx);
                    })
                    .on_key_down(move |event: &KeyDownEvent, window, cx| {
                        let key = event.keystroke.key.as_str();
                        if key == "escape" && any_open {
                            set_open_key(None, window, cx);
                            cx.stop_propagation();
                            return;
                        }
                        if is_activation_key(key) || key == "down" {
                            set_open_key(Some(item_id_key.clone()), window, cx);
                            cx.stop_propagation();
                            return;
                        }
                        let pairs: Vec<(&FocusHandle, bool)> =
                            handles.iter().zip(flags.iter().copied()).collect();
                        if let Some(next_ix) =
                            move_roving_focus(&pairs, key, Axis::Horizontal, direction, window, cx)
                        {
                            if any_open && let Some(next_id) = ids.get(next_ix) {
                                set_open_key(Some(next_id.clone()), window, cx);
                            }
                            cx.stop_propagation();
                        }
                    });
            }

            if let Some(overlay) = focus_visual_overlay(focus_visible, px(4.0), &theme) {
                trigger = trigger.child(overlay);
            }

            let mut popup = Popup::new(
                ElementId::Name(format!("{}-popup-{}", self.id, item.id).into()),
                trigger.a11y_disabled(disabled),
            )
            .anchor(logical_anchor(Anchor::TopLeft, direction))
            .offset(px(4.0));

            if is_open {
                let close_all: WindowCallback = {
                    let set_open = set_open.clone();
                    let restore_focus = handle.clone();
                    Rc::new(move |window, cx| {
                        set_open(None, window, cx);
                        restore_focus.focus(window, cx);
                    })
                };
                let dismiss_out = set_open.clone();
                let state_for_out = state.clone();
                let menu_content = render_menu_entries(
                    &format!("{}-{}", self.id, item.id),
                    &item_a11y_id,
                    &item.title,
                    &item.items,
                    open_submenu_id.as_ref(),
                    &theme,
                    direction,
                    close_all,
                    set_submenu.clone(),
                    Some(report_submenu_bounds.clone()),
                    self.on_item_activate.clone(),
                    window,
                    cx,
                );
                let wrapped = div()
                    .occlude()
                    .on_mouse_down_out(move |event, window, cx| {
                        let in_submenu = state_for_out
                            .read(cx)
                            .submenu_bounds
                            .is_some_and(|b| b.contains(&event.position));
                        if !in_submenu {
                            dismiss_out(None, window, cx);
                        }
                    })
                    .child(menu_content);

                popup = popup.content(ThemeScope::inherit(wrapped, window, cx));
            }

            bar = bar.child(popup);
        }

        bar.a11y_disabled(self.disabled)
    }
}
