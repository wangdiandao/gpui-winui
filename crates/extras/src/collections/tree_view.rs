//! WinUI 3 `TreeView` backed by `gpui_base::Tree` / `TreeState` and `gpui_base::VirtualList`
//! with chevron disclosure, WinUI vertical accent pill, hierarchical tri-state multi-select
//! checkboxes, virtualized visible rows, and roving keyboard focus.

use std::{collections::HashSet, rc::Rc};

use gpui::{
    AccessibleAction, AnyElement, App, Axis, Context, ElementId, Entity, FocusHandle,
    InteractiveElement, IntoElement, KeyDownEvent, ListSizingBehavior, ParentElement, Pixels,
    Render, RenderOnce, Role, SharedString, Size, StatefulInteractiveElement, Styled, Window, div,
    prelude::FluentBuilder as _, px, size, transparent_black,
};
use gpui_base::{
    Checkbox as BaseCheckbox, Scrollbar, TestSupportExt as _, VirtualListScrollHandle,
    v_virtual_list,
};
use gpui_winui_components::display::{Icon, TextBlock};
use gpui_winui_foundation::{
    A11yDisabledExt as _, CheckboxState, ColorRole, Direction, TypeRole, WinUiTheme,
    current_winui_theme, move_roving_focus, resolve_color_role,
};
use gpui_winui_icons::IconName;

pub use gpui_base::{TreeEntry, TreeEntryState, TreeEvent, TreeItem, TreeState};

use crate::{
    collections::helpers::{
        control_radius, selection_indicator_overlay, tri_state_checkbox_indicator,
    },
    support::{
        PointerState, animated_hsla, apply_a11y, attach_pointer_tracking, focus_visual_overlay,
        is_activation_key, is_keyboard_focused, pad_start, row_for_direction,
        subtle_selected_border,
    },
};

type SelectHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
type SelectionChangeHandler = Rc<dyn Fn(&[SharedString], &mut Window, &mut App)>;
type IconResolver = Rc<dyn Fn(&TreeEntry) -> Option<IconName>>;

/// Selection mode for [`TreeView`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TreeSelectionMode {
    /// Nodes expand/collapse without selection highlight.
    None,
    /// One node is selected at a time (default WinUI 3 mode).
    #[default]
    Single,
    /// Nodes display WinUI hierarchical tri-state checkboxes (checking a parent checks all
    /// descendants; partial descendant selection renders the parent as `Indeterminate`).
    Multiple,
}

fn collect_roots(state: &TreeState) -> Vec<TreeItem> {
    let mut roots = Vec::new();
    let mut ix = 0;
    while let Some(entry) = state.entry(ix) {
        if entry.is_root() {
            roots.push(entry.item().clone());
        }
        ix += 1;
    }
    roots
}

fn find_item<'a>(roots: &'a [TreeItem], target_id: &SharedString) -> Option<&'a TreeItem> {
    for root in roots {
        if &root.id == target_id {
            return Some(root);
        }
        if let Some(found) = find_item(&root.children, target_id) {
            return Some(found);
        }
    }
    None
}

fn collect_subtree_ids(item: &TreeItem, out: &mut Vec<SharedString>) {
    out.push(item.id.clone());
    for child in &item.children {
        collect_subtree_ids(child, out);
    }
}

/// Computes the WinUI 3 hierarchical tri-state [`CheckboxState`] of `item` given the currently
/// checked node identifiers `selected`.
///
/// - Leaf nodes are [`CheckboxState::Checked`] iff `selected` contains `item.id`.
/// - Folder nodes evaluate all children recursively: all checked -> [`CheckboxState::Checked`],
///   some checked or any child indeterminate -> [`CheckboxState::Indeterminate`], none checked ->
///   [`CheckboxState::Checked`] if `item.id` itself was seeded, else [`CheckboxState::Unchecked`].
pub(crate) fn compute_node_checkbox_state(
    item: &TreeItem,
    selected: &HashSet<SharedString>,
) -> CheckboxState {
    if item.children.is_empty() {
        return if selected.contains(&item.id) {
            CheckboxState::Checked
        } else {
            CheckboxState::Unchecked
        };
    }

    let mut all_checked = true;
    let mut any_checked_or_indeterminate = false;
    for child in &item.children {
        match compute_node_checkbox_state(child, selected) {
            CheckboxState::Checked => {
                any_checked_or_indeterminate = true;
            }
            CheckboxState::Indeterminate => {
                all_checked = false;
                any_checked_or_indeterminate = true;
            }
            CheckboxState::Unchecked => {
                all_checked = false;
            }
        }
    }

    if all_checked {
        CheckboxState::Checked
    } else if any_checked_or_indeterminate {
        CheckboxState::Indeterminate
    } else if selected.contains(&item.id) {
        CheckboxState::Checked
    } else {
        CheckboxState::Unchecked
    }
}

fn reconcile_ancestors(item: &TreeItem, selected: &mut HashSet<SharedString>) -> CheckboxState {
    if item.children.is_empty() {
        return if selected.contains(&item.id) {
            CheckboxState::Checked
        } else {
            CheckboxState::Unchecked
        };
    }

    let mut all_checked = true;
    let mut any_active = false;
    for child in &item.children {
        match reconcile_ancestors(child, selected) {
            CheckboxState::Checked => {
                any_active = true;
            }
            CheckboxState::Indeterminate => {
                all_checked = false;
                any_active = true;
            }
            CheckboxState::Unchecked => {
                all_checked = false;
            }
        }
    }

    if all_checked {
        selected.insert(item.id.clone());
        CheckboxState::Checked
    } else {
        selected.remove(&item.id);
        if any_active {
            CheckboxState::Indeterminate
        } else {
            CheckboxState::Unchecked
        }
    }
}

/// Computes the next selected node IDs when toggling `target_id` in [`TreeSelectionMode::Multiple`]
/// with full WinUI 3 hierarchical tri-state propagation (downward to descendants, upward to ancestors).
pub(crate) fn toggle_tree_selection_hierarchical(
    roots: &[TreeItem],
    current: &[SharedString],
    target_id: &SharedString,
) -> Vec<SharedString> {
    let mut selected: HashSet<SharedString> = current.iter().cloned().collect();

    if let Some(target_item) = find_item(roots, target_id) {
        let cur_state = compute_node_checkbox_state(target_item, &selected);
        let next_checked = cur_state != CheckboxState::Checked;

        let mut subtree_ids = Vec::new();
        collect_subtree_ids(target_item, &mut subtree_ids);
        if next_checked {
            for id in subtree_ids {
                selected.insert(id);
            }
        } else {
            for id in subtree_ids {
                selected.remove(&id);
            }
        }

        for root in roots {
            let _ = reconcile_ancestors(root, &mut selected);
        }
    } else if !selected.remove(target_id) {
        selected.insert(target_id.clone());
    }

    // Emit deterministic pre-order traversal of checked IDs in the tree, followed by any external IDs.
    let mut ordered = Vec::with_capacity(selected.len());
    let mut seen = HashSet::new();
    for root in roots {
        let mut all_ids = Vec::new();
        collect_subtree_ids(root, &mut all_ids);
        for id in all_ids {
            if selected.contains(&id) && seen.insert(id.clone()) {
                ordered.push(id);
            }
        }
    }
    for id in current {
        if selected.contains(id) && seen.insert(id.clone()) {
            ordered.push(id.clone());
        }
    }
    ordered
}

struct VirtualTreeHost {
    state: Rc<TreeRenderContext>,
}

impl Render for VirtualTreeHost {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

struct TreeRenderContext {
    tree_id: ElementId,
    state: Entity<TreeState>,
    roots: Rc<Vec<TreeItem>>,
    entries: Vec<TreeEntry>,
    state_selected_ix: Option<usize>,
    selection_mode: TreeSelectionMode,
    selected_ids: Rc<Vec<SharedString>>,
    selected_set: Rc<HashSet<SharedString>>,
    tree_disabled: bool,
    row_height: Pixels,
    theme: WinUiTheme,
    focus_handles: Vec<FocusHandle>,
    enabled_flags: Vec<bool>,
    icon_resolver: Option<IconResolver>,
    item_a11y_prefix: SharedString,
    on_select: Option<SelectHandler>,
    on_selection_change: Option<SelectionChangeHandler>,
}

fn update_tree_entry(
    state: &Entity<TreeState>,
    target_id: &SharedString,
    target_expanded: Option<bool>,
    toggle_if_folder: bool,
    cx: &mut App,
) {
    state.update(cx, |st, cx| {
        let mut roots = Vec::new();
        let mut ix = 0;
        let mut found_folder: Option<(TreeItem, bool)> = None;
        while let Some(entry) = st.entry(ix) {
            if entry.is_root() {
                roots.push(entry.item().clone());
            }
            if &entry.item().id == target_id && entry.is_folder() {
                found_folder = Some((entry.item().clone(), entry.is_expanded()));
            }
            ix += 1;
        }

        let mut changed_expansion = false;
        if let Some((item, cur_expanded)) = found_folder {
            let next_expanded = target_expanded.unwrap_or(if toggle_if_folder {
                !cur_expanded
            } else {
                cur_expanded
            });
            if next_expanded != cur_expanded {
                let _ = item.expanded(next_expanded);
                changed_expansion = true;
            }
        }

        if changed_expansion {
            st.set_items(roots, cx);
        }

        let next_ix = st.index_of(target_id);
        st.set_selected_index(next_ix, cx);
    });
}

fn render_tree_row(
    ctx: &TreeRenderContext,
    ix: usize,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let entry = &ctx.entries[ix];
    let item = entry.item();
    let item_id = item.id.clone();
    let is_folder = entry.is_folder();
    let is_expanded = entry.is_expanded();
    let disabled = ctx.tree_disabled || entry.is_disabled();
    let direction = ctx.theme.layout.direction;
    let radius = control_radius();

    let state_selected = ctx.state_selected_ix == Some(ix);
    let check_state = if ctx.selection_mode == TreeSelectionMode::Multiple {
        compute_node_checkbox_state(item, &ctx.selected_set)
    } else if ctx.selected_set.contains(&item_id) {
        CheckboxState::Checked
    } else {
        CheckboxState::Unchecked
    };
    let is_selected = match ctx.selection_mode {
        TreeSelectionMode::None => false,
        TreeSelectionMode::Single => {
            if ctx.selected_ids.is_empty() {
                state_selected
            } else {
                check_state == CheckboxState::Checked || state_selected
            }
        }
        TreeSelectionMode::Multiple => check_state == CheckboxState::Checked,
    };

    let handle = ctx.focus_handles[ix].clone();
    let focus_visible = !disabled && is_keyboard_focused(&handle, window);

    let row_bg = if disabled {
        resolve_color_role(ColorRole::SubtleFillDisabled, &ctx.theme)
    } else if is_selected {
        resolve_color_role(ColorRole::SubtleFillSecondary, &ctx.theme)
    } else {
        resolve_color_role(ColorRole::SubtleFillTransparent, &ctx.theme)
    };
    let hover_bg = if is_selected {
        resolve_color_role(ColorRole::SubtleFillTertiary, &ctx.theme)
    } else {
        resolve_color_role(ColorRole::SubtleFillSecondary, &ctx.theme)
    };
    let active_bg = if is_selected {
        resolve_color_role(ColorRole::SubtleFillSecondary, &ctx.theme)
    } else {
        resolve_color_role(ColorRole::SubtleFillTertiary, &ctx.theme)
    };
    let fg_role = if disabled {
        ColorRole::TextFillDisabled
    } else {
        ColorRole::TextFillPrimary
    };
    let border_color = subtle_selected_border(is_selected, &ctx.theme);

    let indent = px(12.0 + (entry.depth() as f32) * 20.0);
    let row_el_id = ElementId::Name(format!("{}-node-{}", ctx.tree_id, item_id).into());
    let row_pointer = PointerState::use_state(&row_el_id, window, cx);
    let (hovered, pressed) = PointerState::snapshot(&row_pointer, disabled, cx);
    let animated_row_bg = animated_hsla(
        &row_el_id, row_bg, hover_bg, active_bg, row_bg, hovered, pressed, disabled, &ctx.theme,
        window, cx,
    );
    let mut row = apply_a11y(
        div().id(row_el_id).test_support(),
        Role::TreeItem,
        Some(item.label.clone()),
        None,
        Some(SharedString::from(format!(
            "{}.{item_id}",
            ctx.item_a11y_prefix
        ))),
    )
    .aria_selected(is_selected)
    .aria_level(entry.depth() + 1)
    .aria_position_in_set(ix + 1)
    .aria_size_of_set(ctx.entries.len())
    .relative()
    .w_full()
    .flex_shrink_0()
    .min_h(ctx.row_height)
    .h(ctx.row_height)
    .rounded(radius)
    .bg(animated_row_bg)
    .border_1()
    .border_color(border_color)
    .items_center()
    .gap(px(8.0))
    .pr(px(12.0));

    if is_folder {
        row = row.aria_expanded(is_expanded);
    }

    row = pad_start(row_for_direction(row, direction), indent, direction);

    let toggle_check = {
        let roots = ctx.roots.clone();
        let selected_ids_cb = ctx.selected_ids.clone();
        let on_selection_change_cb = ctx.on_selection_change.clone();
        let clicked_id = item_id.clone();
        Rc::new(move |window: &mut Window, cx: &mut App| {
            if let Some(cb) = on_selection_change_cb.as_ref() {
                let next =
                    toggle_tree_selection_hierarchical(&roots, &selected_ids_cb, &clicked_id);
                cb(&next, window, cx);
            }
            window.refresh();
        })
    };

    if !disabled {
        let state_entity = ctx.state.clone();
        let on_select_cb = ctx.on_select.clone();
        let clicked_id = item_id.clone();
        let selection_mode = ctx.selection_mode;
        let toggle_check_invoke = toggle_check.clone();

        let invoke = Rc::new(
            move |target_expanded: Option<bool>,
                  toggle_if_folder: bool,
                  toggle_selection: bool,
                  window: &mut Window,
                  cx: &mut App| {
                update_tree_entry(
                    &state_entity,
                    &clicked_id,
                    target_expanded,
                    toggle_if_folder,
                    cx,
                );
                if let Some(cb) = on_select_cb.as_ref() {
                    cb(&clicked_id, window, cx);
                }
                if selection_mode == TreeSelectionMode::Multiple && toggle_selection {
                    toggle_check_invoke(window, cx);
                } else {
                    window.refresh();
                }
            },
        );

        let invoke_click = invoke.clone();
        let invoke_a11y = invoke.clone();
        let invoke_key = invoke.clone();
        let handles_for_key = ctx.focus_handles.clone();
        let enabled_for_key = ctx.enabled_flags.clone();
        let toggle_folder_on_row_click = selection_mode != TreeSelectionMode::Multiple;

        row = attach_pointer_tracking(row, row_pointer, false)
            .track_focus(&handle)
            .on_click(move |event, window, cx| {
                if matches!(event, gpui::ClickEvent::Keyboard(_)) {
                    return;
                }
                cx.stop_propagation();
                invoke_click(None, toggle_folder_on_row_click, true, window, cx);
            })
            .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                invoke_a11y(None, toggle_folder_on_row_click, true, window, cx);
            })
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                let key = event.keystroke.key.as_str();
                if is_activation_key(key) {
                    invoke_key(None, toggle_folder_on_row_click, true, window, cx);
                    cx.stop_propagation();
                    return;
                }
                if is_folder {
                    let expand_key = match direction {
                        Direction::Ltr => "right",
                        Direction::Rtl => "left",
                    };
                    let collapse_key = match direction {
                        Direction::Ltr => "left",
                        Direction::Rtl => "right",
                    };
                    if key == expand_key {
                        invoke_key(Some(true), false, false, window, cx);
                        cx.stop_propagation();
                        return;
                    }
                    if key == collapse_key {
                        invoke_key(Some(false), false, false, window, cx);
                        cx.stop_propagation();
                        return;
                    }
                }
                let pairs: Vec<(&FocusHandle, bool)> = handles_for_key
                    .iter()
                    .zip(enabled_for_key.iter().copied())
                    .collect();
                if move_roving_focus(&pairs, key, Axis::Vertical, direction, window, cx).is_some() {
                    cx.stop_propagation();
                }
            });

        if is_folder {
            let invoke_expand = invoke.clone();
            let invoke_collapse = invoke;
            row = row
                .on_a11y_action(AccessibleAction::Expand, move |_, window, cx| {
                    invoke_expand(Some(true), false, false, window, cx);
                })
                .on_a11y_action(AccessibleAction::Collapse, move |_, window, cx| {
                    invoke_collapse(Some(false), false, false, window, cx);
                });
        }
    }

    // Accent selection pill (3 × 16 epx flush at the logical start edge)
    if ctx.selection_mode != TreeSelectionMode::None
        && let Some(pill) =
            selection_indicator_overlay(is_selected, disabled, px(16.0), direction, &ctx.theme)
    {
        row = row.child(pill);
    }

    // Chevron disclosure button (16 × 16 epx)
    if is_folder {
        let chevron = if is_expanded {
            IconName::ChevronDown
        } else {
            IconName::ChevronRight
        };
        let toggle_id = ElementId::Name(format!("{}-toggle-{}", ctx.tree_id, item_id).into());
        let toggle_pointer = PointerState::use_state(&toggle_id, window, cx);
        let (toggle_hovered, toggle_pressed) =
            PointerState::snapshot(&toggle_pointer, disabled, cx);
        let toggle_bg = animated_hsla(
            &toggle_id,
            gpui::transparent_black(),
            hover_bg,
            active_bg,
            gpui::transparent_black(),
            toggle_hovered,
            toggle_pressed,
            disabled,
            &ctx.theme,
            window,
            cx,
        );
        let mut chevron_btn = div()
            .id(toggle_id)
            .test_support()
            .size(px(16.0))
            .flex_shrink_0()
            .rounded(radius)
            .bg(toggle_bg)
            .flex()
            .items_center()
            .justify_center()
            .child(
                Icon::new(chevron)
                    .size(px(12.0))
                    .color_spec(ColorRole::TextFillSecondary),
            );
        if !disabled {
            let state_entity = ctx.state.clone();
            let clicked_id = item_id.clone();
            chevron_btn = attach_pointer_tracking(chevron_btn, toggle_pointer, false).on_click(
                move |_, window, cx| {
                    cx.stop_propagation();
                    update_tree_entry(&state_entity, &clicked_id, None, true, cx);
                    window.refresh();
                },
            );
        }
        row = row.child(chevron_btn);
    } else {
        row = row.child(div().w(px(16.0)).flex_shrink_0());
    }

    // Optional hierarchical tri-state multi-select checkbox
    if ctx.selection_mode == TreeSelectionMode::Multiple {
        let check_el_id = ElementId::Name(format!("{}-check-{}", ctx.tree_id, item_id).into());
        let mut cb_el = BaseCheckbox::new(check_el_id)
            .state(check_state.to_base())
            .disabled(disabled)
            .accessibility_label(item.label.clone())
            .accessibility_id(SharedString::from(format!(
                "{}.{item_id}.check",
                ctx.item_a11y_prefix
            )))
            .flex()
            .items_center()
            .justify_center()
            .child(tri_state_checkbox_indicator(
                check_state,
                disabled,
                &ctx.theme,
            ));
        if !disabled {
            let toggle_cb = toggle_check.clone();
            let toggle_a11y = toggle_check;
            // UIA `TogglePattern.Toggle` (and `Invoke`) arrive as AccessKit `Click`. Without an
            // explicit listener GPUI synthesizes a pointer click at the node centre, which can land
            // on the row (toggling twice) or miss a virtualized row entirely, so wire the toggle
            // directly to the hierarchical tri-state propagation.
            cb_el = cb_el
                .on_change(move |_, _, window, cx| {
                    cx.stop_propagation();
                    toggle_cb(window, cx);
                })
                .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                    toggle_a11y(window, cx);
                });
        }
        row = row.child(cb_el);
    }

    // Node icon
    let icon_name = if let Some(resolver) = ctx.icon_resolver.as_ref() {
        resolver(entry)
    } else if is_folder {
        Some(if is_expanded {
            IconName::FolderOpen
        } else {
            IconName::Folder
        })
    } else {
        Some(IconName::Document)
    };
    if let Some(icon_name) = icon_name {
        row = row.child(
            Icon::new(icon_name)
                .size(px(16.0))
                .filled(is_selected)
                .color_spec(if is_selected && !disabled {
                    ColorRole::AccentTextFillPrimary
                } else {
                    fg_role
                }),
        );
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

/// WinUI 3 `TreeView` backed by [`TreeState`] and `gpui_base::VirtualList` with Fluent chevron
/// disclosure, Accent selection pill, hierarchical tri-state multi-select checkboxes,
/// virtualized visible nodes, and keyboard navigation.
#[derive(IntoElement)]
pub struct TreeView {
    id: ElementId,
    state: Entity<TreeState>,
    selection_mode: TreeSelectionMode,
    selected_ids: Vec<SharedString>,
    height: Pixels,
    scroll_handle: Option<VirtualListScrollHandle>,
    disabled: bool,
    icon_resolver: Option<IconResolver>,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    item_accessibility_id_prefix: Option<SharedString>,
    on_select: Option<SelectHandler>,
    on_selection_change: Option<SelectionChangeHandler>,
}

impl TreeView {
    /// Creates a new [`TreeView`] backed by a caller-owned `Entity<TreeState>`.
    pub fn new(id: impl Into<ElementId>, state: &Entity<TreeState>) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            selection_mode: TreeSelectionMode::Single,
            selected_ids: Vec::new(),
            height: px(220.0),
            scroll_handle: None,
            disabled: false,
            icon_resolver: None,
            accessibility_label: None,
            accessibility_id: None,
            item_accessibility_id_prefix: None,
            on_select: None,
            on_selection_change: None,
        }
    }

    /// Sets the [`TreeSelectionMode`] (`None`, `Single`, or `Multiple`).
    pub fn selection_mode(mut self, mode: TreeSelectionMode) -> Self {
        self.selection_mode = mode;
        self
    }

    /// Sets the controlled selected node identifiers (used for [`TreeSelectionMode::Multiple`] checkboxes
    /// or to synchronize selection highlight externally).
    pub fn selected_ids(mut self, ids: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.selected_ids = ids.into_iter().map(Into::into).collect();
        self
    }

    /// Sets the fixed viewport height for the virtualized tree list (defaults to `220 epx`).
    pub fn height(mut self, height: impl Into<Pixels>) -> Self {
        self.height = height.into();
        self
    }

    /// Attaches a caller-owned [`VirtualListScrollHandle`] for programmatic scrolling.
    pub fn track_scroll(mut self, handle: &VirtualListScrollHandle) -> Self {
        self.scroll_handle = Some(handle.clone());
        self
    }

    /// Disables user interaction on this tree view.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Overrides the default folder/document Fluent icon for each tree entry.
    pub fn icon_for(mut self, resolver: impl Fn(&TreeEntry) -> Option<IconName> + 'static) -> Self {
        self.icon_resolver = Some(Rc::new(resolver));
        self
    }

    /// Sets the accessible label for the tree container.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` for the tree container.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Sets a prefix for per-row UIA `AutomationId`s (e.g. `"gallery.collections.tree"` -> `"gallery.collections.tree.<item_id>"`).
    pub fn item_accessibility_id_prefix(mut self, prefix: impl Into<SharedString>) -> Self {
        self.item_accessibility_id_prefix = Some(prefix.into());
        self
    }

    /// Registers a callback invoked when a node is selected/activated.
    pub fn on_select(
        mut self,
        callback: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(callback));
        self
    }

    /// Registers a callback invoked with updated checked node IDs in [`TreeSelectionMode::Multiple`].
    pub fn on_selection_change(
        mut self,
        callback: impl Fn(&[SharedString], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_selection_change = Some(Rc::new(callback));
        self
    }
}

impl RenderOnce for TreeView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = (*current_winui_theme(window, cx)).clone();
        let radius = control_radius();
        let row_height = px(theme.layout.metrics().tree_item_height.max(28.0));
        let border = resolve_color_role(ColorRole::ControlStrokeDefault, &theme);

        let (entries, roots, state_selected_ix) = {
            let st = self.state.read(cx);
            let mut list = Vec::new();
            let mut ix = 0;
            while let Some(entry) = st.entry(ix) {
                list.push(entry.clone());
                ix += 1;
            }
            (list, collect_roots(st), st.selected_index())
        };
        let entry_count = entries.len();

        let focus_handles_entity = window.use_keyed_state(
            ElementId::Name(format!("{}-tree-handles", self.id).into()),
            cx,
            |_, _| Vec::<FocusHandle>::new(),
        );
        focus_handles_entity.update(cx, |handles, cx| {
            while handles.len() < entry_count {
                handles.push(cx.focus_handle());
            }
            handles.truncate(entry_count);
        });
        let focus_handles = focus_handles_entity.read(cx).clone();
        let enabled_flags: Vec<bool> = entries
            .iter()
            .map(|e| !self.disabled && !e.is_disabled())
            .collect();

        let item_a11y_prefix = self
            .item_accessibility_id_prefix
            .or_else(|| self.accessibility_id.clone())
            .unwrap_or_else(|| SharedString::from(format!("{}", self.id)));

        let selected_set: HashSet<SharedString> = self.selected_ids.iter().cloned().collect();
        let render_ctx = Rc::new(TreeRenderContext {
            tree_id: self.id.clone(),
            state: self.state,
            roots: Rc::new(roots),
            entries,
            state_selected_ix,
            selection_mode: self.selection_mode,
            selected_ids: Rc::new(self.selected_ids),
            selected_set: Rc::new(selected_set),
            tree_disabled: self.disabled,
            row_height,
            theme,
            focus_handles,
            enabled_flags,
            icon_resolver: self.icon_resolver,
            item_a11y_prefix,
            on_select: self.on_select,
            on_selection_change: self.on_selection_change,
        });

        let scroll_handle = self.scroll_handle.unwrap_or_else(|| {
            window
                .use_keyed_state(
                    ElementId::Name(format!("{}-tree-scroll", self.id).into()),
                    cx,
                    |_, _| VirtualListScrollHandle::new(),
                )
                .read(cx)
                .clone()
        });
        let host = window.use_keyed_state(
            ElementId::Name(format!("{}-tree-vhost", self.id).into()),
            cx,
            |_, _| VirtualTreeHost {
                state: render_ctx.clone(),
            },
        );
        host.update(cx, |h, _| {
            h.state = render_ctx.clone();
        });

        let item_sizes: Rc<Vec<Size<Pixels>>> = Rc::new(
            (0..entry_count)
                .map(|_| size(px(320.0), row_height))
                .collect(),
        );
        let vlist = v_virtual_list(
            host,
            ElementId::Name(format!("{}-tree-vlist", self.id).into()),
            item_sizes,
            |host, visible_range, window, cx| {
                let state = host.state.clone();
                visible_range
                    .map(|ix| render_tree_row(&state, ix, window, cx))
                    .collect()
            },
        )
        .track_scroll(&scroll_handle)
        .with_sizing_behavior(ListSizingBehavior::Infer)
        .size_full()
        .gap(px(4.0));

        let scrollbar = Scrollbar::vertical(&scroll_handle).id(ElementId::Name(
            format!("{}-tree-scrollbar", self.id).into(),
        ));

        apply_a11y(
            div().id(self.id).test_support(),
            Role::Tree,
            self.accessibility_label,
            None,
            self.accessibility_id,
        )
        .relative()
        .w_full()
        .h(self.height)
        .overflow_hidden()
        .rounded(radius)
        .bg(transparent_black())
        .border_1()
        .border_color(border)
        .px(px(4.0))
        .py(px(2.0))
        .child(vlist)
        .when(entry_count > 0, |this| this.child(scrollbar))
        .a11y_disabled(self.disabled)
    }
}
