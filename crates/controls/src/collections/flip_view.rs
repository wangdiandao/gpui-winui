//! `FlipView`.
//!
//! Port of `DefaultFlipViewStyle` (`controls/dev/CommonStyles/FlipView_themeresources.xaml`)
//! and `DefaultFlipViewItemStyle` (`FlipViewItem_themeresources.xaml`) at microsoft-ui-xaml
//! `winui3/release/2.5.4-experimental`: a `Grid` with a snapping `ScrollViewer` that
//! shows one item at a time, and previous/next buttons (16x38, or 38x16 when vertical)
//! that appear while the pointer is over the control. Arrow keys, Page Up/Down, Home/End,
//! and the mouse wheel flip, as `FlipView` and `Selector` handle them.

use std::{
    cell::Cell,
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{
    AnyElement, App, ElementId, InteractiveElement, IntoElement, MouseButton, ParentElement,
    RenderOnce, Role, SharedString, StatefulInteractiveElement, StyleRefinement, Styled, Window,
    div, prelude::FluentBuilder, px,
};
use gpui_base::{
    TestSupportExt,
    motion::{Easing, Transition, transition},
};
use gpui_winui_core::{focus::paint_focus_visual, paint::hsla, theme};
use gpui_winui_theme::{Color, Theme, Thickness, keys};

use super::{
    layout::Orientation,
    parts::{ItemTemplate, color, font_icon, measured_width, width_probe},
};
use crate::common::{
    notify_after_draw,
    pointer::{PointerState, keyboard_focused, pointer_state, retained_focus, track_pointer},
    style::StyleExt,
};

/// The scroll animation `FlipView` requests from its `ScrollViewer` when flipping.
const FLIP_DURATION: Duration = Duration::from_millis(250);
/// `Margin="1"` of the navigation buttons.
const BUTTON_MARGIN: f32 = 1.0;
/// The navigation button size across and along the flip direction.
const BUTTON_THICKNESS: f32 = 16.0;
const BUTTON_LENGTH: f32 = 38.0;

/// `FLIP_VIEW_DISTINCT_SCROLL_WHEEL_DELAY_MS`: the pause after which the wheel flips again
/// in the same direction.
const WHEEL_DELAY: Duration = Duration::from_millis(200);

/// Flips and returns whether there was an item to flip to.
type FlipFn = Rc<dyn Fn(Direction, &mut Window, &mut App) -> bool>;
type IndexChanged = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// A `FlipView`: shows one item at a time and flips between them.
///
/// ```
/// use gpui::{IntoElement, ParentElement, Styled, div, px};
/// use gpui_winui_controls::collections::FlipView;
///
/// let pictures = FlipView::new("pictures", 3, |index, _, _| {
///     div().child(format!("Picture {index}")).into_any_element()
/// })
/// .selected_index(0)
/// .on_selection_changed(|index, _, _| println!("show {index}"))
/// .h(px(200.0));
/// ```
#[derive(IntoElement)]
pub struct FlipView {
    id: ElementId,
    count: usize,
    template: ItemTemplate,
    selected: usize,
    orientation: Orientation,
    on_selection_changed: Option<IndexChanged>,
    border: Option<(Color, f32)>,
    label: Option<SharedString>,
    item_label: Option<Rc<dyn Fn(usize) -> SharedString>>,
    style: StyleRefinement,
}

impl Styled for FlipView {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl FlipView {
    /// A `FlipView` of `count` items built by `template`.
    pub fn new(
        id: impl Into<ElementId>,
        count: usize,
        template: impl Fn(usize, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            count,
            template: Rc::new(template),
            selected: 0,
            orientation: Orientation::Horizontal,
            on_selection_changed: None,
            border: None,
            label: None,
            item_label: None,
            style: StyleRefinement::default(),
        }
    }

    /// Sets `SelectedIndex`.
    pub fn selected_index(mut self, index: usize) -> Self {
        self.selected = index;
        self
    }

    /// Flips vertically (`ItemsPanel` a vertical `VirtualizingStackPanel`).
    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Handles `SelectionChanged` with the requested index. Apply it to flip.
    pub fn on_selection_changed(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_selection_changed = Some(Rc::new(handler));
        self
    }

    /// Sets `BorderBrush` and `BorderThickness`.
    pub fn border(mut self, brush: Color, thickness: f32) -> Self {
        self.border = Some((brush, thickness));
        self
    }

    /// Sets the accessible name.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The accessible name of each item.
    pub fn item_label(mut self, label: impl Fn(usize) -> SharedString + 'static) -> Self {
        self.item_label = Some(Rc::new(label));
        self
    }
}

#[derive(Clone, Copy)]
enum Direction {
    Previous,
    Next,
}

impl RenderOnce for FlipView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx).clone();
        let style = theme.control_style("FlipView", None);
        let radius = style
            .corner_radius("CornerRadius")
            .unwrap_or_else(|| theme.corner_radius(keys::CONTROL_CORNER_RADIUS));
        let count = self.count;
        let selected = self.selected.min(count.saturating_sub(1));
        let horizontal = self.orientation == Orientation::Horizontal;
        let hover = pointer_state((self.id.clone(), "hover"), window, cx);
        let hovered = hover.read(cx).hovered;
        // The selected FlipViewItem is the tab stop.
        let focus = retained_focus((self.id.clone(), "focus"), window, cx).tab_stop(true);
        // Width of the viewport (or height when vertical) from the last frame.
        let extent_state = measured_width((self.id.clone(), "extent"), window, cx);
        let height_state = window.use_keyed_state((self.id.clone(), "height"), cx, |_, _| None);
        let extent = if horizontal {
            *extent_state.read(cx)
        } else {
            *height_state.read(cx)
        }
        .map(f32::from)
        .unwrap_or(0.0);
        let offset = transition(
            (self.id.clone(), "offset"),
            selected as f32 * extent,
            Transition::new(FLIP_DURATION).easing(Easing::EaseOut),
            window,
            cx,
        );

        let on_change = self.on_selection_changed.clone();
        let edge_change = self.on_selection_changed.clone();
        let flip: FlipFn = Rc::new(
            move |direction: Direction, window: &mut Window, cx: &mut App| {
                let target = match direction {
                    Direction::Previous => selected.checked_sub(1),
                    Direction::Next => (selected + 1 < count).then_some(selected + 1),
                };
                if let (Some(target), Some(handler)) = (target, &on_change) {
                    handler(target, window, cx);
                }
                target.is_some()
            },
        );

        let items = (0..count).map(|index| {
            let content = (self.template)(index, window, cx);
            div()
                .id((self.id.clone(), format!("item-{index}")))
                .role(Role::ListItem)
                .aria_selected(index == selected)
                .when_some(self.item_label.as_ref(), |item, label| {
                    item.aria_label(label(index))
                })
                .flex_none()
                .overflow_hidden()
                .when(horizontal, |item| item.h_full().w(px(extent)))
                .when(!horizontal, |item| item.w_full().h(px(extent)))
                .bg(color(&theme, keys::FLIP_VIEW_ITEM_BACKGROUND))
                .flex()
                .child(div().size_full().child(content))
        });
        let strip = div()
            .absolute()
            .flex()
            .when(horizontal, |strip| {
                strip.flex_row().top_0().bottom_0().left(px(-offset))
            })
            .when(!horizontal, |strip| {
                strip.flex_col().left_0().right_0().top(px(-offset))
            })
            .children(items);

        let key_flip = flip.clone();
        let wheel_flip = flip.clone();
        // `m_lastScrollWheelTime` and the direction of `m_lastScrollWheelDelta`.
        let wheel = window
            .use_keyed_state((self.id.clone(), "wheel"), cx, |_, _| {
                Rc::new(Cell::new(None::<(Instant, Option<bool>)>))
            })
            .read(cx)
            .clone();
        let focus_visual = keyboard_focused(&focus, window).then(|| theme.clone());
        let mut base = div();
        *base.style() = self.style;
        let root = base
            .id(self.id.clone())
            .role(Role::List)
            .when_some(self.label, |root, label| root.aria_label(label))
            .test_support()
            .track_focus(&focus)
            .on_key_down(move |event, window, cx| {
                let direction = match (event.keystroke.key.as_str(), horizontal) {
                    ("left", true) | ("up", false) | ("pageup", _) => Direction::Previous,
                    ("right", true) | ("down", false) | ("pagedown", _) => Direction::Next,
                    ("home" | "end", _) => {
                        let last = count.saturating_sub(1);
                        let target = if event.keystroke.key == "home" {
                            0
                        } else {
                            last
                        };
                        if let (true, Some(handler)) = (target != selected, &edge_change) {
                            handler(target, window, cx);
                        }
                        cx.stop_propagation();
                        return;
                    }
                    _ => return,
                };
                key_flip(direction, window, cx);
                cx.stop_propagation();
            })
            .on_scroll(move |event, window, cx| {
                // `OnPointerWheelChanged`: one flip per wheel gesture; past the first and
                // last items the wheel scrolls the parent.
                let delta = event.delta.pixel_delta(px(16.0)).y;
                if event.modifiers.control || delta == px(0.0) {
                    return;
                }
                let next = delta < px(0.0);
                let (elapsed, flipped) = wheel.get().map_or((true, None), |(time, flipped)| {
                    (time.elapsed() > WHEEL_DELAY, flipped)
                });
                let can_flip = elapsed || flipped != Some(next);
                let direction = if next {
                    Direction::Next
                } else {
                    Direction::Previous
                };
                let moved = can_flip && wheel_flip(direction, window, cx);
                wheel.set(Some((
                    Instant::now(),
                    if moved { Some(next) } else { flipped },
                )));
                if moved || !can_flip {
                    cx.stop_propagation();
                }
            });
        let root = track_pointer(root, &hover);
        root.relative()
            .overflow_hidden()
            .rounded(px(radius.top_left))
            .bg(color(&theme, keys::FLIP_VIEW_BACKGROUND))
            .when_some(self.border, |root, (brush, thickness)| {
                root.border(px(thickness)).border_color(hsla(brush))
            })
            .child(width_probe(extent_state))
            .child({
                let height_state = height_state.clone();
                gpui::canvas(
                    move |bounds, window, cx| {
                        if *height_state.read(cx) != Some(bounds.size.height) {
                            height_state.update(cx, |height, _| *height = Some(bounds.size.height));
                            notify_after_draw(&height_state, window, cx);
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0()
                .size_full()
            })
            .child(strip)
            .when_some(focus_visual, |root, theme| {
                root.child(
                    gpui::canvas(
                        |_, _, _| {},
                        move |bounds, _, window, _| {
                            paint_focus_visual(bounds, radius, Thickness::default(), &theme, window)
                        },
                    )
                    .absolute()
                    .inset_0()
                    .size_full(),
                )
            })
            .when(hovered && selected > 0, |root| {
                root.child(nav_button(
                    &self.id,
                    &theme,
                    horizontal,
                    Direction::Previous,
                    &flip,
                    window,
                    cx,
                ))
            })
            .when(hovered && selected + 1 < count, |root| {
                root.child(nav_button(
                    &self.id,
                    &theme,
                    horizontal,
                    Direction::Next,
                    &flip,
                    window,
                    cx,
                ))
            })
    }
}

fn nav_button(
    id: &ElementId,
    theme: &Theme,
    horizontal: bool,
    direction: Direction,
    flip: &FlipFn,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let name = match (horizontal, direction) {
        (true, Direction::Previous) => "PreviousButtonHorizontal",
        (true, Direction::Next) => "NextButtonHorizontal",
        (false, Direction::Previous) => "PreviousButtonVertical",
        (false, Direction::Next) => "NextButtonVertical",
    };
    let glyph = match (horizontal, direction) {
        (true, Direction::Previous) => "\u{EDD9}",
        (true, Direction::Next) => "\u{EDDA}",
        (false, Direction::Previous) => "\u{EDDB}",
        (false, Direction::Next) => "\u{EDDC}",
    };
    let pointer = pointer_state((id.clone(), name), window, cx);
    let PointerState { hovered, .. } = *pointer.read(cx);
    let pressed = pointer.read(cx).pressed();
    let (background, border, foreground) = if pressed {
        (
            keys::FLIP_VIEW_NEXT_PREVIOUS_BUTTON_BACKGROUND_PRESSED,
            keys::FLIP_VIEW_NEXT_PREVIOUS_BUTTON_BORDER_BRUSH_PRESSED,
            keys::FLIP_VIEW_NEXT_PREVIOUS_ARROW_FOREGROUND_PRESSED,
        )
    } else if hovered {
        (
            keys::FLIP_VIEW_NEXT_PREVIOUS_BUTTON_BACKGROUND_POINTER_OVER,
            keys::FLIP_VIEW_NEXT_PREVIOUS_BUTTON_BORDER_BRUSH_POINTER_OVER,
            keys::FLIP_VIEW_NEXT_PREVIOUS_ARROW_FOREGROUND_POINTER_OVER,
        )
    } else {
        (
            keys::FLIP_VIEW_NEXT_PREVIOUS_BUTTON_BACKGROUND,
            keys::FLIP_VIEW_NEXT_PREVIOUS_BUTTON_BORDER_BRUSH,
            keys::FLIP_VIEW_NEXT_PREVIOUS_ARROW_FOREGROUND,
        )
    };
    let font_size = theme.double(keys::FLIP_VIEW_BUTTON_FONT_SIZE) as f32;
    // Pressed: the arrow's ScaleTransform goes to FlipViewButtonScalePressed.
    let scale = if pressed {
        theme.double(keys::FLIP_VIEW_BUTTON_SCALE_PRESSED) as f32
    } else {
        1.0
    };
    let radius = theme.corner_radius(keys::CONTROL_CORNER_RADIUS).top_left;
    let (w, h) = if horizontal {
        (BUTTON_THICKNESS, BUTTON_LENGTH)
    } else {
        (BUTTON_LENGTH, BUTTON_THICKNESS)
    };
    let flip = flip.clone();
    let button = div()
        .id((id.clone(), name))
        .role(Role::Button)
        .aria_label(match direction {
            Direction::Previous => "Previous",
            Direction::Next => "Next",
        })
        .w(px(w))
        .h(px(h))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(radius))
        .bg(color(theme, background))
        .border(px(theme
            .thickness(keys::FLIP_VIEW_BUTTON_BORDER_THEME_THICKNESS)
            .left))
        .border_color(color(theme, border))
        .child(font_icon(
            theme,
            glyph,
            font_size * scale,
            color(theme, foreground),
        ))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(move |_, window, cx| {
            flip(direction, window, cx);
        });
    let button = track_pointer(button, &pointer);
    let slot = div().absolute().inset_0().flex().p(px(BUTTON_MARGIN));
    let slot = match (horizontal, direction) {
        (true, Direction::Previous) => slot.items_center().justify_start(),
        (true, Direction::Next) => slot.items_center().justify_end(),
        (false, Direction::Previous) => slot.flex_col().items_center().justify_start(),
        (false, Direction::Next) => slot.flex_col().items_center().justify_end(),
    };
    slot.child(button)
}
