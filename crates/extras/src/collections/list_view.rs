//! WinUI 3 `ListView` control with single, multiple, and extended selection,
//! WinUI vertical accent selection pill, optional virtualized scrolling, and roving keyboard focus.

use std::rc::Rc;

use gpui::{
    AccessibleAction, AnyElement, App, Axis, Context, ElementId, FocusHandle, InteractiveElement,
    IntoElement, KeyDownEvent, ListSizingBehavior, ParentElement, Pixels, Render, RenderOnce, Role,
    SharedString, Size, StatefulInteractiveElement, Styled, Window, div,
    prelude::FluentBuilder as _, px, size, transparent_black,
};
use gpui_base::{Scrollbar, TestSupportExt as _, VirtualListScrollHandle, v_virtual_list};
use gpui_winui_components::display::{Icon, TextBlock};
use gpui_winui_foundation::{
    A11yDisabledExt as _, ColorRole, Direction, TypeRole, WinUiTheme, current_winui_theme,
    move_roving_focus, resolve_color_role,
};
use gpui_winui_icons::IconName;

use crate::{
    collections::helpers::{
        control_radius, list_selection_checkbox, selection_indicator_overlay,
    },
    support::{
        PointerState, animated_hsla, apply_a11y, attach_pointer_tracking, focus_visual_overlay,
        is_activation_key, is_keyboard_focused, is_primary_shortcut_modifier, row_for_direction,
        subtle_selected_border,
    },
};

type SelectionChangeHandler = Rc<dyn Fn(&[SharedString], &mut Window, &mut App)>;
type ItemClickHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
type TrailingRenderer = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// Selection behavior for WinUI 3 collection controls ([`ListView`], [`super::GridView`], [`super::DataGrid`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ListSelectionMode {
    /// Items cannot be selected (clicks still fire `on_item_click`).
    None,
    /// At most one item may be selected at a time (default WinUI 3 mode).
    #[default]
    Single,
    /// Clicking toggles items independently with WinUI multi-select checkboxes.
    Multiple,
    /// Plain click selects one item; Ctrl/Cmd-click toggles; Shift-click selects a contiguous range.
    Extended,
}

/// One data item rendered inside a [`ListView`].
#[derive(Clone)]
pub struct ListViewItem {
    /// Stable unique identifier reported in selection callbacks.
    pub id: SharedString,
    /// Primary display label (`Body` type role).
    pub label: SharedString,
    /// Optional secondary caption rendered below `label`.
    pub subtitle: Option<SharedString>,
    /// Optional leading Fluent icon.
    pub icon: Option<IconName>,
    /// Optional trailing text metadata (e.g. badge or timestamp).
    pub trailing_text: Option<SharedString>,
    /// Optional custom trailing renderer.
    trailing: Option<TrailingRenderer>,
    /// Disables selection and activation for this item.
    pub disabled: bool,
    /// Optional accessibility label override (defaults to `label`).
    pub accessibility_label: Option<SharedString>,
    /// Optional Windows UIA `AutomationId` override.
    pub accessibility_id: Option<SharedString>,
}

impl ListViewItem {
    /// Creates a new enabled [`ListViewItem`] with a stable `id` and visible `label`.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            subtitle: None,
            icon: None,
            trailing_text: None,
            trailing: None,
            disabled: false,
            accessibility_label: None,
            accessibility_id: None,
        }
    }

    /// Sets secondary caption text below the primary label.
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Sets a leading Fluent icon.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Sets trailing caption metadata aligned to the logical end edge.
    pub fn trailing_text(mut self, text: impl Into<SharedString>) -> Self {
        self.trailing_text = Some(text.into());
        self
    }

    /// Sets a custom trailing slot builder invoked whenever this row renders.
    pub fn trailing(
        mut self,
        render: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.trailing = Some(Rc::new(render));
        self
    }

    /// Marks this item disabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Overrides the accessible name exposed to Windows UI Automation.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` for this list item.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }
}

#[derive(Default)]
struct ListViewInternalState {
    focus_handles: Vec<FocusHandle>,
    anchor_index: Option<usize>,
}

struct VirtualListHost {
    state: Rc<ListViewRenderContext>,
}

impl Render for VirtualListHost {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

#[derive(Clone)]
struct ListViewRenderContext {
    list_id: ElementId,
    items: Vec<ListViewItem>,
    selected_ids: Vec<SharedString>,
    selection_mode: ListSelectionMode,
    list_disabled: bool,
    row_height: Pixels,
    theme: WinUiTheme,
    focus_handles: Vec<FocusHandle>,
    anchor_index: Option<usize>,
    state_entity: gpui::Entity<ListViewInternalState>,
    on_selection_change: Option<SelectionChangeHandler>,
    on_item_click: Option<ItemClickHandler>,
}

/// Computes the next controlled selection list for a click/activation on `index`.
pub(crate) fn compute_next_selection(
    mode: ListSelectionMode,
    all_ids: &[SharedString],
    current: &[SharedString],
    anchor: Option<usize>,
    index: usize,
    ctrl_pressed: bool,
    shift_pressed: bool,
) -> Option<(Vec<SharedString>, Option<usize>)> {
    let target = all_ids.get(index)?;
    match mode {
        ListSelectionMode::None => None,
        ListSelectionMode::Single => Some((vec![target.clone()], Some(index))),
        ListSelectionMode::Multiple => {
            let mut next = current.to_vec();
            if let Some(pos) = next.iter().position(|id| id == target) {
                next.remove(pos);
            } else {
                next.push(target.clone());
            }
            Some((next, Some(index)))
        }
        ListSelectionMode::Extended => {
            if shift_pressed {
                let start = anchor.unwrap_or(index).min(index);
                let end = anchor.unwrap_or(index).max(index);
                let next = all_ids[start..=end].to_vec();
                Some((next, Some(anchor.unwrap_or(index))))
            } else if ctrl_pressed {
                let mut next = current.to_vec();
                if let Some(pos) = next.iter().position(|id| id == target) {
                    next.remove(pos);
                } else {
                    next.push(target.clone());
                }
                Some((next, Some(index)))
            } else {
                Some((vec![target.clone()], Some(index)))
            }
        }
    }
}

fn render_list_row(
    ctx: &ListViewRenderContext,
    ix: usize,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let item = &ctx.items[ix];
    let disabled = ctx.list_disabled || item.disabled;
    let selected = ctx.selection_mode != ListSelectionMode::None
        && ctx.selected_ids.iter().any(|id| id == &item.id);
    let direction = ctx.theme.layout.direction;
    let focus_handle = ctx.focus_handles[ix].clone();
    let focus_visible = !disabled && is_keyboard_focused(&focus_handle, window);

    let bg = if selected {
        resolve_color_role(ColorRole::SubtleFillSecondary, &ctx.theme)
    } else if disabled {
        resolve_color_role(ColorRole::SubtleFillDisabled, &ctx.theme)
    } else {
        resolve_color_role(ColorRole::SubtleFillTransparent, &ctx.theme)
    };
    let hover_bg = if selected {
        resolve_color_role(ColorRole::SubtleFillTertiary, &ctx.theme)
    } else {
        resolve_color_role(ColorRole::SubtleFillSecondary, &ctx.theme)
    };
    let active_bg = if selected {
        resolve_color_role(ColorRole::SubtleFillSecondary, &ctx.theme)
    } else {
        resolve_color_role(ColorRole::SubtleFillTertiary, &ctx.theme)
    };
    let fg_role = if disabled {
        ColorRole::TextFillDisabled
    } else {
        ColorRole::TextFillPrimary
    };
    let sub_role = if disabled {
        ColorRole::TextFillDisabled
    } else {
        ColorRole::TextFillSecondary
    };
    let border_color = subtle_selected_border(selected, &ctx.theme);

    let row_el_id = ElementId::Name(format!("{}-item-{}", ctx.list_id, item.id).into());
    let row_pointer = PointerState::use_state(&row_el_id, window, cx);
    let (hovered, pressed) = PointerState::snapshot(&row_pointer, disabled, cx);
    let animated_bg = animated_hsla(
        &row_el_id, bg, hover_bg, active_bg, bg, hovered, pressed, disabled, &ctx.theme, window, cx,
    );
    let a11y_label = item
        .accessibility_label
        .clone()
        .unwrap_or_else(|| item.label.clone());

    // Selectable rows mirror `ListBox`: expose `aria_selected` so Windows UIA publishes
    // `SelectionItemPattern` (`IsSelected` / `Select`, routed to the explicit AccessKit `Click`
    // listener below) and reports `selected` on active rows. `ListSelectionMode::None` keeps
    // `aria_selected` unset so `accesskit_consumer::is_invocable()` exposes `InvokePattern` for
    // item-click-only lists.
    let mut row = apply_a11y(
        div().id(row_el_id).test_support(),
        Role::ListItem,
        Some(a11y_label),
        item.subtitle.clone(),
        item.accessibility_id.clone(),
    )
    .aria_position_in_set(ix + 1)
    .aria_size_of_set(ctx.items.len())
    .when(ctx.selection_mode != ListSelectionMode::None, |row| {
        row.aria_selected(selected)
    })
    .relative()
    .w_full()
    .flex_shrink_0()
    .min_h(ctx.row_height)
    .px(px(12.0))
    .py(px(6.0))
    .rounded(control_radius())
    .bg(animated_bg)
    .border_1()
    .border_color(border_color)
    .items_center()
    .gap(px(12.0));

    row = row_for_direction(row, direction);

    if !disabled {
        row = attach_pointer_tracking(row, row_pointer, false).track_focus(&focus_handle);
    }

    if !disabled {
        let all_ids: Vec<SharedString> = ctx.items.iter().map(|i| i.id.clone()).collect();
        let current_selected = ctx.selected_ids.clone();
        let selection_mode = ctx.selection_mode;
        let anchor_index = ctx.anchor_index;
        let state_entity = ctx.state_entity.clone();
        let on_selection_change = ctx.on_selection_change.clone();
        let on_item_click = ctx.on_item_click.clone();
        let item_id = item.id.clone();

        let activate = Rc::new(
            move |ctrl_pressed: bool, shift_pressed: bool, window: &mut Window, cx: &mut App| {
                if let Some(cb) = on_item_click.as_ref() {
                    cb(&item_id, window, cx);
                }
                if let Some((next, next_anchor)) = compute_next_selection(
                    selection_mode,
                    &all_ids,
                    &current_selected,
                    anchor_index,
                    ix,
                    ctrl_pressed,
                    shift_pressed,
                ) {
                    state_entity.update(cx, |s, _| {
                        s.anchor_index = next_anchor;
                    });
                    if let Some(cb) = on_selection_change.as_ref() {
                        cb(&next, window, cx);
                    }
                }
                window.refresh();
            },
        );

        let activate_click = activate.clone();
        let activate_a11y = activate.clone();
        row = row
            .on_click(move |event, window, cx| {
                if matches!(event, gpui::ClickEvent::Keyboard(_)) {
                    return;
                }
                let modifiers = event.modifiers();
                let ctrl = is_primary_shortcut_modifier(modifiers, cx);
                activate_click(ctrl, modifiers.shift, window, cx);
            })
            .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                activate_a11y(false, false, window, cx);
            });

        let focus_handles = ctx.focus_handles.clone();
        let enabled_flags: Vec<bool> = ctx
            .items
            .iter()
            .map(|i| !ctx.list_disabled && !i.disabled)
            .collect();
        let activate_key = activate;
        row = row.on_key_down(move |event: &KeyDownEvent, window, cx| {
            let key = event.keystroke.key.as_str();
            if is_activation_key(key) {
                let modifiers = event.keystroke.modifiers;
                let ctrl = is_primary_shortcut_modifier(modifiers, cx);
                activate_key(ctrl, modifiers.shift, window, cx);
                cx.stop_propagation();
                return;
            }
            let pairs: Vec<(&FocusHandle, bool)> = focus_handles
                .iter()
                .zip(enabled_flags.iter().copied())
                .collect();
            if move_roving_focus(&pairs, key, Axis::Vertical, direction, window, cx).is_some() {
                cx.stop_propagation();
            }
        });
    }

    // Accent selection pill (3 × 16 epx flush at the logical start edge, matching ListViewItemPresenter)
    if ctx.selection_mode != ListSelectionMode::None
        && let Some(pill) =
            selection_indicator_overlay(selected, disabled, px(16.0), direction, &ctx.theme)
    {
        row = row.child(pill);
    }

    // Multi-select 20 × 20 WinUI 3 checkbox indicator
    if ctx.selection_mode == ListSelectionMode::Multiple {
        row = row.child(list_selection_checkbox(
            selected, hovered, pressed, disabled, &ctx.theme,
        ));
    }

    if let Some(icon) = item.icon {
        row = row.child(Icon::new(icon).size(px(16.0)).filled(selected).color_spec(
            if selected && !disabled {
                ColorRole::AccentTextFillPrimary
            } else {
                fg_role
            },
        ));
    }

    let mut text_col = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .child(
            TextBlock::new(item.label.clone())
                .type_role(TypeRole::Body)
                .color(fg_role)
                .truncate(true),
        );
    if let Some(subtitle) = &item.subtitle {
        text_col = text_col.child(
            TextBlock::new(subtitle.clone())
                .type_role(TypeRole::Caption)
                .color(sub_role)
                .truncate(true),
        );
    }
    row = row.child(text_col);

    if let Some(trailing_text) = &item.trailing_text {
        row = row.child(
            TextBlock::new(trailing_text.clone())
                .type_role(TypeRole::Caption)
                .color(sub_role),
        );
    }
    if let Some(trailing) = &item.trailing {
        row = row.child(trailing(window, cx));
    }

    if let Some(overlay) = focus_visual_overlay(focus_visible, control_radius(), &ctx.theme) {
        row = row.child(overlay);
    }

    row.a11y_disabled(disabled).into_any_element()
}

/// WinUI 3 `ListView` supporting single, multiple, and extended selection, vertical accent pill,
/// optional virtualized scrolling via `gpui_base::VirtualList`, and roving Up/Down/Home/End focus.
#[derive(IntoElement)]
pub struct ListView {
    id: ElementId,
    items: Vec<ListViewItem>,
    selection_mode: ListSelectionMode,
    selected_ids: Vec<SharedString>,
    scroll_handle: Option<VirtualListScrollHandle>,
    max_height: Option<Pixels>,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    on_selection_change: Option<SelectionChangeHandler>,
    on_item_click: Option<ItemClickHandler>,
}

impl ListView {
    /// Creates a new [`ListView`] with [`ListSelectionMode::Single`].
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            selection_mode: ListSelectionMode::Single,
            selected_ids: Vec::new(),
            scroll_handle: None,
            max_height: None,
            disabled: false,
            accessibility_label: None,
            accessibility_id: None,
            on_selection_change: None,
            on_item_click: None,
        }
    }

    /// Appends one [`ListViewItem`].
    pub fn item(mut self, item: ListViewItem) -> Self {
        self.items.push(item);
        self
    }

    /// Extends the list with an iterator of [`ListViewItem`]s.
    pub fn items(mut self, items: impl IntoIterator<Item = ListViewItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Sets the [`ListSelectionMode`] (`None`, `Single`, `Multiple`, or `Extended`).
    pub fn selection_mode(mut self, mode: ListSelectionMode) -> Self {
        self.selection_mode = mode;
        self
    }

    /// Sets a single controlled selected item identifier.
    pub fn selected_id(mut self, id: Option<impl Into<SharedString>>) -> Self {
        self.selected_ids = id.map(Into::into).into_iter().collect();
        self
    }

    /// Sets the controlled list of selected item identifiers.
    pub fn selected_ids(mut self, ids: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.selected_ids = ids.into_iter().map(Into::into).collect();
        self
    }

    /// Attaches a caller-owned [`VirtualListScrollHandle`] for programmatic scrolling.
    pub fn track_scroll(mut self, handle: &VirtualListScrollHandle) -> Self {
        self.scroll_handle = Some(handle.clone());
        self
    }

    /// Constrains the list viewport height and activates `gpui_base::VirtualList` virtualized scrolling.
    pub fn max_height(mut self, height: impl Into<Pixels>) -> Self {
        self.max_height = Some(height.into());
        self
    }

    /// Disables interaction across all items in the list.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the accessible label for the list container.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` for the list container.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Registers a controlled callback invoked with the next selected item IDs.
    pub fn on_selection_change(
        mut self,
        callback: impl Fn(&[SharedString], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_selection_change = Some(Rc::new(callback));
        self
    }

    /// Registers a callback invoked whenever an enabled item is activated.
    pub fn on_item_click(
        mut self,
        callback: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_item_click = Some(Rc::new(callback));
        self
    }
}

impl RenderOnce for ListView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = (*current_winui_theme(window, cx)).clone();
        let metrics = theme.layout.metrics();
        let has_subtitles = self.items.iter().any(|i| i.subtitle.is_some());
        let row_height = if has_subtitles {
            px(metrics.list_item_height + 14.0)
        } else {
            px(metrics.list_item_height)
        };

        let state_entity = window.use_keyed_state(
            ElementId::Name(format!("{}-state", self.id).into()),
            cx,
            |_, _| ListViewInternalState::default(),
        );
        let item_count = self.items.len();
        state_entity.update(cx, |s, cx| {
            while s.focus_handles.len() < item_count {
                s.focus_handles.push(cx.focus_handle());
            }
            s.focus_handles.truncate(item_count);
        });
        let (focus_handles, anchor_index) = {
            let s = state_entity.read(cx);
            (s.focus_handles.clone(), s.anchor_index)
        };

        let render_ctx = Rc::new(ListViewRenderContext {
            list_id: self.id.clone(),
            items: self.items,
            selected_ids: self.selected_ids,
            selection_mode: self.selection_mode,
            list_disabled: self.disabled,
            row_height,
            theme: theme.clone(),
            focus_handles,
            anchor_index,
            state_entity,
            on_selection_change: self.on_selection_change,
            on_item_click: self.on_item_click,
        });

        let border = resolve_color_role(ColorRole::ControlStrokeDefault, &theme);

        let container = apply_a11y(
            div().id(self.id.clone()).test_support(),
            Role::List,
            self.accessibility_label,
            None,
            self.accessibility_id,
        )
        .w_full()
        .rounded(control_radius())
        .bg(transparent_black())
        .border_1()
        .border_color(border)
        .px(px(4.0))
        .py(px(2.0));

        if let Some(max_height) = self.max_height {
            let scroll_handle = self.scroll_handle.unwrap_or_else(|| {
                window
                    .use_keyed_state(
                        ElementId::Name(format!("{}-scroll", self.id).into()),
                        cx,
                        |_, _| VirtualListScrollHandle::new(),
                    )
                    .read(cx)
                    .clone()
            });
            let host = window.use_keyed_state(
                ElementId::Name(format!("{}-vhost", self.id).into()),
                cx,
                |_, _| VirtualListHost {
                    state: render_ctx.clone(),
                },
            );
            host.update(cx, |h, _| {
                h.state = render_ctx.clone();
            });

            let item_sizes: Rc<Vec<Size<Pixels>>> = Rc::new(
                (0..item_count)
                    .map(|_| size(px(320.0), row_height))
                    .collect(),
            );
            let vlist = v_virtual_list(
                host,
                ElementId::Name(format!("{}-vlist", self.id).into()),
                item_sizes,
                |host, visible_range, window, cx| {
                    let state = host.state.clone();
                    visible_range
                        .map(|ix| render_list_row(&state, ix, window, cx))
                        .collect()
                },
            )
            .track_scroll(&scroll_handle)
            .with_sizing_behavior(ListSizingBehavior::Infer)
            .size_full()
            .gap(px(4.0));

            let scrollbar = Scrollbar::vertical(&scroll_handle)
                .id(ElementId::Name(format!("{}-scrollbar", self.id).into()));

            container
                .relative()
                .h(max_height)
                .overflow_hidden()
                .child(vlist)
                .when(item_count > 0, |this| this.child(scrollbar))
                .a11y_disabled(self.disabled)
        } else {
            let mut rows = Vec::with_capacity(item_count);
            for ix in 0..item_count {
                rows.push(render_list_row(&render_ctx, ix, window, cx));
            }
            container
                .flex()
                .flex_col()
                .gap(px(4.0))
                .children(rows)
                .a11y_disabled(self.disabled)
        }
    }
}

#[allow(dead_code)]
fn _assert_direction_used(_: Direction) {}
