//! `ListView` and `GridView`.
//!
//! Port of the `ListView` and `GridView` styles in `dxaml/xcp/dxaml/themes/generic.xaml`
//! (microsoft-ui-xaml `winui3/release/2.5.4-experimental`): a `Border` around a
//! `ScrollViewer` whose `ItemsPresenter` shows the header, the items in an
//! `ItemsStackPanel` (ListView) or `ItemsWrapGrid` (GridView), and the footer.
//! Interaction follows `ListViewBase`: see [`super::selection`].
//!
//! Both controls are data driven: an item count and an item template closure. The
//! selection is controlled: pass it with [`ListViewBase::selected`] and apply the
//! changes reported by [`ListViewBase::on_selection_changed`].

use std::{cell::RefCell, collections::HashMap, rc::Rc};

use gpui::{
    AnyElement, App, Bounds, ClickEvent, ElementId, FocusHandle, InteractiveElement, IntoElement,
    KeyDownEvent, ListAlignment, ListOffset, ListSizingBehavior, ListState, Modifiers,
    ParentElement, Pixels, RenderOnce, Role, ScrollHandle, SharedString, Size,
    StatefulInteractiveElement, StyleRefinement, Styled, Window, div, list, prelude::FluentBuilder,
    px,
};
use gpui_base::TestSupportExt;
use gpui_winui_core::{paint::hsla, theme};
use gpui_winui_theme::{Color, Thickness};

use super::{
    list_view_item::{ItemKind, ListViewBaseItem},
    parts::{ContentAlignment, IndexHandler, ItemBounds, ItemTemplate, reveal_list_item},
    selection::{Gesture, SelectionChangedEvent, SelectionMode, SelectionState},
};
use crate::common::{style::StyleExt, virtual_grid::VirtualGrid};

/// Builds an element on demand (headers are rebuilt whenever the list lays them out).
pub type ElementBuilder = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// Builds the group header shown above an item, if a group starts there.
pub type GroupHeaderBuilder = Rc<dyn Fn(usize, &mut Window, &mut App) -> Option<AnyElement>>;

/// Handles `SelectionChanged`.
pub type SelectionHandler = Rc<dyn Fn(&SelectionChangedEvent, &mut Window, &mut App)>;

/// Where `ScrollIntoView` places an item (`ScrollIntoViewAlignment`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScrollIntoViewAlignment {
    /// Scrolls the least distance that brings the item into view.
    #[default]
    Default,
    /// Aligns the item with the top of the viewport.
    Leading,
}

/// A saved scroll position (`ListViewPersistenceHelper.GetRelativeScrollPosition`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScrollPosition {
    /// The first visible item.
    pub item: usize,
    /// How far the viewport top is into that item.
    pub offset: Pixels,
}

#[derive(Default)]
struct ScrollInner {
    list: Option<ListState>,
    leading: usize,
    /// A `GridView`'s scroll container, its item bounds, and its group bounds (keyed by
    /// the first item of each group).
    grid: Option<(ScrollHandle, ItemBounds, ItemBounds)>,
}

/// Scrolls a [`ListView`] programmatically.
#[derive(Clone, Default)]
pub struct ListViewScrollHandle(Rc<RefCell<ScrollInner>>);

impl ListViewScrollHandle {
    /// A handle; pass it to [`ListViewBase::track_scroll`].
    pub fn new() -> Self {
        Self::default()
    }

    /// `ScrollIntoView(item, alignment)`.
    pub fn scroll_into_view(&self, index: usize, alignment: ScrollIntoViewAlignment) {
        let inner = self.0.borrow();
        if let Some((scroll, items, groups)) = &inner.grid {
            // A group's first item brings its header into view as well (as
            // `SemanticZoom` does when it shows a group in the zoomed-in view).
            let Some(item) = groups.get(index).or_else(|| items.get(index)) else {
                return;
            };
            match alignment {
                ScrollIntoViewAlignment::Default => reveal(scroll, item),
                ScrollIntoViewAlignment::Leading => {
                    let mut offset = scroll.offset();
                    offset.y += scroll.bounds().top() - item.top();
                    scroll.set_offset(offset);
                }
            }
            return;
        }
        let Some(list) = &inner.list else { return };
        let index = index.saturating_add(inner.leading);
        match alignment {
            ScrollIntoViewAlignment::Default => reveal_list_item(list, index),
            ScrollIntoViewAlignment::Leading => list.scroll_to(ListOffset {
                item_ix: index,
                offset_in_item: px(0.0),
            }),
        }
    }

    /// The current scroll position.
    pub fn position(&self) -> Option<ScrollPosition> {
        let inner = self.0.borrow();
        let top = inner.list.as_ref()?.logical_scroll_top();
        Some(ScrollPosition {
            item: top.item_ix.saturating_sub(inner.leading),
            offset: top.offset_in_item,
        })
    }

    /// Restores a position returned by [`Self::position`].
    pub fn set_position(&self, position: ScrollPosition) {
        let inner = self.0.borrow();
        if let Some(list) = &inner.list {
            list.scroll_to(ListOffset {
                item_ix: position.item.saturating_add(inner.leading),
                offset_in_item: position.offset,
            });
        }
    }
}

/// Where a `ListView` stacks its items (`ItemsStackPanel.VerticalAlignment`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ItemsAlignment {
    /// Items start at the top.
    #[default]
    Top,
    /// Items start at the bottom and new items keep the last one in view
    /// (`ItemsUpdatingScrollMode.KeepLastItemInView`).
    Bottom,
}

/// Retained per-control state.
struct BaseState {
    focus: HashMap<usize, FocusHandle>,
    current: Option<usize>,
    anchor: Option<usize>,
    list: Option<(ListState, usize, ItemsAlignment)>,
    scroll: ScrollHandle,
    bounds: ItemBounds,
    group_bounds: ItemBounds,
}

impl BaseState {
    fn focus_for(&mut self, index: usize, cx: &mut App) -> FocusHandle {
        self.focus
            .entry(index)
            .or_insert_with(|| cx.focus_handle())
            .clone()
    }
}

/// Creates `ListView`s: a scrolling vertical list of selectable items.
///
/// The selection is controlled: apply the changes [`ListViewBase::on_selection_changed`]
/// reports and pass them back with [`ListViewBase::selected`].
///
/// ```
/// use gpui::{IntoElement, ParentElement, Styled, div, px};
/// use gpui_winui_controls::collections::{ListView, SelectionMode};
///
/// let mail = ["Invoice", "Meeting notes"];
/// let list = ListView::new("mail", mail.len(), move |index, _, _| {
///     div().child(mail[index]).into_any_element()
/// })
/// .selection_mode(SelectionMode::Extended)
/// .selected([0])
/// .on_selection_changed(|event, _, _| println!("{:?}", event.selected))
/// .item_label(move |index| mail[index].into())
/// .h(px(200.0));
/// ```
pub struct ListView;

impl ListView {
    /// A `ListView` of `count` items built by `template`.
    #[allow(clippy::new_ret_no_self)]
    pub fn new(
        id: impl Into<ElementId>,
        count: usize,
        template: impl Fn(usize, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> ListViewBase {
        ListViewBase::new(id, ItemKind::List, count, template)
    }
}

/// Creates `GridView`s: selectable items of one size in rows that wrap.
///
/// ```
/// use gpui::{IntoElement, ParentElement, Styled, div, px};
/// use gpui_winui_controls::collections::GridView;
///
/// let photos = GridView::new("photos", 12, |index, _, _| {
///     div().size(px(96.0)).child(format!("Photo {index}")).into_any_element()
/// })
/// .maximum_columns(4)
/// .item_click_enabled(true)
/// .on_item_click(|index, _, _| println!("open photo {index}"))
/// .h(px(300.0));
/// ```
pub struct GridView;

impl GridView {
    /// A `GridView` of `count` items built by `template`.
    #[allow(clippy::new_ret_no_self)]
    pub fn new(
        id: impl Into<ElementId>,
        count: usize,
        template: impl Fn(usize, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> ListViewBase {
        ListViewBase::new(id, ItemKind::Grid, count, template)
    }
}

/// A `ListView` or `GridView` (`ListViewBase`).
#[derive(IntoElement)]
pub struct ListViewBase {
    id: ElementId,
    kind: ItemKind,
    count: usize,
    template: ItemTemplate,
    mode: SelectionMode,
    selected: Vec<usize>,
    on_selection_changed: Option<SelectionHandler>,
    item_click_enabled: bool,
    on_item_click: Option<IndexHandler>,
    header: Option<ElementBuilder>,
    footer: Option<ElementBuilder>,
    group_header: Option<GroupHeaderBuilder>,
    item_padding: Option<Thickness>,
    item_alignment: Option<ContentAlignment>,
    item_margin: Option<Thickness>,
    item_label: Option<Rc<dyn Fn(usize) -> SharedString>>,
    max_columns: Option<usize>,
    right_to_left: bool,
    items_alignment: ItemsAlignment,
    border: Option<(Color, f32)>,
    padding: Option<Thickness>,
    scroll: Option<ListViewScrollHandle>,
    label: Option<SharedString>,
    style: StyleRefinement,
}

impl Styled for ListViewBase {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ListViewBase {
    fn new(
        id: impl Into<ElementId>,
        kind: ItemKind,
        count: usize,
        template: impl Fn(usize, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            kind,
            count,
            template: Rc::new(template),
            mode: SelectionMode::Single,
            selected: Vec::new(),
            on_selection_changed: None,
            item_click_enabled: false,
            on_item_click: None,
            header: None,
            footer: None,
            group_header: None,
            item_padding: None,
            item_alignment: None,
            item_margin: None,
            item_label: None,
            max_columns: None,
            right_to_left: false,
            items_alignment: ItemsAlignment::Top,
            border: None,
            padding: None,
            scroll: None,
            label: None,
            style: StyleRefinement::default(),
        }
    }

    /// Sets `SelectionMode` (default `Single`).
    pub fn selection_mode(mut self, mode: SelectionMode) -> Self {
        self.mode = mode;
        self
    }

    /// The selected item indices.
    pub fn selected(mut self, selected: impl IntoIterator<Item = usize>) -> Self {
        self.selected = SelectionState::new(selected).selected;
        self
    }

    /// Handles `SelectionChanged`. Apply the new selection to keep it.
    pub fn on_selection_changed(
        mut self,
        handler: impl Fn(&SelectionChangedEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_selection_changed = Some(Rc::new(handler));
        self
    }

    /// Sets `IsItemClickEnabled`.
    pub fn item_click_enabled(mut self, enabled: bool) -> Self {
        self.item_click_enabled = enabled;
        self
    }

    /// Handles `ItemClick` (raised when `IsItemClickEnabled`).
    pub fn on_item_click(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_item_click = Some(Rc::new(handler));
        self
    }

    /// Sets `Header`, built by `header`.
    pub fn header(
        mut self,
        header: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.header = Some(Rc::new(header));
        self
    }

    /// Sets `Footer`, built by `footer`.
    pub fn footer(
        mut self,
        footer: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.footer = Some(Rc::new(footer));
        self
    }

    /// Groups the items (`GroupStyle.HeaderTemplate`): `header` returns the content of
    /// the group header shown above an item that starts a group.
    pub fn group_header(
        mut self,
        header: impl Fn(usize, &mut Window, &mut App) -> Option<AnyElement> + 'static,
    ) -> Self {
        self.group_header = Some(Rc::new(header));
        self
    }

    /// `FlowDirection="RightToLeft"`: a `GridView` lays its items out from the right
    /// edge, and Left and Right move the other way.
    pub fn right_to_left(mut self, right_to_left: bool) -> Self {
        self.right_to_left = right_to_left;
        self
    }

    /// Overrides the item containers' `Padding`.
    pub fn item_padding(mut self, padding: Thickness) -> Self {
        self.item_padding = Some(padding);
        self
    }

    /// Overrides the item containers' `HorizontalContentAlignment`.
    pub fn item_content_alignment(mut self, alignment: ContentAlignment) -> Self {
        self.item_alignment = Some(alignment);
        self
    }

    /// Overrides the item containers' `Margin`.
    pub fn item_margin(mut self, margin: Thickness) -> Self {
        self.item_margin = Some(margin);
        self
    }

    /// The accessible name of each item.
    pub fn item_label(mut self, label: impl Fn(usize) -> SharedString + 'static) -> Self {
        self.item_label = Some(Rc::new(label));
        self
    }

    /// `ItemsWrapGrid.MaximumRowsOrColumns` (GridView).
    pub fn maximum_columns(mut self, columns: usize) -> Self {
        self.max_columns = Some(columns.max(1));
        self
    }

    /// `ItemsStackPanel.VerticalAlignment` with `ItemsUpdatingScrollMode` (ListView).
    pub fn items_alignment(mut self, alignment: ItemsAlignment) -> Self {
        self.items_alignment = alignment;
        self
    }

    /// Sets `BorderBrush` and `BorderThickness`.
    pub fn border(mut self, brush: Color, thickness: f32) -> Self {
        self.border = Some((brush, thickness));
        self
    }

    /// Overrides `Padding`.
    pub fn padding(mut self, padding: Thickness) -> Self {
        self.padding = Some(padding);
        self
    }

    /// Connects a scroll handle (ListView).
    pub fn track_scroll(mut self, handle: &ListViewScrollHandle) -> Self {
        self.scroll = Some(handle.clone());
        self
    }

    /// Sets the accessible name.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

/// Everything item and key handlers need, shared by the item closures.
struct Shared {
    id: ElementId,
    kind: ItemKind,
    count: usize,
    mode: SelectionMode,
    selected: Vec<usize>,
    template: ItemTemplate,
    on_selection_changed: Option<SelectionHandler>,
    item_click_enabled: bool,
    on_item_click: Option<IndexHandler>,
    item_padding: Option<Thickness>,
    item_alignment: Option<ContentAlignment>,
    item_margin: Option<Thickness>,
    item_label: Option<Rc<dyn Fn(usize) -> SharedString>>,
    group_header: Option<GroupHeaderBuilder>,
    right_to_left: bool,
    state: gpui::Entity<BaseState>,
    leading: usize,
}

impl Shared {
    fn emit(&self, next: SelectionState, window: &mut Window, cx: &mut App) {
        self.state.update(cx, |state, _| state.anchor = next.anchor);
        if next.selected != self.selected
            && let Some(handler) = &self.on_selection_changed
        {
            handler(
                &SelectionChangedEvent::diff(&self.selected, &next.selected),
                window,
                cx,
            );
        }
    }

    fn selection(&self, cx: &App) -> SelectionState {
        SelectionState {
            selected: self.selected.clone(),
            anchor: self.state.read(cx).anchor,
        }
    }

    /// `OnItemPrimaryInteractionGesture` / `OnItemSecondaryInteractionGesture`.
    fn activate(
        &self,
        index: usize,
        modifiers: Modifiers,
        keyboard: bool,
        window: &mut Window,
        cx: &mut App,
    ) {
        let focus = self.state.update(cx, |state, cx| {
            state.current = Some(index);
            state.focus_for(index, cx)
        });
        if keyboard || !focus.is_focused(window) {
            focus.focus(window, cx);
        }
        if self.item_click_enabled
            && let Some(handler) = &self.on_item_click
        {
            handler(index, window, cx);
        }
        let gesture = if modifiers.control {
            Gesture::Secondary
        } else {
            Gesture::Primary
        };
        let mut next = self.selection(cx);
        next.activate(self.mode, index, gesture, modifiers.shift);
        self.emit(next, window, cx);
    }

    fn move_to(&self, index: usize, modifiers: Modifiers, window: &mut Window, cx: &mut App) {
        let index = index.min(self.count.saturating_sub(1));
        let focus = self.state.update(cx, |state, cx| {
            state.current = Some(index);
            if let Some((list, ..)) = &state.list {
                reveal_list_item(list, index + self.leading);
            } else if let Some(bounds) = state.bounds.get(index) {
                reveal(&state.scroll, bounds);
            }
            state.focus_for(index, cx)
        });
        focus.focus(window, cx);
        let mut next = self.selection(cx);
        next.navigate(self.mode, index, modifiers.control, modifiers.shift);
        self.emit(next, window, cx);
        window.refresh();
    }

    fn key_down(&self, event: &KeyDownEvent, window: &mut Window, cx: &mut App) -> bool {
        if self.count == 0 {
            return false;
        }
        let modifiers = event.keystroke.modifiers;
        let current = self.state.read(cx).current.unwrap_or(0).min(self.count - 1);
        let last = self.count - 1;
        let page = self.page_size(current, cx);
        // Left and Right follow the flow direction.
        let key = match (event.keystroke.key.as_str(), self.right_to_left) {
            ("left", true) => "right",
            ("right", true) => "left",
            (key, _) => key,
        };
        let target = match (key, self.kind) {
            ("up", ItemKind::List) | ("left", ItemKind::Grid) => Some(current.saturating_sub(1)),
            ("down", ItemKind::List) | ("right", ItemKind::Grid) => Some((current + 1).min(last)),
            ("up", ItemKind::Grid) => Some(self.nearest(current, 0, -1, cx)),
            ("down", ItemKind::Grid) => Some(self.nearest(current, 0, 1, cx)),
            ("home", _) => Some(0),
            ("end", _) => Some(last),
            ("pageup", _) => Some(current.saturating_sub(page)),
            ("pagedown", _) => Some((current + page).min(last)),
            // Unmodified Space and Enter reach the item as a keyboard click.
            ("space" | "enter", _) if modifiers.modified() => {
                self.activate(current, modifiers, true, window, cx);
                return true;
            }
            ("a", _) if modifiers.control => {
                let mut next = self.selection(cx);
                if next.select_all(self.mode, self.count) {
                    self.emit(next, window, cx);
                }
                return true;
            }
            _ => None,
        };
        let Some(target) = target else { return false };
        self.move_to(target, modifiers, window, cx);
        true
    }

    fn nearest(&self, from: usize, dx: i32, dy: i32, cx: &App) -> usize {
        self.state
            .read(cx)
            .bounds
            .nearest(from, dx, dy)
            .unwrap_or(from)
    }

    fn page_size(&self, current: usize, cx: &App) -> usize {
        let state = self.state.read(cx);
        let viewport = match &state.list {
            Some((list, ..)) => list.viewport_bounds().size.height,
            None => state.scroll.bounds().size.height,
        };
        let item = state
            .bounds
            .get(current)
            .map(|bounds| bounds.size.height)
            .unwrap_or(px(40.0));
        if item <= px(0.0) {
            return 1;
        }
        ((f32::from(viewport) / f32::from(item)).floor() as usize).max(1)
    }

    /// Roving tab stop: Tab enters the list at the focused or first selected item.
    fn tab_target(&self, cx: &App) -> usize {
        self.state
            .read(cx)
            .current
            .filter(|&current| current < self.count)
            .or_else(|| self.selected.first().copied())
            .unwrap_or(0)
    }

    /// Builds item `index`. `cell` is the size of a `GridView` cell, once known.
    fn render_item(
        self: &Rc<Self>,
        index: usize,
        cell: Option<Size<Pixels>>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let (focus, bounds) = self.state.update(cx, |state, cx| {
            (state.focus_for(index, cx), state.bounds.clone())
        });
        let focus = focus.tab_stop(index == self.tab_target(cx));
        let content = (self.template)(index, window, cx);
        let shared = self.clone();
        let mut item = ListViewBaseItem::new((self.id.clone(), format!("item-{index}")), self.kind)
            .child(content)
            .selected(self.selected.binary_search(&index).is_ok())
            .selection_mode(self.mode)
            .track_focus(&focus)
            .position_in_set(index + 1, self.count)
            // ItemsWrapGrid: without ItemWidth/ItemHeight every cell takes the size of
            // the first item.
            .cell(cell)
            .on_click(move |event, window, cx| {
                let keyboard = matches!(event, ClickEvent::Keyboard(_));
                shared.activate(index, event.modifiers(), keyboard, window, cx)
            });
        if let Some(padding) = self.item_padding {
            item = item.padding(padding);
        }
        if let Some(alignment) = self.item_alignment {
            item = item.content_alignment(alignment);
        }
        if let Some(margin) = self.item_margin {
            item = item.margin(margin);
        }
        if let Some(label) = &self.item_label {
            item = item.accessibility_label(label(index));
        }
        // GridView groups are laid out by the grid panel, which places the headers.
        let group_header = self
            .group_header
            .as_ref()
            .filter(|_| self.kind == ItemKind::List)
            .and_then(|header| header(index, window, cx));
        let item = div()
            .relative()
            .when(self.kind == ItemKind::List, |wrapper| wrapper.w_full())
            .child(item)
            // The grid panel records the bounds of its cells itself.
            .when(self.kind == ItemKind::List, |wrapper| {
                wrapper.child(bounds.probe(index))
            });
        match group_header {
            Some(header) => div()
                .flex()
                .flex_col()
                .when(self.kind == ItemKind::List, |wrapper| wrapper.w_full())
                .child(header_item(self.kind, header, window, cx))
                .child(item)
                .into_any_element(),
            None => item.into_any_element(),
        }
    }
}

/// Scrolls a plain scroll container so that `bounds` is visible.
fn reveal(scroll: &ScrollHandle, item: Bounds<Pixels>) {
    let viewport = scroll.bounds();
    let mut offset = scroll.offset();
    if item.top() < viewport.top() {
        offset.y += viewport.top() - item.top();
    } else if item.bottom() > viewport.bottom() {
        offset.y -= item.bottom() - viewport.bottom();
    }
    scroll.set_offset(offset);
}

impl RenderOnce for ListViewBase {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx).clone();
        let target = match self.kind {
            ItemKind::List => "ListView",
            ItemKind::Grid => "GridView",
        };
        let style = theme.control_style(target, None);
        let padding = self
            .padding
            .or_else(|| style.thickness("Padding"))
            .unwrap_or_default();
        let state = window.use_keyed_state((self.id.clone(), "state"), cx, |_, _| BaseState {
            focus: HashMap::new(),
            current: None,
            anchor: None,
            list: None,
            scroll: ScrollHandle::new(),
            bounds: ItemBounds::default(),
            group_bounds: ItemBounds::default(),
        });
        let mut selection = SelectionState::new(self.selected.iter().copied());
        selection.coerce(self.mode, self.count);
        let leading = usize::from(self.header.is_some());
        let shared = Rc::new(Shared {
            id: self.id.clone(),
            kind: self.kind,
            count: self.count,
            mode: self.mode,
            selected: selection.selected,
            template: self.template.clone(),
            on_selection_changed: self.on_selection_changed.clone(),
            item_click_enabled: self.item_click_enabled,
            on_item_click: self.on_item_click.clone(),
            item_padding: self.item_padding,
            item_alignment: self.item_alignment,
            item_margin: self.item_margin,
            item_label: self.item_label.clone(),
            group_header: self.group_header.clone(),
            right_to_left: self.right_to_left,
            state: state.clone(),
            leading,
        });
        // Forget removed items.
        state.update(cx, |state, _| {
            let count = self.count;
            state.focus.retain(|index, _| *index < count);
            state.bounds.truncate(count);
            state.group_bounds.truncate(count);
            state.current = state.current.filter(|&current| current < count);
            state.anchor = state.anchor.filter(|&anchor| anchor < count);
        });

        let key_shared = shared.clone();
        let mut root = div()
            .id(self.id.clone())
            .role(match self.kind {
                ItemKind::List => Role::List,
                ItemKind::Grid => Role::Grid,
            })
            .when_some(self.label.clone(), |root, label| root.aria_label(label))
            .test_support()
            .on_key_down(move |event, window, cx| {
                if key_shared.key_down(event, window, cx) {
                    cx.stop_propagation();
                }
            })
            .relative()
            .flex()
            .flex_col()
            .overflow_hidden();
        *root.style() = self.style.clone();
        root = root.relative().flex().flex_col().overflow_hidden();
        if let Some((brush, thickness)) = self.border {
            root = root.border(px(thickness)).border_color(hsla(brush));
        }
        if let Some(radius) = style.corner_radius("CornerRadius") {
            root = root.rounded(px(radius.top_left));
        }
        let height_is_auto =
            self.style.size.height.is_none() && self.style.max_size.height.is_none();

        match self.kind {
            ItemKind::List => {
                let total = self.count + leading + usize::from(self.footer.is_some());
                let list_state = state.update(cx, |state, _| match &mut state.list {
                    Some((list, count, alignment)) if *alignment == self.items_alignment => {
                        if *count != total {
                            let follow = self.items_alignment == ItemsAlignment::Bottom
                                && list.is_scrolled_to_end().unwrap_or(true);
                            // Splicing every item scrolls back to the first one.
                            let top = list.logical_scroll_top();
                            list.splice(0..*count, total);
                            *count = total;
                            if follow {
                                list.scroll_to_end();
                            } else {
                                list.scroll_to(top);
                            }
                        }
                        list.clone()
                    }
                    _ => {
                        let alignment = match self.items_alignment {
                            ItemsAlignment::Top => ListAlignment::Top,
                            ItemsAlignment::Bottom => ListAlignment::Bottom,
                        };
                        let list = ListState::new(total, alignment, px(200.0));
                        state.list = Some((list.clone(), total, self.items_alignment));
                        list
                    }
                });
                if let Some(handle) = &self.scroll {
                    let mut inner = handle.0.borrow_mut();
                    inner.list = Some(list_state.clone());
                    inner.leading = leading;
                    inner.grid = None;
                }
                let header = self.header.clone();
                let footer = self.footer.clone();
                let count = self.count;
                let items = shared.clone();
                let mut list_element = list(list_state.clone(), move |ix, window, cx| {
                    if ix < leading
                        && let Some(header) = &header
                    {
                        return header(window, cx);
                    }
                    let index = ix - leading;
                    if index >= count {
                        return match &footer {
                            Some(footer) => footer(window, cx),
                            None => div().into_any_element(),
                        };
                    }
                    items.render_item(index, None, window, cx)
                })
                .flex_1()
                .w_full()
                .pl(px(padding.left))
                .pr(px(padding.right))
                .pt(px(padding.top))
                .pb(px(padding.bottom));
                if height_is_auto {
                    list_element = list_element.with_sizing_behavior(ListSizingBehavior::Infer);
                    return root.child(list_element);
                }
                // The template's ScrollViewer draws the vertical scroll bar.
                crate::scrolling::vertical_scroll_bar_overlay(
                    root.child(list_element),
                    (self.id.clone(), "ScrollViewer").into(),
                    &list_state,
                    window,
                    cx,
                )
            }
            ItemKind::Grid => {
                let scroll = state.read(cx).scroll.clone();
                let group_bounds = state.read(cx).group_bounds.clone();
                if let Some(handle) = &self.scroll {
                    let mut inner = handle.0.borrow_mut();
                    inner.list = None;
                    inner.grid = Some((
                        scroll.clone(),
                        state.read(cx).bounds.clone(),
                        group_bounds.clone(),
                    ));
                }
                // Grouped: each group is a GridViewHeaderItem above its own ItemsWrapGrid.
                let mut groups: Vec<(usize, Option<AnyElement>, usize)> = vec![(0, None, 0)];
                for index in 0..self.count {
                    let header = self
                        .group_header
                        .as_ref()
                        .and_then(|header| header(index, window, cx));
                    if let Some(header) = header {
                        groups.push((index, Some(header_item(self.kind, header, window, cx)), 0));
                    }
                    groups.last_mut().expect("a group").2 += 1;
                }
                let max_columns = self.max_columns;
                let right_to_left = self.right_to_left;
                let tab_target = shared.tab_target(cx);
                let item_bounds = state.read(cx).bounds.clone();
                // ItemsWrapGrid realizes the items in view.
                let wrap_grid = |first: usize, count: usize| {
                    let items = shared.clone();
                    let bounds = item_bounds.clone();
                    let sizes = item_bounds.clone();
                    VirtualGrid::wrap(count, max_columns, move |index, cell, window, cx| {
                        // Later groups keep the cell size of the first item of the grid.
                        let cell = cell.or_else(|| {
                            let first_cell = sizes.get(0).filter(|_| first > 0)?;
                            Some(first_cell.size)
                        });
                        items.render_item(first + index, cell, window, cx)
                    })
                    .right_to_left(right_to_left)
                    .pinned(tab_target.checked_sub(first))
                    .record_bounds(move |index, cell| bounds.set(first + index, cell))
                };
                let panel = div().flex().flex_col().children(
                    groups
                        .into_iter()
                        .filter(|(_, header, count)| header.is_some() || *count > 0)
                        .map(|(first, header, count)| {
                            div()
                                .relative()
                                .flex()
                                .flex_col()
                                .children(header)
                                .child(wrap_grid(first, count))
                                .child(group_bounds.probe(first))
                        }),
                );
                let scroll_id: ElementId = (self.id.clone(), "ScrollViewer").into();
                let bar_scroll = scroll.clone();
                let root = root.child(
                    div()
                        .id((self.id.clone(), "scroll"))
                        .flex_1()
                        .w_full()
                        .when(!height_is_auto, |scroller| scroller.overflow_y_scroll())
                        .track_scroll(&scroll)
                        .pl(px(padding.left))
                        .pr(px(padding.right))
                        .pt(px(padding.top))
                        .pb(px(padding.bottom))
                        .children(self.header.map(|header| header(window, cx)))
                        .child(panel)
                        .children(self.footer.map(|footer| footer(window, cx))),
                );
                if height_is_auto {
                    return root;
                }
                crate::scrolling::vertical_scroll_bar_overlay(
                    root,
                    scroll_id,
                    &bar_scroll,
                    window,
                    cx,
                )
            }
        }
    }
}

/// A `ListViewHeaderItem` or `GridViewHeaderItem` (generic.xaml): `Margin="0,0,0,4"`,
/// `Padding="12,8,12,0"`, the content at `ListViewHeaderItemThemeFontSize` /
/// `GridViewHeaderItemThemeFontSize`, and a divider line below it with
/// `Margin="12,8,12,0"`.
fn header_item(
    kind: ItemKind,
    content: AnyElement,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    use gpui_winui_theme::keys;
    let theme = theme(cx);
    let (target, font_size, min_height, background, divider) = match kind {
        ItemKind::List => (
            "ListViewHeaderItem",
            keys::LIST_VIEW_HEADER_ITEM_THEME_FONT_SIZE,
            keys::LIST_VIEW_HEADER_ITEM_MIN_HEIGHT,
            keys::LIST_VIEW_HEADER_ITEM_BACKGROUND,
            keys::LIST_VIEW_HEADER_ITEM_DIVIDER_STROKE,
        ),
        ItemKind::Grid => (
            "GridViewHeaderItem",
            keys::GRID_VIEW_HEADER_ITEM_THEME_FONT_SIZE,
            keys::GRID_VIEW_HEADER_ITEM_MIN_HEIGHT,
            keys::GRID_VIEW_HEADER_ITEM_BACKGROUND,
            keys::GRID_VIEW_HEADER_ITEM_DIVIDER_STROKE,
        ),
    };
    let style = theme.control_style(target, None);
    let padding = style.thickness("Padding").unwrap_or_default();
    let margin = style.thickness("Margin").unwrap_or_default();
    let text =
        gpui_winui_core::text::TextSpec::control(theme).with_size(theme.double(font_size) as f32);
    div()
        .w_full()
        .flex()
        .flex_col()
        .min_h(px(theme.double(min_height) as f32))
        .mb(px(margin.bottom))
        .bg(hsla(theme.color(background)))
        .font(text.font())
        .text_size(text.size)
        .line_height(text.line_height(window))
        .child(
            div()
                .pl(px(padding.left))
                .pr(px(padding.right))
                .pt(px(padding.top))
                .pb(px(padding.bottom))
                .child(content),
        )
        .child(
            // Rectangle Height="1" with a 0.5 px stroke.
            div()
                .mt(px(8.0))
                .mx(px(12.0))
                .h(px(1.0))
                .border_t(px(0.5))
                .border_color(hsla(theme.color(divider))),
        )
        .into_any_element()
}
