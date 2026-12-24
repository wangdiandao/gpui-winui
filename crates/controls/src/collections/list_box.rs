//! `ListBox`.
//!
//! Port of `DefaultListBoxStyle` and `DefaultListBoxItemStyle`
//! (`controls/dev/CommonStyles/ListBox_themeresources.xaml`, microsoft-ui-xaml
//! `winui3/release/2.5.4-experimental`): a `Border` with `ListBoxBackground` around a
//! `ScrollViewer` of `ListBoxItem`s, each a `Grid` whose background follows
//! `CommonStates` with the content at `Padding` (`ListBoxItemPadding`).
//! Selection follows `Selector` (see [`super::selection`]).

use std::{collections::HashMap, rc::Rc};

use gpui::{
    AnyElement, App, ElementId, FocusHandle, InteractiveElement, IntoElement, ParentElement,
    RenderOnce, Role, ScrollHandle, SharedString, StatefulInteractiveElement, StyleRefinement,
    Styled, Window, canvas, div, prelude::FluentBuilder, px,
};
use gpui_base::TestSupportExt;
use gpui_winui_core::{focus::paint_focus_visual, text::TextSpec, theme};
use gpui_winui_theme::{CornerRadius, Thickness, keys};

use super::{
    list_view::SelectionHandler,
    parts::{ItemTemplate, color},
    selection::{Gesture, SelectionChangedEvent, SelectionMode, SelectionState},
};
use crate::common::{
    pointer::{keyboard_focused, pointer_state, track_pointer},
    style::StyleExt,
    wheel::contain_wheel,
};

/// A `ListBox`.
#[derive(IntoElement)]
pub struct ListBox {
    id: ElementId,
    count: usize,
    template: ItemTemplate,
    mode: SelectionMode,
    selected: Vec<usize>,
    on_selection_changed: Option<SelectionHandler>,
    label: Option<SharedString>,
    style: StyleRefinement,
}

impl Styled for ListBox {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ListBox {
    /// A `ListBox` of `count` items built by `template`.
    pub fn new(
        id: impl Into<ElementId>,
        count: usize,
        template: impl Fn(usize, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            count,
            template: Rc::new(template),
            mode: SelectionMode::Single,
            selected: Vec::new(),
            on_selection_changed: None,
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

    /// Sets the accessible name.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

struct BoxState {
    focus: HashMap<usize, FocusHandle>,
    current: Option<usize>,
    anchor: Option<usize>,
}

struct Shared {
    count: usize,
    mode: SelectionMode,
    selected: Vec<usize>,
    on_selection_changed: Option<SelectionHandler>,
    state: gpui::Entity<BoxState>,
}

impl Shared {
    fn focus(&self, index: usize, window: &mut Window, cx: &mut App) {
        let focus = self.state.update(cx, |state, cx| {
            state.current = Some(index);
            state
                .focus
                .entry(index)
                .or_insert_with(|| cx.focus_handle())
                .clone()
        });
        focus.focus(window, cx);
    }

    fn apply(&self, f: impl FnOnce(&mut SelectionState), window: &mut Window, cx: &mut App) {
        let mut next = SelectionState {
            selected: self.selected.clone(),
            anchor: self.state.read(cx).anchor,
        };
        f(&mut next);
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
}

impl RenderOnce for ListBox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx).clone();
        let style = theme.control_style("ListBox", None);
        let item_style = theme.control_style("ListBoxItem", None);
        let padding = item_style.thickness("Padding").unwrap_or_default();
        let state = window.use_keyed_state((self.id.clone(), "state"), cx, |_, _| BoxState {
            focus: HashMap::new(),
            current: None,
            anchor: None,
        });
        let scroll = window
            .use_keyed_state((self.id.clone(), "scroll"), cx, |_, _| ScrollHandle::new())
            .read(cx)
            .clone();
        let mut selection = SelectionState::new(self.selected.iter().copied());
        selection.coerce(self.mode, self.count);
        let shared = Rc::new(Shared {
            count: self.count,
            mode: self.mode,
            selected: selection.selected.clone(),
            on_selection_changed: self.on_selection_changed,
            state: state.clone(),
        });
        let tab_target = state
            .read(cx)
            .current
            .filter(|&current| current < self.count)
            .or_else(|| selection.selected.first().copied())
            .unwrap_or(0);
        let text = TextSpec::control(&theme);
        let items: Vec<AnyElement> = (0..self.count)
            .map(|index| {
                let id: ElementId = (self.id.clone(), format!("item-{index}")).into();
                let focus = state
                    .update(cx, |state, cx| {
                        state
                            .focus
                            .entry(index)
                            .or_insert_with(|| cx.focus_handle())
                            .clone()
                    })
                    .tab_stop(index == tab_target);
                let pointer = pointer_state((id.clone(), "pointer"), window, cx);
                let flags = *pointer.read(cx);
                let selected = selection.is_selected(index);
                let background = match (selected, flags.pressed(), flags.hovered) {
                    (false, false, false) => None,
                    (false, false, true) => Some(keys::LIST_BOX_ITEM_BACKGROUND_POINTER_OVER),
                    (false, true, _) => Some(keys::LIST_BOX_ITEM_BACKGROUND_PRESSED),
                    (true, false, false) => Some(keys::LIST_BOX_ITEM_BACKGROUND_SELECTED),
                    (true, false, true) => {
                        Some(keys::LIST_BOX_ITEM_BACKGROUND_SELECTED_POINTER_OVER)
                    }
                    (true, true, _) => Some(keys::LIST_BOX_ITEM_BACKGROUND_SELECTED_PRESSED),
                };
                let focus_visual = keyboard_focused(&focus, window);
                let content = (self.template)(index, window, cx);
                let click = shared.clone();
                let root = div()
                    .id(id)
                    .role(Role::ListItem)
                    .aria_selected(selected)
                    .test_support()
                    .track_focus(&focus);
                track_pointer(root, &pointer)
                    .on_click(move |event, window, cx| {
                        click.focus(index, window, cx);
                        let modifiers = event.modifiers();
                        let gesture = if modifiers.control {
                            Gesture::Secondary
                        } else {
                            Gesture::Primary
                        };
                        click.apply(
                            |next| {
                                next.activate(click.mode, index, gesture, modifiers.shift);
                            },
                            window,
                            cx,
                        );
                    })
                    .relative()
                    .w_full()
                    .flex()
                    .when_some(background, |item, key| item.bg(color(&theme, key)))
                    .pl(px(padding.left))
                    .pr(px(padding.right))
                    .pt(px(padding.top))
                    .pb(px(padding.bottom))
                    .text_color(color(&theme, keys::LIST_BOX_ITEM_FOREGROUND))
                    .child(content)
                    .when(focus_visual, |item| {
                        let theme = theme.clone();
                        item.child(
                            canvas(
                                |_, _, _| {},
                                move |bounds, _, window, _| {
                                    paint_focus_visual(
                                        bounds,
                                        CornerRadius::default(),
                                        Thickness::default(),
                                        &theme,
                                        window,
                                    )
                                },
                            )
                            .absolute()
                            .inset_0()
                            .size_full(),
                        )
                    })
                    .into_any_element()
            })
            .collect();

        let key_shared = shared.clone();
        let mut base = div();
        *base.style() = self.style;
        base.id(self.id.clone())
            .role(Role::ListBox)
            .when_some(self.label, |root, label| root.aria_label(label))
            .test_support()
            .on_key_down(move |event, window, cx| {
                let shared = &key_shared;
                if shared.count == 0 {
                    return;
                }
                let current = shared
                    .state
                    .read(cx)
                    .current
                    .unwrap_or(0)
                    .min(shared.count - 1);
                let modifiers = event.keystroke.modifiers;
                let target = match event.keystroke.key.as_str() {
                    "up" => current.saturating_sub(1),
                    "down" => (current + 1).min(shared.count - 1),
                    "home" => 0,
                    "end" => shared.count - 1,
                    // Unmodified Space reaches the item as a keyboard click.
                    "space" if modifiers.modified() => {
                        let gesture = if modifiers.control {
                            Gesture::Secondary
                        } else {
                            Gesture::Primary
                        };
                        shared.apply(
                            |next| {
                                next.activate(shared.mode, current, gesture, modifiers.shift);
                            },
                            window,
                            cx,
                        );
                        cx.stop_propagation();
                        return;
                    }
                    _ => return,
                };
                shared.focus(target, window, cx);
                shared.apply(
                    |next| {
                        next.navigate(shared.mode, target, modifiers.control, modifiers.shift);
                    },
                    window,
                    cx,
                );
                cx.stop_propagation();
            })
            .flex()
            .flex_col()
            .overflow_y_scroll()
            .track_scroll(&scroll)
            .map(|list| contain_wheel(list, &scroll))
            .bg(gpui_winui_core::paint::hsla(
                style
                    .brush("Background")
                    .map(|brush| brush.representative_color())
                    .unwrap_or_else(|| theme.color(keys::LIST_BOX_BACKGROUND)),
            ))
            .border(px(style
                .thickness("BorderThickness")
                .unwrap_or_default()
                .left))
            .border_color(color(&theme, keys::LIST_BOX_BORDER))
            .font(text.font())
            .text_size(text.size)
            .line_height(text.line_height(window))
            .children(items)
    }
}
