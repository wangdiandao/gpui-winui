//! WinUI 3 `TreeView` backed by `gpui_base::Tree` / `TreeState` with chevron disclosure,
//! WinUI vertical accent pill, optional multi-select checkboxes, and roving keyboard focus.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, Entity, InteractiveElement, IntoElement, ParentElement, Pixels,
    RenderOnce, Role, SharedString, StatefulInteractiveElement, StyleRefinement, Styled, Window,
    div, px,
};
use gpui_base::{TestSupportExt as _, Tree};
use gpui_winui_components::display::{Icon, TextBlock};
use gpui_winui_foundation::{
    A11yDisabledExt as _, ColorRole, TypeRole, current_winui_theme, resolve_color_role,
};
use gpui_winui_icons::IconName;

pub use gpui_base::{TreeEntry, TreeEntryState, TreeEvent, TreeItem, TreeState};

use crate::support::{
    accent_selection_pill, apply_a11y, focus_visual_overlay, is_keyboard_focused, pad_start,
    row_for_direction, selection_checkbox_indicator, subtle_selected_border,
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

impl RenderOnce for TreeView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = (*current_winui_theme(window, cx)).clone();
        let direction = theme.layout.direction;
        let row_height = px(theme.layout.metrics().list_item_height - 4.0);
        let bg = resolve_color_role(ColorRole::CardBackgroundFillDefault, &theme);
        let border = resolve_color_role(ColorRole::CardStrokeDefault, &theme);
        let tree_focus = gpui::Focusable::focus_handle(self.state.read(cx), cx);
        let tree_focus_visible = !self.disabled && is_keyboard_focused(&tree_focus, window);

        let selection_mode = self.selection_mode;
        let selected_ids = Rc::new(self.selected_ids);
        let tree_disabled = self.disabled;
        let icon_resolver = self.icon_resolver;
        let on_select = self.on_select;
        let on_selection_change = self.on_selection_change;
        let item_a11y_prefix = self.item_accessibility_id_prefix;
        let theme_for_items = theme.clone();
        let tree_id = self.id.clone();

        let mut list_style = StyleRefinement::default();
        list_style.size.width = Some(gpui::relative(1.0).into());
        list_style.size.height = Some(gpui::relative(1.0).into());

        let base_tree = Tree::new(&self.state)
            .size_full()
            .list_style(list_style)
            .item(move |_ix, entry, entry_state, _window, _cx| -> AnyElement {
                let item = entry.item();
                let item_id = item.id.clone();
                let disabled = tree_disabled || entry.is_disabled();
                let is_checked = selected_ids.iter().any(|id| id == &item_id);
                let is_selected = match selection_mode {
                    TreeSelectionMode::None => false,
                    TreeSelectionMode::Single => {
                        if selected_ids.is_empty() {
                            entry_state.is_selected()
                        } else {
                            is_checked || entry_state.is_selected()
                        }
                    }
                    TreeSelectionMode::Multiple => is_checked,
                };

                let row_bg = if disabled {
                    resolve_color_role(ColorRole::SubtleFillDisabled, &theme_for_items)
                } else if is_selected {
                    resolve_color_role(ColorRole::SubtleFillSecondary, &theme_for_items)
                } else {
                    resolve_color_role(ColorRole::SubtleFillTransparent, &theme_for_items)
                };
                let hover_bg = resolve_color_role(ColorRole::SubtleFillSecondary, &theme_for_items);
                let fg_role = if disabled {
                    ColorRole::TextFillDisabled
                } else {
                    ColorRole::TextFillPrimary
                };
                let border_color = subtle_selected_border(is_selected, &theme_for_items);

                let indent = px(8.0 + (entry.depth() as f32) * 16.0);
                let row_el_id = ElementId::Name(format!("{}-node-{}", tree_id, item_id).into());
                let mut row = div()
                    .id(row_el_id)
                    .test_support()
                    .w_full()
                    .h(row_height)
                    .rounded(px(4.0))
                    .bg(row_bg)
                    .border_1()
                    .border_color(border_color)
                    .items_center()
                    .gap(px(6.0))
                    .pr(px(8.0));

                if let Some(prefix) = &item_a11y_prefix {
                    row = row.accessibility_id(SharedString::from(format!("{prefix}.{item_id}")));
                }

                row = pad_start(row_for_direction(row, direction), indent, direction);

                if !disabled {
                    let on_select = on_select.clone();
                    let on_selection_change = on_selection_change.clone();
                    let selected_ids = selected_ids.clone();
                    let clicked_id = item_id.clone();
                    row = row
                        .cursor_pointer()
                        .hover(move |s| s.bg(hover_bg))
                        .on_click(move |_, window, cx| {
                            if let Some(cb) = on_select.as_ref() {
                                cb(&clicked_id, window, cx);
                            }
                            if selection_mode == TreeSelectionMode::Multiple
                                && let Some(cb) = on_selection_change.as_ref()
                            {
                                let mut next = (*selected_ids).clone();
                                if let Some(pos) = next.iter().position(|id| id == &clicked_id) {
                                    next.remove(pos);
                                } else {
                                    next.push(clicked_id.clone());
                                }
                                cb(&next, window, cx);
                            }
                        });
                }

                // Accent selection pill
                if selection_mode != TreeSelectionMode::None {
                    row = row.child(accent_selection_pill(
                        is_selected,
                        px(14.0),
                        &theme_for_items,
                    ));
                }

                // Chevron disclosure slot
                if entry.is_folder() {
                    let chevron = if entry.is_expanded() {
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
                    row = row.child(selection_checkbox_indicator(
                        is_checked,
                        disabled,
                        &theme_for_items,
                    ));
                }

                // Node icon
                let icon_name = if let Some(resolver) = icon_resolver.as_ref() {
                    resolver(entry)
                } else if entry.is_folder() {
                    Some(if entry.is_expanded() {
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

                row.a11y_disabled(disabled).into_any_element()
            });

        let mut container = apply_a11y(
            div().id(self.id).test_support(),
            Role::Group,
            self.accessibility_label,
            None,
            self.accessibility_id,
        )
        .relative()
        .w_full()
        .h(self.height)
        .rounded(px(4.0))
        .bg(bg)
        .border_1()
        .border_color(border)
        .p(px(4.0))
        .child(base_tree);

        if let Some(overlay) = focus_visual_overlay(tree_focus_visible, px(4.0), &theme) {
            container = container.child(overlay);
        }

        container.a11y_disabled(self.disabled)
    }
}
