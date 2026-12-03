//! Internal date/time math, formatting, and WinUI 3 Fluent chrome helpers for `date_time`.

use std::{
    rc::Rc,
    time::{SystemTime, UNIX_EPOCH},
};

use gpui::{
    AccessibleAction, AnyElement, App, Corners, ElementId, InteractiveElement, IntoElement,
    ParentElement, Pixels, Role, SharedString, StatefulInteractiveElement, Styled, Window, canvas,
    div, px,
};
use gpui_base::TestSupportExt as _;
use gpui_winui_components::display::Icon;
use gpui_winui_foundation::{
    ColorRole, ControlColors, ElevationBorder, FocusVisual, TypeRole, WinUiTheme,
    resolve_color_role, text_style,
};
use gpui_winui_icons::IconName;
use jiff::civil::{Date, Time, Weekday};

use super::ClockIdentifier;

/// Returns the current UTC civil date derived from `SystemTime::now()` without requiring TZ data.
pub(crate) fn today_utc() -> Date {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let days = secs.div_euclid(86_400);
    civil_from_days(days).unwrap_or_else(|| Date::constant(2026, 1, 1))
}

/// Howard Hinnant's civil-from-days algorithm (epoch 1970-01-01 = day 0).
fn civil_from_days(z: i64) -> Option<Date> {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64; // [0, 146096]
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365; // [0, 399]
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // [0, 365]
    let mp = (5 * doy + 2) / 153; // [0, 11]
    let d = doy - (153 * mp + 2) / 5 + 1; // [1, 31]
    let m = if mp < 10 { mp + 3 } else { mp - 9 }; // [1, 12]
    let year = (y + i64::from(m <= 2)).clamp(1, 9999) as i16;
    Date::new(year, m as i8, d as i8).ok()
}

/// Returns whether `year` is a Gregorian leap year.
pub(crate) const fn is_leap_year(year: i16) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
}

/// Returns the number of days in `month` (`1..=12`) of `year`.
pub(crate) const fn days_in_month(year: i16, month: i8) -> i8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => 30,
    }
}

/// Constructs a valid [`Date`] clamping `year`, `month`, and `day` into valid Gregorian bounds.
pub(crate) fn clamp_date(year: i16, month: i8, day: i8) -> Date {
    let year = year.clamp(1900, 2200);
    let month = month.clamp(1, 12);
    let max_day = days_in_month(year, month);
    let day = day.clamp(1, max_day);
    Date::new(year, month, day).expect("clamped civil date is valid")
}

/// Shifts `date` by `delta_months` months, clamping day to the target month's length.
pub(crate) fn add_months(date: Date, delta_months: i32) -> Date {
    let total = i32::from(date.year()) * 12 + i32::from(date.month() - 1) + delta_months;
    let year = total.div_euclid(12).clamp(1900, 2200) as i16;
    let month = (total.rem_euclid(12) + 1) as i8;
    clamp_date(year, month, date.day())
}

/// Full English month name for `1..=12`.
pub(crate) const fn month_name(month: i8) -> &'static str {
    match month {
        1 => "January",
        2 => "February",
        3 => "March",
        4 => "April",
        5 => "May",
        6 => "June",
        7 => "July",
        8 => "August",
        9 => "September",
        10 => "October",
        11 => "November",
        12 => "December",
        _ => "January",
    }
}

/// Three-letter English month abbreviation for `1..=12`.
pub(crate) const fn month_short_name(month: i8) -> &'static str {
    match month {
        1 => "Jan",
        2 => "Feb",
        3 => "Mar",
        4 => "Apr",
        5 => "May",
        6 => "Jun",
        7 => "Jul",
        8 => "Aug",
        9 => "Sep",
        10 => "Oct",
        11 => "Nov",
        12 => "Dec",
        _ => "Jan",
    }
}

/// Two-letter weekday abbreviation matching WinUI 3 `CalendarView`.
pub(crate) const fn weekday_short_name(day: Weekday) -> &'static str {
    match day {
        Weekday::Sunday => "Su",
        Weekday::Monday => "Mo",
        Weekday::Tuesday => "Tu",
        Weekday::Wednesday => "We",
        Weekday::Thursday => "Th",
        Weekday::Friday => "Fr",
        Weekday::Saturday => "Sa",
    }
}

/// Returns the 7 weekdays starting at `first`.
pub(crate) fn weekday_order(first: Weekday) -> [Weekday; 7] {
    let all = [
        Weekday::Sunday,
        Weekday::Monday,
        Weekday::Tuesday,
        Weekday::Wednesday,
        Weekday::Thursday,
        Weekday::Friday,
        Weekday::Saturday,
    ];
    let start = all.iter().position(|&d| d == first).unwrap_or(0);
    let mut out = [Weekday::Sunday; 7];
    for (i, slot) in out.iter_mut().enumerate() {
        *slot = all[(start + i) % 7];
    }
    out
}

/// Returns the weekday offset (`0..=6`) of `day` relative to `first_day_of_week`.
pub(crate) fn weekday_offset(day: Weekday, first: Weekday) -> usize {
    let order = weekday_order(first);
    order.iter().position(|&w| w == day).unwrap_or(0)
}

/// Formats `date` in standard US/WinUI short form (`M/D/YYYY`).
pub(crate) fn format_date_short(date: Date) -> String {
    format!("{}/{}/{}", date.month(), date.day(), date.year())
}

/// Formats `date` in human-readable form (`March 15, 2026`).
pub(crate) fn format_date_long(date: Date) -> String {
    format!(
        "{} {}, {}",
        month_name(date.month()),
        date.day(),
        date.year()
    )
}

/// Formats `time` according to `clock`.
pub(crate) fn format_time(time: Time, clock: ClockIdentifier) -> String {
    match clock {
        ClockIdentifier::TwelveHour => {
            let (hour12, meridiem) = to_12_hour(time.hour());
            format!("{hour12}:{:02} {meridiem}", time.minute())
        }
        ClockIdentifier::TwentyFourHour => {
            format!("{:02}:{:02}", time.hour(), time.minute())
        }
    }
}

/// Converts 24-hour (`0..=23`) into `(1..=12, "AM" | "PM")`.
pub(crate) const fn to_12_hour(hour24: i8) -> (i8, &'static str) {
    match hour24 {
        0 => (12, "AM"),
        1..=11 => (hour24, "AM"),
        12 => (12, "PM"),
        _ => (hour24 - 12, "PM"),
    }
}

/// Converts `(hour12: 1..=12, is_pm)` into 24-hour (`0..=23`).
pub(crate) fn from_12_hour(hour12: i8, is_pm: bool) -> i8 {
    let h = hour12.clamp(1, 12);
    match (h, is_pm) {
        (12, false) => 0,
        (12, true) => 12,
        (h, false) => h,
        (h, true) => h + 12,
    }
}

/// Wraps `index + delta` into `0..len` (looping arithmetic).
pub(crate) const fn wrap_index(index: usize, delta: isize, len: usize) -> usize {
    if len == 0 {
        return 0;
    }
    ((index as isize + delta).rem_euclid(len as isize)) as usize
}

/// Renders an overlay canvas painting WinUI's directional [`ElevationBorder`] and optional
/// two-layer keyboard [`FocusVisual`].
pub(crate) fn chrome_overlay(
    border: ElevationBorder,
    radius: Pixels,
    focus_visual: Option<FocusVisual>,
) -> AnyElement {
    canvas(
        move |bounds, _window, _cx| bounds,
        move |bounds, _, window, _cx| {
            let corners = Corners::all(radius);
            border.paint(bounds, corners, window);
            if let Some(focus) = focus_visual {
                focus.paint(bounds, corners, window);
            }
        },
    )
    .absolute()
    .inset_0()
    .into_any_element()
}

/// Renders a WinUI 3 Flyout bottom Accept / Dismiss split action bar.
#[allow(clippy::too_many_arguments)]
pub(crate) fn picker_action_bar(
    id_prefix: ElementId,
    label_prefix: &str,
    a11y_id_prefix: Option<&str>,
    theme: &WinUiTheme,
    on_accept: impl Fn(&mut Window, &mut App) + 'static,
    on_dismiss: impl Fn(&mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let divider = resolve_color_role(ColorRole::DividerStrokeDefault, theme);
    let hover_bg = resolve_color_role(ColorRole::SubtleFillSecondary, theme);
    let active_bg = resolve_color_role(ColorRole::SubtleFillTertiary, theme);
    let fg = resolve_color_role(ColorRole::TextFillPrimary, theme);
    let row_h = px(theme.layout.metrics().control_height.max(36.0));

    let accept_label = SharedString::from(format!("{label_prefix} Accept"));
    let dismiss_label = SharedString::from(format!("{label_prefix} Dismiss"));
    let on_accept = Rc::new(on_accept);
    let on_accept_a11y = on_accept.clone();
    let on_dismiss = Rc::new(on_dismiss);
    let on_dismiss_a11y = on_dismiss.clone();

    let mut accept_btn = div()
        .id((id_prefix.clone(), "accept"))
        .test_support()
        .role(Role::Button)
        .aria_label(accept_label)
        .focusable()
        .cursor_pointer()
        .flex_1()
        .h(row_h)
        .flex()
        .items_center()
        .justify_center()
        .text_color(fg)
        .hover(move |s| s.bg(hover_bg))
        .active(move |s| s.bg(active_bg))
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            on_accept(window, cx);
        })
        .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
            on_accept_a11y(window, cx);
        })
        .child(Icon::new(IconName::Checkmark).size(px(14.0)));

    if let Some(prefix) = a11y_id_prefix {
        accept_btn = accept_btn.accessibility_id(SharedString::from(format!("{prefix}.accept")));
    }

    let mut dismiss_btn = div()
        .id((id_prefix, "dismiss"))
        .test_support()
        .role(Role::Button)
        .aria_label(dismiss_label)
        .focusable()
        .cursor_pointer()
        .flex_1()
        .h(row_h)
        .flex()
        .items_center()
        .justify_center()
        .text_color(fg)
        .hover(move |s| s.bg(hover_bg))
        .active(move |s| s.bg(active_bg))
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            on_dismiss(window, cx);
        })
        .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
            on_dismiss_a11y(window, cx);
        })
        .child(Icon::new(IconName::Dismiss).size(px(14.0)));

    if let Some(prefix) = a11y_id_prefix {
        dismiss_btn = dismiss_btn.accessibility_id(SharedString::from(format!("{prefix}.dismiss")));
    }

    let _ = (window, cx);
    div()
        .w_full()
        .border_t_1()
        .border_color(divider)
        .flex()
        .items_center()
        .child(accept_btn)
        .child(div().w(px(1.0)).h(row_h).bg(divider))
        .child(dismiss_btn)
        .into_any_element()
}

/// Renders one looping selector column (previous row, accent-highlighted selected row, next row,
/// plus up/down step buttons) used by WinUI 3 [`super::DatePicker`] and [`super::TimePicker`].
#[allow(clippy::too_many_arguments)]
pub(crate) fn picker_looping_column(
    id: ElementId,
    column_name: &str,
    a11y_id_prefix: Option<&str>,
    prev_label: SharedString,
    current_label: SharedString,
    next_label: SharedString,
    width: Pixels,
    theme: &WinUiTheme,
    on_step: impl Fn(isize, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let on_step = std::rc::Rc::new(on_step);
    let accent_bg = resolve_color_role(ColorRole::AccentFillDefault, theme);
    let accent_fg = resolve_color_role(ColorRole::TextOnAccentFillPrimary, theme);
    let muted_fg = resolve_color_role(ColorRole::TextFillSecondary, theme);
    let hover_bg = resolve_color_role(ColorRole::SubtleFillSecondary, theme);
    let active_bg = resolve_color_role(ColorRole::SubtleFillTertiary, theme);
    let row_h = px(theme.layout.metrics().control_height.max(32.0));

    let step_prev = on_step.clone();
    let step_prev_a11y = on_step.clone();
    let step_prev_row = on_step.clone();
    let step_next = on_step.clone();
    let step_next_a11y = on_step.clone();
    let step_next_row = on_step.clone();

    let mut up_btn = div()
        .id((id.clone(), "up"))
        .test_support()
        .role(Role::Button)
        .aria_label(SharedString::from(format!("Previous {column_name}")))
        .focusable()
        .cursor_pointer()
        .w_full()
        .h(px(24.0))
        .rounded(px(4.0))
        .flex()
        .items_center()
        .justify_center()
        .text_color(muted_fg)
        .hover(move |s| s.bg(hover_bg))
        .active(move |s| s.bg(active_bg))
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            step_prev(-1, window, cx);
        })
        .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
            step_prev_a11y(-1, window, cx);
        })
        .child(Icon::new(IconName::ChevronUp).size(px(12.0)));

    let mut down_btn = div()
        .id((id.clone(), "down"))
        .test_support()
        .role(Role::Button)
        .aria_label(SharedString::from(format!("Next {column_name}")))
        .focusable()
        .cursor_pointer()
        .w_full()
        .h(px(24.0))
        .rounded(px(4.0))
        .flex()
        .items_center()
        .justify_center()
        .text_color(muted_fg)
        .hover(move |s| s.bg(hover_bg))
        .active(move |s| s.bg(active_bg))
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            step_next(1, window, cx);
        })
        .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
            step_next_a11y(1, window, cx);
        })
        .child(Icon::new(IconName::ChevronDown).size(px(12.0)));

    if let Some(prefix) = a11y_id_prefix {
        up_btn = up_btn.accessibility_id(SharedString::from(format!("{prefix}.up")));
        down_btn = down_btn.accessibility_id(SharedString::from(format!("{prefix}.down")));
    }

    let prev_row = div()
        .id((id.clone(), "prev"))
        .cursor_pointer()
        .w_full()
        .h(row_h)
        .rounded(px(4.0))
        .flex()
        .items_center()
        .justify_center()
        .hover(move |s| s.bg(hover_bg))
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            step_prev_row(-1, window, cx);
        })
        .child(
            text_style(div().truncate(), TypeRole::Body, window, cx)
                .text_color(muted_fg)
                .child(prev_label),
        );

    let current_row = div()
        .id((id.clone(), "current"))
        .w_full()
        .h(row_h)
        .rounded(px(4.0))
        .bg(accent_bg)
        .flex()
        .items_center()
        .justify_center()
        .child(
            text_style(div().truncate(), TypeRole::BodyStrong, window, cx)
                .text_color(accent_fg)
                .child(current_label),
        );

    let next_row = div()
        .id((id.clone(), "next"))
        .cursor_pointer()
        .w_full()
        .h(row_h)
        .rounded(px(4.0))
        .flex()
        .items_center()
        .justify_center()
        .hover(move |s| s.bg(hover_bg))
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            step_next_row(1, window, cx);
        })
        .child(
            text_style(div().truncate(), TypeRole::Body, window, cx)
                .text_color(muted_fg)
                .child(next_label),
        );

    let on_scroll = on_step;
    div()
        .id(id)
        .w(width)
        .flex()
        .flex_col()
        .gap(px(2.0))
        .p(px(4.0))
        .on_scroll(move |event, window, cx| {
            cx.stop_propagation();
            let dy = event.delta.pixel_delta(px(20.0)).y;
            if dy > px(0.0) {
                on_scroll(-1, window, cx);
            } else if dy < px(0.0) {
                on_scroll(1, window, cx);
            }
        })
        .child(up_btn)
        .child(prev_row)
        .child(current_row)
        .child(next_row)
        .child(down_btn)
        .into_any_element()
}

/// Renders an optional WinUI control header label (`Body` typography) above a picker control.
pub(crate) fn render_picker_header(
    header: Option<SharedString>,
    disabled: bool,
    theme: &WinUiTheme,
    window: &Window,
    cx: &App,
) -> Option<AnyElement> {
    let text = header?;
    let color = if disabled {
        resolve_color_role(ColorRole::TextFillDisabled, theme)
    } else {
        resolve_color_role(ColorRole::TextFillPrimary, theme)
    };
    Some(
        text_style(div().mb(px(4.0)), TypeRole::Body, window, cx)
            .text_color(color)
            .child(text)
            .into_any_element(),
    )
}

/// Applies WinUI standard button colors + optional disabled state helper.
pub(crate) fn picker_trigger_colors(
    theme: &WinUiTheme,
    disabled: bool,
) -> (ControlColors, ControlColors, ControlColors) {
    (
        ControlColors::standard(theme, false, false, disabled),
        ControlColors::standard(theme, true, false, disabled),
        ControlColors::standard(theme, false, true, disabled),
    )
}

/// Convenience helper for wrapping a button element with `.a11y_disabled(disabled)`.
pub(crate) fn finish_a11y_disabled<E: gpui_base::A11yDisabledExt>(
    el: E,
    disabled: bool,
) -> impl IntoElement {
    el.a11y_disabled(disabled)
}
