//! WinUI 3 `TreeView` backed by `gpui_base::Tree` / `TreeState` with chevron disclosure,
//! WinUI vertical accent pill, optional multi-select checkboxes, and roving keyboard focus.

use std::rc::Rc;

use gpui::{
    AccessibleAction, App, Axis, ElementId, Entity, FocusHandle, InteractiveElement, IntoElement,
    KeyDownEvent, ParentElement, Pixels, RenderOnce, Role, SharedString,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_base::TestSupportExt as _;
use gpui_winui_components::display::{Icon, TextBlock};
use gpui_winui_foundation::{
    A11yDisabledExt as _, ColorRole, Direction, TypeRole, current_winui_theme, move_roving_focus,
    resolve_color_role,
};
use gpui_winui_icons::IconName;

pub use gpui_base::{TreeEntry, TreeEntryState, TreeEvent, TreeItem, TreeState};

use crate::support::{
    accent_selection_pill, apply_a11y, focus_visual_overlay, is_activation_key,
    is_keyboard_focused, pad_start, row_for_direction, selection_checkbox_indicator,
    subtle_selected_border,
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
    /// Nodes display WinUI multi-select checkboxes and toggle independently.
    Multiple,
}

/// WinUI 3 `TreeView` backed by [`TreeState`] with Fluent chevron disclosure,
/// Accent selection pill, optional multi-select checkboxes, and keyboard navigation.
#[derive(IntoElement)]
pub struct TreeView {
    id: ElementId,
    state: Entity<TreeState>,
    selection_mode: TreeSelectionMode,
    selected_ids: Vec<SharedString>,
    height: Pixels,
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

impl RenderOnce for TreeView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = (*current_winui_theme(window, cx)).clone();
        let direction = theme.layout.direction;
        let row_height = px(theme.layout.metrics().list_item_height - 4.0);
        let bg = resolve_color_role(ColorRole::CardBackgroundFillDefault, &theme);
        let border = resolve_color_role(ColorRole::CardStrokeDefault, &theme);

        let (entries, state_selected_ix) = {
            let st = self.state.read(cx);
            let mut list = Vec::new();
            let mut ix = 0;
            while let Some(entry) = st.entry(ix) {
                list.push(entry.clone());
                ix += 1;
            }
            (list, st.selected_index())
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

        let selection_mode = self.selection_mode;
        let selected_ids = Rc::new(self.selected_ids);
        let tree_disabled = self.disabled;
        let icon_resolver = self.icon_resolver;
        let on_select = self.on_select;
        let on_selection_change = self.on_selection_change;
        let item_a11y_prefix = self
            .item_accessibility_id_prefix
            .or_else(|| self.accessibility_id.clone())
            .unwrap_or_else(|| SharedString::from(format!("{}", self.id)));

        let mut rows = Vec::with_capacity(entry_count);
        for (ix, entry) in entries.iter().enumerate() {
            let item = entry.item();
            let item_id = item.id.clone();
            let is_folder = entry.is_folder();
            let is_expanded = entry.is_expanded();
            let disabled = tree_disabled || entry.is_disabled();
            let state_selected = state_selected_ix == Some(ix);
            let is_checked = selected_ids.iter().any(|id| id == &item_id);
            let is_selected = match selection_mode {
                TreeSelectionMode::None => false,
                TreeSelectionMode::Single => {
                    if selected_ids.is_empty() {
                        state_selected
                    } else {
                        is_checked || state_selected
                    }
                }
                TreeSelectionMode::Multiple => is_checked,
            };

            let handle = focus_handles[ix].clone();
            let focus_visible = !disabled && is_keyboard_focused(&handle, window);

            let row_bg = if disabled {
                resolve_color_role(ColorRole::SubtleFillDisabled, &theme)
            } else if is_selected {
                resolve_color_role(ColorRole::SubtleFillSecondary, &theme)
            } else {
                resolve_color_role(ColorRole::SubtleFillTransparent, &theme)
            };
            let hover_bg = resolve_color_role(ColorRole::SubtleFillSecondary, &theme);
            let active_bg = resolve_color_role(ColorRole::SubtleFillTertiary, &theme);
            let fg_role = if disabled {
                ColorRole::TextFillDisabled
            } else {
                ColorRole::TextFillPrimary
            };
            let border_color = subtle_selected_border(is_selected, &theme);

            let indent = px(8.0 + (entry.depth() as f32) * 16.0);
            let row_el_id = ElementId::Name(format!("{}-node-{}", self.id, item_id).into());
            let mut row = apply_a11y(
                div().id(row_el_id).test_support(),
                Role::TreeItem,
                Some(item.label.clone()),
                None,
                Some(SharedString::from(format!("{item_a11y_prefix}.{item_id}"))),
            )
            .aria_selected(is_selected)
            .aria_level(entry.depth() + 1)
            .aria_position_in_set(ix + 1)
            .aria_size_of_set(entry_count)
            .relative()
            .w_full()
            .h(row_height)
            .rounded(px(4.0))
            .bg(row_bg)
            .border_1()
            .border_color(border_color)
            .items_center()
            .gap(px(6.0))
            .pr(px(8.0));

            if is_folder {
                row = row.aria_expanded(is_expanded);
            }

            row = pad_start(row_for_direction(row, direction), indent, direction);

            if !disabled {
                let state_entity = self.state.clone();
                let on_select_cb = on_select.clone();
                let on_selection_change_cb = on_selection_change.clone();
                let selected_ids_cb = selected_ids.clone();
                let clicked_id = item_id.clone();

                let invoke = Rc::new(
                    move |target_expanded: Option<bool>,
                          toggle_if_folder: bool,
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
                        if selection_mode == TreeSelectionMode::Multiple
                            && let Some(cb) = on_selection_change_cb.as_ref()
                        {
                            let mut next = (*selected_ids_cb).clone();
                            if let Some(pos) = next.iter().position(|id| id == &clicked_id) {
                                next.remove(pos);
                            } else {
                                next.push(clicked_id.clone());
                            }
                            cb(&next, window, cx);
                        }
                        window.refresh();
                    },
                );

                let invoke_click = invoke.clone();
                let invoke_a11y = invoke.clone();
                let invoke_key = invoke.clone();
                let handles_for_key = focus_handles.clone();
                let enabled_for_key = enabled_flags.clone();

                row = row
                    .track_focus(&handle)
                    .cursor_pointer()
                    .hover(move |s| s.bg(hover_bg))
                    .active(move |s| s.bg(active_bg))
                    .on_click(move |_, window, cx| {
                        cx.stop_propagation();
                        invoke_click(None, true, window, cx);
                    })
                    .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                        invoke_a11y(None, true, window, cx);
                    })
                    .on_key_down(move |event: &KeyDownEvent, window, cx| {
                        let key = event.keystroke.key.as_str();
                        if is_activation_key(key) {
                            invoke_key(None, true, window, cx);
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
                                invoke_key(Some(true), false, window, cx);
                                cx.stop_propagation();
                                return;
                            }
                            if key == collapse_key {
                                invoke_key(Some(false), false, window, cx);
                                cx.stop_propagation();
                                return;
                            }
                        }
                        let pairs: Vec<(&FocusHandle, bool)> = handles_for_key
                            .iter()
                            .zip(enabled_for_key.iter().copied())
                            .collect();
                        if move_roving_focus(&pairs, key, Axis::Vertical, direction, window, cx)
                            .is_some()
                        {
                            cx.stop_propagation();
                        }
                    });

                if is_folder {
                    let invoke_expand = invoke.clone();
                    let invoke_collapse = invoke;
                    row = row
                        .on_a11y_action(AccessibleAction::Expand, move |_, window, cx| {
                            invoke_expand(Some(true), false, window, cx);
                        })
                        .on_a11y_action(AccessibleAction::Collapse, move |_, window, cx| {
                            invoke_collapse(Some(false), false, window, cx);
                        });
                }
            }

            // Accent selection pill
            if selection_mode != TreeSelectionMode::None {
                row = row.child(accent_selection_pill(is_selected, px(14.0), &theme));
            }

            // Chevron disclosure slot
            if is_folder {
                let chevron = if is_expanded {
                    IconName::ChevronDown
                } else {
                    IconName::ChevronRight
                };
                row = row.child(
                    Icon::new(chevron)
                        .size(px(12.0))
                        .color_spec(ColorRole::TextFillSecondary),
                );
            } else {
                row = row.child(div().w(px(12.0)).flex_shrink_0());
            }

            // Optional multi-select checkbox
            if selection_mode == TreeSelectionMode::Multiple {
                row = row.child(selection_checkbox_indicator(is_checked, disabled, &theme));
            }

            // Node icon
            let icon_name = if let Some(resolver) = icon_resolver.as_ref() {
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

            if let Some(overlay) = focus_visual_overlay(focus_visible, px(4.0), &theme) {
                row = row.child(overlay);
            }

            rows.push(row.a11y_disabled(disabled));
        }

        let container = apply_a11y(
            div().id(self.id).test_support(),
            Role::Tree,
            self.accessibility_label,
            None,
            self.accessibility_id,
        )
        .relative()
        .w_full()
        .h(self.height)
        .overflow_y_scroll()
        .rounded(px(4.0))
        .bg(bg)
        .border_1()
        .border_color(border)
        .p(px(4.0))
        .flex()
        .flex_col()
        .gap(px(2.0))
        .children(rows);

        container.a11y_disabled(self.disabled)
    }
}
