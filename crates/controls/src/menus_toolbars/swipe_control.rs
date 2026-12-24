//! `SwipeControl`, `SwipeItems`, and `SwipeItem`.
//!
//! Port of `DefaultSwipeControlStyle` (`controls/dev/SwipeControl/SwipeControl.xaml`)
//! and `SwipeItemStyle` (`SwipeControl_themeresources.xaml`), microsoft-ui-xaml
//! `winui3/release/2.5.4-experimental`. WinUI drives the swipe with an
//! `InteractionTracker` fed by touch; here a pointer drag moves the content.
//! Behavior follows `SwipeControl.cpp` and `SwipeItem.cpp`: dragging right
//! reveals `LeftItems`, dragging left reveals `RightItems`; in `Reveal` mode the
//! items are `s_swipeItemWidth` wide and the content rests open when released
//! past half of them, and an item invokes when pressed; in `Execute` mode the
//! single item fills the revealed area, switches from the pre-threshold to the
//! post-threshold colors at `c_ThresholdValue`, and invokes when released past
//! it. `BehaviorOnInvoked` decides whether the control closes afterwards.

use std::{
    any::Any,
    cell::Cell,
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{
    AnyElement, App, Bounds, ElementId, InteractiveElement, IntoElement, MouseButton,
    MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, RenderOnce, Role, SharedString,
    StatefulInteractiveElement, StyleRefinement, Styled, Window, canvas, div, px,
};
use gpui_base::{StyledExt, TestSupportExt, motion::Easing};
use gpui_winui_core::{
    paint::{BackgroundSizing, Chrome, hsla},
    text::TextSpec,
    theme,
};
use gpui_winui_theme::{Brush, Color, Thickness, keys};

use super::{app_bar::AppBarIcon, ui_command::XamlUICommand};
use crate::common::motion::{key_spline, progress};

/// `s_swipeItemWidth`.
const SWIPE_ITEM_WIDTH: f32 = 68.0;
/// `c_ThresholdValue`: the drag distance that arms an `Execute` item.
const THRESHOLD: f32 = 100.0;
/// Pointer travel before a press becomes a drag.
const DRAG_START: f32 = 4.0;
/// `SwipeItemStyle`: `ContentRoot` `Margin="4,4,4,2"`, icon `Viewbox`
/// `MaxHeight="16"` with `Margin="0,0,0,2"`, and `TextLabel` `FontSize="12"`.
const ITEM_CONTENT_MARGIN: Thickness = Thickness::new(4.0, 4.0, 4.0, 2.0);
const ITEM_ICON_SIZE: f32 = 16.0;
const ITEM_ICON_MARGIN_BOTTOM: f32 = 2.0;
const ITEM_LABEL_FONT_SIZE: f32 = 12.0;

/// `SwipeMode`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SwipeMode {
    /// The items are revealed and wait to be invoked.
    #[default]
    Reveal,
    /// The single item invokes when the swipe passes the threshold.
    Execute,
}

/// `SwipeBehaviorOnInvoked`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SwipeBehaviorOnInvoked {
    /// `Reveal` mode closes, `Execute` mode remains open.
    #[default]
    Auto,
    /// Closes after the item is invoked.
    Close,
    /// Remains open after the item is invoked.
    RemainOpen,
}

type Invoked = Rc<dyn Fn(&mut Window, &mut App)>;

/// A WinUI `SwipeItem`: a command that a swipe reveals or invokes.
#[derive(Clone)]
pub struct SwipeItem {
    text: SharedString,
    icon: Option<Rc<dyn Fn() -> AppBarIcon>>,
    background: Option<Brush>,
    foreground: Option<Color>,
    behavior: SwipeBehaviorOnInvoked,
    on_invoked: Option<Invoked>,
    command: Option<XamlUICommand>,
    parameter: Option<Rc<dyn Any>>,
}

impl SwipeItem {
    /// An item with `Text`.
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            icon: None,
            background: None,
            foreground: None,
            behavior: SwipeBehaviorOnInvoked::Auto,
            on_invoked: None,
            command: None,
            parameter: None,
        }
    }

    /// `Command`: supplies the text and icon the item does not set, and runs
    /// when the item is invoked.
    pub fn command(mut self, command: &XamlUICommand) -> Self {
        if self.text.is_empty() {
            self.text = command.label().clone();
        }
        if self.icon.is_none()
            && let Some(icon) = command.icon()
        {
            self.icon = Some(Rc::new(move || AppBarIcon::Symbol(icon)));
        }
        self.command = Some(command.clone());
        self
    }

    /// `CommandParameter`.
    pub fn command_parameter(mut self, parameter: Rc<dyn Any>) -> Self {
        self.parameter = Some(parameter);
        self
    }

    /// `IconSource`, built each time the item renders.
    pub fn icon(mut self, icon: impl Fn() -> AppBarIcon + 'static) -> Self {
        self.icon = Some(Rc::new(icon));
        self
    }

    /// `Background`.
    pub fn background(mut self, brush: Brush) -> Self {
        self.background = Some(brush);
        self
    }

    /// `Foreground`.
    pub fn foreground(mut self, color: Color) -> Self {
        self.foreground = Some(color);
        self
    }

    /// `BehaviorOnInvoked`.
    pub fn behavior_on_invoked(mut self, behavior: SwipeBehaviorOnInvoked) -> Self {
        self.behavior = behavior;
        self
    }

    /// `Invoked`.
    pub fn on_invoked(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_invoked = Some(Rc::new(handler));
        self
    }
}

/// A WinUI `SwipeItems` collection: the commands on one side of a [`SwipeControl`].
#[derive(Clone, Default)]
pub struct SwipeItems {
    mode: SwipeMode,
    items: Vec<SwipeItem>,
}

impl SwipeItems {
    /// An empty collection in `mode`.
    pub fn new(mode: SwipeMode) -> Self {
        Self {
            mode,
            items: Vec::new(),
        }
    }

    /// Adds an item (`Execute` mode uses only the first).
    pub fn item(mut self, item: SwipeItem) -> Self {
        self.items.push(item);
        self
    }

    fn reveal_width(&self) -> f32 {
        match self.mode {
            SwipeMode::Reveal => SWIPE_ITEM_WIDTH * self.items.len() as f32,
            SwipeMode::Execute => f32::INFINITY,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct Drag {
    start_x: Pixels,
    start_offset: f32,
    dragging: bool,
}

#[derive(Default)]
struct SwipeState {
    /// Content translation: positive reveals the left items.
    offset: f32,
    /// A snap animation: from, to, start.
    animation: Option<(f32, f32, Instant)>,
    drag: Option<Drag>,
    /// Whether the last press moved the content (and so is not a click).
    last_was_drag: bool,
    width: Rc<Cell<f32>>,
    left: Option<SwipeItems>,
    right: Option<SwipeItems>,
}

impl SwipeState {
    fn was_drag(&self) -> bool {
        self.drag.map_or(self.last_was_drag, |drag| drag.dragging)
    }

    fn current(&self, now: Instant, duration: Duration, easing: Easing) -> f32 {
        match self.animation {
            Some((from, to, start)) => {
                let t = progress(start, Duration::ZERO, duration, now);
                from + (to - from) * easing.sample(t)
            }
            None => self.offset,
        }
    }
}

/// A WinUI `SwipeControl`: content that swipes sideways to show commands.
#[derive(IntoElement)]
pub struct SwipeControl {
    id: ElementId,
    content: Option<AnyElement>,
    left: Option<SwipeItems>,
    right: Option<SwipeItems>,
    border_brush: Option<Brush>,
    border_thickness: Thickness,
    background: Option<Brush>,
    style: StyleRefinement,
}

impl SwipeControl {
    /// A swipe control keyed by `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            content: None,
            left: None,
            right: None,
            border_brush: None,
            border_thickness: Thickness::default(),
            background: None,
            style: StyleRefinement::default(),
        }
    }

    /// `Content`.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// `LeftItems`, revealed by swiping right.
    pub fn left_items(mut self, items: SwipeItems) -> Self {
        self.left = Some(items);
        self
    }

    /// `RightItems`, revealed by swiping left.
    pub fn right_items(mut self, items: SwipeItems) -> Self {
        self.right = Some(items);
        self
    }

    /// `BorderBrush` and `BorderThickness` of the content.
    pub fn border(mut self, brush: Brush, thickness: Thickness) -> Self {
        self.border_brush = Some(brush);
        self.border_thickness = thickness;
        self
    }

    /// `Background` of the content (transparent by default).
    pub fn background(mut self, brush: Brush) -> Self {
        self.background = Some(brush);
        self
    }
}

impl Styled for SwipeControl {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Moves the content to `to`, animated.
fn snap(state: &gpui::Entity<SwipeState>, to: f32, animate: bool, cx: &mut App) {
    state.update(cx, |state, cx| {
        if animate && (state.offset - to).abs() > f32::EPSILON {
            state.animation = Some((state.offset, to, Instant::now()));
        } else {
            state.animation = None;
        }
        state.offset = to;
        cx.notify();
    });
}

/// Invokes `item` and applies its `BehaviorOnInvoked`.
fn invoke(
    item: &SwipeItem,
    mode: SwipeMode,
    state: &gpui::Entity<SwipeState>,
    window: &mut Window,
    cx: &mut App,
) {
    let close = match item.behavior {
        SwipeBehaviorOnInvoked::Close => true,
        SwipeBehaviorOnInvoked::RemainOpen => false,
        SwipeBehaviorOnInvoked::Auto => mode == SwipeMode::Reveal,
    };
    if close {
        let animate = !cx.reduce_motion();
        snap(state, 0.0, animate, cx);
    }
    if let Some(on_invoked) = &item.on_invoked {
        on_invoked(window, cx);
    }
    if let Some(command) = &item.command {
        command.execute(item.parameter.as_deref(), window, cx);
    }
}

/// Ends a drag: rests open or closed, or invokes an armed `Execute` item.
fn release(state: &gpui::Entity<SwipeState>, window: &mut Window, cx: &mut App) {
    let Some(drag) = state.read(cx).drag else {
        return;
    };
    state.update(cx, |state, cx| {
        state.drag = None;
        state.last_was_drag = drag.dragging;
        cx.notify();
    });
    if !drag.dragging {
        return;
    }
    let animate = !cx.reduce_motion();
    let (offset, width) = {
        let s = state.read(cx);
        (s.offset, s.width.get())
    };
    let items = {
        let s = state.read(cx);
        if offset > 0.0 {
            s.left.clone()
        } else if offset < 0.0 {
            s.right.clone()
        } else {
            None
        }
    };
    let Some(items) = items.filter(|items| !items.items.is_empty()) else {
        snap(state, 0.0, animate, cx);
        return;
    };
    let sign = offset.signum();
    match items.mode {
        SwipeMode::Reveal => {
            let open = items.reveal_width();
            let target = if offset.abs() >= open / 2.0 {
                sign * open
            } else {
                0.0
            };
            snap(state, target, animate, cx);
        }
        SwipeMode::Execute => {
            if offset.abs() < THRESHOLD {
                snap(state, 0.0, animate, cx);
                return;
            }
            let item = items.items[0].clone();
            if item.behavior != SwipeBehaviorOnInvoked::Close {
                snap(state, sign * width, animate, cx);
            }
            invoke(&item, SwipeMode::Execute, state, window, cx);
        }
    }
}

/// The `SwipeItemStyle` visual of one item.
#[allow(clippy::too_many_arguments)]
fn item_visual(
    id: ElementId,
    item: &SwipeItem,
    background: Brush,
    foreground: Color,
    width: Option<f32>,
    on_press: Option<Invoked>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let theme = theme(cx).clone();
    let pressed = window.use_keyed_state((id.clone(), "pressed"), cx, |_, _| false);
    let background = if *pressed.read(cx) && on_press.is_some() {
        theme.brush(keys::SWIPE_ITEM_BACKGROUND_PRESSED)
    } else {
        background
    };
    let label = TextSpec::control(&theme).with_size(ITEM_LABEL_FONT_SIZE);
    let icon = item.icon.as_ref().map(|icon| match icon() {
        AppBarIcon::Symbol(glyph) => {
            let spec = TextSpec::symbol(&theme, ITEM_ICON_SIZE);
            div()
                .font(spec.font())
                .text_size(spec.size)
                .line_height(px(ITEM_ICON_SIZE))
                .child(glyph.char().to_string())
                .into_any_element()
        }
        AppBarIcon::Font { glyph, family } => {
            let spec = TextSpec::new(&family, ITEM_ICON_SIZE, 400.0);
            div()
                .font(spec.font())
                .text_size(spec.size)
                .line_height(px(ITEM_ICON_SIZE))
                .child(glyph)
                .into_any_element()
        }
        AppBarIcon::Element(element) => element,
    });
    let chrome = Chrome {
        background,
        background_sizing: BackgroundSizing::InnerBorderEdge,
        border_brush: Brush::Solid(Default::default()),
        border_thickness: Thickness::default(),
        corner_radius: Default::default(),
    };
    let mut root = div()
        .id(id)
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .h_full()
        .min_w(px(SWIPE_ITEM_WIDTH))
        .text_color(hsla(foreground))
        .child(
            canvas(
                |bounds, _, _| bounds,
                move |bounds, _, window, _| chrome.paint(bounds, window),
            )
            .absolute()
            .inset_0()
            .size_full(),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .ml(px(ITEM_CONTENT_MARGIN.left))
                .mt(px(ITEM_CONTENT_MARGIN.top))
                .mr(px(ITEM_CONTENT_MARGIN.right))
                .mb(px(ITEM_CONTENT_MARGIN.bottom))
                .children(icon.map(|icon| {
                    div()
                        .flex()
                        .justify_center()
                        .max_h(px(ITEM_ICON_SIZE))
                        .min_w(px(ITEM_ICON_SIZE))
                        .mb(px(ITEM_ICON_MARGIN_BOTTOM))
                        .child(icon)
                }))
                .child(
                    div()
                        .font(label.font())
                        .text_size(label.size)
                        .line_height(label.line_height(window))
                        .text_center()
                        .child(item.text.clone()),
                ),
        );
    if let Some(width) = width {
        root = root.w(px(width));
    }
    if let Some(on_press) = on_press {
        let down = pressed.clone();
        let up = pressed.clone();
        let up_out = pressed.clone();
        root = root
            .role(Role::Button)
            .aria_label(item.text.clone())
            .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                down.update(cx, |p, cx| {
                    *p = true;
                    cx.notify();
                });
                cx.stop_propagation();
            })
            .on_mouse_up(MouseButton::Left, move |_, _, cx| {
                up.update(cx, |p, cx| {
                    *p = false;
                    cx.notify();
                })
            })
            .on_mouse_up_out(MouseButton::Left, move |_, _, cx| {
                up_out.update(cx, |p, cx| {
                    *p = false;
                    cx.notify();
                })
            })
            .on_click(move |_, window, cx| on_press(window, cx));
    }
    root.into_any_element()
}

impl RenderOnce for SwipeControl {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx).clone();
        let state =
            window.use_keyed_state((self.id.clone(), "swipe"), cx, |_, _| SwipeState::default());
        let duration = gpui_winui_core::visual_state::duration(
            &theme,
            keys::CONTROL_NORMAL_ANIMATION_DURATION,
        );
        let easing = key_spline(&theme, keys::CONTROL_FAST_OUT_SLOW_IN_KEY_SPLINE);
        let now = Instant::now();
        let offset = state.read(cx).current(now, duration, easing);
        if let Some((_, _, start)) = state.read(cx).animation {
            if now.saturating_duration_since(start) < duration {
                window.request_animation_frame();
            } else {
                state.update(cx, |state, _| state.animation = None);
            }
        }
        let width_cell = state.read(cx).width.clone();
        let control_width = width_cell.get();

        // The revealed side.
        let side = if offset > 0.0 {
            self.left.clone().map(|items| (items, true))
        } else if offset < 0.0 {
            self.right.clone().map(|items| (items, false))
        } else {
            None
        };
        let revealed = offset.abs();
        let mut background_layer = None;
        if let Some((items, from_left)) = side {
            let default_background = theme.brush(keys::SWIPE_ITEM_BACKGROUND);
            let default_foreground = theme.color(keys::SWIPE_ITEM_FOREGROUND);
            let mut stack = div()
                .flex()
                .flex_row()
                .h_full()
                .w(px(revealed))
                .overflow_hidden();
            stack = if from_left {
                stack.absolute().left_0().top_0().bottom_0()
            } else {
                stack.absolute().right_0().top_0().bottom_0().justify_end()
            };
            match items.mode {
                SwipeMode::Reveal => {
                    let ordered: Vec<(usize, &SwipeItem)> = if from_left {
                        items.items.iter().enumerate().collect()
                    } else {
                        items.items.iter().enumerate().rev().collect()
                    };
                    for (index, item) in ordered {
                        let invoke_state = state.clone();
                        let invoke_item = item.clone();
                        let on_press: Invoked = Rc::new(move |window, cx| {
                            invoke(&invoke_item, SwipeMode::Reveal, &invoke_state, window, cx)
                        });
                        stack = stack.child(
                            div().flex_none().h_full().child(item_visual(
                                (
                                    self.id.clone(),
                                    SharedString::from(format!(
                                        "{}-{index}",
                                        if from_left { "left" } else { "right" }
                                    )),
                                )
                                    .into(),
                                item,
                                item.background
                                    .clone()
                                    .unwrap_or(default_background.clone()),
                                item.foreground.unwrap_or(default_foreground),
                                Some(SWIPE_ITEM_WIDTH),
                                Some(on_press),
                                window,
                                cx,
                            )),
                        );
                    }
                }
                SwipeMode::Execute => {
                    if let Some(item) = items.items.first() {
                        let armed = revealed >= THRESHOLD;
                        let background = item.background.clone().unwrap_or_else(|| {
                            theme.brush(if armed {
                                keys::SWIPE_ITEM_POST_THRESHOLD_EXECUTE_BACKGROUND
                            } else {
                                keys::SWIPE_ITEM_PRE_THRESHOLD_EXECUTE_BACKGROUND
                            })
                        });
                        let foreground = item.foreground.unwrap_or_else(|| {
                            theme.color(if armed {
                                keys::SWIPE_ITEM_POST_THRESHOLD_EXECUTE_FOREGROUND
                            } else {
                                keys::SWIPE_ITEM_PRE_THRESHOLD_EXECUTE_FOREGROUND
                            })
                        });
                        let chrome = Chrome {
                            background: background.clone(),
                            background_sizing: BackgroundSizing::InnerBorderEdge,
                            border_brush: Brush::Solid(Default::default()),
                            border_thickness: Thickness::default(),
                            corner_radius: Default::default(),
                        };
                        stack = stack
                            .child(
                                canvas(
                                    |bounds, _, _| bounds,
                                    move |bounds, _, window, _| chrome.paint(bounds, window),
                                )
                                .absolute()
                                .inset_0()
                                .size_full(),
                            )
                            .child(div().flex_none().h_full().child(item_visual(
                                (self.id.clone(), "execute").into(),
                                item,
                                Brush::Solid(Color::TRANSPARENT),
                                foreground,
                                None,
                                None,
                                window,
                                cx,
                            )));
                    }
                }
            }
            background_layer = Some(stack);
        }

        // The content, translated by the swipe, with its border.
        let content_chrome = Chrome {
            background: self
                .background
                .clone()
                .unwrap_or(Brush::Solid(Color::TRANSPARENT)),
            background_sizing: BackgroundSizing::InnerBorderEdge,
            border_brush: self
                .border_brush
                .clone()
                .unwrap_or(Brush::Solid(Color::TRANSPARENT)),
            border_thickness: self.border_thickness,
            corner_radius: Default::default(),
        };
        let border = self.border_thickness;
        let close_state = state.clone();
        let content = div()
            .id("ContentRoot")
            .test_support()
            .absolute()
            .top_0()
            .bottom_0()
            .left(px(offset))
            .w_full()
            .flex()
            .flex_col()
            .justify_center()
            .pl(px(border.left))
            .pt(px(border.top))
            .pr(px(border.right))
            .pb(px(border.bottom))
            .child(
                canvas(
                    |bounds, _, _| bounds,
                    move |bounds, _, window, _| content_chrome.paint(bounds, window),
                )
                .absolute()
                .inset_0()
                .size_full(),
            )
            .children(self.content)
            // `InputEater`: a press on the content of an open control closes it.
            .on_click(move |_, _, cx| {
                let s = close_state.read(cx);
                if s.offset != 0.0 && !s.was_drag() {
                    let animate = !cx.reduce_motion();
                    snap(&close_state, 0.0, animate, cx);
                }
            });

        // Drag tracking, with window-wide move and release listeners while a drag is active.
        let left = self.left.clone();
        let right = self.right.clone();
        let down_state = state.clone();
        let drag_state = state.clone();
        let dragging = state.read(cx).drag.is_some();
        let tracker = canvas(
            move |bounds: Bounds<Pixels>, _, _| width_cell.set(f32::from(bounds.size.width)),
            move |_, _, window, _| {
                if !dragging {
                    return;
                }
                let move_state = drag_state.clone();
                let (left, right) = (left.clone(), right.clone());
                window.on_mouse_event(move |event: &MouseMoveEvent, _, _, cx| {
                    let Some(drag) = move_state.read(cx).drag else {
                        return;
                    };
                    let dx = f32::from(event.position.x - drag.start_x);
                    if !drag.dragging && dx.abs() < DRAG_START {
                        return;
                    }
                    let max_left = left
                        .as_ref()
                        .filter(|items| !items.items.is_empty())
                        .map_or(0.0, |items| items.reveal_width().min(control_width));
                    let max_right = right
                        .as_ref()
                        .filter(|items| !items.items.is_empty())
                        .map_or(0.0, |items| items.reveal_width().min(control_width));
                    let offset = (drag.start_offset + dx).clamp(-max_right, max_left);
                    move_state.update(cx, |state, cx| {
                        state.offset = offset;
                        state.animation = None;
                        if let Some(drag) = &mut state.drag {
                            drag.dragging = true;
                        }
                        cx.notify();
                    });
                });
                let up_state = drag_state.clone();
                window.on_mouse_event(move |_: &MouseUpEvent, _, window, cx| {
                    release(&up_state, window, cx);
                });
            },
        )
        .absolute()
        .inset_0()
        .size_full();

        let (left_items, right_items) = (self.left.clone(), self.right.clone());
        state.update(cx, |state, _| {
            state.left = left_items;
            state.right = right_items;
        });

        div()
            .id(self.id)
            .relative()
            .overflow_hidden()
            .min_h(px(theme.double(keys::LIST_VIEW_ITEM_MIN_HEIGHT) as f32))
            .min_w(px(theme.double(keys::LIST_VIEW_ITEM_MIN_WIDTH) as f32))
            .child(tracker)
            .children(background_layer)
            .child(content)
            .on_mouse_down(MouseButton::Left, move |event, _, cx| {
                down_state.update(cx, |state, cx| {
                    state.drag = Some(Drag {
                        start_x: event.position.x,
                        start_offset: state.offset,
                        dragging: false,
                    });
                    state.animation = None;
                    cx.notify();
                });
            })
            .refine_style(&self.style)
    }
}
