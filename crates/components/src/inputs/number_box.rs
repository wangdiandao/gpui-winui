use std::rc::Rc;

use gpui::{
    AccessibleAction, App, ElementId, Entity, FocusHandle, Focusable as _, InteractiveElement,
    IntoElement, KeyDownEvent, MouseButton, ParentElement, RenderOnce, Role, ScrollDelta,
    ScrollEvent, SharedString, StatefulInteractiveElement, Styled, TextAlign, Window, div, px,
};
use gpui_base::{
    TestSupportExt as _,
    input::{Input, InputAccessibility, InputBase, InputState},
};
use gpui_winui_foundation::{
    A11yDisabledExt as _, ColorRole, Density, Direction, MotionSpec, TypeRole, animate,
    current_winui_strings, current_winui_theme, resolve_color_role, text_style,
};
use gpui_winui_icons::IconName;

use crate::{
    chrome::{PointerState, faster_motion_spec, lerp_hsla},
    inputs::chrome::{
        animated_input_surface_fill, animated_text_control_border, apply_input_shell_padding,
        apply_logical_row, attach_hover_tracking, derived_child_a11y_id, derived_child_label,
        inline_icon_button, input_corner_radius, input_min_height, input_min_width, input_slot_gap,
        nested_input_corner_radius, text_control_border_overlay, wrap_field_chrome,
    },
};

/// Placement of increment/decrement spin buttons on a WinUI 3 [`NumberBox`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SpinButtonPlacementMode {
    /// No spin buttons rendered (keyboard Up/Down/PageUp/PageDown and mouse wheel remain active).
    Hidden,
    /// Displays inline trailing Up/Down spin buttons side-by-side inside the input shell.
    #[default]
    Inline,
    /// Displays a compact vertically stacked Up/Down spin cluster at the trailing edge.
    Compact,
}

type ValueChangeHandler = Rc<dyn Fn(f64, &mut Window, &mut App)>;
type ValueFormatter = Rc<dyn Fn(f64) -> SharedString>;
type ValueParser = Rc<dyn Fn(&str) -> Option<f64>>;

fn default_format_number(value: f64, step: f64) -> SharedString {
    if !value.is_finite() {
        return SharedString::new_static("0");
    }
    let step_str = format!("{step}");
    let step_decimals = step_str
        .split('.')
        .nth(1)
        .map_or(0, |frac| frac.trim_end_matches('0').len());
    if step_decimals == 0 && (value - value.round()).abs() < 1e-9 {
        SharedString::from(format!("{}", value.round() as i64))
    } else {
        let formatted = format!("{value:.precision$}", precision = step_decimals.max(2));
        let trimmed = formatted.trim_end_matches('0').trim_end_matches('.');
        SharedString::from(trimmed.to_owned())
    }
}

fn default_parse_number(raw: &str) -> Option<f64> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    trimmed.parse::<f64>().ok().filter(|v| v.is_finite())
}

fn compute_stepped_value(
    current: f64,
    delta: f64,
    min: Option<f64>,
    max: Option<f64>,
    wrap: bool,
) -> f64 {
    let mut next = current + delta;
    // Eliminate binary floating-point drift such as 0.1 + 0.2 = 0.30000000000000004.
    next = (next * 1e9).round() / 1e9;
    if wrap
        && let (Some(lo), Some(hi)) = (min, max)
        && hi >= lo
    {
        if next > hi {
            return lo;
        }
        if next < lo {
            return hi;
        }
        return next;
    }
    if let Some(lo) = min {
        next = next.max(lo);
    }
    if let Some(hi) = max {
        next = next.min(hi);
    }
    next
}

/// WinUI 3 numeric input with configurable spin buttons, keyboard/wheel stepping, clamping, and
/// wrap behavior.
///
/// Supports [`SpinButtonPlacementMode::Hidden`], [`SpinButtonPlacementMode::Inline`], and
/// [`SpinButtonPlacementMode::Compact`]; `small_change` (Up/Down/Wheel/Spin buttons) and
/// `large_change` (PageUp/PageDown); `min`/`max` clamping or wrap-around; and optional custom
/// number formatting and parsing.
#[derive(IntoElement)]
pub struct NumberBox {
    id: ElementId,
    state: Entity<InputState>,
    spin_button_placement: SpinButtonPlacementMode,
    small_change: f64,
    large_change: f64,
    min: Option<f64>,
    max: Option<f64>,
    wrap: bool,
    header: Option<SharedString>,
    placeholder: Option<SharedString>,
    description: Option<SharedString>,
    error: Option<SharedString>,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    focus_handle: Option<FocusHandle>,
    formatter: Option<ValueFormatter>,
    parser: Option<ValueParser>,
    on_value_change: Option<ValueChangeHandler>,
}

impl NumberBox {
    /// Creates a [`NumberBox`] bound to a caller-owned `TextBoxState` (`InputState`).
    pub fn new(id: impl Into<ElementId>, state: &Entity<InputState>) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            spin_button_placement: SpinButtonPlacementMode::Inline,
            small_change: 1.0,
            large_change: 10.0,
            min: None,
            max: None,
            wrap: false,
            header: None,
            placeholder: None,
            description: None,
            error: None,
            disabled: false,
            accessibility_label: None,
            accessibility_id: None,
            focus_handle: None,
            formatter: None,
            parser: None,
            on_value_change: None,
        }
    }

    /// Sets [`SpinButtonPlacementMode`] (`Hidden`, `Inline`, or `Compact`).
    pub fn spin_button_placement(mut self, mode: SpinButtonPlacementMode) -> Self {
        self.spin_button_placement = mode;
        self
    }

    /// Sets the step increment for Up/Down arrows, mouse wheel, and spin buttons (default `1.0`).
    pub fn small_change(mut self, step: f64) -> Self {
        if step.is_finite() && step > 0.0 {
            self.small_change = step;
        }
        self
    }

    /// Sets the step increment for PageUp/PageDown keys (default `10.0`).
    pub fn large_change(mut self, step: f64) -> Self {
        if step.is_finite() && step > 0.0 {
            self.large_change = step;
        }
        self
    }

    /// Sets the inclusive minimum bound.
    pub fn min(mut self, min: f64) -> Self {
        if min.is_finite() {
            self.min = Some(min);
        }
        self
    }

    /// Sets the inclusive maximum bound.
    pub fn max(mut self, max: f64) -> Self {
        if max.is_finite() {
            self.max = Some(max);
        }
        self
    }

    /// Wraps from `max` back to `min` (and vice versa) when both bounds are set.
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// Sets the WinUI 3 header label displayed above the number box.
    pub fn header(mut self, header: impl Into<SharedString>) -> Self {
        self.header = Some(header.into());
        self
    }

    /// Sets the placeholder text displayed when empty.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Sets helper description text displayed below the number box.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets validation error text below the number box.
    pub fn error(mut self, error: impl Into<SharedString>) -> Self {
        self.error = Some(error.into());
        self
    }

    /// Disables editing and stepping.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the accessible name exposed to Windows UIA / AccessKit.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` exposed via AccessKit `author_id`.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Associates an external caller-owned [`FocusHandle`] with this control.
    pub fn track_focus(mut self, handle: &FocusHandle) -> Self {
        self.focus_handle = Some(handle.clone());
        self
    }

    /// Supplies a custom numeric display formatter.
    pub fn formatter(mut self, f: impl Fn(f64) -> SharedString + 'static) -> Self {
        self.formatter = Some(Rc::new(f));
        self
    }

    /// Supplies a custom numeric text parser.
    pub fn parser(mut self, f: impl Fn(&str) -> Option<f64> + 'static) -> Self {
        self.parser = Some(Rc::new(f));
        self
    }

    /// Callback invoked whenever stepping or accessibility `SetValue` updates the numeric value.
    pub fn on_value_change(
        mut self,
        handler: impl Fn(f64, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_value_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for NumberBox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let strings = current_winui_strings(window, cx);
        let metrics = theme.layout.metrics();
        let direction = theme.layout.direction;
        let disabled = self.disabled;
        let effective_label = self
            .accessibility_label
            .clone()
            .or_else(|| self.header.clone());

        let placeholder_sync = self.placeholder.clone();
        let is_rtl = direction == Direction::Rtl;
        self.state.update(cx, |s, cx| {
            s.set_disabled(disabled, cx);
            s.set_text_align(
                if is_rtl {
                    TextAlign::Right
                } else {
                    TextAlign::Left
                },
                cx,
            );
            // Keep semantic ownership on the outer `Role::SpinButton` frame so no stray unnamed
            // inner `TextInput` leaks into the accessibility tree.
            s.set_accessibility(InputAccessibility::new(None));
            if let Some(ref ph) = placeholder_sync
                && s.presentation().placeholder() != ph
            {
                s.set_placeholder(ph.clone(), window, cx);
            }
        });

        let parser = self.parser.clone();
        let formatter = self.formatter.clone();
        let parse_text = {
            let parser = parser.clone();
            move |text: &str| -> Option<f64> {
                match &parser {
                    Some(p) => p(text),
                    None => default_parse_number(text),
                }
            }
        };

        let raw_value = self.state.read(cx).value();
        let current_numeric = parse_text(&raw_value);
        let is_focused = self.state.read(cx).focus_handle(cx).is_focused(window) && !disabled;

        let apply_value: ValueChangeHandler = {
            let state = self.state.clone();
            let formatter = formatter.clone();
            let small_change = self.small_change;
            let on_change = self.on_value_change.clone();
            Rc::new(move |val, window, cx| {
                let text = match &formatter {
                    Some(fmt) => fmt(val),
                    None => default_format_number(val, small_change),
                };
                state.update(cx, |s, cx| {
                    s.set_value(text, window, cx);
                    s.focus(window, cx);
                });
                if let Some(ref cb) = on_change {
                    cb(val, window, cx);
                }
                window.refresh();
            })
        };

        let step_by: ValueChangeHandler = {
            let state = self.state.clone();
            let min = self.min;
            let max = self.max;
            let wrap = self.wrap;
            let parser = parser.clone();
            let apply_value = apply_value.clone();
            Rc::new(move |delta, window, cx| {
                if disabled {
                    return;
                }
                let raw = state.read(cx).value();
                let current = match &parser {
                    Some(p) => p(&raw),
                    None => default_parse_number(&raw),
                }
                .unwrap_or_else(|| min.unwrap_or(0.0));
                let next = compute_stepped_value(current, delta, min, max, wrap);
                apply_value(next, window, cx);
            })
        };

        let shell_pointer = PointerState::use_state(&self.id, window, cx);
        let (shell_hovered, _) = PointerState::snapshot(&shell_pointer, disabled, cx);
        let surface_fill = animated_input_surface_fill(
            &self.id,
            &theme,
            shell_hovered,
            is_focused,
            disabled,
            window,
            cx,
        );
        let text_color = resolve_color_role(
            if disabled {
                ColorRole::TextFillDisabled
            } else {
                ColorRole::TextFillPrimary
            },
            &theme,
        );
        let border = animated_text_control_border(
            &self.id,
            &theme,
            is_focused,
            disabled,
            self.error.is_some(),
            window,
            cx,
        );
        let radius = input_corner_radius();
        let nested_radius = nested_input_corner_radius(1.0);
        let min_height = input_min_height(&theme, false);
        let min_width = if self.spin_button_placement == SpinButtonPlacementMode::Inline {
            let nb_min = match theme.layout.density {
                Density::Compact => px(96.0),
                Density::Standard => px(120.0),
            };
            input_min_width(&theme).max(nb_min)
        } else {
            input_min_width(&theme)
        };
        let slot_gap = input_slot_gap(&theme);
        let up_disabled = disabled
            || (!self.wrap
                && matches!((current_numeric, self.max), (Some(v), Some(hi)) if v >= hi));
        let down_disabled = disabled
            || (!self.wrap
                && matches!((current_numeric, self.min), (Some(v), Some(lo)) if v <= lo));

        let inc_label = derived_child_label(effective_label.as_ref(), strings.increment.as_ref());
        let dec_label = derived_child_label(effective_label.as_ref(), strings.decrement.as_ref());
        let inc_a11y_id = derived_child_a11y_id(self.accessibility_id.as_ref(), "increment");
        let dec_a11y_id = derived_child_a11y_id(self.accessibility_id.as_ref(), "decrement");
        let small = self.small_change;
        let large = self.large_change;

        let spin_controls = match self.spin_button_placement {
            SpinButtonPlacementMode::Hidden => None,
            SpinButtonPlacementMode::Inline => {
                let step_inc = step_by.clone();
                let step_dec = step_by.clone();
                Some(
                    apply_logical_row(div(), direction)
                        .items_center()
                        .gap(px(2.0))
                        .flex_shrink_0()
                        .child(inline_icon_button(
                            (self.id.clone(), "inc"),
                            IconName::ChevronUp,
                            px(12.0),
                            inc_label,
                            inc_a11y_id,
                            None,
                            up_disabled,
                            &theme,
                            None,
                            window,
                            cx,
                            move |window, cx| step_inc(small, window, cx),
                        ))
                        .child(inline_icon_button(
                            (self.id.clone(), "dec"),
                            IconName::ChevronDown,
                            px(12.0),
                            dec_label,
                            dec_a11y_id,
                            None,
                            down_disabled,
                            &theme,
                            None,
                            window,
                            cx,
                            move |window, cx| step_dec(-small, window, cx),
                        ))
                        .into_any_element(),
                )
            }
            SpinButtonPlacementMode::Compact => {
                let step_inc = step_by.clone();
                let step_dec = step_by.clone();
                let divider = resolve_color_role(ColorRole::DividerStrokeDefault, &theme);
                let rest_bg = resolve_color_role(ColorRole::SubtleFillTransparent, &theme);
                let hover_bg = resolve_color_role(ColorRole::SubtleFillSecondary, &theme);
                let active_bg = resolve_color_role(ColorRole::SubtleFillTertiary, &theme);
                let rest_fg = resolve_color_role(ColorRole::TextFillSecondary, &theme);
                let press_fg = resolve_color_role(ColorRole::TextFillTertiary, &theme);
                let disabled_fg = resolve_color_role(ColorRole::TextFillDisabled, &theme);
                let spin_spec = if disabled {
                    MotionSpec::Instant
                } else {
                    faster_motion_spec(&theme)
                };
                let spin_w = match theme.layout.density {
                    Density::Compact => px(18.0),
                    Density::Standard => px(22.0),
                };
                let half_h = px(((metrics.control_height - 2.0) * 0.5).max(10.0));

                let up_id: ElementId = (self.id.clone(), "inc").into();
                let up_pointer = PointerState::use_state(&up_id, window, cx);
                let (up_hovered, up_pressed) = PointerState::snapshot(&up_pointer, up_disabled, cx);
                let up_hover_t = animate(
                    ElementId::NamedChild(up_id.clone().into(), "hover-mix".into()),
                    if !up_disabled && (up_hovered || up_pressed) {
                        1.0
                    } else {
                        0.0
                    },
                    spin_spec,
                    window,
                    cx,
                );
                let up_press_t = animate(
                    ElementId::NamedChild(up_id.clone().into(), "press-mix".into()),
                    if !up_disabled && up_pressed { 1.0 } else { 0.0 },
                    spin_spec,
                    window,
                    cx,
                );
                let up_bg = lerp_hsla(
                    lerp_hsla(rest_bg, hover_bg, up_hover_t),
                    active_bg,
                    up_press_t,
                );
                let up_fg = if up_disabled {
                    disabled_fg
                } else {
                    lerp_hsla(rest_fg, press_fg, up_press_t)
                };

                let mut up_btn = div()
                    .id(up_id)
                    .test_support()
                    .role(Role::Button)
                    .aria_label(inc_label)
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(spin_w)
                    .h(half_h)
                    .rounded_t(nested_radius)
                    .bg(up_bg)
                    .text_color(up_fg)
                    .cursor(gpui::CursorStyle::Arrow)
                    .child(
                        crate::display::Icon::new(IconName::ChevronUp)
                            .size(px(10.0))
                            .color(up_fg),
                    );
                if let Some(id) = inc_a11y_id {
                    up_btn = up_btn.accessibility_id(id);
                }
                if !up_disabled {
                    let step_inc_a11y = step_inc.clone();
                    let up_h = up_pointer.clone();
                    let up_d = up_pointer.clone();
                    let up_u = up_pointer.clone();
                    let up_uo = up_pointer;
                    up_btn = up_btn
                        .on_hover(move |hovered, window, cx| {
                            let changed = up_h.update(cx, |s, _| {
                                let changed = s.hovered != *hovered || (!*hovered && s.pressed);
                                s.hovered = *hovered;
                                if !*hovered {
                                    s.pressed = false;
                                }
                                changed
                            });
                            if changed {
                                window.refresh();
                            }
                        })
                        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                            window.prevent_default();
                            cx.stop_propagation();
                            up_d.update(cx, |s, _| s.pressed = true);
                            window.refresh();
                        })
                        .on_mouse_up(MouseButton::Left, move |_, window, cx| {
                            up_u.update(cx, |s, _| s.pressed = false);
                            window.refresh();
                        })
                        .on_mouse_up_out(MouseButton::Left, move |_, window, cx| {
                            up_uo.update(cx, |s, _| s.pressed = false);
                            window.refresh();
                        })
                        .on_click(move |_, window, cx| {
                            cx.stop_propagation();
                            step_inc(small, window, cx);
                        })
                        .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                            step_inc_a11y(small, window, cx);
                        });
                }

                let down_id: ElementId = (self.id.clone(), "dec").into();
                let down_pointer = PointerState::use_state(&down_id, window, cx);
                let (down_hovered, down_pressed) =
                    PointerState::snapshot(&down_pointer, down_disabled, cx);
                let down_hover_t = animate(
                    ElementId::NamedChild(down_id.clone().into(), "hover-mix".into()),
                    if !down_disabled && (down_hovered || down_pressed) {
                        1.0
                    } else {
                        0.0
                    },
                    spin_spec,
                    window,
                    cx,
                );
                let down_press_t = animate(
                    ElementId::NamedChild(down_id.clone().into(), "press-mix".into()),
                    if !down_disabled && down_pressed {
                        1.0
                    } else {
                        0.0
                    },
                    spin_spec,
                    window,
                    cx,
                );
                let down_bg = lerp_hsla(
                    lerp_hsla(rest_bg, hover_bg, down_hover_t),
                    active_bg,
                    down_press_t,
                );
                let down_fg = if down_disabled {
                    disabled_fg
                } else {
                    lerp_hsla(rest_fg, press_fg, down_press_t)
                };

                let mut down_btn = div()
                    .id(down_id)
                    .test_support()
                    .role(Role::Button)
                    .aria_label(dec_label)
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(spin_w)
                    .h(half_h)
                    .rounded_b(nested_radius)
                    .bg(down_bg)
                    .text_color(down_fg)
                    .cursor(gpui::CursorStyle::Arrow)
                    .child(
                        crate::display::Icon::new(IconName::ChevronDown)
                            .size(px(10.0))
                            .color(down_fg),
                    );
                if let Some(id) = dec_a11y_id {
                    down_btn = down_btn.accessibility_id(id);
                }
                if !down_disabled {
                    let step_dec_a11y = step_dec.clone();
                    let dn_h = down_pointer.clone();
                    let dn_d = down_pointer.clone();
                    let dn_u = down_pointer.clone();
                    let dn_uo = down_pointer;
                    down_btn = down_btn
                        .on_hover(move |hovered, window, cx| {
                            let changed = dn_h.update(cx, |s, _| {
                                let changed = s.hovered != *hovered || (!*hovered && s.pressed);
                                s.hovered = *hovered;
                                if !*hovered {
                                    s.pressed = false;
                                }
                                changed
                            });
                            if changed {
                                window.refresh();
                            }
                        })
                        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                            window.prevent_default();
                            cx.stop_propagation();
                            dn_d.update(cx, |s, _| s.pressed = true);
                            window.refresh();
                        })
                        .on_mouse_up(MouseButton::Left, move |_, window, cx| {
                            dn_u.update(cx, |s, _| s.pressed = false);
                            window.refresh();
                        })
                        .on_mouse_up_out(MouseButton::Left, move |_, window, cx| {
                            dn_uo.update(cx, |s, _| s.pressed = false);
                            window.refresh();
                        })
                        .on_click(move |_, window, cx| {
                            cx.stop_propagation();
                            step_dec(-small, window, cx);
                        })
                        .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                            step_dec_a11y(-small, window, cx);
                        });
                }

                let cluster = div()
                    .flex()
                    .flex_col()
                    .flex_shrink_0()
                    .border_color(divider);
                let cluster = match direction {
                    Direction::Ltr => cluster.border_l(px(1.0)).pl(px(2.0)),
                    Direction::Rtl => cluster.border_r(px(1.0)).pr(px(2.0)),
                };

                Some(
                    cluster
                        .child(up_btn.a11y_disabled(up_disabled))
                        .child(down_btn.a11y_disabled(down_disabled))
                        .into_any_element(),
                )
            }
        };

        let mut frame = apply_input_shell_padding(
            apply_logical_row(
                InputBase::new(self.id)
                    .role(Role::SpinButton)
                    .focused(is_focused)
                    .disabled(disabled)
                    .relative()
                    .w_full()
                    .min_w(min_width)
                    .min_h(min_height)
                    .rounded(radius)
                    .bg(surface_fill)
                    .text_color(text_color),
                direction,
            ),
            &theme,
            false,
        )
        .items_center()
        .gap(slot_gap);

        if let Some(label) = effective_label {
            frame = frame.accessibility_label(label);
        }
        if let Some(a11y_id) = self.accessibility_id {
            frame = frame.accessibility_id(a11y_id);
        }
        if let Some(val) = current_numeric {
            frame = frame.aria_numeric_value(val);
        }
        if let Some(min) = self.min {
            frame = frame.aria_min_numeric_value(min);
        }
        if let Some(max) = self.max {
            frame = frame.aria_max_numeric_value(max);
        }
        frame = frame.aria_value(raw_value);

        if let Some(handle) = self.focus_handle
            && self.state.read(cx).focus_handle(cx) != handle
        {
            frame = frame.track_focus(&handle);
        }

        if !disabled {
            let state_focus = self.state.clone();
            let state_a11y_focus = self.state.clone();
            let step_key = step_by.clone();
            let step_wheel = step_by.clone();
            let step_a11y_inc = step_by.clone();
            let step_a11y_dec = step_by.clone();
            let apply_a11y_set = apply_value.clone();
            let parser_a11y = parser.clone();
            let min = self.min;
            let max = self.max;
            let state_wheel = self.state.clone();

            frame = attach_hover_tracking(frame, shell_pointer, false)
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    if !window.default_prevented() {
                        state_focus.update(cx, |s, cx| s.focus(window, cx));
                    }
                })
                .on_a11y_action(AccessibleAction::Focus, move |_, window, cx| {
                    state_a11y_focus.update(cx, |s, cx| s.focus(window, cx));
                })
                .capture_key_down(move |event: &KeyDownEvent, window, cx| {
                    match event.keystroke.key.as_str() {
                        "up" => {
                            step_key(small, window, cx);
                            cx.stop_propagation();
                        }
                        "down" => {
                            step_key(-small, window, cx);
                            cx.stop_propagation();
                        }
                        "pageup" => {
                            step_key(large, window, cx);
                            cx.stop_propagation();
                        }
                        "pagedown" => {
                            step_key(-large, window, cx);
                            cx.stop_propagation();
                        }
                        _ => {}
                    }
                })
                .on_scroll(move |event: &ScrollEvent, window, cx| {
                    if !state_wheel.read(cx).focus_handle(cx).is_focused(window) {
                        return;
                    }
                    let dy = match event.delta {
                        ScrollDelta::Lines(delta) => delta.y,
                        ScrollDelta::Pixels(delta) => f32::from(delta.y),
                    };
                    if dy > 0.0 {
                        step_wheel(small, window, cx);
                        cx.stop_propagation();
                    } else if dy < 0.0 {
                        step_wheel(-small, window, cx);
                        cx.stop_propagation();
                    }
                })
                .on_a11y_action(AccessibleAction::Increment, move |_, window, cx| {
                    step_a11y_inc(small, window, cx);
                })
                .on_a11y_action(AccessibleAction::Decrement, move |_, window, cx| {
                    step_a11y_dec(-small, window, cx);
                })
                .on_a11y_action(AccessibleAction::SetValue, move |data, window, cx| {
                    let parsed = match data {
                        Some(gpui::accesskit::ActionData::NumericValue(v)) => Some(*v),
                        Some(gpui::accesskit::ActionData::Value(s)) => match &parser_a11y {
                            Some(p) => p(s),
                            None => default_parse_number(s),
                        },
                        _ => None,
                    };
                    if let Some(mut v) = parsed {
                        if let Some(lo) = min {
                            v = v.max(lo);
                        }
                        if let Some(hi) = max {
                            v = v.min(hi);
                        }
                        apply_a11y_set(v, window, cx);
                    }
                });
        }

        let editor_wrap = text_style(div().flex_1().min_w_0(), TypeRole::Body, window, cx)
            .text_color(text_color)
            .child(Input::new(&self.state));

        frame = frame.child(editor_wrap);
        if let Some(spin) = spin_controls {
            frame = frame.child(spin);
        }
        frame = frame.child(text_control_border_overlay(border, radius));

        wrap_field_chrome(
            self.header,
            self.description,
            self.error,
            disabled,
            &theme,
            frame.into_any_element(),
        )
    }
}
