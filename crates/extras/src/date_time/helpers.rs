//! Internal date/time math, formatting, and WinUI 3 Fluent chrome helpers for `date_time`.

use std::{
    rc::Rc,
    time::{SystemTime, UNIX_EPOCH},
};

use gpui::{
    AccessibleAction, AnyElement, App, Corners, ElementId, FocusHandle, InteractiveElement,
    IntoElement, KeyDownEvent, ParentElement, Pixels, Role, SharedString,
    StatefulInteractiveElement, Styled, Window, canvas, div, px, transparent_black,
};
use gpui_base::{A11yDisabledExt as _, TestSupportExt as _};
use gpui_winui_components::display::Icon;
use gpui_winui_foundation::{
    ColorRole, ControlColors, Direction, ElevationBorder, FocusVisual, TypeRole, WinUiStrings,
    WinUiTheme, resolve_color_role, text_style,
};
use gpui_winui_icons::IconName;
use jiff::civil::{Date, Time, Weekday};

use crate::support::{
    PointerState, animated_control_colors, animated_hsla, attach_pointer_tracking,
    paint_control_chrome,
};

use super::ClockIdentifier;

/// Applies logical horizontal flex direction (`flex_row` in LTR, `flex_row_reverse` in RTL)
/// honoring local `ThemeScope::direction` overrides.
pub(crate) fn row_for_direction<E: Styled>(el: E, direction: Direction) -> E {
    match direction {
        Direction::Ltr => el.flex().flex_row(),
        Direction::Rtl => el.flex().flex_row_reverse(),
    }
}

/// Returns the current UTC civil date derived from `SystemTime::now()` without requiring TZ data.
pub(crate) fn today_utc() -> Date {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let days = secs.div_euclid(86_400);
    civil_from_days(days).unwrap_or_else(|| Date::constant(2026, 1, 1))
}

/// Howard Hinnant's days-from-civil algorithm (inverse of [`civil_from_days`]).
fn days_from_civil(date: Date) -> i64 {
    let y = i64::from(date.year()) - i64::from(date.month() <= 2);
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as u64; // [0, 399]
    let m = i64::from(date.month());
    let d = i64::from(date.day()) as u64;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) as u64 + 2) / 5 + d - 1; // [0, 365]
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy; // [0, 146096]
    era * 146_097 + (doe as i64) - 719_468
}

/// Shifts `date` by `delta_days`, clamping the result into the supported Gregorian year range
/// (`1900-01-01`..=`2200-12-31`).
pub(crate) fn add_days(date: Date, delta_days: i32) -> Date {
    let target = days_from_civil(date) + i64::from(delta_days);
    let min_date = Date::constant(1900, 1, 1);
    let max_date = Date::constant(2200, 12, 31);
    let clamped = target.clamp(days_from_civil(min_date), days_from_civil(max_date));
    civil_from_days(clamped).unwrap_or(date)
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

/// Localized full month name for `1..=12` from [`WinUiStrings`].
pub(crate) fn month_name(month: i8, strings: &WinUiStrings) -> SharedString {
    let idx = (month.clamp(1, 12) - 1) as usize;
    SharedString::from(strings.month_names[idx].as_ref().to_owned())
}

/// Localized short month abbreviation for `1..=12` from [`WinUiStrings`].
pub(crate) fn month_short_name(month: i8, strings: &WinUiStrings) -> SharedString {
    let idx = (month.clamp(1, 12) - 1) as usize;
    SharedString::from(strings.month_short_names[idx].as_ref().to_owned())
}

/// Localized short weekday abbreviation from [`WinUiStrings`] (index 0 = Sunday .. 6 = Saturday).
pub(crate) fn weekday_short_name(day: Weekday, strings: &WinUiStrings) -> SharedString {
    let idx = match day {
        Weekday::Sunday => 0,
        Weekday::Monday => 1,
        Weekday::Tuesday => 2,
        Weekday::Wednesday => 3,
        Weekday::Thursday => 4,
        Weekday::Friday => 5,
        Weekday::Saturday => 6,
    };
    SharedString::from(strings.weekday_short_names[idx].as_ref().to_owned())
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

/// Formats `date` in human-readable localized form (e.g., `March 15, 2026`).
pub(crate) fn format_date_long(date: Date, strings: &WinUiStrings) -> String {
    format!(
        "{} {}, {}",
        month_name(date.month(), strings),
        date.day(),
        date.year()
    )
}

/// Localized AM / PM label from [`WinUiStrings`].
pub(crate) fn meridiem_label(is_pm: bool, strings: &WinUiStrings) -> SharedString {
    if is_pm {
        SharedString::from(strings.pm.as_ref().to_owned())
    } else {
        SharedString::from(strings.am.as_ref().to_owned())
    }
}

/// Formats `time` according to `clock` using localized AM/PM labels from [`WinUiStrings`].
pub(crate) fn format_time(time: Time, clock: ClockIdentifier, strings: &WinUiStrings) -> String {
    match clock {
        ClockIdentifier::TwelveHour => {
            let (hour12, is_pm) = to_12_hour(time.hour());
            let meridiem = meridiem_label(is_pm, strings);
            format!("{hour12}:{:02} {meridiem}", time.minute())
        }
        ClockIdentifier::TwentyFourHour => {
            format!("{:02}:{:02}", time.hour(), time.minute())
        }
    }
}

/// Converts 24-hour (`0..=23`) into `(1..=12, is_pm)`.
pub(crate) const fn to_12_hour(hour24: i8) -> (i8, bool) {
    match hour24 {
        0 => (12, false),
        1..=11 => (hour24, false),
        12 => (12, true),
        _ => (hour24 - 12, true),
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
    paint_control_chrome(Some(border), Corners::all(radius), focus_visual)
}

/// Renders a WinUI 3 Flyout bottom Accept / Dismiss split action bar.
#[allow(clippy::too_many_arguments)]
pub(crate) fn picker_action_bar(
    id_prefix: ElementId,
    label_prefix: &str,
    a11y_id_prefix: Option<&str>,
    theme: &WinUiTheme,
    strings: &WinUiStrings,
    on_accept: impl Fn(&mut Window, &mut App) + 'static,
    on_dismiss: impl Fn(&mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let divider = resolve_color_role(ColorRole::DividerStrokeDefault, theme);
    let hover_bg = resolve_color_role(ColorRole::SubtleFillSecondary, theme);
    let active_bg = resolve_color_role(ColorRole::SubtleFillTertiary, theme);
    let fg = resolve_color_role(ColorRole::TextFillPrimary, theme);
    // DatePickerFlyoutPresenterAcceptDismissHostGridHeight = 41 (1px top divider + 40px row).
    let row_h = px(theme.layout.metrics().control_height.max(40.0));

    let accept_label = SharedString::from(format!("{label_prefix} {}", strings.confirm));
    let dismiss_label = SharedString::from(format!("{label_prefix} {}", strings.dismiss));
    let on_accept = Rc::new(on_accept);
    let on_accept_a11y = on_accept.clone();
    let on_accept_key = on_accept.clone();
    let on_dismiss = Rc::new(on_dismiss);
    let on_dismiss_a11y = on_dismiss.clone();
    let on_dismiss_key = on_dismiss.clone();

    let accept_id: ElementId = (id_prefix.clone(), "accept").into();
    let accept_pointer = PointerState::use_state(&accept_id, window, cx);
    let (accept_hovered, accept_pressed) = PointerState::snapshot(&accept_pointer, false, cx);
    let accept_bg = animated_hsla(
        &accept_id,
        transparent_black(),
        hover_bg,
        active_bg,
        transparent_black(),
        accept_hovered,
        accept_pressed,
        false,
        theme,
        window,
        cx,
    );

    let mut accept_btn = attach_pointer_tracking(
        div()
            .id(accept_id)
            .test_support()
            .role(Role::Button)
            .aria_label(accept_label)
            .focusable()
            .flex_1()
            .h(row_h)
            .flex()
            .items_center()
            .justify_center()
            .bg(accept_bg)
            .text_color(fg),
        accept_pointer,
        false,
    )
    .on_click(move |_, window, cx| {
        cx.stop_propagation();
        on_accept(window, cx);
    })
    .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
        on_accept_a11y(window, cx);
    })
    .on_key_down(move |event: &KeyDownEvent, window, cx| {
        if !event.keystroke.modifiers.modified()
            && matches!(event.keystroke.key.as_str(), "enter" | "space")
        {
            cx.stop_propagation();
            on_accept_key(window, cx);
        }
    })
    .child(Icon::new(IconName::Checkmark).size(px(14.0)));

    if let Some(prefix) = a11y_id_prefix {
        accept_btn = accept_btn.accessibility_id(SharedString::from(format!("{prefix}.accept")));
    }

    let dismiss_id: ElementId = (id_prefix, "dismiss").into();
    let dismiss_pointer = PointerState::use_state(&dismiss_id, window, cx);
    let (dismiss_hovered, dismiss_pressed) = PointerState::snapshot(&dismiss_pointer, false, cx);
    let dismiss_bg = animated_hsla(
        &dismiss_id,
        transparent_black(),
        hover_bg,
        active_bg,
        transparent_black(),
        dismiss_hovered,
        dismiss_pressed,
        false,
        theme,
        window,
        cx,
    );

    let mut dismiss_btn = attach_pointer_tracking(
        div()
            .id(dismiss_id)
            .test_support()
            .role(Role::Button)
            .aria_label(dismiss_label)
            .focusable()
            .flex_1()
            .h(row_h)
            .flex()
            .items_center()
            .justify_center()
            .bg(dismiss_bg)
            .text_color(fg),
        dismiss_pointer,
        false,
    )
    .on_click(move |_, window, cx| {
        cx.stop_propagation();
        on_dismiss(window, cx);
    })
    .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
        on_dismiss_a11y(window, cx);
    })
    .on_key_down(move |event: &KeyDownEvent, window, cx| {
        if !event.keystroke.modifiers.modified()
            && matches!(event.keystroke.key.as_str(), "enter" | "space")
        {
            cx.stop_propagation();
            on_dismiss_key(window, cx);
        }
    })
    .child(Icon::new(IconName::Dismiss).size(px(14.0)));

    if let Some(prefix) = a11y_id_prefix {
        dismiss_btn = dismiss_btn.accessibility_id(SharedString::from(format!("{prefix}.dismiss")));
    }

    let _ = (window, cx);
    row_for_direction(
        div()
            .w_full()
            .border_t_1()
            .border_color(divider)
            .items_center(),
        theme.layout.direction,
    )
    .child(accept_btn)
    .child(div().w(px(1.0)).h(row_h).bg(divider))
    .child(dismiss_btn)
    .into_any_element()
}

/// Renders one keyboard-accessible looping selector column (previous row, accent-highlighted
/// selected row, next row, plus up/down step buttons) used by WinUI 3 [`super::DatePicker`] and
/// [`super::TimePicker`].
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
    focus_handle: Option<FocusHandle>,
    on_step: impl Fn(isize, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    picker_selector_column(
        id,
        column_name,
        a11y_id_prefix,
        Some(prev_label),
        current_label,
        Some(next_label),
        width,
        theme,
        focus_handle,
        on_step,
        window,
        cx,
    )
}

/// Renders one keyboard-accessible selector column that may be bounded at either end
/// (`prev_label: None` at the top, `next_label: None` at the bottom), as used by WinUI 3's
/// non-looping AM/PM `LoopingSelector` (`ShouldLoop="False"`) in [`super::TimePicker`].
#[allow(clippy::too_many_arguments)]
pub(crate) fn picker_selector_column(
    id: ElementId,
    column_name: &str,
    a11y_id_prefix: Option<&str>,
    prev_label: Option<SharedString>,
    current_label: SharedString,
    next_label: Option<SharedString>,
    width: Pixels,
    theme: &WinUiTheme,
    focus_handle: Option<FocusHandle>,
    on_step: impl Fn(isize, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let on_step = std::rc::Rc::new(on_step);
    let accent_bg = resolve_color_role(ColorRole::AccentFillDefault, theme);
    let accent_fg = resolve_color_role(ColorRole::TextOnAccentFillPrimary, theme);
    let muted_fg = resolve_color_role(ColorRole::TextFillSecondary, theme);
    let disabled_fg = resolve_color_role(ColorRole::TextFillDisabled, theme);
    let hover_bg = resolve_color_role(ColorRole::SubtleFillSecondary, theme);
    let active_bg = resolve_color_role(ColorRole::SubtleFillTertiary, theme);
    let focus_visual = FocusVisual::from_theme(theme);
    let row_h = px(theme.layout.metrics().control_height.max(32.0));
    let can_step_prev = prev_label.is_some();
    let can_step_next = next_label.is_some();

    let col_focus = focus_handle.unwrap_or_else(|| {
        window
            .use_keyed_state((id.clone(), "col-focus"), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone()
    });
    let focus_visible = col_focus.is_focused(window) && window.last_input_was_keyboard();

    let step_prev = on_step.clone();
    let step_prev_a11y = on_step.clone();
    let step_prev_row = on_step.clone();
    let step_prev_row_a11y = on_step.clone();
    let step_next = on_step.clone();
    let step_next_a11y = on_step.clone();
    let step_next_row = on_step.clone();
    let step_next_row_a11y = on_step.clone();
    let step_key = on_step.clone();

    let up_id: ElementId = (id.clone(), "up").into();
    let up_pointer = PointerState::use_state(&up_id, window, cx);
    let (up_hovered, up_pressed) = PointerState::snapshot(&up_pointer, !can_step_prev, cx);
    let up_bg = animated_hsla(
        &up_id,
        transparent_black(),
        hover_bg,
        active_bg,
        transparent_black(),
        up_hovered,
        up_pressed,
        !can_step_prev,
        theme,
        window,
        cx,
    );

    let mut up_btn = div()
        .id(up_id)
        .test_support()
        .role(Role::Button)
        .aria_label(SharedString::from(format!("Previous {column_name}")))
        .w_full()
        .h(px(24.0))
        .rounded(px(4.0))
        .bg(up_bg)
        .flex()
        .items_center()
        .justify_center()
        .text_color(if can_step_prev { muted_fg } else { disabled_fg })
        .child(Icon::new(IconName::ChevronUp).size(px(12.0)));

    if can_step_prev {
        let col_focus_up = col_focus.clone();
        up_btn = attach_pointer_tracking(up_btn, up_pointer, false)
            .focusable()
            .on_click(move |_, window, cx| {
                cx.stop_propagation();
                col_focus_up.focus(window, cx);
                step_prev(-1, window, cx);
            })
            .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                step_prev_a11y(-1, window, cx);
            });
    }

    let down_id: ElementId = (id.clone(), "down").into();
    let down_pointer = PointerState::use_state(&down_id, window, cx);
    let (down_hovered, down_pressed) = PointerState::snapshot(&down_pointer, !can_step_next, cx);
    let down_bg = animated_hsla(
        &down_id,
        transparent_black(),
        hover_bg,
        active_bg,
        transparent_black(),
        down_hovered,
        down_pressed,
        !can_step_next,
        theme,
        window,
        cx,
    );

    let mut down_btn = div()
        .id(down_id)
        .test_support()
        .role(Role::Button)
        .aria_label(SharedString::from(format!("Next {column_name}")))
        .w_full()
        .h(px(24.0))
        .rounded(px(4.0))
        .bg(down_bg)
        .flex()
        .items_center()
        .justify_center()
        .text_color(if can_step_next { muted_fg } else { disabled_fg })
        .child(Icon::new(IconName::ChevronDown).size(px(12.0)));

    if can_step_next {
        let col_focus_down = col_focus.clone();
        down_btn = attach_pointer_tracking(down_btn, down_pointer, false)
            .focusable()
            .on_click(move |_, window, cx| {
                cx.stop_propagation();
                col_focus_down.focus(window, cx);
                step_next(1, window, cx);
            })
            .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                step_next_a11y(1, window, cx);
            });
    }

    if let Some(prefix) = a11y_id_prefix {
        up_btn = up_btn.accessibility_id(SharedString::from(format!("{prefix}.up")));
        down_btn = down_btn.accessibility_id(SharedString::from(format!("{prefix}.down")));
    }

    let prev_row: AnyElement = if let Some(label) = prev_label {
        let col_focus_prev = col_focus.clone();
        let prev_id: ElementId = (id.clone(), "prev").into();
        let prev_pointer = PointerState::use_state(&prev_id, window, cx);
        let (prev_hovered, prev_pressed) = PointerState::snapshot(&prev_pointer, false, cx);
        let prev_bg = animated_hsla(
            &prev_id,
            transparent_black(),
            hover_bg,
            active_bg,
            transparent_black(),
            prev_hovered,
            prev_pressed,
            false,
            theme,
            window,
            cx,
        );
        attach_pointer_tracking(
            div()
                .id(prev_id)
                .test_support()
                .role(Role::Button)
                .aria_label(label.clone())
                .w_full()
                .h(row_h)
                .rounded(px(4.0))
                .bg(prev_bg)
                .flex()
                .items_center()
                .justify_center(),
            prev_pointer,
            false,
        )
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            col_focus_prev.focus(window, cx);
            step_prev_row(-1, window, cx);
        })
        .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
            step_prev_row_a11y(-1, window, cx);
        })
        .child(
            text_style(div().truncate(), TypeRole::Body, window, cx)
                .text_color(muted_fg)
                .child(label),
        )
        .into_any_element()
    } else {
        div().w_full().h(row_h).into_any_element()
    };

    let current_row = div()
        .id((id.clone(), "current"))
        .test_support()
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
                .child(current_label.clone()),
        );

    let next_row: AnyElement = if let Some(label) = next_label {
        let col_focus_next = col_focus.clone();
        let next_id: ElementId = (id.clone(), "next").into();
        let next_pointer = PointerState::use_state(&next_id, window, cx);
        let (next_hovered, next_pressed) = PointerState::snapshot(&next_pointer, false, cx);
        let next_bg = animated_hsla(
            &next_id,
            transparent_black(),
            hover_bg,
            active_bg,
            transparent_black(),
            next_hovered,
            next_pressed,
            false,
            theme,
            window,
            cx,
        );
        attach_pointer_tracking(
            div()
                .id(next_id)
                .test_support()
                .role(Role::Button)
                .aria_label(label.clone())
                .w_full()
                .h(row_h)
                .rounded(px(4.0))
                .bg(next_bg)
                .flex()
                .items_center()
                .justify_center(),
            next_pointer,
            false,
        )
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            col_focus_next.focus(window, cx);
            step_next_row(1, window, cx);
        })
        .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
            step_next_row_a11y(1, window, cx);
        })
        .child(
            text_style(div().truncate(), TypeRole::Body, window, cx)
                .text_color(muted_fg)
                .child(label),
        )
        .into_any_element()
    } else {
        div().w_full().h(row_h).into_any_element()
    };

    let on_scroll = on_step;
    let mut col = div()
        .id(id)
        .test_support()
        .relative()
        .role(Role::SpinButton)
        .aria_label(SharedString::from(column_name.to_owned()))
        .aria_value(current_label)
        .track_focus(&col_focus)
        .w(width)
        .rounded(px(4.0))
        .flex()
        .flex_col()
        .gap(px(2.0))
        .p(px(4.0))
        .on_scroll(move |event, window, cx| {
            cx.stop_propagation();
            let dy = event.delta.pixel_delta(px(20.0)).y;
            if dy > px(0.0) && can_step_prev {
                on_scroll(-1, window, cx);
            } else if dy < px(0.0) && can_step_next {
                on_scroll(1, window, cx);
            }
        })
        .on_key_down(move |event: &KeyDownEvent, window, cx| {
            if event.keystroke.modifiers.modified() {
                return;
            }
            match event.keystroke.key.as_str() {
                "up" => {
                    cx.stop_propagation();
                    if can_step_prev {
                        step_key(-1, window, cx);
                    }
                }
                "down" | "space" => {
                    cx.stop_propagation();
                    if can_step_next {
                        step_key(1, window, cx);
                    }
                }
                _ => {}
            }
        })
        .child(up_btn.a11y_disabled(!can_step_prev))
        .child(prev_row)
        .child(current_row)
        .child(next_row)
        .child(down_btn.a11y_disabled(!can_step_next));

    if let Some(prefix) = a11y_id_prefix {
        col = col.accessibility_id(SharedString::from(prefix.to_owned()));
    }
    if focus_visible {
        col = col.child(
            canvas(
                move |b, _, _| b,
                move |b, _, w, _| focus_visual.paint(b, Corners::all(px(4.0)), w),
            )
            .absolute()
            .inset_0(),
        );
    }

    col.into_any_element()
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

/// Applies WinUI standard button colors with `83 ms` animated hover/press fill and
/// `ElevationBorder` flattening on press.
pub(crate) fn animated_picker_trigger_colors(
    id: &ElementId,
    theme: &WinUiTheme,
    hovered: bool,
    pressed: bool,
    disabled: bool,
    window: &mut Window,
    cx: &mut App,
) -> ControlColors {
    animated_control_colors(
        id,
        ControlColors::standard(theme, false, false, false),
        ControlColors::standard(theme, true, false, false),
        ControlColors::standard(theme, false, true, false),
        ControlColors::standard(theme, false, false, true),
        hovered,
        pressed,
        disabled,
        theme,
        window,
        cx,
    )
}

/// Convenience helper for wrapping a button element with `.a11y_disabled(disabled)`.
pub(crate) fn finish_a11y_disabled<E: gpui_base::A11yDisabledExt>(
    el: E,
    disabled: bool,
) -> impl IntoElement {
    el.a11y_disabled(disabled)
}
