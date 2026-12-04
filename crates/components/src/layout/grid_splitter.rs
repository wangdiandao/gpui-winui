use std::rc::Rc;

use gpui::{
    AccessibleAction, App, BorderStyle, Bounds, Corners, CursorStyle, Edges, ElementId, Entity,
    FocusHandle, InteractiveElement as _, IntoElement, KeyDownEvent, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, Orientation as A11yOrientation, ParentElement as _, Pixels,
    Point, RenderOnce, Role, SharedString, StatefulInteractiveElement as _, StyleRefinement,
    Styled, Window, canvas, div, point, px, quad, size, transparent_black,
};
use gpui_base::{StyledExt as _, TestSupportExt as _};
use gpui_winui_foundation::{
    A11yDisabledExt as _, ColorRole, CornerRadiusRole, Density, Direction, DragCapture,
    FocusVisual, InteractionSource, InteractionState, apply_control_a11y, current_winui_theme,
    resolve_color_role, resolve_corners,
};

use crate::layout::Orientation;

type ResizeDeltaHandler = Rc<dyn Fn(Pixels, &mut Window, &mut App)>;
type ValueChangeHandler = Rc<dyn Fn(f32, &mut Window, &mut App)>;
type ResetHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// Default keyboard resize step in logical pixels (`16 epx`; `Shift` multiplies by 3).
pub const DEFAULT_SPLITTER_KEYBOARD_INCREMENT: Pixels = px(16.0);

#[derive(Default)]
struct SplitterDragState {
    hovered: bool,
    dragging: bool,
    last_pointer: Option<Point<Pixels>>,
    drag_start_value: Option<f32>,
    cumulative_delta: Pixels,
    capture: Option<DragCapture>,
}

/// Interactive WinUI CommunityToolkit / Fluent [`GridSplitter`] for resizing adjacent columns
/// (`Orientation::Vertical`) or rows (`Orientation::Horizontal`).
///
/// Features:
/// - Fluent centered grip pill (`ControlStrongFillDefault` at rest/hover → `AccentFillDefault`
///   while dragging), hover track feedback (`SubtleFillSecondary`), and two-layer keyboard
///   [`FocusVisual`].
/// - Pointer drag with [`DragCapture`] Win32 capture-loss safety and `Escape` drag cancellation.
/// - Keyboard resizing with arrow keys (`Left`/`Right` for vertical splitters, `Up`/`Down` for
///   horizontal splitters, `Shift` for 3× coarse steps, RTL-aware horizontal mirroring).
/// - Double-click reset invoking [`GridSplitter::on_reset`] (and restoring `default_value` when
///   controlled via [`GridSplitter::value`] / [`GridSplitter::on_value_change`]).
/// - Windows UIA / AccessKit interactive `Role::Slider` semantics (`SetFocus`, orientation,
///   range values, and `Increment`/`Decrement`/`SetValue` actions).
#[derive(IntoElement)]
pub struct GridSplitter {
    id: ElementId,
    style: StyleRefinement,
    orientation: Orientation,
    thickness: Option<Pixels>,
    keyboard_increment: Pixels,
    rtl_aware: bool,
    disabled: bool,
    value: Option<f32>,
    min_value: Option<f32>,
    max_value: Option<f32>,
    default_value: Option<f32>,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    focus_handle: Option<FocusHandle>,
    interaction_source: Option<Entity<InteractionSource>>,
    on_resize: Option<ResizeDeltaHandler>,
    on_value_change: Option<ValueChangeHandler>,
    on_reset: Option<ResetHandler>,
}

impl GridSplitter {
    /// Creates a vertical [`GridSplitter`] (sits between left/right panes and resizes
    /// horizontally).
    pub fn vertical(id: impl Into<ElementId>) -> Self {
        Self::new(id).orientation(Orientation::Vertical)
    }

    /// Creates a horizontal [`GridSplitter`] (sits between top/bottom panes and resizes
    /// vertically).
    pub fn horizontal(id: impl Into<ElementId>) -> Self {
        Self::new(id).orientation(Orientation::Horizontal)
    }

    /// Creates a [`GridSplitter`] defaulting to `Orientation::Vertical`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            orientation: Orientation::Vertical,
            thickness: None,
            keyboard_increment: DEFAULT_SPLITTER_KEYBOARD_INCREMENT,
            rtl_aware: true,
            disabled: false,
            value: None,
            min_value: None,
            max_value: None,
            default_value: None,
            accessibility_label: None,
            accessibility_id: None,
            focus_handle: None,
            interaction_source: None,
            on_resize: None,
            on_value_change: None,
            on_reset: None,
        }
    }

    /// Sets the splitter bar [`Orientation`] (`Vertical` divides columns; `Horizontal` divides rows).
    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Overrides the interactive hit-target thickness (defaults to `12 epx` in `Standard` density
    /// and `8 epx` in `Compact` density).
    pub fn thickness(mut self, thickness: impl Into<Pixels>) -> Self {
        self.thickness = Some(thickness.into().max(px(4.0)));
        self
    }

    /// Sets the pixel increment applied per arrow key press (defaults to `16 epx`; holding `Shift`
    /// steps by `3×`).
    pub fn keyboard_increment(mut self, increment: impl Into<Pixels>) -> Self {
        self.keyboard_increment = increment.into().max(px(1.0));
        self
    }

    /// Controls whether horizontal resize deltas mirror in RTL layouts (defaults to `true`).
    pub fn rtl_aware(mut self, rtl_aware: bool) -> Self {
        self.rtl_aware = rtl_aware;
        self
    }

    /// Disables pointer dragging, double-click reset, and keyboard resizing.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the controlled numeric split position (used with [`Self::on_value_change`]).
    pub fn value(mut self, value: f32) -> Self {
        self.value = Some(value);
        self
    }

    /// Sets the minimum clamped value when using [`Self::value`] / [`Self::on_value_change`].
    pub fn min(mut self, min: f32) -> Self {
        self.min_value = Some(min);
        self
    }

    /// Sets the maximum clamped value when using [`Self::value`] / [`Self::on_value_change`].
    pub fn max(mut self, max: f32) -> Self {
        self.max_value = Some(max);
        self
    }

    /// Sets the reset value restored on double-click when using [`Self::on_value_change`].
    pub fn default_value(mut self, value: f32) -> Self {
        self.default_value = Some(value);
        self
    }

    /// Sets the accessible name exposed to Windows UIA (`Role::Slider`).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId`.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Uses a caller-owned [`FocusHandle`].
    pub fn track_focus(mut self, handle: &FocusHandle) -> Self {
        self.focus_handle = Some(handle.clone());
        self
    }

    /// Connects a passive [`InteractionSource`] observer.
    pub fn interaction_source(mut self, source: &Entity<InteractionSource>) -> Self {
        self.interaction_source = Some(source.clone());
        self
    }

    /// Callback invoked with incremental logical pixel deltas during pointer drag or keyboard
    /// resizing.
    pub fn on_resize(mut self, handler: impl Fn(Pixels, &mut Window, &mut App) + 'static) -> Self {
        self.on_resize = Some(Rc::new(handler));
        self
    }

    /// Callback invoked with the clamped next value when [`Self::value`] is controlled.
    pub fn on_value_change(
        mut self,
        handler: impl Fn(f32, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_value_change = Some(Rc::new(handler));
        self
    }

    /// Callback invoked when the user double-clicks the splitter to reset its position.
    pub fn on_reset(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_reset = Some(Rc::new(handler));
        self
    }
}

impl Styled for GridSplitter {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

fn clamp_value(value: f32, min: Option<f32>, max: Option<f32>) -> f32 {
    let mut v = value;
    if let Some(lo) = min {
        v = v.max(lo);
    }
    if let Some(hi) = max {
        v = v.min(hi);
    }
    v
}

impl RenderOnce for GridSplitter {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let is_rtl = self.rtl_aware && theme.layout.direction == Direction::Rtl;
        let disabled = self.disabled;
        let orientation = self.orientation;

        let default_thickness = match theme.layout.density {
            Density::Standard => px(12.0),
            Density::Compact => px(8.0),
        };
        let thickness = self.thickness.unwrap_or(default_thickness);

        let focus_handle = self.focus_handle.unwrap_or_else(|| {
            window
                .use_keyed_state((self.id.clone(), "winui-splitter-focus"), cx, |_, cx| {
                    cx.focus_handle()
                })
                .read(cx)
                .clone()
        });

        let drag_state =
            window.use_keyed_state((self.id.clone(), "winui-splitter-drag"), cx, |_, _| {
                SplitterDragState::default()
            });

        let (is_hovered, is_dragging) = {
            let st = drag_state.read(cx);
            (st.hovered && !disabled, st.dragging && !disabled)
        };
        let is_focused = !disabled && focus_handle.is_focused(window);
        let show_focus_ring = is_focused && window.last_input_was_keyboard();

        if let Some(source) = &self.interaction_source {
            let mut state = InteractionState::default();
            state.hovered = is_hovered;
            state.pressed = is_dragging;
            state.focused = show_focus_ring;
            state.disabled = disabled;
            state.dragged = is_dragging;
            let tracker = InteractionSource::track(source, &self.id, window, cx);
            tracker.record(state, cx);
        }

        let track_bg = if disabled {
            transparent_black()
        } else if is_hovered || is_dragging {
            resolve_color_role(ColorRole::SubtleFillSecondary, &theme)
        } else {
            transparent_black()
        };

        let pill_color = if disabled {
            resolve_color_role(ColorRole::ControlStrongFillDisabled, &theme)
        } else if is_dragging {
            resolve_color_role(ColorRole::AccentFillDefault, &theme)
        } else {
            resolve_color_role(ColorRole::ControlStrongFillDefault, &theme)
        };

        let focus_visual = show_focus_ring.then(|| FocusVisual::from_theme(&theme));
        let layout_direction = theme.layout.direction;
        let cursor = if disabled {
            CursorStyle::Arrow
        } else {
            match orientation {
                Orientation::Vertical => CursorStyle::ResizeLeftRight,
                Orientation::Horizontal => CursorStyle::ResizeUpDown,
            }
        };

        let on_resize = self.on_resize.clone();
        let on_value_change = self.on_value_change.clone();
        let on_reset = self.on_reset.clone();
        let current_value = self.value;
        let min_value = self.min_value;
        let max_value = self.max_value;
        let default_value = self.default_value;
        let increment = self.keyboard_increment;

        let apply_delta: ResizeDeltaHandler = {
            let on_resize = on_resize.clone();
            let on_value_change = on_value_change.clone();
            Rc::new(move |delta: Pixels, window: &mut Window, cx: &mut App| {
                if delta == px(0.0) {
                    return;
                }
                if let Some(handler) = &on_resize {
                    handler(delta, window, cx);
                }
                if let (Some(handler), Some(val)) = (&on_value_change, current_value) {
                    let next = clamp_value(val + f32::from(delta), min_value, max_value);
                    handler(next, window, cx);
                }
            })
        };

        let mut root = div()
            .id(self.id.clone())
            .relative()
            .flex_shrink_0()
            .bg(track_bg)
            .cursor(cursor)
            .track_focus(&focus_handle)
            .tab_stop(!disabled);

        root = match orientation {
            Orientation::Vertical => root.w(thickness).h_full(),
            Orientation::Horizontal => root.h(thickness).w_full(),
        };

        let label = self
            .accessibility_label
            .or_else(|| Some(SharedString::from("Resize splitter")));
        let a11y_orientation = match orientation {
            Orientation::Vertical => A11yOrientation::Vertical,
            Orientation::Horizontal => A11yOrientation::Horizontal,
        };
        // Expose interactive `Role::Slider` (UIA `SliderControlType`) so assistive technologies
        // and UIA automation discover the splitter in interactive trees with `SetFocus` and
        // range/step resize semantics (AccessKit maps `Role::Splitter` to non-interactive
        // `UIA_SeparatorControlTypeId`).
        root = apply_control_a11y(root, Role::Slider, label, None, self.accessibility_id)
            .aria_orientation(a11y_orientation);
        if let Some(val) = current_value {
            root = root.aria_numeric_value(f64::from(val));
        }
        if let Some(min) = min_value {
            root = root.aria_min_numeric_value(f64::from(min));
        }
        if let Some(max) = max_value {
            root = root.aria_max_numeric_value(f64::from(max));
        }

        if !disabled {
            let a11y_focus = focus_handle.clone();
            let a11y_inc = apply_delta.clone();
            let a11y_dec = apply_delta.clone();
            let a11y_set_value = on_value_change.clone();
            let a11y_set_resize = on_resize.clone();
            root = root
                .on_a11y_action(AccessibleAction::Focus, move |_, window, cx| {
                    a11y_focus.focus(window, cx);
                    window.refresh();
                })
                .on_a11y_action(AccessibleAction::Increment, move |_, window, cx| {
                    a11y_inc(increment, window, cx);
                    window.refresh();
                })
                .on_a11y_action(AccessibleAction::Decrement, move |_, window, cx| {
                    a11y_dec(-increment, window, cx);
                    window.refresh();
                })
                .on_a11y_action(AccessibleAction::SetValue, move |data, window, cx| {
                    let parsed = match data {
                        Some(gpui::accesskit::ActionData::NumericValue(v)) => Some(*v as f32),
                        Some(gpui::accesskit::ActionData::Value(s)) => s.trim().parse::<f32>().ok(),
                        _ => None,
                    };
                    if let Some(target) = parsed {
                        let clamped = clamp_value(target, min_value, max_value);
                        if let Some(val) = current_value {
                            let delta = px(clamped - val);
                            if delta != px(0.0)
                                && let Some(handler) = &a11y_set_resize
                            {
                                handler(delta, window, cx);
                            }
                        }
                        if let Some(handler) = &a11y_set_value {
                            handler(clamped, window, cx);
                        }
                        window.refresh();
                    }
                });

            // Hover tracking
            let drag_for_hover = drag_state.clone();
            root = root.on_hover(move |hovered, window, cx| {
                drag_for_hover.update(cx, |st, _| {
                    st.hovered = *hovered;
                });
                window.refresh();
            });

            // Pointer down: double-click resets; single-click starts drag
            let drag_for_down = drag_state.clone();
            let focus_for_down = focus_handle.clone();
            let on_reset_down = on_reset.clone();
            let on_value_down = on_value_change.clone();
            root = root.on_mouse_down(
                MouseButton::Left,
                move |event: &MouseDownEvent, window, cx| {
                    focus_for_down.focus(window, cx);
                    if event.click_count >= 2 {
                        drag_for_down.update(cx, |st, _| {
                            st.dragging = false;
                            st.last_pointer = None;
                            st.capture = None;
                            st.cumulative_delta = px(0.0);
                        });
                        if let (Some(handler), Some(def)) = (&on_value_down, default_value) {
                            handler(clamp_value(def, min_value, max_value), window, cx);
                        }
                        if let Some(handler) = &on_reset_down {
                            handler(window, cx);
                        }
                        window.refresh();
                        return;
                    }

                    let drag_for_lost = drag_for_down.clone();
                    let capture = DragCapture::watch_pointer(window, cx, move |window, cx| {
                        drag_for_lost.update(cx, |st, _| {
                            st.dragging = false;
                            st.last_pointer = None;
                            st.capture = None;
                        });
                        window.refresh();
                    });

                    drag_for_down.update(cx, |st, _| {
                        st.dragging = true;
                        st.last_pointer = Some(event.position);
                        st.drag_start_value = current_value;
                        st.cumulative_delta = px(0.0);
                        st.capture = Some(capture);
                    });
                    window.refresh();
                },
            );

            // Keyboard arrow resize and Escape drag cancel
            let drag_for_key = drag_state.clone();
            let apply_for_key = apply_delta.clone();
            let on_resize_cancel = on_resize.clone();
            let on_value_cancel = on_value_change.clone();
            root = root.on_key_down(move |event: &KeyDownEvent, window, cx| {
                let key = event.keystroke.key.as_str();
                if key == "escape" {
                    let cancel_info = drag_for_key.update(cx, |st, _| {
                        if !st.dragging {
                            return None;
                        }
                        st.dragging = false;
                        st.last_pointer = None;
                        st.capture = None;
                        let revert_delta = -st.cumulative_delta;
                        let start_val = st.drag_start_value.take();
                        st.cumulative_delta = px(0.0);
                        Some((revert_delta, start_val))
                    });
                    if let Some((revert_delta, start_val)) = cancel_info {
                        if revert_delta != px(0.0)
                            && let Some(handler) = &on_resize_cancel
                        {
                            handler(revert_delta, window, cx);
                        }
                        if let (Some(handler), Some(val)) = (&on_value_cancel, start_val) {
                            handler(clamp_value(val, min_value, max_value), window, cx);
                        }
                        cx.stop_propagation();
                        window.refresh();
                    }
                    return;
                }

                let multiplier = if event.keystroke.modifiers.shift {
                    3.0
                } else {
                    1.0
                };
                let step = increment * multiplier;
                let sign = match (orientation, key) {
                    (Orientation::Vertical, "left") => Some(if is_rtl { 1.0 } else { -1.0 }),
                    (Orientation::Vertical, "right") => Some(if is_rtl { -1.0 } else { 1.0 }),
                    (Orientation::Horizontal, "up") => Some(-1.0),
                    (Orientation::Horizontal, "down") => Some(1.0),
                    _ => None,
                };
                if let Some(sign) = sign {
                    apply_for_key(step * sign, window, cx);
                    cx.stop_propagation();
                }
            });
        }

        // Paint Fluent grip pill, optional FocusVisual, and window-level drag listeners while active.
        let drag_for_paint = drag_state.clone();
        let on_resize_paint = on_resize.clone();
        let on_value_paint = on_value_change.clone();
        let visual_layer = canvas(
            |_, _, _| {},
            move |bounds: Bounds<Pixels>, (), window: &mut Window, cx: &mut App| {
                // Centered Fluent grip pill (4 × 24 epx vertical, 24 × 4 epx horizontal).
                let (pill_w, pill_h) = match orientation {
                    Orientation::Vertical => (
                        px(4.0).min(bounds.size.width),
                        px(24.0).min(bounds.size.height),
                    ),
                    Orientation::Horizontal => (
                        px(24.0).min(bounds.size.width),
                        px(4.0).min(bounds.size.height),
                    ),
                };
                if pill_w > px(0.0) && pill_h > px(0.0) {
                    let pill_origin = point(
                        bounds.origin.x + (bounds.size.width - pill_w) * 0.5,
                        bounds.origin.y + (bounds.size.height - pill_h) * 0.5,
                    );
                    window.paint_quad(quad(
                        Bounds {
                            origin: pill_origin,
                            size: size(pill_w, pill_h),
                        },
                        Corners::all(px(2.0)),
                        pill_color,
                        Edges::all(px(0.0)),
                        transparent_black(),
                        BorderStyle::Solid,
                    ));
                }

                if let Some(focus) = focus_visual {
                    let focus_corners = resolve_corners(
                        CornerRadiusRole::Control.shape(),
                        f32::from(bounds.size.width),
                        f32::from(bounds.size.height),
                        layout_direction,
                    );
                    focus.paint(bounds, focus_corners, window);
                }

                if !disabled && drag_for_paint.read(cx).dragging {
                    let drag_move = drag_for_paint.clone();
                    let on_resize_move = on_resize_paint.clone();
                    let on_value_move = on_value_paint.clone();
                    window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                        if !phase.bubble() {
                            return;
                        }
                        if event.pressed_button != Some(MouseButton::Left) {
                            drag_move.update(cx, |st, _| {
                                st.dragging = false;
                                st.last_pointer = None;
                                st.capture = None;
                            });
                            window.refresh();
                            return;
                        }
                        let delta_info = drag_move.update(cx, |st, _| {
                            if !st.dragging {
                                return None;
                            }
                            let prev = st.last_pointer.replace(event.position)?;
                            let raw_delta = match orientation {
                                Orientation::Vertical => {
                                    let dx = event.position.x - prev.x;
                                    if is_rtl { -dx } else { dx }
                                }
                                Orientation::Horizontal => event.position.y - prev.y,
                            };
                            st.cumulative_delta += raw_delta;
                            Some((raw_delta, st.drag_start_value, st.cumulative_delta))
                        });
                        if let Some((raw_delta, start_val, cumulative)) = delta_info {
                            if raw_delta != px(0.0)
                                && let Some(handler) = &on_resize_move
                            {
                                handler(raw_delta, window, cx);
                            }
                            if let (Some(handler), Some(start)) = (&on_value_move, start_val) {
                                let next = clamp_value(
                                    start + f32::from(cumulative),
                                    min_value,
                                    max_value,
                                );
                                handler(next, window, cx);
                            }
                        }
                    });

                    let drag_up = drag_for_paint.clone();
                    window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                        if !phase.bubble() || event.button != MouseButton::Left {
                            return;
                        }
                        drag_up.update(cx, |st, _| {
                            st.dragging = false;
                            st.last_pointer = None;
                            st.drag_start_value = None;
                            st.cumulative_delta = px(0.0);
                            st.capture = None;
                        });
                        window.refresh();
                    });
                }
            },
        )
        .size_full();

        root.child(visual_layer)
            .refine_style(&self.style)
            .a11y_disabled(disabled)
            .test_support()
    }
}
