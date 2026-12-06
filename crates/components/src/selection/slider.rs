//! WinUI 3 [`Slider`] control backed by `gpui_base::slider::SliderState`.

use std::rc::Rc;

use gpui::{
    AccessibleAction, App, Axis, Corners, ElementId, Entity, FocusHandle, InteractiveElement as _,
    IntoElement, KeyDownEvent, MouseButton, ParentElement as _, Pixels, RenderOnce, SharedString,
    StatefulInteractiveElement as _, Styled, Window, accesskit::ActionData, div, px, relative,
};
use gpui_base::{
    TestSupportExt as _,
    slider::{SliderIndicator, SliderState, SliderThumb, SliderTrack, SliderValue},
};
use gpui_winui_foundation::{
    A11yDisabledExt as _, ColorRole, Direction, ElevationBorder, ElevationBorderRole,
    ElevationLevel, FocusVisual, InteractionSource, MotionSpec, RangeThumb, TypeRole, animate,
    current_winui_theme, elevation_shadows, range_semantics, resolve_color_role, text_style,
};

use crate::chrome::{
    PointerState, attach_pointer_tracking, control_corners, control_radius, fast_motion_spec,
    faster_motion_spec, interaction_state, is_keyboard_focus_visible, lerp_elevation_border,
    lerp_hsla, paint_control_chrome, pill_corners, record_interaction, resolve_focus_handle,
};

type ValueFormatter = Rc<dyn Fn(f32) -> SharedString>;

/// Placement of optional tick marks along a WinUI 3 [`Slider`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TickPlacement {
    /// No tick marks are rendered (default).
    #[default]
    None,
    /// Ticks above a horizontal slider or to the left/start of a vertical slider.
    TopLeft,
    /// Ticks below a horizontal slider or to the right/end of a vertical slider.
    BottomRight,
    /// Ticks on both sides outside the track.
    Outside,
    /// Ticks aligned directly behind the track centerline.
    Inline,
}

#[derive(Default)]
struct DragRevertState {
    initial_value: Option<SliderValue>,
}

/// WinUI 3 continuous/stepped slider supporting horizontal and vertical orientations,
/// tick marks, live value tooltip, RTL mirroring, `Home`/`End`/`PageUp`/`PageDown`,
/// `Escape` drag cancellation, and Windows UIA `RangeValue` semantics.
#[derive(IntoElement)]
pub struct Slider {
    id: ElementId,
    state: Entity<SliderState>,
    axis: Axis,
    header: Option<SharedString>,
    tick_frequency: Option<f32>,
    tick_placement: TickPlacement,
    show_value_tooltip: bool,
    value_formatter: Option<ValueFormatter>,
    length: Option<Pixels>,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    focus_handle: Option<FocusHandle>,
    interaction_source: Option<Entity<InteractionSource>>,
}

impl Slider {
    /// Creates a horizontal [`Slider`] bound to `state`.
    pub fn new(id: impl Into<ElementId>, state: &Entity<SliderState>) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            axis: Axis::Horizontal,
            header: None,
            tick_frequency: None,
            tick_placement: TickPlacement::None,
            show_value_tooltip: true,
            value_formatter: None,
            length: None,
            disabled: false,
            accessibility_label: None,
            accessibility_id: None,
            focus_handle: None,
            interaction_source: None,
        }
    }

    /// Sets the slider orientation (`Axis::Horizontal` or `Axis::Vertical`).
    pub fn axis(mut self, axis: Axis) -> Self {
        self.axis = axis;
        self
    }

    /// Sets horizontal orientation.
    pub fn horizontal(mut self) -> Self {
        self.axis = Axis::Horizontal;
        self
    }

    /// Sets vertical orientation.
    pub fn vertical(mut self) -> Self {
        self.axis = Axis::Vertical;
        self
    }

    /// Sets an optional header label rendered above the slider.
    pub fn header(mut self, header: impl Into<SharedString>) -> Self {
        self.header = Some(header.into());
        self
    }

    /// Sets the numeric spacing between tick marks (e.g. `10.0` for ticks every 10 units).
    pub fn tick_frequency(mut self, frequency: f32) -> Self {
        self.tick_frequency = (frequency > 0.0 && frequency.is_finite()).then_some(frequency);
        self
    }

    /// Sets where tick marks render relative to the track.
    pub fn tick_placement(mut self, placement: TickPlacement) -> Self {
        self.tick_placement = placement;
        self
    }

    /// Controls whether the live value tooltip appears while hovering, dragging, or focused.
    pub fn show_value_tooltip(mut self, show: bool) -> Self {
        self.show_value_tooltip = show;
        self
    }

    /// Customizes formatting of the live value tooltip text.
    pub fn value_formatter(mut self, formatter: impl Fn(f32) -> SharedString + 'static) -> Self {
        self.value_formatter = Some(Rc::new(formatter));
        self
    }

    /// Sets an explicit track length along the slider's primary axis.
    pub fn length(mut self, length: impl Into<Pixels>) -> Self {
        self.length = Some(length.into());
        self
    }

    /// Disables pointer, keyboard, and assistive-technology edits.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the accessible name exposed to Windows UIA (defaults to header).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` (`author_id`).
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Uses a caller-owned [`FocusHandle`].
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus_handle = Some(focus.clone());
        self
    }

    /// Connects a passive [`InteractionSource`] observer.
    pub fn interaction_source(mut self, source: &Entity<InteractionSource>) -> Self {
        self.interaction_source = Some(source.clone());
        self
    }
}

fn format_default_value(value: f32) -> SharedString {
    if (value - value.round()).abs() < 1e-3 {
        SharedString::from(format!("{}", value.round() as i64))
    } else {
        SharedString::from(format!("{value:.1}"))
    }
}

/// Parses a UIA `SetValue` string for a [`Slider`], stripping common unit suffixes (`%`, `epx`,
/// `px`, `pt`, `dp`, `ms`, `s`, `x`, `×`) and converting percentage-formatted values (such as
/// `"125%"` or `"125"` on a `1.0..=2.0` `"100%"`-formatted scale slider) into the slider's numeric
/// range.
fn parse_slider_a11y_value(raw: &str, min: f32, max: f32, formatted_hint: &str) -> Option<f64> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let has_percent = trimmed.contains('%');
    let first_token = trimmed.split_whitespace().next()?;
    let lower = first_token.to_ascii_lowercase();
    let stripped = lower
        .trim_end_matches('%')
        .trim_end_matches("epx")
        .trim_end_matches("px")
        .trim_end_matches("pt")
        .trim_end_matches("dp")
        .trim_end_matches("ms")
        .trim_end_matches('s')
        .trim_end_matches('x')
        .trim_end_matches('×');
    let parsed = stripped.parse::<f64>().ok().filter(|v| v.is_finite())?;
    let formatted_as_percent = formatted_hint.trim().ends_with('%');
    let is_fractional_percent_range = max <= 10.0 && min >= 0.0;
    if is_fractional_percent_range
        && (has_percent || (formatted_as_percent && parsed > f64::from(max)))
    {
        Some(parsed / 100.0)
    } else {
        Some(parsed)
    }
}

fn normalize_slider_a11y_numeric(
    value: f64,
    min: f32,
    max: f32,
    formatted_hint: &str,
) -> Option<f64> {
    if !value.is_finite() {
        return None;
    }
    if formatted_hint.trim().ends_with('%') && max <= 10.0 && min >= 0.0 && value > f64::from(max) {
        Some(value / 100.0)
    } else {
        Some(value)
    }
}

impl RenderOnce for Slider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let metrics = theme.layout.metrics();
        let is_rtl = theme.layout.direction == Direction::Rtl;
        let thumb_size = metrics.slider_thumb_size;
        let track_thickness = metrics.slider_track_thickness;
        let scale = thumb_size / 20.0;
        let cross_offset = -(thumb_size - track_thickness) * 0.5;
        let half_thumb = -thumb_size * 0.5;
        let track_cross_slot = (thumb_size + 4.0).max(20.0);
        let pointer_state = PointerState::use_state(&self.id, window, cx);
        let drag_revert =
            window.use_keyed_state((self.id.clone(), "winui-slider-drag"), cx, |_, _| {
                DragRevertState::default()
            });
        let (hovered, pressed) = PointerState::snapshot(&pointer_state, self.disabled, cx);
        let focus_handle = resolve_focus_handle(&self.id, self.focus_handle.as_ref(), window, cx);
        let focus_visible = is_keyboard_focus_visible(&focus_handle, self.disabled, window);
        let is_dragging = pressed || drag_revert.read(cx).initial_value.is_some();

        record_interaction(
            self.interaction_source.as_ref(),
            &self.id,
            interaction_state(hovered, pressed, focus_visible, self.disabled, is_dragging),
            window,
            cx,
        );

        let slider_read = self.state.read(cx);
        let current_val = slider_read.value().end();
        let min_val = slider_read.min_value();
        let max_val = slider_read.max_value();
        let pct = slider_read.percentage().end.clamp(0.0, 1.0);
        let formatted_value = self
            .value_formatter
            .as_ref()
            .map_or_else(|| format_default_value(current_val), |fmt| fmt(current_val));

        let fast_spec = if self.disabled {
            MotionSpec::Instant
        } else {
            fast_motion_spec(&theme)
        };
        let faster_spec = if self.disabled {
            MotionSpec::Instant
        } else {
            faster_motion_spec(&theme)
        };

        let hover_t = animate(
            ElementId::NamedChild(self.id.clone().into(), "hover-mix".into()),
            if !self.disabled && (hovered || is_dragging) {
                1.0
            } else {
                0.0
            },
            faster_spec,
            window,
            cx,
        );
        let press_t = animate(
            ElementId::NamedChild(self.id.clone().into(), "press-mix".into()),
            if !self.disabled && is_dragging {
                1.0
            } else {
                0.0
            },
            faster_spec,
            window,
            cx,
        );

        let rail_color = resolve_color_role(
            if self.disabled {
                ColorRole::ControlStrongFillDisabled
            } else {
                ColorRole::ControlStrongFillDefault
            },
            &theme,
        );
        let fill_color = if self.disabled {
            resolve_color_role(ColorRole::AccentFillDisabled, &theme)
        } else {
            lerp_hsla(
                lerp_hsla(
                    resolve_color_role(ColorRole::AccentFillDefault, &theme),
                    resolve_color_role(ColorRole::AccentFillSecondary, &theme),
                    hover_t,
                ),
                resolve_color_role(ColorRole::AccentFillTertiary, &theme),
                press_t,
            )
        };
        let thumb_outer_bg = resolve_color_role(ColorRole::ControlSolidFillDefault, &theme);
        let thumb_circle_border = if self.disabled {
            ElevationBorder::resolve(ElevationBorderRole::Circle, &theme, true)
        } else {
            lerp_elevation_border(
                ElevationBorder::resolve(ElevationBorderRole::Circle, &theme, false),
                ElevationBorder::resolve(ElevationBorderRole::Circle, &theme, true),
                press_t,
            )
        };

        let target_dot_size = if self.disabled {
            10.0 * scale
        } else if is_dragging {
            8.0 * scale
        } else if hovered {
            14.0 * scale
        } else {
            10.0 * scale
        };
        let inner_dot_size = animate(
            ElementId::NamedChild(self.id.clone().into(), "thumb-dot-size".into()),
            target_dot_size,
            fast_spec,
            window,
            cx,
        );

        let tick_positions: Vec<f32> = if let Some(freq) = self.tick_frequency
            && self.tick_placement != TickPlacement::None
            && max_val > min_val
        {
            let span = max_val - min_val;
            let count = ((span / freq).floor() as usize).min(100);
            (0..=count)
                .map(|i| ((i as f32 * freq) / span).clamp(0.0, 1.0))
                .collect()
        } else {
            Vec::new()
        };

        let tick_color = resolve_color_role(
            if self.disabled {
                ColorRole::ControlStrongFillDisabled
            } else {
                ColorRole::ControlStrongFillDefault
            },
            &theme,
        );
        let inline_tick_color = resolve_color_role(
            if self.disabled {
                ColorRole::ControlStrongFillDisabled
            } else {
                ColorRole::ControlFillInputActive
            },
            &theme,
        );
        let make_ticks = |horizontal: bool, inline: bool| -> gpui::Div {
            let color = if inline {
                inline_tick_color
            } else {
                tick_color
            };
            let mut bar = div().relative();
            if horizontal {
                bar = bar.w_full().h(px(4.0));
            } else {
                bar = bar.h_full().w(px(4.0));
            }
            for t in &tick_positions {
                let frac = if horizontal && is_rtl { 1.0 - *t } else { *t };
                let tick = if horizontal {
                    div()
                        .absolute()
                        .top_0()
                        .left(relative(frac))
                        .w(px(1.0))
                        .h(px(4.0))
                        .bg(color)
                } else {
                    div()
                        .absolute()
                        .left_0()
                        .bottom(relative(frac))
                        .h(px(1.0))
                        .w(px(4.0))
                        .bg(color)
                };
                bar = bar.child(tick);
            }
            bar
        };

        let dot_id = ElementId::NamedChild(self.id.clone().into(), "thumb-dot".into());
        let thumb_visual = div()
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .size(px(thumb_size))
            .rounded_full()
            .bg(thumb_outer_bg)
            .shadow(elevation_shadows(ElevationLevel::Control, theme.mode()))
            .child(
                div()
                    .id(dot_id)
                    .test_support()
                    .size(px(inner_dot_size))
                    .rounded_full()
                    .bg(fill_color),
            )
            .child(paint_control_chrome(
                Some(thumb_circle_border),
                pill_corners(),
                None,
            ));

        let show_tooltip =
            self.show_value_tooltip && !self.disabled && (hovered || is_dragging || focus_visible);
        let tooltip_opacity = animate(
            ElementId::NamedChild(self.id.clone().into(), "tooltip-opacity".into()),
            if show_tooltip { 1.0 } else { 0.0 },
            faster_spec,
            window,
            cx,
        );
        let tooltip_bg = resolve_color_role(ColorRole::SolidBackgroundFillTertiary, &theme);
        let tooltip_border = resolve_color_role(ColorRole::SurfaceStrokeFlyout, &theme);
        let tooltip_fg = resolve_color_role(ColorRole::TextFillPrimary, &theme);
        let radius = control_radius();

        let tooltip_el = (tooltip_opacity > 0.01).then(|| {
            let tooltip_id = ElementId::NamedChild(self.id.clone().into(), "value-tooltip".into());
            let mut tip = div()
                .id(tooltip_id)
                .test_support()
                .aria_label(formatted_value.clone())
                .absolute()
                .whitespace_nowrap()
                .px(px(8.0))
                .py(px(3.0))
                .rounded(radius)
                .bg(tooltip_bg)
                .border_1()
                .border_color(tooltip_border)
                .opacity(tooltip_opacity.clamp(0.0, 1.0))
                .shadow(elevation_shadows(ElevationLevel::Tooltip, theme.mode()))
                .child(
                    text_style(div(), TypeRole::Caption, window, cx)
                        .text_color(tooltip_fg)
                        .child(formatted_value.clone()),
                );
            tip = match self.axis {
                Axis::Horizontal => tip.top(px(-(thumb_size + 12.0))).left(px(-6.0)),
                Axis::Vertical if is_rtl => tip.top(px(-2.0)).right(px(thumb_size + 8.0)),
                Axis::Vertical => tip.top(px(-2.0)).left(px(thumb_size + 8.0)),
            };
            tip
        });

        let thumb = SliderThumb::new(&self.state)
            .axis(self.axis)
            .disabled(self.disabled)
            .absolute()
            .size(px(thumb_size))
            .child(thumb_visual);
        let thumb = if let Some(tip) = tooltip_el {
            thumb.child(tip)
        } else {
            thumb
        };

        let track_content = match self.axis {
            Axis::Horizontal => {
                let thumb = if is_rtl {
                    thumb
                        .top(px(cross_offset))
                        .right(relative(pct))
                        .mr(px(half_thumb))
                } else {
                    thumb
                        .top(px(cross_offset))
                        .left(relative(pct))
                        .ml(px(half_thumb))
                };
                let active_bar = if is_rtl {
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .right_0()
                        .w(relative(pct))
                        .rounded_full()
                        .bg(fill_color)
                } else {
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .left_0()
                        .w(relative(pct))
                        .rounded_full()
                        .bg(fill_color)
                };
                let mut indicator = SliderIndicator::new(&self.state)
                    .relative()
                    .w_full()
                    .h(px(track_thickness))
                    .rounded_full()
                    .bg(rail_color)
                    .child(active_bar)
                    .child(thumb);
                if self.tick_placement == TickPlacement::Inline && !tick_positions.is_empty() {
                    indicator =
                        indicator.child(div().absolute().inset_0().child(make_ticks(true, true)));
                }

                let mut stack = div()
                    .flex()
                    .flex_col()
                    .justify_center()
                    .w_full()
                    .gap(px(4.0));
                if matches!(
                    self.tick_placement,
                    TickPlacement::TopLeft | TickPlacement::Outside
                ) && !tick_positions.is_empty()
                {
                    stack = stack.child(make_ticks(true, false));
                }
                stack = stack.child(
                    div()
                        .flex()
                        .items_center()
                        .h(px(track_cross_slot))
                        .w_full()
                        .child(indicator),
                );
                if matches!(
                    self.tick_placement,
                    TickPlacement::BottomRight | TickPlacement::Outside
                ) && !tick_positions.is_empty()
                {
                    stack = stack.child(make_ticks(true, false));
                }

                SliderTrack::new(&self.state)
                    .axis(Axis::Horizontal)
                    .disabled(self.disabled)
                    .w(self.length.unwrap_or(px(220.0)))
                    .py(px(4.0))
                    .child(stack)
            }
            Axis::Vertical => {
                let thumb = thumb
                    .left(px(cross_offset))
                    .bottom(relative(pct))
                    .mb(px(half_thumb));
                let active_bar = div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .h(relative(pct))
                    .rounded_full()
                    .bg(fill_color);
                let mut indicator = SliderIndicator::new(&self.state)
                    .relative()
                    .h_full()
                    .w(px(track_thickness))
                    .rounded_full()
                    .bg(rail_color)
                    .child(active_bar)
                    .child(thumb);
                if self.tick_placement == TickPlacement::Inline && !tick_positions.is_empty() {
                    indicator =
                        indicator.child(div().absolute().inset_0().child(make_ticks(false, true)));
                }

                let mut row = div().flex().flex_row().items_center().h_full().gap(px(4.0));
                if matches!(
                    self.tick_placement,
                    TickPlacement::TopLeft | TickPlacement::Outside
                ) && !tick_positions.is_empty()
                {
                    row = row.child(make_ticks(false, false));
                }
                row = row.child(
                    div()
                        .flex()
                        .justify_center()
                        .w(px(track_cross_slot))
                        .h_full()
                        .child(indicator),
                );
                if matches!(
                    self.tick_placement,
                    TickPlacement::BottomRight | TickPlacement::Outside
                ) && !tick_positions.is_empty()
                {
                    row = row.child(make_ticks(false, false));
                }

                SliderTrack::new(&self.state)
                    .axis(Axis::Vertical)
                    .disabled(self.disabled)
                    .h(self.length.unwrap_or(px(140.0)))
                    .px(px(4.0))
                    .child(row)
            }
        };

        let a11y_label = self.accessibility_label.or_else(|| self.header.clone());
        let focus_visual = focus_visible.then(|| FocusVisual::from_theme(&theme));

        let mut host = div()
            .id(self.id)
            .relative()
            .rounded(radius)
            .cursor(gpui::CursorStyle::Arrow);

        if !self.disabled || focus_handle.is_focused(window) {
            host = host.track_focus(&focus_handle.clone().tab_stop(!self.disabled));
        }

        if self.disabled {
            host = host
                .role(gpui::Role::Slider)
                .aria_value(formatted_value)
                .aria_numeric_value(f64::from(current_val))
                .aria_min_numeric_value(f64::from(min_val))
                .aria_max_numeric_value(f64::from(max_val))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());
        } else {
            let formatted_hint = formatted_value.clone();
            host = range_semantics(host, &self.state, RangeThumb::Start, self.axis, cx)
                .aria_value(formatted_value);
            let drag_state = self.state.clone();
            let drag_capture_revert = drag_revert.clone();
            let drag_focus = focus_handle.clone();
            let release_revert = drag_revert.clone();
            let release_out_revert = drag_revert.clone();
            let esc_state = self.state.clone();
            let esc_revert = drag_revert;
            let esc_pointer = pointer_state.clone();
            let a11y_set_state = self.state.clone();
            let a11y_click_state = self.state.clone();

            host = host
                .on_a11y_action(AccessibleAction::SetValue, move |data, window, cx| {
                    let target = match data {
                        Some(ActionData::Value(raw)) => {
                            let state = a11y_set_state.read(cx);
                            parse_slider_a11y_value(
                                raw,
                                state.min_value(),
                                state.max_value(),
                                &formatted_hint,
                            )
                        }
                        Some(ActionData::NumericValue(num)) => {
                            let state = a11y_set_state.read(cx);
                            normalize_slider_a11y_numeric(
                                *num,
                                state.min_value(),
                                state.max_value(),
                                &formatted_hint,
                            )
                        }
                        _ => None,
                    };
                    if let Some(target) = target {
                        a11y_set_state.update(cx, |state, cx| {
                            let clamped = target
                                .clamp(f64::from(state.min_value()), f64::from(state.max_value()))
                                as f32;
                            let delta = clamped - state.value().start();
                            if delta.abs() > 1e-6 {
                                state.step_thumb(true, delta, window, cx);
                                state.handle_release(cx);
                            }
                        });
                        window.refresh();
                    }
                })
                .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                    a11y_click_state.update(cx, |state, cx| {
                        let step = state.accessibility_step();
                        let cur = state.value().start();
                        let next = if cur + step > state.max_value() + 1e-4 {
                            state.min_value()
                        } else {
                            (cur + step).min(state.max_value())
                        };
                        let delta = next - cur;
                        if delta != 0.0 {
                            state.step_thumb(true, delta, window, cx);
                            state.handle_release(cx);
                        }
                    });
                    window.refresh();
                })
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    drag_focus.focus(window, cx);
                    let snapshot = drag_state.read(cx).value();
                    drag_capture_revert.update(cx, |s, _| s.initial_value = Some(snapshot));
                })
                .on_mouse_up(MouseButton::Left, move |_, _, cx| {
                    release_revert.update(cx, |s, _| s.initial_value = None);
                })
                .on_mouse_up_out(MouseButton::Left, move |_, _, cx| {
                    release_out_revert.update(cx, |s, _| s.initial_value = None);
                })
                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                    if event.keystroke.key.as_str() == "escape"
                        && !event.keystroke.modifiers.modified()
                    {
                        let initial = esc_revert.update(cx, |s, _| s.initial_value.take());
                        if let Some(prev) = initial {
                            window.release_pointer();
                            cx.stop_active_drag(window);
                            esc_pointer.update(cx, |s, _| s.pressed = false);
                            esc_state.update(cx, |state, cx| {
                                state.set_value(prev, window, cx);
                                state.handle_release(cx);
                            });
                            window.refresh();
                            cx.stop_propagation();
                        }
                    }
                });
        }

        if let Some(label) = a11y_label {
            host = host.aria_label(label);
        }
        if let Some(a11y_id) = self.accessibility_id {
            host = host.accessibility_id(a11y_id);
        }
        host = attach_pointer_tracking(host, pointer_state, self.disabled);
        let corners: Corners<Pixels> = control_corners();
        let host = host
            .test_support()
            .child(track_content)
            .child(paint_control_chrome(None, corners, focus_visual))
            .a11y_disabled(self.disabled);

        if let Some(header) = self.header {
            let header_color = resolve_color_role(
                if self.disabled {
                    ColorRole::TextFillDisabled
                } else {
                    ColorRole::TextFillPrimary
                },
                &theme,
            );
            div()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(
                    text_style(div(), TypeRole::Body, window, cx)
                        .text_color(header_color)
                        .child(header),
                )
                .child(host)
                .into_any_element()
        } else {
            host.into_any_element()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slider_a11y_value_parser_handles_percentages_and_units() {
        // Fractional percentage-formatted scale slider (1.0..=2.0 displaying "100%".."200%").
        assert_eq!(
            parse_slider_a11y_value("125%", 1.0, 2.0, "100%"),
            Some(1.25)
        );
        assert_eq!(parse_slider_a11y_value("125", 1.0, 2.0, "100%"), Some(1.25));
        assert_eq!(parse_slider_a11y_value("1.5", 1.0, 2.0, "100%"), Some(1.5));
        assert_eq!(
            normalize_slider_a11y_numeric(150.0, 1.0, 2.0, "100%"),
            Some(1.5)
        );
        assert_eq!(
            normalize_slider_a11y_numeric(1.5, 1.0, 2.0, "100%"),
            Some(1.5)
        );

        // Standard 0..=100 percentage slider keeps raw percentage numbers unscaled.
        assert_eq!(
            parse_slider_a11y_value("75%", 0.0, 100.0, "50%"),
            Some(75.0)
        );
        assert_eq!(parse_slider_a11y_value("75", 0.0, 100.0, "50%"), Some(75.0));

        // Unit suffixes stripped cleanly.
        assert_eq!(
            parse_slider_a11y_value("24px", 0.0, 64.0, "16px"),
            Some(24.0)
        );
        assert_eq!(
            parse_slider_a11y_value("16epx", 0.0, 64.0, "12epx"),
            Some(16.0)
        );
        assert_eq!(parse_slider_a11y_value("1.5x", 0.5, 3.0, "1.0x"), Some(1.5));
        assert_eq!(parse_slider_a11y_value("  ", 0.0, 100.0, "50"), None);
    }
}
