//! WinUI 3 `TimePicker`: Hour/Minute/AM-PM button + column-selector flyout supporting 12h/24h clocks and `minute_increment`.

use std::rc::Rc;

use gpui::{
    AccessibleAction, Anchor, App, ElementId, InteractiveElement, IntoElement, ParentElement,
    RenderOnce, Role, SharedString, StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_base::{LogicalStyledExt as _, Popover, TestSupportExt as _};
use gpui_winui_foundation::{
    ColorRole, FocusVisual, MaterialSurface, ThemeScope, TypeRole, current_winui_theme,
    logical_anchor, resolve_color_role, text_style,
};
use jiff::civil::Time;

use super::helpers::{
    chrome_overlay, finish_a11y_disabled, format_time, from_12_hour, picker_action_bar,
    picker_looping_column, picker_trigger_colors, render_picker_header, to_12_hour, wrap_index,
};

/// Clock display mode for a WinUI 3 [`TimePicker`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ClockIdentifier {
    /// 12-hour clock (`1..=12` + `AM`/`PM` column, default).
    #[default]
    TwelveHour,
    /// 24-hour clock (`00..=23`, no AM/PM column).
    TwentyFourHour,
}

type TimeChangeCallback = Rc<dyn Fn(&Time, &mut Window, &mut App)>;

#[derive(Clone, Debug)]
struct TimePickerPending {
    open: bool,
    pending: Time,
}

/// WinUI 3 `TimePicker` featuring a segmented `[ Hour | Minute | AM/PM ]` (or `[ Hour | Minute ]`)
/// trigger button and a looping column-selector Acrylic flyout with Accept/Dismiss buttons.
#[derive(IntoElement)]
pub struct TimePicker {
    id: ElementId,
    header: Option<SharedString>,
    time: Option<Time>,
    clock_identifier: ClockIdentifier,
    minute_increment: u8,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    on_change: Option<TimeChangeCallback>,
}

impl TimePicker {
    /// Creates a new WinUI 3 [`TimePicker`] defaulting to [`ClockIdentifier::TwelveHour`] and
    /// 1-minute increments.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            header: None,
            time: None,
            clock_identifier: ClockIdentifier::TwelveHour,
            minute_increment: 1,
            disabled: false,
            accessibility_label: None,
            accessibility_id: None,
            on_change: None,
        }
    }

    /// Sets the optional header label above the control.
    pub fn header(mut self, header: impl Into<SharedString>) -> Self {
        self.header = Some(header.into());
        self
    }

    /// Sets the controlled selected [`Time`].
    pub fn time(mut self, time: Option<Time>) -> Self {
        self.time = time;
        self
    }

    /// Configures 12-hour or 24-hour clock display.
    pub fn clock_identifier(mut self, clock: ClockIdentifier) -> Self {
        self.clock_identifier = clock;
        self
    }

    /// Sets the minute step increment (`1..=59`, e.g., `1`, `5`, `15`, `30`).
    pub fn minute_increment(mut self, increment: u8) -> Self {
        self.minute_increment = increment.clamp(1, 59);
        self
    }

    /// Disables the picker trigger and prevents opening the flyout.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the Windows UIA accessible name for the time picker.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` for the time picker (and flyout controls prefix).
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Callback invoked when the user confirms a time with the flyout Accept button.
    pub fn on_change(mut self, handler: impl Fn(&Time, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

fn minute_stops(increment: u8) -> Vec<i8> {
    let step = increment.clamp(1, 59) as i8;
    let mut stops = Vec::new();
    let mut m = 0i8;
    while m < 60 {
        stops.push(m);
        m += step;
    }
    stops
}

fn nearest_stop_index(minute: i8, stops: &[i8]) -> usize {
    stops
        .iter()
        .enumerate()
        .min_by_key(|&(_, &s)| (s - minute).abs())
        .map_or(0, |(idx, _)| idx)
}

impl RenderOnce for TimePicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = (*current_winui_theme(window, cx)).clone();
        let height = px(theme.layout.metrics().control_height);
        let disabled = self.disabled;
        let (rest, hover, press) = picker_trigger_colors(&theme, disabled);
        let divider = resolve_color_role(ColorRole::DividerStrokeDefault, &theme);
        let secondary_fg = resolve_color_role(ColorRole::TextFillSecondary, &theme);
        let focus_visual = FocusVisual::from_theme(&theme);

        let clock = self.clock_identifier;
        let increment = self.minute_increment;
        let default_time = self.time.unwrap_or_else(|| Time::constant(9, 0, 0, 0));

        let state = window.use_keyed_state((self.id.clone(), "tp-state"), cx, |_, _| {
            TimePickerPending {
                open: false,
                pending: default_time,
            }
        });
        let is_open = !disabled && state.read(cx).open;

        let trigger_focus = window
            .use_keyed_state((self.id.clone(), "tp-focus"), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let focus_visible =
            !disabled && trigger_focus.is_focused(window) && window.last_input_was_keyboard();

        let label = self
            .accessibility_label
            .clone()
            .or_else(|| self.header.clone())
            .unwrap_or_else(|| SharedString::new_static("Time Picker"));

        let value_str: SharedString = self
            .time
            .map(|t| SharedString::from(format_time(t, clock)))
            .unwrap_or_else(|| SharedString::new_static("Select a time"));

        let (hour_text, min_text, meridiem_text): (
            SharedString,
            SharedString,
            Option<SharedString>,
        ) = match (self.time, clock) {
            (Some(t), ClockIdentifier::TwelveHour) => {
                let (h12, ampm) = to_12_hour(t.hour());
                (
                    SharedString::from(format!("{h12}")),
                    SharedString::from(format!("{:02}", t.minute())),
                    Some(SharedString::new_static(ampm)),
                )
            }
            (Some(t), ClockIdentifier::TwentyFourHour) => (
                SharedString::from(format!("{:02}", t.hour())),
                SharedString::from(format!("{:02}", t.minute())),
                None,
            ),
            (None, ClockIdentifier::TwelveHour) => (
                SharedString::new_static("hour"),
                SharedString::new_static("minute"),
                Some(SharedString::new_static("AM")),
            ),
            (None, ClockIdentifier::TwentyFourHour) => (
                SharedString::new_static("hour"),
                SharedString::new_static("minute"),
                None,
            ),
        };

        let text_color = if disabled || self.time.is_some() {
            rest.foreground
        } else {
            secondary_fg
        };

        let build_trigger = {
            let id = self.id.clone();
            let a11y_id = self.accessibility_id.clone();
            let label = label.clone();
            let value_str = value_str.clone();
            let state = state.clone();
            let trigger_focus = trigger_focus.clone();

            move |expanded: bool, window: &Window, cx: &App| {
                let mut segments = vec![
                    div()
                        .w(px(68.0))
                        .px(px(10.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            text_style(div().truncate(), TypeRole::Body, window, cx)
                                .text_color(text_color)
                                .child(hour_text.clone()),
                        )
                        .into_any_element(),
                    div().w(px(1.0)).h_full().bg(divider).into_any_element(),
                    div()
                        .w(px(68.0))
                        .px(px(10.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            text_style(div().truncate(), TypeRole::Body, window, cx)
                                .text_color(text_color)
                                .child(min_text.clone()),
                        )
                        .into_any_element(),
                ];

                if let Some(ref ampm) = meridiem_text {
                    segments.push(div().w(px(1.0)).h_full().bg(divider).into_any_element());
                    segments.push(
                        div()
                            .w(px(64.0))
                            .px(px(10.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(
                                text_style(div().truncate(), TypeRole::Body, window, cx)
                                    .text_color(text_color)
                                    .child(ampm.clone()),
                            )
                            .into_any_element(),
                    );
                }

                let mut btn = div()
                    .id(id.clone())
                    .test_support()
                    .relative()
                    .role(Role::Button)
                    .aria_label(label.clone())
                    .aria_expanded(expanded)
                    .aria_value(value_str.clone())
                    .h(height)
                    .rounded(px(4.0))
                    .bg(rest.background)
                    .flex_row_dir(cx)
                    .items_stretch()
                    .children(segments)
                    .child(chrome_overlay(
                        rest.border,
                        px(4.0),
                        focus_visible.then_some(focus_visual),
                    ));

                if let Some(ref aid) = a11y_id {
                    btn = btn.accessibility_id(aid.clone());
                }

                if !disabled {
                    let set_open = Rc::new({
                        let state = state.clone();
                        move |next: bool, window: &mut Window, cx: &mut App| {
                            state.update(cx, |s, cx| {
                                s.open = next;
                                if s.open {
                                    s.pending = default_time;
                                }
                                cx.notify();
                            });
                            window.refresh();
                        }
                    });
                    let set_click = set_open.clone();
                    let set_expand = set_open.clone();
                    let set_collapse = set_open;
                    btn = btn
                        .track_focus(&trigger_focus)
                        .cursor_pointer()
                        .hover(move |s| s.bg(hover.background))
                        .active(move |s| s.bg(press.background))
                        .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                            set_click(!expanded, window, cx);
                        })
                        .on_a11y_action(AccessibleAction::Expand, move |_, window, cx| {
                            set_expand(true, window, cx);
                        })
                        .on_a11y_action(AccessibleAction::Collapse, move |_, window, cx| {
                            set_collapse(false, window, cx);
                        });
                }

                finish_a11y_disabled(btn, disabled).into_any_element()
            }
        };

        let header_el = render_picker_header(self.header, disabled, &theme, window, cx);

        let control = if disabled {
            build_trigger(false, window, cx)
        } else {
            let anchor = logical_anchor(Anchor::BottomLeft, theme.layout.direction);
            let state_open = state.clone();
            let state_content = state.clone();
            let on_change = self.on_change;
            let id = self.id.clone();
            let a11y_id = self.accessibility_id.clone();

            Popover::new((self.id.clone(), "popover"))
                .anchor(anchor)
                .offset(px(4.0))
                .open(is_open)
                .overlay_closable(true)
                .on_open_change(move |&next, window, cx| {
                    state_open.update(cx, |s, cx| {
                        s.open = next;
                        if next {
                            s.pending = default_time;
                        }
                        cx.notify();
                    });
                    window.refresh();
                })
                .trigger_with(move |expanded, window, cx| build_trigger(expanded, window, cx))
                .content(move |_popover_state, window, cx| {
                    let flyout_theme = (*current_winui_theme(window, cx)).clone();
                    let pending = state_content.read(cx).pending;
                    let divider_c =
                        resolve_color_role(ColorRole::DividerStrokeDefault, &flyout_theme);
                    let pop_entity = cx.entity().downgrade();

                    // Hour column
                    let (prev_h_lbl, cur_h_lbl, next_h_lbl) = match clock {
                        ClockIdentifier::TwelveHour => {
                            let (h12, _) = to_12_hour(pending.hour());
                            let idx = (h12 - 1) as usize;
                            let prev_h = wrap_index(idx, -1, 12) + 1;
                            let next_h = wrap_index(idx, 1, 12) + 1;
                            (
                                SharedString::from(format!("{prev_h}")),
                                SharedString::from(format!("{h12}")),
                                SharedString::from(format!("{next_h}")),
                            )
                        }
                        ClockIdentifier::TwentyFourHour => {
                            let idx = pending.hour() as usize;
                            let prev_h = wrap_index(idx, -1, 24);
                            let next_h = wrap_index(idx, 1, 24);
                            (
                                SharedString::from(format!("{prev_h:02}")),
                                SharedString::from(format!("{idx:02}")),
                                SharedString::from(format!("{next_h:02}")),
                            )
                        }
                    };

                    let st_hour = state_content.clone();
                    let hour_prefix = a11y_id.as_ref().map(|p| format!("{p}.hour"));
                    let hour_col = picker_looping_column(
                        (id.clone(), "col-hour").into(),
                        &format!("{label} Hour"),
                        hour_prefix.as_deref(),
                        prev_h_lbl,
                        cur_h_lbl,
                        next_h_lbl,
                        px(76.0),
                        &flyout_theme,
                        move |delta, window, cx| {
                            st_hour.update(cx, |s, cx| {
                                let next_hour24 = match clock {
                                    ClockIdentifier::TwelveHour => {
                                        let (h12, ampm) = to_12_hour(s.pending.hour());
                                        let is_pm = ampm == "PM";
                                        let idx = (h12 - 1) as usize;
                                        let next_h12 = (wrap_index(idx, delta, 12) + 1) as i8;
                                        from_12_hour(next_h12, is_pm)
                                    }
                                    ClockIdentifier::TwentyFourHour => {
                                        wrap_index(s.pending.hour() as usize, delta, 24) as i8
                                    }
                                };
                                s.pending = Time::new(next_hour24, s.pending.minute(), 0, 0)
                                    .expect("valid time");
                                cx.notify();
                            });
                            window.refresh();
                        },
                        window,
                        cx,
                    );

                    // Minute column (stepped by minute_increment)
                    let stops = minute_stops(increment);
                    let m_idx = nearest_stop_index(pending.minute(), &stops);
                    let prev_m = stops[wrap_index(m_idx, -1, stops.len())];
                    let cur_m = stops[m_idx];
                    let next_m = stops[wrap_index(m_idx, 1, stops.len())];

                    let st_min = state_content.clone();
                    let stops_for_cb = stops.clone();
                    let min_prefix = a11y_id.as_ref().map(|p| format!("{p}.minute"));
                    let min_col = picker_looping_column(
                        (id.clone(), "col-minute").into(),
                        &format!("{label} Minute"),
                        min_prefix.as_deref(),
                        SharedString::from(format!("{prev_m:02}")),
                        SharedString::from(format!("{cur_m:02}")),
                        SharedString::from(format!("{next_m:02}")),
                        px(76.0),
                        &flyout_theme,
                        move |delta, window, cx| {
                            st_min.update(cx, |s, cx| {
                                let cur_idx = nearest_stop_index(s.pending.minute(), &stops_for_cb);
                                let next_idx = wrap_index(cur_idx, delta, stops_for_cb.len());
                                let next_min = stops_for_cb[next_idx];
                                s.pending = Time::new(s.pending.hour(), next_min, 0, 0)
                                    .expect("valid time");
                                cx.notify();
                            });
                            window.refresh();
                        },
                        window,
                        cx,
                    );

                    let mut cols = vec![
                        hour_col,
                        div().w(px(1.0)).bg(divider_c).into_any_element(),
                        min_col,
                    ];

                    if clock == ClockIdentifier::TwelveHour {
                        let (_, ampm) = to_12_hour(pending.hour());
                        let other = if ampm == "AM" { "PM" } else { "AM" };
                        let st_ampm = state_content.clone();
                        let ampm_prefix = a11y_id.as_ref().map(|p| format!("{p}.period"));
                        cols.push(div().w(px(1.0)).bg(divider_c).into_any_element());
                        cols.push(picker_looping_column(
                            (id.clone(), "col-period").into(),
                            &format!("{label} Period"),
                            ampm_prefix.as_deref(),
                            SharedString::new_static(other),
                            SharedString::new_static(ampm),
                            SharedString::new_static(other),
                            px(72.0),
                            &flyout_theme,
                            move |delta, window, cx| {
                                if delta != 0 {
                                    st_ampm.update(cx, |s, cx| {
                                        let (h12, cur_ampm) = to_12_hour(s.pending.hour());
                                        let next_pm = cur_ampm == "AM";
                                        let next_h24 = from_12_hour(h12, next_pm);
                                        s.pending = Time::new(next_h24, s.pending.minute(), 0, 0)
                                            .expect("valid time");
                                        cx.notify();
                                    });
                                    window.refresh();
                                }
                            },
                            window,
                            cx,
                        ));
                    }

                    let st_accept = state_content.clone();
                    let pop_accept = pop_entity.clone();
                    let on_change = on_change.clone();
                    let st_dismiss = state_content.clone();
                    let pop_dismiss = pop_entity;

                    let actions = picker_action_bar(
                        (id.clone(), "actions").into(),
                        &label,
                        a11y_id.as_deref(),
                        &flyout_theme,
                        move |window, cx| {
                            let committed = st_accept.read(cx).pending;
                            st_accept.update(cx, |s, cx| {
                                s.open = false;
                                cx.notify();
                            });
                            if let Some(ref cb) = on_change {
                                cb(&committed, window, cx);
                            }
                            let _ = pop_accept.update(cx, |p, cx| p.dismiss(window, cx));
                            window.refresh();
                        },
                        move |window, cx| {
                            st_dismiss.update(cx, |s, cx| {
                                s.open = false;
                                cx.notify();
                            });
                            let _ = pop_dismiss.update(cx, |p, cx| p.dismiss(window, cx));
                            window.refresh();
                        },
                        window,
                        cx,
                    );

                    ThemeScope::inherit(
                        MaterialSurface::flyout(div().flex().flex_col(), &flyout_theme, window)
                            .child(div().flex_row_dir(cx).items_stretch().children(cols))
                            .child(actions),
                        window,
                        cx,
                    )
                })
                .into_any_element()
        };

        let mut container = div().flex().flex_col();
        if let Some(h) = header_el {
            container = container.child(h);
        }
        container.child(control)
    }
}
