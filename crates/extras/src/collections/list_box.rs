//! Classic WinUI 3 `ListBox` bordered inline list selection control supporting
//! `Single`, `Multiple`, and `Extended` selection modes, Up/Down/Home/End/Space keyboard
//! navigation, and WinUI `ControlStrokeDefault` + `ControlCornerRadius` framing.

use std::rc::Rc;

use gpui::{
    AccessibleAction, AnyElement, App, Axis, Context, ElementId, FocusHandle, InteractiveElement,
    IntoElement, KeyDownEvent, ListSizingBehavior, ParentElement, Pixels, Render, RenderOnce, Role,
    SharedString, Size, StatefulInteractiveElement, Styled, Window, div,
    prelude::FluentBuilder as _, px, size,
};
use gpui_base::{Scrollbar, TestSupportExt as _, VirtualListScrollHandle, v_virtual_list};
use gpui_winui_components::display::TextBlock;
use gpui_winui_foundation::{
    A11yDisabledExt as _, ColorRole, TypeRole, WinUiTheme, current_winui_theme, move_roving_focus,
    resolve_color_role,
};

use crate::{
    collections::{
        helpers::{control_radius, selection_indicator_overlay},
        list_view::{ListSelectionMode, compute_next_selection},
    },
    support::{
        PointerState, animated_hsla, apply_a11y, attach_pointer_tracking, focus_visual_overlay,
        is_activation_key, is_keyboard_focused, is_primary_shortcut_modifier, row_for_direction,
        subtle_selected_border,
    },
};

type SelectionChangedHandler = Rc<dyn Fn(&[SharedString], &mut Window, &mut App)>;

/// Selection mode for WinUI 3 [`ListBox`] (`Microsoft.UI.Xaml.Controls.SelectionMode`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ListBoxSelectionMode {
    /// At most one item may be selected at a time (default).
    #[default]
    Single,
    /// Clicking or pressing Space toggles items independently.
    Multiple,
    /// Plain activation selects one item; Ctrl/Cmd toggles; Shift selects a contiguous range.
    Extended,
}

impl From<ListBoxSelectionMode> for ListSelectionMode {
    fn from(mode: ListBoxSelectionMode) -> Self {
        match mode {
            ListBoxSelectionMode::Single => Self::Single,
            ListBoxSelectionMode::Multiple => Self::Multiple,
            ListBoxSelectionMode::Extended => Self::Extended,
        }
    }
}

/// One inline selectable option inside a [`ListBox`].
#[derive(Clone, Debug)]
pub struct ListBoxItem {
    /// Stable unique identifier reported in [`ListBox::on_selection_changed`].
    pub id: SharedString,
    /// Visible item label (`Body` type role).
    pub label: SharedString,
    /// Disables selection for this item.
    pub disabled: bool,
    /// Optional accessible name override (defaults to `label`).
    pub accessibility_label: Option<SharedString>,
    /// Optional Windows UIA `AutomationId`.
    pub accessibility_id: Option<SharedString>,
}

impl ListBoxItem {
    /// Creates a new enabled [`ListBoxItem`].
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            disabled: false,
            accessibility_label: None,
            accessibility_id: None,
        }
    }

    /// Disables this option.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Overrides the accessible label exposed to Windows UIA.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` for this option.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }
}

#[derive(Default)]
struct ListBoxInternalState {
    focus_handles: Vec<FocusHandle>,
    anchor_index: Option<usize>,
}

struct VirtualListBoxHost {
    state: Rc<ListBoxRenderContext>,
}

impl Render for VirtualListBoxHost {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

struct ListBoxRenderContext {
    list_id: ElementId,
    items: Vec<ListBoxItem>,
    all_ids: Vec<SharedString>,
    enabled_flags: Vec<bool>,
    selection_mode: ListBoxSelectionMode,
    selected_ids: Vec<SharedString>,
    list_disabled: bool,
    row_height: Pixels,
    theme: WinUiTheme,
    focus_handles: Vec<FocusHandle>,
    anchor_index: Option<usize>,
    state_entity: gpui::Entity<ListBoxInternalState>,
    on_selection_changed: Option<SelectionChangedHandler>,
}

fn render_list_box_row(
    ctx: &ListBoxRenderContext,
    ix: usize,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let item = &ctx.items[ix];
    let disabled = ctx.list_disabled || item.disabled;
    let selected = ctx.selected_ids.iter().any(|id| id == &item.id);
    let direction = ctx.theme.layout.direction;
    let radius = control_radius();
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

    let mut row = apply_a11y(
        div().id(row_el_id).test_support(),
        Role::ListBoxOption,
        Some(a11y_label),
        None,
        item.accessibility_id.clone(),
    )
    .aria_selected(selected)
    .aria_position_in_set(ix + 1)
    .aria_size_of_set(ctx.items.len())
    .relative()
    .w_full()
    .flex_shrink_0()
    .min_h(ctx.row_height)
    .px(px(12.0))
    .py(px(6.0))
    .rounded(radius)
    .bg(animated_bg)
    .border_1()
    .border_color(subtle_selected_border(selected, &ctx.theme))
    .items_center()
    .gap(px(8.0));

    row = row_for_direction(row, direction);

    if !disabled {
        let all_ids = ctx.all_ids.clone();
        let current_selected = ctx.selected_ids.clone();
        let selection_mode = ListSelectionMode::from(ctx.selection_mode);
        let anchor_index = ctx.anchor_index;
        let state_entity = ctx.state_entity.clone();
        let on_selection_changed = ctx.on_selection_changed.clone();

        let activate = Rc::new(
            move |ctrl: bool, shift: bool, window: &mut Window, cx: &mut App| {
                if let Some((next, next_anchor)) = compute_next_selection(
                    selection_mode,
                    &all_ids,
                    &current_selected,
                    anchor_index,
                    ix,
                    ctrl,
                    shift,
                ) {
                    state_entity.update(cx, |s, _| {
                        s.anchor_index = next_anchor;
                    });
                    if let Some(cb) = on_selection_changed.as_ref() {
                        cb(&next, window, cx);
                    }
                }
                window.refresh();
            },
        );

        let activate_click = activate.clone();
        let activate_a11y = activate.clone();
        let focus_handles = ctx.focus_handles.clone();
        let enabled_flags = ctx.enabled_flags.clone();

        row = attach_pointer_tracking(row, row_pointer, false)
            .track_focus(&focus_handle)
            .on_click(move |event, window, cx| {
                if matches!(event, gpui::ClickEvent::Keyboard(_)) {
                    return;
                }
                let mods = event.modifiers();
                activate_click(
                    is_primary_shortcut_modifier(mods, cx),
                    mods.shift,
                    window,
                    cx,
                );
            })
            .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                activate_a11y(false, false, window, cx);
            })
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                let key = event.keystroke.key.as_str();
                if is_activation_key(key) {
                    let mods = event.keystroke.modifiers;
                    activate(
                        is_primary_shortcut_modifier(mods, cx),
                        mods.shift,
                        window,
                        cx,
                    );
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

    if let Some(pill) =
        selection_indicator_overlay(selected, disabled, px(16.0), direction, &ctx.theme)
    {
        row = row.child(pill);
    }

    row = row.child(
        TextBlock::new(item.label.clone())
            .type_role(TypeRole::Body)
            .color(fg_role)
            .truncate(true),
    );

    if let Some(overlay) = focus_visual_overlay(focus_visible, radius, &ctx.theme) {
        row = row.child(overlay);
    }

    row.a11y_disabled(disabled).into_any_element()
}

/// Classic WinUI 3 `ListBox` inline bordered selection list (`ControlStrokeDefault` border,
/// `ControlCornerRadius`, `Single`/`Multiple`/`Extended` selection, Up/Down/Home/End/Space keys,
/// and optional `gpui_base::VirtualList` scrolling).
#[derive(IntoElement)]
pub struct ListBox {
    id: ElementId,
    items: Vec<ListBoxItem>,
    selection_mode: ListBoxSelectionMode,
    selected_ids: Vec<SharedString>,
    max_height: Option<Pixels>,
    scroll_handle: Option<VirtualListScrollHandle>,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    on_selection_changed: Option<SelectionChangedHandler>,
}

impl ListBox {
    /// Creates a new [`ListBox`] with [`ListBoxSelectionMode::Single`].
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            selection_mode: ListBoxSelectionMode::Single,
            selected_ids: Vec::new(),
            max_height: None,
            scroll_handle: None,
            disabled: false,
            accessibility_label: None,
            accessibility_id: None,
            on_selection_changed: None,
        }
    }

    /// Appends one [`ListBoxItem`].
    pub fn item(mut self, item: ListBoxItem) -> Self {
        self.items.push(item);
        self
    }

    /// Appends multiple [`ListBoxItem`]s.
    pub fn items(mut self, items: impl IntoIterator<Item = ListBoxItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Sets the [`ListBoxSelectionMode`] (`Single`, `Multiple`, or `Extended`).
    pub fn selection_mode(mut self, mode: ListBoxSelectionMode) -> Self {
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

    /// Constrains the box height and activates `gpui_base::VirtualList` scrolling.
    pub fn max_height(mut self, height: impl Into<Pixels>) -> Self {
        self.max_height = Some(height.into());
        self
    }

    /// Attaches a caller-owned [`VirtualListScrollHandle`].
    pub fn track_scroll(mut self, handle: &VirtualListScrollHandle) -> Self {
        self.scroll_handle = Some(handle.clone());
        self
    }

    /// Disables all options in the list box.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the accessible label for the list box container.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` for the list box container.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Registers a controlled callback invoked with the next selected item IDs.
    pub fn on_selection_changed(
        mut self,
        callback: impl Fn(&[SharedString], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_selection_changed = Some(Rc::new(callback));
        self
    }
}

impl RenderOnce for ListBox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = (*current_winui_theme(window, cx)).clone();
        let radius = control_radius();
        let row_height = px((theme.layout.metrics().list_item_height - 4.0).max(28.0));

        let state_entity = window.use_keyed_state(
            ElementId::Name(format!("{}-lb-state", self.id).into()),
            cx,
            |_, _| ListBoxInternalState::default(),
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

        let all_ids: Vec<SharedString> = self.items.iter().map(|i| i.id.clone()).collect();
        let enabled_flags: Vec<bool> = self
            .items
            .iter()
            .map(|i| !self.disabled && !i.disabled)
            .collect();

        let bg = resolve_color_role(
            if self.disabled {
                ColorRole::ControlFillDisabled
            } else {
                ColorRole::ControlFillDefault
            },
            &theme,
        );
        let border = resolve_color_role(ColorRole::ControlStrokeDefault, &theme);

        let render_ctx = Rc::new(ListBoxRenderContext {
            list_id: self.id.clone(),
            items: self.items,
            all_ids,
            enabled_flags,
            selection_mode: self.selection_mode,
            selected_ids: self.selected_ids,
            list_disabled: self.disabled,
            row_height,
            theme,
            focus_handles,
            anchor_index,
            state_entity,
            on_selection_changed: self.on_selection_changed,
        });

        let container = apply_a11y(
            div().id(self.id.clone()).test_support(),
            Role::ListBox,
            self.accessibility_label,
            None,
            self.accessibility_id,
        )
        .w_full()
        .rounded(radius)
        .bg(bg)
        .border_1()
        .border_color(border)
        .p(px(4.0));

        if let Some(max_height) = self.max_height {
            let scroll_handle = self.scroll_handle.unwrap_or_else(|| {
                window
                    .use_keyed_state(
                        ElementId::Name(format!("{}-lb-scroll", self.id).into()),
                        cx,
                        |_, _| VirtualListScrollHandle::new(),
                    )
                    .read(cx)
                    .clone()
            });
            let host = window.use_keyed_state(
                ElementId::Name(format!("{}-lb-vhost", self.id).into()),
                cx,
                |_, _| VirtualListBoxHost {
                    state: render_ctx.clone(),
                },
            );
            host.update(cx, |h, _| {
                h.state = render_ctx.clone();
            });
            let sizes: Rc<Vec<Size<Pixels>>> = Rc::new(
                (0..item_count)
                    .map(|_| size(px(280.0), row_height))
                    .collect(),
            );
            let vlist = v_virtual_list(
                host,
                ElementId::Name(format!("{}-lb-vlist", self.id).into()),
                sizes,
                |host, range, window, cx| {
                    let st = host.state.clone();
                    range
                        .map(|ix| render_list_box_row(&st, ix, window, cx))
                        .collect()
                },
            )
            .track_scroll(&scroll_handle)
            .with_sizing_behavior(ListSizingBehavior::Infer)
            .size_full()
            .gap(px(2.0));

            let scrollbar = Scrollbar::vertical(&scroll_handle)
                .id(ElementId::Name(format!("{}-lb-scrollbar", self.id).into()));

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
                rows.push(render_list_box_row(&render_ctx, ix, window, cx));
            }
            container
                .flex()
                .flex_col()
                .gap(px(2.0))
                .children(rows)
                .a11y_disabled(self.disabled)
        }
    }
}
