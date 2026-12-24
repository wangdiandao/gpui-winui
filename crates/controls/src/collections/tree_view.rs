//! `TreeView`.
//!
//! Port of `DefaultTreeViewStyle` (`controls/dev/TreeView/TreeView.xaml`) and
//! `MUX_TreeViewItemStyle` (`TreeViewItem.xaml`) at microsoft-ui-xaml
//! `winui3/release/2.5.4-experimental`. Each visible node is a `TreeViewItem`: a
//! `ContentPresenterGrid` (margin `TreeViewItemPresenterMargin`, padding
//! `TreeViewItemPresenterPadding`) with a selection indicator, then a grid indented by
//! 16 px per level (`TreeViewItem::UpdateIndentation`) holding the multi-select check
//! box, the expand/collapse chevron (`GlyphSize` 8, glyphs U+E76C/U+E70D), and the
//! content. Keyboard handling follows `TreeViewItem::HandleExpandCollapse`.

use std::{
    collections::{HashMap, HashSet},
    rc::Rc,
};

use gpui::{
    AnyElement, App, ElementId, FocusHandle, InteractiveElement, IntoElement, MouseButton,
    ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement, StyleRefinement,
    Styled, Window, canvas, div, prelude::FluentBuilder, px,
};
use gpui_base::TestSupportExt;
use gpui_winui_core::{focus::paint_focus_visual, text::TextSpec, theme};
use gpui_winui_theme::{ResourceKey, Theme, Thickness, keys};

use super::{
    parts::{color, font_icon, string},
    selection::SelectionMode,
};
use crate::common::{
    pointer::{expand_actions, keyboard_focused, pointer_state, track_pointer},
    style::StyleExt,
};

/// `TreeViewItem::UpdateIndentation`: 16 px per depth level.
const INDENTATION: f32 = 16.0;
/// `TreeViewItem` `GlyphSize`, `CollapsedGlyph`, and `ExpandedGlyph` defaults.
const GLYPH_SIZE: f32 = 8.0;
const COLLAPSED_GLYPH: &str = "\u{E76C}";
const EXPANDED_GLYPH: &str = "\u{E70D}";
/// `CollapsedGlyph`/`ExpandedGlyph` `TextBlock`: 12x12 with `Padding="2"`.
const GLYPH_BOX: f32 = 12.0;
/// `ExpandCollapseChevron` `Padding="14,0"` (`0,0,14,0` in multi-select).
const CHEVRON_PADDING: f32 = 14.0;
/// `MultiSelectCheckBox` `Width="32"` and `Margin="10,0,0,0"`.
const CHECK_BOX_WIDTH: f32 = 32.0;
const CHECK_BOX_MARGIN: f32 = 10.0;
/// `SelectionIndicator`: 3x16, `RadiusX="2"`.
const INDICATOR_WIDTH: f32 = 3.0;
const INDICATOR_HEIGHT: f32 = 16.0;
const INDICATOR_RADIUS: f32 = 2.0;

/// What a node shows.
#[derive(Clone)]
enum NodeContent {
    Text(SharedString),
    Element(super::list_view::ElementBuilder),
}

/// A `TreeViewNode`: an item of a [`TreeView`], identified by a key that is unique in the
/// tree.
#[derive(Clone)]
pub struct TreeViewNode {
    key: SharedString,
    label: SharedString,
    content: NodeContent,
    children: Vec<TreeViewNode>,
    expanded: bool,
}

impl TreeViewNode {
    fn has_descendant(&self, key: &SharedString) -> bool {
        self.children
            .iter()
            .any(|child| child.key == *key || child.has_descendant(key))
    }

    /// A node identified by `key` that shows `text`.
    pub fn new(key: impl Into<SharedString>, text: impl Into<SharedString>) -> Self {
        let text = text.into();
        Self {
            key: key.into(),
            label: text.clone(),
            content: NodeContent::Text(text),
            children: Vec::new(),
            expanded: false,
        }
    }

    /// Shows an element instead of the text (an `ItemTemplate`); the text stays the
    /// accessible name.
    pub fn content(
        mut self,
        content: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.content = NodeContent::Element(Rc::new(content));
        self
    }

    /// Adds a child node.
    pub fn child(mut self, child: TreeViewNode) -> Self {
        self.children.push(child);
        self
    }

    /// Adds child nodes.
    pub fn children(mut self, children: impl IntoIterator<Item = TreeViewNode>) -> Self {
        self.children.extend(children);
        self
    }

    /// Sets the initial `IsExpanded`.
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }

    /// The node's key.
    pub fn key(&self) -> &SharedString {
        &self.key
    }

    fn descendants(&self, out: &mut Vec<SharedString>) {
        for child in &self.children {
            out.push(child.key.clone());
            child.descendants(out);
        }
    }
}

type KeyHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
type KeysHandler = Rc<dyn Fn(&[SharedString], &mut Window, &mut App)>;

/// A `TreeView`: a hierarchy of nodes that expand and collapse.
///
/// The control keeps which nodes are expanded; the selection is controlled.
///
/// ```
/// use gpui_winui_controls::collections::{TreeView, TreeViewNode};
///
/// let tree = TreeView::new(
///     "files",
///     [TreeViewNode::new("docs", "Documents")
///         .expanded(true)
///         .child(TreeViewNode::new("docs/plan", "Plan"))],
/// )
/// .selected(["docs/plan".into()])
/// .on_selection_changed(|keys, _, _| println!("{keys:?}"));
/// ```
#[derive(IntoElement)]
pub struct TreeView {
    id: ElementId,
    roots: Vec<TreeViewNode>,
    mode: SelectionMode,
    selected: Vec<SharedString>,
    on_selection_changed: Option<KeysHandler>,
    on_item_invoked: Option<KeyHandler>,
    on_expanding: Option<KeyHandler>,
    on_collapsed: Option<KeyHandler>,
    label: Option<SharedString>,
    style: StyleRefinement,
}

impl Styled for TreeView {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl TreeView {
    /// A tree of `roots` (`RootNodes`).
    pub fn new(id: impl Into<ElementId>, roots: impl IntoIterator<Item = TreeViewNode>) -> Self {
        Self {
            id: id.into(),
            roots: roots.into_iter().collect(),
            mode: SelectionMode::Single,
            selected: Vec::new(),
            on_selection_changed: None,
            on_item_invoked: None,
            on_expanding: None,
            on_collapsed: None,
            label: None,
            style: StyleRefinement::default(),
        }
    }

    /// Sets `SelectionMode`: `None`, `Single` (default), or `Multiple` (check boxes).
    pub fn selection_mode(mut self, mode: SelectionMode) -> Self {
        self.mode = match mode {
            SelectionMode::Extended => SelectionMode::Single,
            mode => mode,
        };
        self
    }

    /// The keys of the selected nodes.
    pub fn selected(mut self, keys: impl IntoIterator<Item = SharedString>) -> Self {
        self.selected = keys.into_iter().collect();
        self
    }

    /// Handles `SelectionChanged` with the new selected keys. Apply them to keep them.
    pub fn on_selection_changed(
        mut self,
        handler: impl Fn(&[SharedString], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_selection_changed = Some(Rc::new(handler));
        self
    }

    /// Handles `ItemInvoked`.
    pub fn on_item_invoked(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_item_invoked = Some(Rc::new(handler));
        self
    }

    /// Handles `Expanding`.
    pub fn on_expanding(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_expanding = Some(Rc::new(handler));
        self
    }

    /// Handles `Collapsed`.
    pub fn on_collapsed(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_collapsed = Some(Rc::new(handler));
        self
    }

    /// Sets the accessible name.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

/// A visible row.
struct Row {
    node: TreeViewNode,
    depth: usize,
    parent: Option<usize>,
    position: (usize, usize),
}

fn flatten(
    nodes: &[TreeViewNode],
    depth: usize,
    parent: Option<usize>,
    expanded: &HashMap<SharedString, bool>,
    rows: &mut Vec<Row>,
) {
    for (index, node) in nodes.iter().enumerate() {
        let row = rows.len();
        rows.push(Row {
            node: node.clone(),
            depth,
            parent,
            position: (index + 1, nodes.len()),
        });
        if is_expanded(node, expanded) {
            flatten(&node.children, depth + 1, Some(row), expanded, rows);
        }
    }
}

fn is_expanded(node: &TreeViewNode, expanded: &HashMap<SharedString, bool>) -> bool {
    !node.children.is_empty() && expanded.get(&node.key).copied().unwrap_or(node.expanded)
}

/// `TreeNodeSelectionState`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TreeNodeSelectionState {
    /// Not selected and no descendant selected.
    Unselected,
    /// Some descendants selected.
    PartialSelected,
    /// Selected.
    Selected,
}

/// The multi-select state of `node` given the selected keys.
pub fn tree_selection_state(
    node: &TreeViewNode,
    selected: &[SharedString],
) -> TreeNodeSelectionState {
    if selected.contains(&node.key) {
        return TreeNodeSelectionState::Selected;
    }
    let mut descendants = Vec::new();
    node.descendants(&mut descendants);
    if descendants.iter().any(|key| selected.contains(key)) {
        TreeNodeSelectionState::PartialSelected
    } else {
        TreeNodeSelectionState::Unselected
    }
}

/// Multi-select toggling as `ViewModel` does it: the node and its descendants take the
/// new state, then each ancestor is selected exactly when all its children are.
pub fn toggle_tree_selection(
    roots: &[TreeViewNode],
    key: &SharedString,
    selected: &[SharedString],
) -> Vec<SharedString> {
    fn find<'a>(nodes: &'a [TreeViewNode], key: &SharedString) -> Option<&'a TreeViewNode> {
        nodes.iter().find_map(|node| {
            if &node.key == key {
                Some(node)
            } else {
                find(&node.children, key)
            }
        })
    }
    fn settle(node: &TreeViewNode, set: &mut Vec<SharedString>) -> bool {
        if node.children.is_empty() {
            return set.contains(&node.key);
        }
        let mut all = true;
        for child in &node.children {
            all &= settle(child, set);
        }
        set.retain(|k| k != &node.key);
        if all {
            set.push(node.key.clone());
        }
        all
    }
    let mut set = selected.to_vec();
    let Some(node) = find(roots, key) else {
        return set;
    };
    let select = tree_selection_state(node, selected) != TreeNodeSelectionState::Selected;
    let mut affected = vec![node.key.clone()];
    node.descendants(&mut affected);
    set.retain(|k| !affected.contains(k));
    if select {
        set.extend(affected);
    }
    for root in roots {
        settle(root, &mut set);
    }
    set
}

struct TreeState {
    expanded: HashMap<SharedString, bool>,
    focus: HashMap<SharedString, FocusHandle>,
    current: Option<SharedString>,
}

struct Shared {
    roots: Vec<TreeViewNode>,
    mode: SelectionMode,
    selected: Vec<SharedString>,
    on_selection_changed: Option<KeysHandler>,
    on_item_invoked: Option<KeyHandler>,
    on_expanding: Option<KeyHandler>,
    on_collapsed: Option<KeyHandler>,
    state: gpui::Entity<TreeState>,
}

impl Shared {
    fn set_expanded(&self, node: &TreeViewNode, expanded: bool, window: &mut Window, cx: &mut App) {
        self.state.update(cx, |state, _| {
            state.expanded.insert(node.key.clone(), expanded);
        });
        // Collapsing hides the focused descendant: the focus moves to the node.
        let state = self.state.read(cx);
        let hides_focus = !expanded
            && state.current.as_ref().is_some_and(|key| {
                node.has_descendant(key)
                    && state
                        .focus
                        .get(key)
                        .is_some_and(|focus| focus.is_focused(window))
            });
        if hides_focus {
            self.focus(&node.key, window, cx);
        }
        let handler = if expanded {
            &self.on_expanding
        } else {
            &self.on_collapsed
        };
        if let Some(handler) = handler {
            handler(&node.key, window, cx);
        }
        window.refresh();
    }

    fn select(&self, key: &SharedString, window: &mut Window, cx: &mut App) {
        let next = match self.mode {
            SelectionMode::None => return,
            SelectionMode::Multiple => toggle_tree_selection(&self.roots, key, &self.selected),
            _ => vec![key.clone()],
        };
        if next != self.selected
            && let Some(handler) = &self.on_selection_changed
        {
            handler(&next, window, cx);
        }
    }

    fn focus(&self, key: &SharedString, window: &mut Window, cx: &mut App) {
        let focus = self.state.update(cx, |state, cx| {
            state.current = Some(key.clone());
            state
                .focus
                .entry(key.clone())
                .or_insert_with(|| cx.focus_handle())
                .clone()
        });
        focus.focus(window, cx);
    }

    fn click(&self, key: &SharedString, window: &mut Window, cx: &mut App) {
        self.focus(key, window, cx);
        if let Some(handler) = &self.on_item_invoked {
            handler(key, window, cx);
        }
        // With `SelectionMode="Multiple"` the inner list selects nothing: only the check
        // boxes and Space change the selection.
        if self.mode != SelectionMode::Multiple {
            self.select(key, window, cx);
        }
    }

    fn key_down(&self, key: &str, rows: &[Row], window: &mut Window, cx: &mut App) -> bool {
        if rows.is_empty() {
            return false;
        }
        let current_key = self.state.read(cx).current.clone();
        let current = current_key
            .and_then(|k| rows.iter().position(|row| row.node.key == k))
            .unwrap_or(0);
        let row = &rows[current];
        let expanded = is_expanded(&row.node, &self.state.read(cx).expanded);
        let target = match key {
            "up" => current.checked_sub(1),
            "down" => (current + 1 < rows.len()).then_some(current + 1),
            "home" => Some(0),
            "end" => Some(rows.len() - 1),
            "left" if expanded => {
                self.set_expanded(&row.node, false, window, cx);
                return true;
            }
            "left" => row.parent,
            "right" if !expanded && !row.node.children.is_empty() => {
                self.set_expanded(&row.node, true, window, cx);
                return true;
            }
            "right" if expanded => Some(current + 1),
            "space" if self.mode == SelectionMode::Multiple => {
                self.select(&row.node.key.clone(), window, cx);
                return true;
            }
            _ => return false,
        };
        if let Some(target) = target.and_then(|target| rows.get(target)) {
            let key = target.node.key.clone();
            self.focus(&key, window, cx);
            // Selection follows focus in single selection (`TreeViewList` is a ListView).
            if self.mode == SelectionMode::Single {
                self.select(&key, window, cx);
            }
            window.refresh();
        }
        true
    }
}

#[derive(Clone, Copy)]
struct ItemState {
    selected: bool,
    pointer_over: bool,
    pressed: bool,
}

impl ItemState {
    /// `CommonStates` setters: (background, foreground, indicator, indicator opacity).
    fn keys(self) -> (ResourceKey, ResourceKey, ResourceKey, f32) {
        match (self.selected, self.pressed, self.pointer_over) {
            (false, false, false) => (
                keys::TREE_VIEW_ITEM_BACKGROUND,
                keys::TREE_VIEW_ITEM_FOREGROUND,
                keys::TREE_VIEW_ITEM_SELECTION_INDICATOR_FOREGROUND,
                0.0,
            ),
            (false, false, true) => (
                keys::TREE_VIEW_ITEM_BACKGROUND_POINTER_OVER,
                keys::TREE_VIEW_ITEM_FOREGROUND_POINTER_OVER,
                keys::TREE_VIEW_ITEM_SELECTION_INDICATOR_FOREGROUND_POINTER_OVER,
                0.0,
            ),
            (false, true, _) => (
                keys::TREE_VIEW_ITEM_BACKGROUND_PRESSED,
                keys::TREE_VIEW_ITEM_FOREGROUND_PRESSED,
                keys::TREE_VIEW_ITEM_SELECTION_INDICATOR_FOREGROUND_PRESSED,
                0.0,
            ),
            (true, false, false) => (
                keys::TREE_VIEW_ITEM_BACKGROUND_SELECTED,
                keys::TREE_VIEW_ITEM_FOREGROUND_SELECTED,
                keys::TREE_VIEW_ITEM_SELECTION_INDICATOR_FOREGROUND,
                1.0,
            ),
            (true, false, true) => (
                keys::TREE_VIEW_ITEM_BACKGROUND_SELECTED_POINTER_OVER,
                keys::TREE_VIEW_ITEM_FOREGROUND_SELECTED_POINTER_OVER,
                keys::TREE_VIEW_ITEM_SELECTION_INDICATOR_FOREGROUND_POINTER_OVER,
                1.0,
            ),
            (true, true, _) => (
                keys::TREE_VIEW_ITEM_BACKGROUND_SELECTED_PRESSED,
                keys::TREE_VIEW_ITEM_FOREGROUND_SELECTED_PRESSED,
                keys::TREE_VIEW_ITEM_SELECTION_INDICATOR_FOREGROUND_PRESSED,
                1.0,
            ),
        }
    }
}

impl RenderOnce for TreeView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx).clone();
        let state = window.use_keyed_state((self.id.clone(), "state"), cx, |_, _| TreeState {
            expanded: HashMap::new(),
            focus: HashMap::new(),
            current: None,
        });
        let mut rows = Vec::new();
        flatten(&self.roots, 0, None, &state.read(cx).expanded, &mut rows);
        let shared = Rc::new(Shared {
            roots: self.roots,
            mode: self.mode,
            selected: self.selected,
            on_selection_changed: self.on_selection_changed,
            on_item_invoked: self.on_item_invoked,
            on_expanding: self.on_expanding,
            on_collapsed: self.on_collapsed,
            state: state.clone(),
        });
        // Forget the focus of nodes that are no longer shown; their expansion stays.
        state.update(cx, |state, _| {
            let shown: HashSet<&SharedString> = rows.iter().map(|row| &row.node.key).collect();
            state.focus.retain(|key, _| shown.contains(key));
        });
        let current = state.read(cx).current.clone();
        let tab_target = current
            .filter(|key| rows.iter().any(|row| &row.node.key == key))
            .or_else(|| {
                rows.iter()
                    .find(|row| shared.selected.contains(&row.node.key))
                    .map(|row| row.node.key.clone())
            })
            .or_else(|| rows.first().map(|row| row.node.key.clone()));
        let items: Vec<AnyElement> = rows
            .iter()
            .map(|row| {
                let focus = state
                    .update(cx, |state, cx| {
                        state
                            .focus
                            .entry(row.node.key.clone())
                            .or_insert_with(|| cx.focus_handle())
                            .clone()
                    })
                    .tab_stop(tab_target.as_ref() == Some(&row.node.key));
                let expanded = is_expanded(&row.node, &state.read(cx).expanded);
                render_item(&self.id, row, expanded, &focus, &shared, &theme, window, cx)
            })
            .collect();
        let rows = Rc::new(rows);
        let key_shared = shared.clone();
        let mut base = div();
        *base.style() = self.style;
        base.id(self.id)
            .role(Role::Tree)
            .when_some(self.label, |root, label| root.aria_label(label))
            .test_support()
            .on_key_down(move |event, window, cx| {
                if key_shared.key_down(&event.keystroke.key, &rows, window, cx) {
                    cx.stop_propagation();
                }
            })
            .flex()
            .flex_col()
            .children(items)
    }
}

#[allow(clippy::too_many_arguments)]
fn render_item(
    tree: &ElementId,
    row: &Row,
    expanded: bool,
    focus: &FocusHandle,
    shared: &Rc<Shared>,
    theme: &Theme,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let key = row.node.key.clone();
    let id: ElementId = (tree.clone(), format!("node-{key}")).into();
    let style = theme.control_style("TreeViewItem", None);
    let pointer = pointer_state((id.clone(), "pointer"), window, cx);
    let flags = *pointer.read(cx);
    let multi = shared.mode == SelectionMode::Multiple;
    let selection = tree_selection_state(&row.node, &shared.selected);
    let item = ItemState {
        selected: selection == TreeNodeSelectionState::Selected,
        pointer_over: flags.hovered,
        pressed: flags.pressed(),
    };
    let (background, foreground, indicator, indicator_opacity) = item.keys();
    let radius = style
        .corner_radius("CornerRadius")
        .unwrap_or_else(|| theme.corner_radius(keys::CONTROL_CORNER_RADIUS));
    let presenter_margin = theme.thickness(keys::TREE_VIEW_ITEM_PRESENTER_MARGIN);
    let presenter_padding = if multi {
        Thickness::default()
    } else {
        theme.thickness(keys::TREE_VIEW_ITEM_PRESENTER_PADDING)
    };
    let min_height = style.number("MinHeight").unwrap_or(0.0) as f32;
    let content_height = theme.double(keys::TREE_VIEW_ITEM_CONTENT_HEIGHT) as f32;
    let text = TextSpec::control(theme);
    let has_children = !row.node.children.is_empty();
    let focus_visual = keyboard_focused(focus, window);
    let focus_margin = style.thickness("FocusVisualMargin").unwrap_or_default();

    let content = match &row.node.content {
        NodeContent::Text(text) => div().child(text.clone()).into_any_element(),
        NodeContent::Element(build) => build(window, cx),
    };

    let chevron_shared = shared.clone();
    let chevron_node = row.node.clone();
    let chevron = div()
        .id((id.clone(), "chevron"))
        .flex()
        .items_center()
        .h_full()
        .when(!multi, |chevron| chevron.pl(px(CHEVRON_PADDING)))
        .pr(px(CHEVRON_PADDING))
        .opacity(if has_children { 1.0 } else { 0.0 })
        .child(div().size(px(GLYPH_BOX)).p(px(2.0)).child(font_icon(
            theme,
            if expanded {
                EXPANDED_GLYPH
            } else {
                COLLAPSED_GLYPH
            },
            GLYPH_SIZE,
            color(theme, foreground),
        )))
        .when(has_children, |chevron| {
            chevron.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                cx.stop_propagation();
                chevron_shared.set_expanded(&chevron_node, !expanded, window, cx);
            })
        });

    let check_shared = shared.clone();
    let check_key = key.clone();
    let row_shared = shared.clone();
    let row_key = key.clone();
    let mut root = div()
        .id(id.clone())
        .role(Role::TreeItem)
        .aria_label(row.node.label.clone())
        .aria_level(row.depth + 1)
        .aria_position_in_set(row.position.0)
        .aria_size_of_set(row.position.1)
        .aria_selected(item.selected)
        .when(has_children, |root| {
            let shared = shared.clone();
            let node = row.node.clone();
            expand_actions(root.aria_expanded(expanded), move |expanded, window, cx| {
                shared.set_expanded(&node, expanded, window, cx)
            })
        })
        .test_support()
        .track_focus(focus);
    root = track_pointer(root, &pointer);
    root.on_click(move |_, window, cx| row_shared.click(&row_key, window, cx))
        .relative()
        .w_full()
        .min_h(px(min_height))
        .font(text.font())
        .text_size(text.size)
        .line_height(text.line_height(window))
        .text_color(color(theme, foreground))
        .child(
            // ContentPresenterGrid.
            div()
                .relative()
                .flex()
                .flex_row()
                .items_center()
                .mt(px(presenter_margin.top))
                .mb(px(presenter_margin.bottom))
                .ml(px(presenter_margin.left))
                .mr(px(presenter_margin.right))
                .pt(px(presenter_padding.top))
                .pb(px(presenter_padding.bottom))
                .rounded(px(radius.top_left))
                .bg(color(theme, background))
                .child(
                    div().absolute().inset_0().flex().items_center().child(
                        div()
                            .w(px(INDICATOR_WIDTH))
                            .h(px(INDICATOR_HEIGHT))
                            .rounded(px(INDICATOR_RADIUS))
                            .bg(color(theme, indicator))
                            .opacity(indicator_opacity),
                    ),
                )
                .child(
                    // MultiSelectGrid, indented by depth.
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .flex_1()
                        .pl(px(row.depth as f32 * INDENTATION))
                        .when(multi && item.selected, |grid| {
                            grid.rounded(px(radius.top_left))
                                .bg(color(theme, keys::TREE_VIEW_ITEM_BACKGROUND_SELECTED))
                        })
                        .when(multi, |grid| {
                            grid.child(
                                div()
                                    .id((id.clone(), "check"))
                                    .flex()
                                    .items_center()
                                    .ml(px(CHECK_BOX_MARGIN))
                                    .w(px(CHECK_BOX_WIDTH))
                                    .min_h(px(theme.double(
                                        keys::TREE_VIEW_ITEM_MULTI_SELECT_CHECK_BOX_MIN_HEIGHT,
                                    ) as f32))
                                    .child(check_box(theme, selection))
                                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                        cx.stop_propagation();
                                        check_shared.focus(&check_key, window, cx);
                                        check_shared.select(&check_key, window, cx);
                                    }),
                            )
                        })
                        .child(chevron)
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .min_h(px(content_height))
                                .child(content),
                        ),
                ),
        )
        .when(focus_visual, |root| {
            let theme = theme.clone();
            root.child(
                canvas(
                    |_, _, _| {},
                    move |bounds, _, window, _| {
                        paint_focus_visual(bounds, radius, focus_margin, &theme, window)
                    },
                )
                .absolute()
                .inset_0()
                .size_full(),
            )
        })
        .into_any_element()
}

/// The multi-select `CheckBox` box: `CheckBoxSize`, checked or indeterminate glyph.
fn check_box(theme: &Theme, state: TreeNodeSelectionState) -> impl IntoElement {
    let size = theme.double(keys::CHECK_BOX_SIZE) as f32;
    let (fill, stroke, glyph_key, glyph) = match state {
        TreeNodeSelectionState::Unselected => (
            keys::CHECK_BOX_CHECK_BACKGROUND_FILL_UNCHECKED,
            keys::CHECK_BOX_CHECK_BACKGROUND_STROKE_UNCHECKED,
            keys::CHECK_BOX_CHECK_GLYPH_FOREGROUND_UNCHECKED,
            None,
        ),
        TreeNodeSelectionState::Selected => (
            keys::CHECK_BOX_CHECK_BACKGROUND_FILL_CHECKED,
            keys::CHECK_BOX_CHECK_BACKGROUND_STROKE_CHECKED,
            keys::CHECK_BOX_CHECK_GLYPH_FOREGROUND_CHECKED,
            string(theme, keys::CHECK_BOX_CHECKED_GLYPH),
        ),
        TreeNodeSelectionState::PartialSelected => (
            keys::CHECK_BOX_CHECK_BACKGROUND_FILL_INDETERMINATE,
            keys::CHECK_BOX_CHECK_BACKGROUND_STROKE_INDETERMINATE,
            keys::CHECK_BOX_CHECK_GLYPH_FOREGROUND_INDETERMINATE,
            string(theme, keys::CHECK_BOX_INDETERMINATE_GLYPH),
        ),
    };
    div()
        .size(px(size))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(theme
            .corner_radius(keys::CONTROL_CORNER_RADIUS)
            .top_left))
        .bg(color(theme, fill))
        .border(px(theme.thickness(keys::CHECK_BOX_BORDER_THICKNESS).left))
        .border_color(color(theme, stroke))
        .children(glyph.map(|glyph| {
            font_icon(
                theme,
                glyph,
                theme.double(keys::CHECK_BOX_GLYPH_SIZE) as f32,
                color(theme, glyph_key),
            )
        }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree() -> Vec<TreeViewNode> {
        vec![
            TreeViewNode::new("a", "A")
                .child(TreeViewNode::new("a1", "A1"))
                .child(TreeViewNode::new("a2", "A2")),
            TreeViewNode::new("b", "B"),
        ]
    }

    #[test]
    fn selecting_a_parent_selects_descendants() {
        let roots = tree();
        let selected = toggle_tree_selection(&roots, &"a".into(), &[]);
        assert!(selected.contains(&"a1".into()) && selected.contains(&"a2".into()));
        let selected = toggle_tree_selection(&roots, &"a1".into(), &selected);
        assert_eq!(selected, vec![SharedString::from("a2")]);
        assert_eq!(
            tree_selection_state(&roots[0], &selected),
            TreeNodeSelectionState::PartialSelected
        );
        let selected = toggle_tree_selection(&roots, &"a1".into(), &selected);
        assert!(selected.contains(&"a".into()));
    }

    #[test]
    fn flatten_skips_collapsed_children() {
        let roots = tree();
        let mut rows = Vec::new();
        flatten(&roots, 0, None, &HashMap::new(), &mut rows);
        assert_eq!(rows.len(), 2);
        let expanded = HashMap::from([(SharedString::from("a"), true)]);
        let mut rows = Vec::new();
        flatten(&roots, 0, None, &expanded, &mut rows);
        assert_eq!(rows.len(), 4);
        assert_eq!(rows[1].parent, Some(0));
    }
}
