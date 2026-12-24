//! `ItemsRepeater` and `ItemsView`.
//!
//! `ItemsRepeater` (`controls/dev/Repeater`) lays out items from a template with a
//! [`Layout`] and has no chrome or interaction. `ItemsView` is a port of
//! `DefaultItemsViewStyle` (`controls/dev/ItemsView/ItemsView.xaml`, microsoft-ui-xaml
//! `winui3/release/2.5.4-experimental`): a `ScrollView` around an `ItemsRepeater`
//! whose items are [`ItemContainer`]s. Selection follows `ItemsView`'s selector
//! (see [`super::selection`]); `ItemInvoked` is raised by Enter and double click when
//! `IsItemInvokedEnabled`.

use std::{collections::HashMap, rc::Rc};

use gpui::{
    AnyElement, App, ClickEvent, ElementId, FocusHandle, InteractiveElement, IntoElement,
    KeyDownEvent, KeyboardButton, KeyboardClickEvent, Modifiers, ParentElement, RenderOnce, Role,
    ScrollHandle, SharedString, StatefulInteractiveElement, StyleRefinement, Styled, Window, div,
    prelude::FluentBuilder,
};
use gpui_base::TestSupportExt;

use crate::common::wheel::contain_wheel;

use super::{
    item_container::ItemContainer,
    layout::{Layout, Orientation},
    list_view::SelectionHandler,
    parts::{IndexHandler, ItemBounds, ItemTemplate, measured_width, width_probe},
    selection::{Gesture, SelectionChangedEvent, SelectionMode, SelectionState},
};
use crate::common::virtual_grid::VirtualGrid;

/// An `ItemsRepeater`: items from a template, arranged by a layout.
#[derive(IntoElement)]
pub struct ItemsRepeater {
    id: ElementId,
    count: usize,
    template: ItemTemplate,
    layout: Layout,
    style: StyleRefinement,
}

impl Styled for ItemsRepeater {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ItemsRepeater {
    /// A repeater of `count` items built by `template`, with a vertical `StackLayout`.
    pub fn new(
        id: impl Into<ElementId>,
        count: usize,
        template: impl Fn(usize, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            count,
            template: Rc::new(template),
            layout: Layout::default(),
            style: StyleRefinement::default(),
        }
    }

    /// Sets `Layout`.
    pub fn layout(mut self, layout: Layout) -> Self {
        self.layout = layout;
        self
    }
}

impl RenderOnce for ItemsRepeater {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut root = div();
        *root.style() = self.style;
        let root = root.id(self.id.clone()).relative();
        if let Some(grid) = virtual_grid(&self.layout, self.count, &self.template) {
            return root.child(grid);
        }
        let width = measured_width((self.id, "width"), window, cx);
        let available = *width.read(cx);
        let items = (0..self.count)
            .map(|index| (self.template)(index, window, cx))
            .collect();
        root.child(width_probe(width))
            .child(self.layout.arrange(items, available))
    }
}

/// The virtualizing panel of a `UniformGridLayout`, whose items are arranged without
/// building them. `None` for layouts that need every item.
fn virtual_grid(layout: &Layout, count: usize, template: &ItemTemplate) -> Option<VirtualGrid> {
    let Layout::UniformGrid(layout) = layout else {
        return None;
    };
    let template = template.clone();
    VirtualGrid::uniform(count, *layout, move |index, cell, window, cx| {
        div()
            .overflow_hidden()
            .when_some(cell, |slot, cell| slot.w(cell.width).h(cell.height))
            .child(template(index, window, cx))
            .into_any_element()
    })
}

/// Customizes the `ItemContainer` of an item.
pub type ContainerBuilder = Rc<dyn Fn(usize, ItemContainer) -> ItemContainer>;

struct ViewState {
    focus: HashMap<usize, FocusHandle>,
    current: Option<usize>,
    anchor: Option<usize>,
    scroll: ScrollHandle,
    bounds: ItemBounds,
}

impl ViewState {
    fn focus_for(&mut self, index: usize, cx: &mut App) -> FocusHandle {
        self.focus
            .entry(index)
            .or_insert_with(|| cx.focus_handle())
            .clone()
    }
}

/// An `ItemsView`: selectable and invokable items arranged by a [`Layout`].
///
/// ```
/// use gpui::{IntoElement, ParentElement, Styled, div, px};
/// use gpui_winui_controls::collections::{ItemsView, Layout, UniformGridLayout};
///
/// let photos = ItemsView::new("photos", 100, |index, _, _| {
///     div().size_full().child(format!("Photo {index}")).into_any_element()
/// })
/// .layout(Layout::UniformGrid(UniformGridLayout::default()))
/// .item_invoked_enabled(true)
/// .on_item_invoked(|index, _, _| println!("open photo {index}"))
/// .item_label(|index| format!("Photo {index}").into())
/// .h(px(300.0));
/// ```
#[derive(IntoElement)]
pub struct ItemsView {
    id: ElementId,
    count: usize,
    template: ItemTemplate,
    layout: Layout,
    mode: SelectionMode,
    selected: Vec<usize>,
    on_selection_changed: Option<SelectionHandler>,
    invoke_enabled: bool,
    on_item_invoked: Option<IndexHandler>,
    container: Option<ContainerBuilder>,
    item_label: Option<Rc<dyn Fn(usize) -> SharedString>>,
    label: Option<SharedString>,
    style: StyleRefinement,
}

impl Styled for ItemsView {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ItemsView {
    /// An `ItemsView` of `count` items whose `ItemContainer` content is built by
    /// `template`.
    pub fn new(
        id: impl Into<ElementId>,
        count: usize,
        template: impl Fn(usize, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            count,
            template: Rc::new(template),
            layout: Layout::default(),
            mode: SelectionMode::Single,
            selected: Vec::new(),
            on_selection_changed: None,
            invoke_enabled: false,
            on_item_invoked: None,
            container: None,
            item_label: None,
            label: None,
            style: StyleRefinement::default(),
        }
    }

    /// Sets `Layout` (default: a vertical `StackLayout`).
    pub fn layout(mut self, layout: Layout) -> Self {
        self.layout = layout;
        self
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

    /// Sets `IsItemInvokedEnabled`.
    pub fn item_invoked_enabled(mut self, enabled: bool) -> Self {
        self.invoke_enabled = enabled;
        self
    }

    /// Handles `ItemInvoked`.
    pub fn on_item_invoked(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_item_invoked = Some(Rc::new(handler));
        self
    }

    /// Customizes each `ItemContainer` (size, alignment) as the item template's root
    /// `ItemContainer` would.
    pub fn item_container(
        mut self,
        builder: impl Fn(usize, ItemContainer) -> ItemContainer + 'static,
    ) -> Self {
        self.container = Some(Rc::new(builder));
        self
    }

    /// The accessible name of each item.
    pub fn item_label(mut self, label: impl Fn(usize) -> SharedString + 'static) -> Self {
        self.item_label = Some(Rc::new(label));
        self
    }

    /// Sets the accessible name.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

struct Shared {
    count: usize,
    mode: SelectionMode,
    selected: Vec<usize>,
    on_selection_changed: Option<SelectionHandler>,
    invoke_enabled: bool,
    on_item_invoked: Option<IndexHandler>,
    state: gpui::Entity<ViewState>,
}

impl Shared {
    fn selection(&self, cx: &App) -> SelectionState {
        SelectionState {
            selected: self.selected.clone(),
            anchor: self.state.read(cx).anchor,
        }
    }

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

    fn invoke(&self, index: usize, window: &mut Window, cx: &mut App) {
        if self.invoke_enabled
            && let Some(handler) = &self.on_item_invoked
        {
            handler(index, window, cx);
        }
    }

    fn select(&self, index: usize, modifiers: Modifiers, window: &mut Window, cx: &mut App) {
        let focus = self.state.update(cx, |state, cx| {
            state.current = Some(index);
            state.focus_for(index, cx)
        });
        focus.focus(window, cx);
        let gesture = if modifiers.control {
            Gesture::Secondary
        } else {
            Gesture::Primary
        };
        let mut next = self.selection(cx);
        next.activate(self.mode, index, gesture, modifiers.shift);
        self.emit(next, window, cx);
    }

    fn key_down(&self, event: &KeyDownEvent, window: &mut Window, cx: &mut App) -> bool {
        if self.count == 0 {
            return false;
        }
        let modifiers = event.keystroke.modifiers;
        let current = self.state.read(cx).current.unwrap_or(0).min(self.count - 1);
        let bounds = self.state.read(cx).bounds.clone();
        let target = match event.keystroke.key.as_str() {
            "left" => bounds.nearest(current, -1, 0),
            "right" => bounds.nearest(current, 1, 0),
            "up" => bounds.nearest(current, 0, -1),
            "down" => bounds.nearest(current, 0, 1),
            "home" => Some(0),
            "end" => Some(self.count - 1),
            "pageup" | "pagedown" => {
                let height = self.state.read(cx).scroll.bounds().size.height;
                let dy = if event.keystroke.key == "pageup" {
                    -1
                } else {
                    1
                };
                bounds.page(current, dy, height)
            }
            // Unmodified Space and Enter reach the item as a keyboard click.
            "space" if modifiers.modified() => {
                self.select(current, modifiers, window, cx);
                return true;
            }
            "a" if modifiers.control => {
                let mut next = self.selection(cx);
                if next.select_all(self.mode, self.count) {
                    self.emit(next, window, cx);
                }
                return true;
            }
            _ => return false,
        };
        let Some(target) = target else { return true };
        let focus = self.state.update(cx, |state, cx| {
            state.current = Some(target);
            if let Some(item) = state.bounds.get(target) {
                let viewport = state.scroll.bounds();
                let mut offset = state.scroll.offset();
                if item.top() < viewport.top() {
                    offset.y += viewport.top() - item.top();
                } else if item.bottom() > viewport.bottom() {
                    offset.y -= item.bottom() - viewport.bottom();
                }
                state.scroll.set_offset(offset);
            }
            state.focus_for(target, cx)
        });
        focus.focus(window, cx);
        let mut next = self.selection(cx);
        next.navigate(self.mode, target, modifiers.control, modifiers.shift);
        self.emit(next, window, cx);
        window.refresh();
        true
    }
}

impl RenderOnce for ItemsView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state((self.id.clone(), "state"), cx, |_, _| ViewState {
            focus: HashMap::new(),
            current: None,
            anchor: None,
            scroll: ScrollHandle::new(),
            bounds: ItemBounds::default(),
        });
        let mut selection = SelectionState::new(self.selected.iter().copied());
        selection.coerce(self.mode, self.count);
        let shared = Rc::new(Shared {
            count: self.count,
            mode: self.mode,
            selected: selection.selected.clone(),
            on_selection_changed: self.on_selection_changed.clone(),
            invoke_enabled: self.invoke_enabled,
            on_item_invoked: self.on_item_invoked.clone(),
            state: state.clone(),
        });
        let count = self.count;
        state.update(cx, |state, _| {
            state.focus.retain(|index, _| *index < count);
            state.bounds.truncate(count);
            state.current = state.current.filter(|&current| current < count);
            state.anchor = state.anchor.filter(|&anchor| anchor < count);
        });
        let (current, bounds, scroll) = {
            let state = state.read(cx);
            (state.current, state.bounds.clone(), state.scroll.clone())
        };
        let tab_target = current
            .or_else(|| selection.selected.first().copied())
            .unwrap_or(0);
        let fills_slot = !matches!(self.layout, Layout::Stack(_));
        let stretches = matches!(
            self.layout,
            Layout::Stack(stack) if stack.orientation == Orientation::Vertical
        );
        let item: ItemTemplate = {
            let id = self.id.clone();
            let template = self.template;
            let mode = self.mode;
            let item_label = self.item_label;
            let builder = self.container;
            let shared = shared.clone();
            let bounds = bounds.clone();
            Rc::new(move |index: usize, window: &mut Window, cx: &mut App| {
                let focus = state
                    .update(cx, |state, cx| state.focus_for(index, cx))
                    .tab_stop(index == tab_target);
                let content = template(index, window, cx);
                let on_click = shared.clone();
                let mut container = ItemContainer::new((id.clone(), format!("item-{index}")))
                    .child(content)
                    .selected(selection.is_selected(index))
                    .multi_select(mode == SelectionMode::Multiple)
                    .track_focus(&focus)
                    .fill(fills_slot)
                    .when(stretches, |container| container.w_full())
                    .on_click(move |event, window, cx| match event {
                        // Enter invokes; Space selects.
                        ClickEvent::Keyboard(KeyboardClickEvent {
                            button: KeyboardButton::Enter,
                            ..
                        }) => on_click.invoke(index, window, cx),
                        _ => {
                            on_click.select(index, event.modifiers(), window, cx);
                            // `DoubleTapped` is raised for every second click.
                            if event.click_count().is_multiple_of(2) {
                                on_click.invoke(index, window, cx);
                            }
                        }
                    });
                if let Some(label) = &item_label {
                    container = container.accessibility_label(label(index));
                }
                if let Some(builder) = &builder {
                    container = builder(index, container);
                }
                div()
                    .relative()
                    .when(fills_slot, |slot| slot.size_full())
                    .when(stretches, |slot| slot.w_full())
                    .child(container)
                    .child(bounds.probe(index))
                    .into_any_element()
            })
        };
        let panel = match virtual_grid(&self.layout, self.count, &item) {
            Some(grid) => div().w_full().child(
                grid.pinned(Some(tab_target))
                    .record_bounds(move |index, cell| bounds.set(index, cell)),
            ),
            None => {
                let width = measured_width((self.id.clone(), "width"), window, cx);
                let available = *width.read(cx);
                let items = (0..self.count).map(|ix| item(ix, window, cx)).collect();
                div()
                    .relative()
                    .w_full()
                    .child(width_probe(width))
                    .child(self.layout.arrange(items, available))
            }
        };

        let key_shared = shared.clone();
        let mut root = div();
        *root.style() = self.style;
        root.id(self.id.clone())
            .role(Role::List)
            .when_some(self.label, |root, label| root.aria_label(label))
            .test_support()
            .on_key_down(move |event, window, cx| {
                if key_shared.key_down(event, window, cx) {
                    cx.stop_propagation();
                }
            })
            .relative()
            .flex()
            .flex_col()
            .map(|root| contain_wheel(root, &scroll))
            .child(
                div()
                    .id((self.id.clone(), "scroll"))
                    .flex_1()
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&scroll)
                    .child(panel),
            )
    }
}
