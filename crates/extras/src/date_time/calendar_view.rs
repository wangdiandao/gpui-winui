//! WinUI 3 `CalendarView` with Month / Year / Decade zoom levels, blackout dates, Single / Multiple
//! selection, RTL-aware keyboard arrow grid navigation, and `WinUiStrings` localization.

use std::rc::Rc;

use gpui::{
    AccessibleAction, App, Corners, ElementId, FocusHandle, InteractiveElement, IntoElement,
    KeyDownEvent, ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement,
    Styled, Window, canvas, div, px, transparent_black,
};
use gpui_base::{A11yDisabledExt as _, TestSupportExt as _};
use gpui_winui_components::display::Icon;
use gpui_winui_foundation::{
    ColorRole, Density, Direction, FocusVisual, ThemeMode, TypeRole, current_winui_strings,
    current_winui_theme, resolve_color_role, text_style,
};
use gpui_winui_icons::IconName;
use jiff::civil::{Date, Weekday};

use crate::support::{PointerState, animated_hsla, attach_pointer_tracking};

use super::helpers::{
    add_days, add_months, clamp_date, days_in_month, format_date_long, month_name,
    month_short_name, row_for_direction, today_utc, weekday_offset, weekday_order,
    weekday_short_name,
};

/// Zoom view depth of a WinUI 3 [`CalendarView`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CalendarZoomMode {
    /// Day-of-month 7×6 grid (default).
    #[default]
    Month,
    /// 4×3 grid of months in the active year.
    Year,
    /// 4×3 grid of years in the active decade.
    Decade,
}

/// Selection behavior of a WinUI 3 [`CalendarView`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CalendarSelectionMode {
    /// Single date selection (default).
    #[default]
    Single,
    /// Multiple dates may be toggled on/off simultaneously.
    Multiple,
    /// Read-only browsing without selecting dates.
    None,
}

type DateSelectCallback = Rc<dyn Fn(&Date, &mut Window, &mut App)>;
type MultiDateChangeCallback = Rc<dyn Fn(&[Date], &mut Window, &mut App)>;
type BlackoutPredicate = Rc<dyn Fn(Date) -> bool>;

#[derive(Clone, Debug)]
struct CalendarNavState {
    display_year: i16,
    display_month: i8,
    focused_date: Date,
    zoom: CalendarZoomMode,
    initialized_from: Option<Date>,
}

/// WinUI 3 `CalendarView` supporting Month / Year / Decade zoom views, blackout dates,
/// Single and Multiple selection modes, Today highlight circle, Accent selected circle,
/// Prev/Next navigation, and RTL-aware keyboard arrow grid navigation.
#[derive(IntoElement)]
pub struct CalendarView {
    id: ElementId,
    selection_mode: CalendarSelectionMode,
    selected_dates: Vec<Date>,
    display_date: Option<Date>,
    today: Option<Date>,
    min_date: Option<Date>,
    max_date: Option<Date>,
    first_day_of_week: Weekday,
    blackout: Option<BlackoutPredicate>,
    disabled: bool,
    grid_focus_handle: Option<FocusHandle>,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    on_select: Option<DateSelectCallback>,
    on_selected_dates_change: Option<MultiDateChangeCallback>,
}

impl CalendarView {
    /// Creates a new WinUI 3 [`CalendarView`].
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            selection_mode: CalendarSelectionMode::Single,
            selected_dates: Vec::new(),
            display_date: None,
            today: None,
            min_date: None,
            max_date: None,
            first_day_of_week: Weekday::Sunday,
            blackout: None,
            disabled: false,
            grid_focus_handle: None,
            accessibility_label: None,
            accessibility_id: None,
            on_select: None,
            on_selected_dates_change: None,
        }
    }

    /// Attaches a caller-owned [`FocusHandle`] to the keyboard-navigable calendar grid.
    pub fn track_focus(mut self, handle: &FocusHandle) -> Self {
        self.grid_focus_handle = Some(handle.clone());
        self
    }

    /// Sets the [`CalendarSelectionMode`] (`Single`, `Multiple`, or `None`).
    pub fn selection_mode(mut self, mode: CalendarSelectionMode) -> Self {
        self.selection_mode = mode;
        self
    }

    /// Sets a single controlled selected [`Date`].
    pub fn selected_date(mut self, date: Option<Date>) -> Self {
        self.selected_dates = date.into_iter().collect();
        self
    }

    /// Sets the controlled list of selected [`Date`]s (for [`CalendarSelectionMode::Multiple`]).
    pub fn selected_dates(mut self, dates: impl Into<Vec<Date>>) -> Self {
        self.selected_dates = dates.into();
        self
    }

    /// Sets the initial month/year displayed by the calendar.
    pub fn display_date(mut self, date: Date) -> Self {
        self.display_date = Some(date);
        self
    }

    /// Overrides the date highlighted as "Today" (defaults to current UTC civil date).
    pub fn today(mut self, today: Date) -> Self {
        self.today = Some(today);
        self
    }

    /// Sets the earliest selectable date.
    pub fn min_date(mut self, min: Date) -> Self {
        self.min_date = Some(min);
        self
    }

    /// Sets the latest selectable date.
    pub fn max_date(mut self, max: Date) -> Self {
        self.max_date = Some(max);
        self
    }

    /// Sets the first column weekday (defaults to [`Weekday::Sunday`]).
    pub fn first_day_of_week(mut self, weekday: Weekday) -> Self {
        self.first_day_of_week = weekday;
        self
    }

    /// Predicate marking blackout dates that cannot be selected and render crossed-out/disabled.
    pub fn is_date_blackout(mut self, predicate: impl Fn(Date) -> bool + 'static) -> Self {
        self.blackout = Some(Rc::new(predicate));
        self
    }

    /// Disables all calendar interactions.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the Windows UIA accessible name for the calendar region (and prefix for child buttons).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` for the calendar container and child button prefixes.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Callback fired when the user selects a non-blackout day cell.
    pub fn on_select(mut self, handler: impl Fn(&Date, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    /// Callback fired with the updated selection slice in [`CalendarSelectionMode::Single`] or
    /// [`CalendarSelectionMode::Multiple`].
    pub fn on_selected_dates_change(
        mut self,
        handler: impl Fn(&[Date], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_selected_dates_change = Some(Rc::new(handler));
        self
    }

    fn is_date_blocked(&self, date: Date) -> bool {
        if self.min_date.is_some_and(|min| date < min) {
            return true;
        }
        if self.max_date.is_some_and(|max| date > max) {
            return true;
        }
        self.blackout.as_ref().is_some_and(|f| f(date))
    }
}

impl RenderOnce for CalendarView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let strings = current_winui_strings(window, cx);
        let direction = theme.layout.direction;
        let is_rtl = direction == Direction::Rtl;
        let compact = theme.layout.density == Density::Compact;
        let is_hc = theme.mode() == ThemeMode::HighContrast;
        let today = self.today.unwrap_or_else(today_utc);
        let initial_anchor = self
            .display_date
            .or_else(|| self.selected_dates.first().copied())
            .unwrap_or(today);

        let nav_state =
            window.use_keyed_state((self.id.clone(), "cal-nav"), cx, |_, _| CalendarNavState {
                display_year: initial_anchor.year(),
                display_month: initial_anchor.month(),
                focused_date: initial_anchor,
                zoom: CalendarZoomMode::Month,
                initialized_from: self.display_date,
            });

        // If caller explicitly changed `display_date`, sync displayed month/year and focused date.
        if let Some(requested) = self.display_date {
            let current_init = nav_state.read(cx).initialized_from;
            if current_init != Some(requested) {
                nav_state.update(cx, |s, _| {
                    s.display_year = requested.year();
                    s.display_month = requested.month();
                    s.focused_date = requested;
                    s.initialized_from = Some(requested);
                });
            }
        }

        let grid_focus = self.grid_focus_handle.clone().unwrap_or_else(|| {
            window
                .use_keyed_state((self.id.clone(), "cal-grid-focus"), cx, |_, cx| {
                    cx.focus_handle()
                })
                .read(cx)
                .clone()
        });
        let grid_focus_visible =
            !self.disabled && grid_focus.is_focused(window) && window.last_input_was_keyboard();

        let nav = nav_state.read(cx).clone();
        let decade_start = (nav.display_year / 10) * 10;

        let bg = resolve_color_role(ColorRole::CardBackgroundFillDefault, &theme);
        let border_color = resolve_color_role(ColorRole::ControlStrokeDefault, &theme);
        let divider_color = resolve_color_role(ColorRole::DividerStrokeDefault, &theme);
        let text_primary = resolve_color_role(ColorRole::TextFillPrimary, &theme);
        let text_secondary = resolve_color_role(ColorRole::TextFillSecondary, &theme);
        let text_tertiary = resolve_color_role(ColorRole::TextFillTertiary, &theme);
        let text_disabled = resolve_color_role(ColorRole::TextFillDisabled, &theme);
        let accent_bg = resolve_color_role(ColorRole::AccentFillDefault, &theme);
        let accent_hover = resolve_color_role(ColorRole::AccentFillSecondary, &theme);
        let accent_fg = resolve_color_role(ColorRole::TextOnAccentFillPrimary, &theme);
        let subtle_hover = resolve_color_role(ColorRole::SubtleFillSecondary, &theme);
        let subtle_press = resolve_color_role(ColorRole::SubtleFillTertiary, &theme);
        let focus_visual = FocusVisual::from_theme(&theme);

        let cell_size = px(if compact { 32.0 } else { 38.0 });
        let pad = px(if compact { 8.0 } else { 12.0 });
        // WinUI CalendarView is ~300 epx wide: the 7-column day grid (2 epx gaps) plus padding
        // defines the control width, and Year/Decade tiles split the same width into 4 columns
        // (6 epx gaps) so header chevrons always sit above the grid instead of the far edge of
        // a stretched host.
        let grid_content_w = cell_size * 7.0 + px(2.0) * 6.0;
        let tile_w = (grid_content_w - px(6.0) * 3.0) / 4.0;
        let tile_h = px(if compact { 44.0 } else { 52.0 });
        let header_h = px(if compact { 34.0 } else { 40.0 });
        let calendar_w = grid_content_w + pad * 2.0 + px(2.0);

        let label_prefix = self
            .accessibility_label
            .clone()
            .unwrap_or_else(|| SharedString::from(strings.select_date.as_ref().to_owned()));
        let a11y_prefix = self.accessibility_id.clone();
        let make_a11y_id = |suffix: String| -> Option<SharedString> {
            a11y_prefix
                .as_ref()
                .map(|p| SharedString::from(format!("{p}.{suffix}")))
        };

        let header_title_text: SharedString = match nav.zoom {
            CalendarZoomMode::Month => SharedString::from(format!(
                "{} {}",
                month_name(nav.display_month, &strings),
                nav.display_year
            )),
            CalendarZoomMode::Year => SharedString::from(format!("{}", nav.display_year)),
            CalendarZoomMode::Decade => {
                SharedString::from(format!("{decade_start}–{}", decade_start + 9))
            }
        };

        let disabled = self.disabled;
        let nav_for_zoom = nav_state.clone();
        let nav_for_prev = nav_state.clone();
        let nav_for_next = nav_state.clone();
        let zoom_focus = window
            .use_keyed_state((self.id.clone(), "cal-zoom-focus"), cx, |_, cx| {
                cx.focus_handle()
            })
            .read(cx)
            .clone();
        let zoom_focus_visible =
            !disabled && zoom_focus.is_focused(window) && window.last_input_was_keyboard();

        let zoom_action = Rc::new(move |window: &mut Window, cx: &mut App| {
            if disabled {
                return;
            }
            nav_for_zoom.update(cx, |s, cx| {
                s.zoom = match s.zoom {
                    CalendarZoomMode::Month => CalendarZoomMode::Year,
                    CalendarZoomMode::Year => CalendarZoomMode::Decade,
                    CalendarZoomMode::Decade => CalendarZoomMode::Decade,
                };
                cx.notify();
            });
            window.refresh();
        });
        let zoom_click = zoom_action.clone();
        let zoom_a11y = zoom_action;

        let zoom_id: ElementId = (self.id.clone(), "header-zoom").into();
        let zoom_pointer = PointerState::use_state(&zoom_id, window, cx);
        let (zoom_hovered, zoom_pressed) = PointerState::snapshot(&zoom_pointer, disabled, cx);
        let zoom_bg = animated_hsla(
            &zoom_id,
            transparent_black(),
            subtle_hover,
            subtle_press,
            transparent_black(),
            zoom_hovered,
            zoom_pressed,
            disabled,
            &theme,
            window,
            cx,
        );

        let mut title_btn = div()
            .id(zoom_id)
            .test_support()
            .relative()
            .role(Role::Button)
            .aria_label(SharedString::from(format!(
                "{label_prefix} {header_title_text}"
            )))
            .px(px(8.0))
            .h(px(30.0))
            .rounded(px(4.0))
            .bg(zoom_bg)
            .flex()
            .items_center()
            .text_color(if disabled {
                text_disabled
            } else {
                text_primary
            });

        if let Some(id) = make_a11y_id("zoom".to_owned()) {
            title_btn = title_btn.accessibility_id(id);
        }
        if !disabled {
            title_btn = attach_pointer_tracking(title_btn, zoom_pointer, false)
                .track_focus(&zoom_focus)
                .on_click(move |_, window, cx| {
                    cx.stop_propagation();
                    zoom_click(window, cx);
                })
                .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                    zoom_a11y(window, cx);
                });
        }
        title_btn = title_btn
            .child(text_style(div(), TypeRole::BodyStrong, window, cx).child(header_title_text));
        if zoom_focus_visible {
            title_btn = title_btn.child(
                canvas(
                    move |b, _, _| b,
                    move |b, _, w, _| focus_visual.paint(b, Corners::all(px(4.0)), w),
                )
                .absolute()
                .inset_0(),
            );
        }

        let prev_action = Rc::new(move |window: &mut Window, cx: &mut App| {
            if disabled {
                return;
            }
            nav_for_prev.update(cx, |s, cx| {
                match s.zoom {
                    CalendarZoomMode::Month => {
                        let d = add_months(clamp_date(s.display_year, s.display_month, 1), -1);
                        s.display_year = d.year();
                        s.display_month = d.month();
                        s.focused_date = clamp_date(d.year(), d.month(), s.focused_date.day());
                    }
                    CalendarZoomMode::Year => {
                        s.display_year = (s.display_year - 1).max(1900);
                        s.focused_date =
                            clamp_date(s.display_year, s.display_month, s.focused_date.day());
                    }
                    CalendarZoomMode::Decade => {
                        s.display_year = (s.display_year - 10).max(1900);
                        s.focused_date =
                            clamp_date(s.display_year, s.display_month, s.focused_date.day());
                    }
                }
                cx.notify();
            });
            window.refresh();
        });
        let prev_click = prev_action.clone();
        let prev_a11y = prev_action;

        let prev_id: ElementId = (self.id.clone(), "prev").into();
        let prev_pointer = PointerState::use_state(&prev_id, window, cx);
        let (prev_hovered, prev_pressed) = PointerState::snapshot(&prev_pointer, disabled, cx);
        let prev_bg = animated_hsla(
            &prev_id,
            transparent_black(),
            subtle_hover,
            subtle_press,
            transparent_black(),
            prev_hovered,
            prev_pressed,
            disabled,
            &theme,
            window,
            cx,
        );

        let mut prev_btn = div()
            .id(prev_id)
            .test_support()
            .role(Role::Button)
            .aria_label(SharedString::from(format!(
                "{label_prefix} {}",
                strings.previous_month
            )))
            .size(px(30.0))
            .rounded(px(4.0))
            .bg(prev_bg)
            .flex()
            .items_center()
            .justify_center()
            .text_color(if disabled {
                text_disabled
            } else {
                text_primary
            });
        if let Some(id) = make_a11y_id("prev".to_owned()) {
            prev_btn = prev_btn.accessibility_id(id);
        }
        if !disabled {
            prev_btn = attach_pointer_tracking(prev_btn, prev_pointer, false)
                .focusable()
                .on_click(move |_, window, cx| {
                    cx.stop_propagation();
                    prev_click(window, cx);
                })
                .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                    prev_a11y(window, cx);
                });
        }
        prev_btn = prev_btn.child(Icon::new(IconName::ChevronUp).size(px(14.0)));

        let next_action = Rc::new(move |window: &mut Window, cx: &mut App| {
            if disabled {
                return;
            }
            nav_for_next.update(cx, |s, cx| {
                match s.zoom {
                    CalendarZoomMode::Month => {
                        let d = add_months(clamp_date(s.display_year, s.display_month, 1), 1);
                        s.display_year = d.year();
                        s.display_month = d.month();
                        s.focused_date = clamp_date(d.year(), d.month(), s.focused_date.day());
                    }
                    CalendarZoomMode::Year => {
                        s.display_year = (s.display_year + 1).min(2200);
                        s.focused_date =
                            clamp_date(s.display_year, s.display_month, s.focused_date.day());
                    }
                    CalendarZoomMode::Decade => {
                        s.display_year = (s.display_year + 10).min(2200);
                        s.focused_date =
                            clamp_date(s.display_year, s.display_month, s.focused_date.day());
                    }
                }
                cx.notify();
            });
            window.refresh();
        });
        let next_click = next_action.clone();
        let next_a11y = next_action;

        let next_id: ElementId = (self.id.clone(), "next").into();
        let next_pointer = PointerState::use_state(&next_id, window, cx);
        let (next_hovered, next_pressed) = PointerState::snapshot(&next_pointer, disabled, cx);
        let next_bg = animated_hsla(
            &next_id,
            transparent_black(),
            subtle_hover,
            subtle_press,
            transparent_black(),
            next_hovered,
            next_pressed,
            disabled,
            &theme,
            window,
            cx,
        );

        let mut next_btn = div()
            .id(next_id)
            .test_support()
            .role(Role::Button)
            .aria_label(SharedString::from(format!(
                "{label_prefix} {}",
                strings.next_month
            )))
            .size(px(30.0))
            .rounded(px(4.0))
            .bg(next_bg)
            .flex()
            .items_center()
            .justify_center()
            .text_color(if disabled {
                text_disabled
            } else {
                text_primary
            });
        if let Some(id) = make_a11y_id("next".to_owned()) {
            next_btn = next_btn.accessibility_id(id);
        }
        if !disabled {
            next_btn = attach_pointer_tracking(next_btn, next_pointer, false)
                .focusable()
                .on_click(move |_, window, cx| {
                    cx.stop_propagation();
                    next_click(window, cx);
                })
                .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                    next_a11y(window, cx);
                });
        }
        next_btn = next_btn.child(Icon::new(IconName::ChevronDown).size(px(14.0)));

        let header = row_for_direction(
            div()
                .w_full()
                .h(header_h)
                .px(pad - px(4.0))
                .border_b_1()
                .border_color(divider_color)
                .items_center()
                .justify_between(),
            direction,
        )
        .child(title_btn.a11y_disabled(disabled))
        .child(
            row_for_direction(div().items_center().gap(px(4.0)), direction)
                .child(prev_btn.a11y_disabled(disabled))
                .child(next_btn.a11y_disabled(disabled)),
        );

        let body = match nav.zoom {
            CalendarZoomMode::Month => {
                let first_of_month = clamp_date(nav.display_year, nav.display_month, 1);
                let leading_days = weekday_offset(first_of_month.weekday(), self.first_day_of_week);
                let prev_month_date = add_months(first_of_month, -1);
                let prev_month_days =
                    days_in_month(prev_month_date.year(), prev_month_date.month());
                let cur_month_days = days_in_month(nav.display_year, nav.display_month);
                let next_month_date = add_months(first_of_month, 1);

                let mut cells = Vec::with_capacity(42);
                for slot in 0..42usize {
                    let (date, in_month) = if slot < leading_days {
                        let day = prev_month_days - (leading_days - 1 - slot) as i8;
                        (
                            clamp_date(prev_month_date.year(), prev_month_date.month(), day),
                            false,
                        )
                    } else if slot - leading_days < cur_month_days as usize {
                        let day = (slot - leading_days + 1) as i8;
                        (clamp_date(nav.display_year, nav.display_month, day), true)
                    } else {
                        let day = (slot - leading_days - cur_month_days as usize + 1) as i8;
                        (
                            clamp_date(next_month_date.year(), next_month_date.month(), day),
                            false,
                        )
                    };
                    cells.push((date, in_month));
                }

                let weekday_row = row_for_direction(div().gap(px(2.0)), direction).children(
                    weekday_order(self.first_day_of_week).into_iter().map(|wd| {
                        div()
                            .w(cell_size)
                            .h(px(24.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(
                                text_style(div(), TypeRole::Caption, window, cx)
                                    .text_color(text_secondary)
                                    .child(weekday_short_name(wd, &strings)),
                            )
                    }),
                );

                let mut grid = div().flex().flex_col().gap(px(2.0)).child(weekday_row);

                for row_cells in cells.chunks(7) {
                    let mut row = row_for_direction(div().gap(px(2.0)), direction);
                    for &(date, in_month) in row_cells {
                        let is_today = date == today;
                        let is_selected = self.selected_dates.contains(&date);
                        let is_focused_cell = date == nav.focused_date;
                        let is_blackout = self.is_date_blocked(date);
                        let cell_disabled = disabled
                            || is_blackout
                            || self.selection_mode == CalendarSelectionMode::None;

                        let (cell_bg, cell_hover, cell_fg, ring_color) = if is_selected {
                            (
                                accent_bg,
                                accent_hover,
                                accent_fg,
                                if is_today { Some(accent_fg) } else { None },
                            )
                        } else if is_today {
                            (
                                transparent_black(),
                                subtle_hover,
                                accent_bg,
                                Some(accent_bg),
                            )
                        } else if is_blackout || disabled {
                            (
                                transparent_black(),
                                transparent_black(),
                                text_disabled,
                                None,
                            )
                        } else if !in_month {
                            (transparent_black(), subtle_hover, text_tertiary, None)
                        } else {
                            (transparent_black(), subtle_hover, text_primary, None)
                        };

                        let date_key =
                            format!("{:04}-{:02}-{:02}", date.year(), date.month(), date.day());
                        let day_label = SharedString::from(format!(
                            "{label_prefix} {}",
                            format_date_long(date, &strings)
                        ));

                        // Day cells are WinUI `CalendarViewDayItem`s: a grid cell carrying
                        // `aria_selected` maps to UIA SelectionItem, whose Select (like Invoke)
                        // arrives as `AccessibleAction::Click` and is handled explicitly below.
                        // (`aria_toggled` exposed a Toggle "switch" that desktop automation
                        // could not use to pick a date.)
                        let cell_id: ElementId = (
                            self.id.clone(),
                            SharedString::from(format!("day-{date_key}")),
                        )
                            .into();
                        let cell_pointer = PointerState::use_state(&cell_id, window, cx);
                        let (cell_hovered, cell_pressed) =
                            PointerState::snapshot(&cell_pointer, cell_disabled, cx);
                        let cell_press = if is_selected { accent_bg } else { subtle_press };
                        let animated_cell_bg = animated_hsla(
                            &cell_id,
                            cell_bg,
                            cell_hover,
                            cell_press,
                            cell_bg,
                            cell_hovered,
                            cell_pressed,
                            cell_disabled,
                            &theme,
                            window,
                            cx,
                        );

                        let mut cell_btn = div()
                            .id(cell_id)
                            .test_support()
                            .relative()
                            .role(Role::GridCell)
                            .aria_label(day_label)
                            .aria_selected(is_selected)
                            .size(cell_size)
                            .rounded_full()
                            .bg(animated_cell_bg)
                            .text_color(cell_fg)
                            .flex()
                            .items_center()
                            .justify_center();

                        if let Some(id) = make_a11y_id(format!("day.{date_key}")) {
                            cell_btn = cell_btn.accessibility_id(id);
                        }

                        if let Some(ring) = ring_color {
                            cell_btn = cell_btn
                                .border(px(if is_hc { 2.0 } else { 1.5 }))
                                .border_color(ring);
                        }

                        if !cell_disabled {
                            let on_select = self.on_select.clone();
                            let on_multi = self.on_selected_dates_change.clone();
                            let mode = self.selection_mode;
                            let current_selection = self.selected_dates.clone();
                            let nav_click = nav_state.clone();
                            let focus_click = grid_focus.clone();
                            let handler = Rc::new(move |window: &mut Window, cx: &mut App| {
                                nav_click.update(cx, |s, _| {
                                    s.focused_date = date;
                                    s.display_year = date.year();
                                    s.display_month = date.month();
                                });
                                focus_click.focus(window, cx);
                                if let Some(ref cb) = on_select {
                                    cb(&date, window, cx);
                                }
                                if let Some(ref cb) = on_multi {
                                    let mut next = current_selection.clone();
                                    match mode {
                                        CalendarSelectionMode::Single => {
                                            next.clear();
                                            next.push(date);
                                        }
                                        CalendarSelectionMode::Multiple => {
                                            if let Some(pos) = next.iter().position(|d| *d == date)
                                            {
                                                next.remove(pos);
                                            } else {
                                                next.push(date);
                                                next.sort();
                                            }
                                        }
                                        CalendarSelectionMode::None => {}
                                    }
                                    cb(&next, window, cx);
                                }
                                window.refresh();
                            });
                            let click_h = handler.clone();
                            let a11y_h = handler;
                            cell_btn = attach_pointer_tracking(cell_btn, cell_pointer, false)
                                .focusable()
                                .on_click(move |_, window, cx| {
                                    cx.stop_propagation();
                                    click_h(window, cx);
                                })
                                .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                                    a11y_h(window, cx);
                                });
                        }

                        let mut day_text = text_style(div(), TypeRole::Body, window, cx)
                            .child(format!("{}", date.day()));
                        if is_blackout {
                            day_text = day_text.line_through();
                        }
                        cell_btn = cell_btn.child(day_text);

                        if is_focused_cell && grid_focus_visible {
                            cell_btn = cell_btn.child(
                                canvas(
                                    move |b, _, _| b,
                                    move |b, _, w, _| {
                                        focus_visual.paint(b, Corners::all(cell_size * 0.5), w)
                                    },
                                )
                                .absolute()
                                .inset_0(),
                            );
                        }

                        row = row.child(cell_btn.a11y_disabled(cell_disabled));
                    }
                    grid = grid.child(row);
                }

                grid
            }
            CalendarZoomMode::Year => {
                let mut grid = div().flex().flex_col().gap(px(6.0));
                for row_idx in 0..3 {
                    let mut row = row_for_direction(div().gap(px(6.0)), direction);
                    for col_idx in 0..4 {
                        let m = (row_idx * 4 + col_idx + 1) as i8;
                        let is_current_month =
                            nav.display_year == today.year() && m == today.month();
                        let is_focused_month = nav.display_month == m;
                        let nav_clone = nav_state.clone();
                        let tile_id: ElementId =
                            (self.id.clone(), SharedString::from(format!("month-{m}"))).into();
                        let tile_pointer = PointerState::use_state(&tile_id, window, cx);
                        let (tile_hovered, tile_pressed) =
                            PointerState::snapshot(&tile_pointer, disabled, cx);
                        let tile_rest = if is_current_month {
                            accent_bg
                        } else {
                            transparent_black()
                        };
                        let tile_hover = if is_current_month {
                            accent_hover
                        } else {
                            subtle_hover
                        };
                        let tile_press = if is_current_month {
                            accent_bg
                        } else {
                            subtle_press
                        };
                        let tile_bg = animated_hsla(
                            &tile_id,
                            tile_rest,
                            tile_hover,
                            tile_press,
                            tile_rest,
                            tile_hovered,
                            tile_pressed,
                            disabled,
                            &theme,
                            window,
                            cx,
                        );
                        let mut tile = div()
                            .id(tile_id)
                            .test_support()
                            .relative()
                            .role(Role::Button)
                            .aria_label(SharedString::from(format!(
                                "{label_prefix} {} {}",
                                month_name(m, &strings),
                                nav.display_year
                            )))
                            .w(tile_w)
                            .h(tile_h)
                            .rounded(px(4.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .bg(tile_bg)
                            .text_color(if is_current_month {
                                accent_fg
                            } else if disabled {
                                text_disabled
                            } else {
                                text_primary
                            });
                        if let Some(id) = make_a11y_id(format!("month.{m}")) {
                            tile = tile.accessibility_id(id);
                        }
                        if !disabled {
                            let nav_a11y = nav_clone.clone();
                            tile = attach_pointer_tracking(tile, tile_pointer, false)
                                .focusable()
                                .on_click(move |_, window, cx| {
                                    cx.stop_propagation();
                                    nav_clone.update(cx, |s, cx| {
                                        s.display_month = m;
                                        s.focused_date =
                                            clamp_date(s.display_year, m, s.focused_date.day());
                                        s.zoom = CalendarZoomMode::Month;
                                        cx.notify();
                                    });
                                    window.refresh();
                                })
                                .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                                    nav_a11y.update(cx, |s, cx| {
                                        s.display_month = m;
                                        s.focused_date =
                                            clamp_date(s.display_year, m, s.focused_date.day());
                                        s.zoom = CalendarZoomMode::Month;
                                        cx.notify();
                                    });
                                    window.refresh();
                                });
                        }
                        tile = tile.child(
                            text_style(div(), TypeRole::Body, window, cx)
                                .child(month_short_name(m, &strings)),
                        );
                        if is_focused_month && grid_focus_visible {
                            tile = tile.child(
                                canvas(
                                    move |b, _, _| b,
                                    move |b, _, w, _| {
                                        focus_visual.paint(b, Corners::all(px(4.0)), w)
                                    },
                                )
                                .absolute()
                                .inset_0(),
                            );
                        }
                        row = row.child(tile.a11y_disabled(disabled));
                    }
                    grid = grid.child(row);
                }
                grid
            }
            CalendarZoomMode::Decade => {
                let mut grid = div().flex().flex_col().gap(px(6.0));
                for row_idx in 0..3 {
                    let mut row = row_for_direction(div().gap(px(6.0)), direction);
                    for col_idx in 0..4 {
                        let y = decade_start + (row_idx * 4 + col_idx) as i16;
                        let in_decade = y < decade_start + 10;
                        let is_current_year = y == today.year();
                        let is_focused_year = nav.display_year == y;
                        let nav_clone = nav_state.clone();
                        let tile_id: ElementId =
                            (self.id.clone(), SharedString::from(format!("year-{y}"))).into();
                        let tile_pointer = PointerState::use_state(&tile_id, window, cx);
                        let (tile_hovered, tile_pressed) =
                            PointerState::snapshot(&tile_pointer, disabled, cx);
                        let tile_rest = if is_current_year {
                            accent_bg
                        } else {
                            transparent_black()
                        };
                        let tile_hover = if is_current_year {
                            accent_hover
                        } else {
                            subtle_hover
                        };
                        let tile_press = if is_current_year {
                            accent_bg
                        } else {
                            subtle_press
                        };
                        let tile_bg = animated_hsla(
                            &tile_id,
                            tile_rest,
                            tile_hover,
                            tile_press,
                            tile_rest,
                            tile_hovered,
                            tile_pressed,
                            disabled,
                            &theme,
                            window,
                            cx,
                        );
                        let mut tile = div()
                            .id(tile_id)
                            .test_support()
                            .relative()
                            .role(Role::Button)
                            .aria_label(SharedString::from(format!("{label_prefix} {y}")))
                            .w(tile_w)
                            .h(tile_h)
                            .rounded(px(4.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .bg(tile_bg)
                            .text_color(if is_current_year {
                                accent_fg
                            } else if disabled {
                                text_disabled
                            } else if in_decade {
                                text_primary
                            } else {
                                text_tertiary
                            });
                        if let Some(id) = make_a11y_id(format!("year.{y}")) {
                            tile = tile.accessibility_id(id);
                        }
                        if !disabled {
                            let nav_a11y = nav_clone.clone();
                            tile = attach_pointer_tracking(tile, tile_pointer, false)
                                .focusable()
                                .on_click(move |_, window, cx| {
                                    cx.stop_propagation();
                                    nav_clone.update(cx, |s, cx| {
                                        s.display_year = y;
                                        s.focused_date =
                                            clamp_date(y, s.display_month, s.focused_date.day());
                                        s.zoom = CalendarZoomMode::Year;
                                        cx.notify();
                                    });
                                    window.refresh();
                                })
                                .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                                    nav_a11y.update(cx, |s, cx| {
                                        s.display_year = y;
                                        s.focused_date =
                                            clamp_date(y, s.display_month, s.focused_date.day());
                                        s.zoom = CalendarZoomMode::Year;
                                        cx.notify();
                                    });
                                    window.refresh();
                                });
                        }
                        tile = tile.child(
                            text_style(div(), TypeRole::Body, window, cx).child(format!("{y}")),
                        );
                        if is_focused_year && grid_focus_visible {
                            tile = tile.child(
                                canvas(
                                    move |b, _, _| b,
                                    move |b, _, w, _| {
                                        focus_visual.paint(b, Corners::all(px(4.0)), w)
                                    },
                                )
                                .absolute()
                                .inset_0(),
                            );
                        }
                        row = row.child(tile.a11y_disabled(disabled));
                    }
                    grid = grid.child(row);
                }
                grid
            }
        };

        let mut grid_wrapper = div()
            .id((self.id.clone(), "grid"))
            .test_support()
            .p(pad)
            .aria_value(SharedString::from(format!(
                "{:04}-{:02}-{:02}",
                nav.focused_date.year(),
                nav.focused_date.month(),
                nav.focused_date.day()
            )))
            .child(body);

        if !disabled {
            let nav_key = nav_state.clone();
            let grid_focus_key = grid_focus.clone();
            let on_select = self.on_select.clone();
            let on_multi = self.on_selected_dates_change.clone();
            let mode = self.selection_mode;
            let current_selection = self.selected_dates.clone();
            let min_date = self.min_date;
            let max_date = self.max_date;
            let blackout = self.blackout.clone();

            grid_wrapper = grid_wrapper.track_focus(&grid_focus).on_key_down(
                move |event: &KeyDownEvent, window, cx| {
                    if event.keystroke.modifiers.modified() {
                        return;
                    }
                    let key = event.keystroke.key.as_str();
                    let dir_sign = if is_rtl { -1 } else { 1 };
                    let zoom = nav_key.read(cx).zoom;

                    match zoom {
                        CalendarZoomMode::Month => {
                            let cur = nav_key.read(cx).focused_date;
                            let next_date = match key {
                                "left" => Some(add_days(cur, -dir_sign)),
                                "right" => Some(add_days(cur, dir_sign)),
                                "up" => Some(add_days(cur, -7)),
                                "down" => Some(add_days(cur, 7)),
                                "home" => Some(clamp_date(cur.year(), cur.month(), 1)),
                                "end" => Some(clamp_date(
                                    cur.year(),
                                    cur.month(),
                                    days_in_month(cur.year(), cur.month()),
                                )),
                                "pageup" => Some(add_months(cur, -1)),
                                "pagedown" => Some(add_months(cur, 1)),
                                _ => None,
                            };

                            if let Some(target) = next_date {
                                cx.stop_propagation();
                                nav_key.update(cx, |s, cx| {
                                    s.focused_date = target;
                                    s.display_year = target.year();
                                    s.display_month = target.month();
                                    cx.notify();
                                });
                                grid_focus_key.focus(window, cx);
                                window.refresh();
                                return;
                            }

                            if matches!(key, "enter" | "space") {
                                cx.stop_propagation();
                                let date = nav_key.read(cx).focused_date;
                                let blocked = min_date.is_some_and(|m| date < m)
                                    || max_date.is_some_and(|m| date > m)
                                    || blackout.as_ref().is_some_and(|f| f(date));
                                if !blocked && mode != CalendarSelectionMode::None {
                                    if let Some(ref cb) = on_select {
                                        cb(&date, window, cx);
                                    }
                                    if let Some(ref cb) = on_multi {
                                        let mut next = current_selection.clone();
                                        match mode {
                                            CalendarSelectionMode::Single => {
                                                next.clear();
                                                next.push(date);
                                            }
                                            CalendarSelectionMode::Multiple => {
                                                if let Some(pos) =
                                                    next.iter().position(|d| *d == date)
                                                {
                                                    next.remove(pos);
                                                } else {
                                                    next.push(date);
                                                    next.sort();
                                                }
                                            }
                                            CalendarSelectionMode::None => {}
                                        }
                                        cb(&next, window, cx);
                                    }
                                    window.refresh();
                                }
                            }
                        }
                        CalendarZoomMode::Year => {
                            let cur_s = nav_key.read(cx).clone();
                            let delta_m = match key {
                                "left" => Some(-dir_sign),
                                "right" => Some(dir_sign),
                                "up" => Some(-4),
                                "down" => Some(4),
                                "pageup" => Some(-12),
                                "pagedown" => Some(12),
                                _ => None,
                            };
                            if let Some(dm) = delta_m {
                                cx.stop_propagation();
                                let d = add_months(
                                    clamp_date(
                                        cur_s.display_year,
                                        cur_s.display_month,
                                        cur_s.focused_date.day(),
                                    ),
                                    dm,
                                );
                                nav_key.update(cx, |s, cx| {
                                    s.display_year = d.year();
                                    s.display_month = d.month();
                                    s.focused_date = d;
                                    cx.notify();
                                });
                                window.refresh();
                            } else if key == "home" || key == "end" {
                                cx.stop_propagation();
                                let m = if key == "home" { 1 } else { 12 };
                                nav_key.update(cx, |s, cx| {
                                    s.display_month = m;
                                    s.focused_date =
                                        clamp_date(s.display_year, m, s.focused_date.day());
                                    cx.notify();
                                });
                                window.refresh();
                            } else if matches!(key, "enter" | "space") {
                                cx.stop_propagation();
                                nav_key.update(cx, |s, cx| {
                                    s.zoom = CalendarZoomMode::Month;
                                    cx.notify();
                                });
                                window.refresh();
                            }
                        }
                        CalendarZoomMode::Decade => {
                            let delta_y = match key {
                                "left" => Some(-dir_sign as i16),
                                "right" => Some(dir_sign as i16),
                                "up" => Some(-4),
                                "down" => Some(4),
                                "pageup" => Some(-10),
                                "pagedown" => Some(10),
                                _ => None,
                            };
                            if let Some(dy) = delta_y {
                                cx.stop_propagation();
                                nav_key.update(cx, |s, cx| {
                                    s.display_year = (s.display_year + dy).clamp(1900, 2200);
                                    s.focused_date = clamp_date(
                                        s.display_year,
                                        s.display_month,
                                        s.focused_date.day(),
                                    );
                                    cx.notify();
                                });
                                window.refresh();
                            } else if matches!(key, "enter" | "space") {
                                cx.stop_propagation();
                                nav_key.update(cx, |s, cx| {
                                    s.zoom = CalendarZoomMode::Year;
                                    cx.notify();
                                });
                                window.refresh();
                            }
                        }
                    }
                },
            );
        }

        let mut root = div()
            .id(self.id)
            .test_support()
            .role(Role::Group)
            .aria_label(label_prefix)
            .bg(bg)
            .border_1()
            .border_color(border_color)
            .rounded(px(8.0))
            .w(calendar_w)
            .flex()
            .flex_col()
            .flex_shrink_0()
            .child(header)
            .child(grid_wrapper);

        if let Some(id) = self.accessibility_id {
            root = root.accessibility_id(id);
        }

        root.a11y_disabled(disabled)
    }
}
