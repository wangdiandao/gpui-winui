//! CalendarView, CalendarDatePicker, DatePicker, and TimePicker behavior.

mod support;

use std::{cell::RefCell, rc::Rc};

use gpui::{
    Context, ElementId, IntoElement, Modifiers, ParentElement, Render, SharedString, Styled,
    TestAppContext, VisualTestContext, Window, div, px,
};
use gpui_winui_controls::date_time::{
    CalendarDatePicker, CalendarView, CalendarViewSelectionMode, ClockIdentifier, Date, DatePicker,
    Time, TimePicker, days_in_month,
};
use gpui_winui_theme::keys;
use support::{bounds, click, press, redraw, snapshot};

type Dates = Rc<RefCell<Vec<Vec<Date>>>>;

fn reduce_motion(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_winui_core::init(cx);
        gpui_base::set_reduce_motion_preference(gpui_base::ReduceMotionPreference::Reduce, cx);
    });
}

fn day_id(calendar: &str, date: Date) -> ElementId {
    ElementId::Name(SharedString::from(format!("{calendar}-day-{date}")))
}

fn tap(cx: &mut VisualTestContext, id: impl Into<ElementId>) {
    let center = bounds(cx, id).center();
    click(cx, center);
}

fn find(
    cx: &mut VisualTestContext,
    id: ElementId,
) -> Option<gpui_base::test_support::ElementSnapshot> {
    cx.update(|window, _| gpui_base::test_support::find(window, &[], &id))
}

struct CalendarHost {
    mode: CalendarViewSelectionMode,
    log: Dates,
    blackout: Option<Date>,
}

impl Render for CalendarHost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let log = self.log.clone();
        let blackout = self.blackout;
        div().p(px(40.0)).flex().child(
            CalendarView::new("cal")
                .selection_mode(self.mode)
                .blackout(move |date| Some(date) == blackout)
                .on_selected_dates_changed(move |dates, _, _| {
                    log.borrow_mut().push(dates.to_vec())
                }),
        )
    }
}

fn open_calendar(
    cx: &mut TestAppContext,
    mode: CalendarViewSelectionMode,
    blackout: Option<Date>,
) -> (Dates, &mut VisualTestContext) {
    reduce_motion(cx);
    let log = Dates::default();
    let view_log = log.clone();
    let (_, cx) = support::open(cx, move || CalendarHost {
        mode,
        log: view_log,
        blackout,
    });
    (log, cx)
}

#[gpui::test]
fn calendar_items_follow_the_day_item_style(cx: &mut TestAppContext) {
    let (_, cx) = open_calendar(cx, CalendarViewSelectionMode::Single, None);
    let today = Date::today();
    let theme = cx.update(|_, cx| gpui_winui_core::theme(cx).clone());
    let style = theme.control_style("CalendarViewDayItem", None);
    let min = style.get("MinWidth").and_then(|v| v.double()).unwrap() as f32;
    let item = bounds(cx, day_id("cal", today));
    // `MinWidth`/`MinHeight` 40 inside a `Margin` of 1.
    assert_eq!(item.size.width, px(min));
    assert_eq!(item.size.height, px(min));
    let next = bounds(cx, day_id("cal", today.add_days(7)));
    let margin = style.get("Margin").and_then(|v| v.thickness()).unwrap();
    assert_eq!(
        next.top() - item.top(),
        px(min + margin.top + margin.bottom)
    );
    // The header shows the month and year of today.
    let header = snapshot(cx, ElementId::from((ElementId::from("cal"), "header")));
    assert_eq!(
        header.label(),
        Some(format!("{} {}", today.month_name(), today.year()).as_str())
    );
    // `CalendarViewHeaderNavigationButtonFontSize` is read, not typed.
    assert_eq!(
        theme.double(keys::CALENDAR_VIEW_HEADER_NAVIGATION_BUTTON_FONT_SIZE),
        14.0
    );
}

#[gpui::test]
fn single_selection_toggles_and_replaces(cx: &mut TestAppContext) {
    let (log, cx) = open_calendar(cx, CalendarViewSelectionMode::Single, None);
    let first = Date::today().first_of_month();
    let second = first.add_days(1);
    tap(cx, day_id("cal", first));
    assert_eq!(snapshot(cx, day_id("cal", first)).selected(), Some(true));
    tap(cx, day_id("cal", second));
    assert_eq!(snapshot(cx, day_id("cal", first)).selected(), Some(false));
    // Clicking the selected date deselects it.
    tap(cx, day_id("cal", second));
    assert_eq!(
        &*log.borrow(),
        &[vec![first], vec![second], Vec::<Date>::new()]
    );
}

#[gpui::test]
fn multiple_selection_and_blackout(cx: &mut TestAppContext) {
    let first = Date::today().first_of_month();
    let blocked = first.add_days(2);
    let (log, cx) = open_calendar(cx, CalendarViewSelectionMode::Multiple, Some(blocked));
    tap(cx, day_id("cal", first));
    tap(cx, day_id("cal", first.add_days(1)));
    // A blackout date cannot be selected.
    tap(cx, day_id("cal", blocked));
    assert_eq!(
        &*log.borrow(),
        &[vec![first], vec![first, first.add_days(1)]]
    );
}

#[gpui::test]
fn selection_mode_none_ignores_taps(cx: &mut TestAppContext) {
    let (log, cx) = open_calendar(cx, CalendarViewSelectionMode::None, None);
    tap(cx, day_id("cal", Date::today()));
    assert!(log.borrow().is_empty());
}

#[gpui::test]
fn keyboard_moves_focus_and_switches_views(cx: &mut TestAppContext) {
    let (log, cx) = open_calendar(cx, CalendarViewSelectionMode::Single, None);
    let first = Date::today().first_of_month();
    // A tap focuses the panel at that date.
    tap(cx, day_id("cal", first));
    press(cx, "right");
    press(cx, "down");
    press(cx, "enter");
    assert_eq!(log.borrow().last(), Some(&vec![first.add_days(8)]));
    press(cx, "home");
    press(cx, "space");
    assert_eq!(log.borrow().last(), Some(&vec![first]));
    // Page Down moves a month ahead.
    press(cx, "pagedown");
    press(cx, "enter");
    assert_eq!(log.borrow().last(), Some(&vec![first.add_months(1)]));
    let header = ElementId::from((ElementId::from("cal"), "header"));
    let next_month = first.add_months(1);
    assert_eq!(
        snapshot(cx, header.clone()).label(),
        Some(format!("{} {}", next_month.month_name(), next_month.year()).as_str())
    );
    // Ctrl+Up goes to the year view, then the decade view.
    press(cx, "ctrl-up");
    assert_eq!(
        snapshot(cx, header.clone()).label(),
        Some(next_month.year().to_string().as_str())
    );
    press(cx, "ctrl-up");
    let decade = next_month.year() - next_month.year().rem_euclid(10);
    assert_eq!(
        snapshot(cx, header.clone()).label(),
        Some(format!("{} - {}", decade, decade + 9).as_str())
    );
    // Enter on a year opens the year view; Enter on a month opens the month view.
    press(cx, "enter");
    press(cx, "right");
    press(cx, "enter");
    let month = next_month.add_months(1);
    assert_eq!(
        snapshot(cx, header).label(),
        Some(format!("{} {}", month.month_name(), month.year()).as_str())
    );
}

#[gpui::test]
fn navigation_buttons_change_the_month(cx: &mut TestAppContext) {
    let (_, cx) = open_calendar(cx, CalendarViewSelectionMode::Single, None);
    let next = ElementId::from((ElementId::from("cal"), "next"));
    tap(cx, next);
    let month = Date::today().first_of_month().add_months(1);
    let header = snapshot(cx, ElementId::from((ElementId::from("cal"), "header")));
    assert_eq!(
        header.label(),
        Some(format!("{} {}", month.month_name(), month.year()).as_str())
    );
    // The header button opens the year view.
    let header_id = ElementId::from((ElementId::from("cal"), "header"));
    tap(cx, header_id.clone());
    assert_eq!(
        snapshot(cx, header_id).label(),
        Some(month.year().to_string().as_str())
    );
}

struct PickerHost {
    dates: Rc<RefCell<Vec<Option<Date>>>>,
    times: Rc<RefCell<Vec<Option<Time>>>>,
    calendar: Rc<RefCell<Vec<Option<Date>>>>,
}

impl Render for PickerHost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let dates = self.dates.clone();
        let times = self.times.clone();
        let calendar = self.calendar.clone();
        div()
            .p(px(40.0))
            .flex()
            .flex_col()
            .gap(px(60.0))
            .child(
                DatePicker::new("dp")
                    .header("Pick a date")
                    .on_selected_date_changed(move |date, _, _| dates.borrow_mut().push(date)),
            )
            .child(
                TimePicker::new("tp")
                    .minute_increment(15)
                    .clock_identifier(ClockIdentifier::TwentyFourHour)
                    .on_selected_time_changed(move |time, _, _| times.borrow_mut().push(time)),
            )
            .child(
                CalendarDatePicker::new("cdp")
                    .header("Calendar")
                    .placeholder("Pick a date")
                    .on_date_changed(move |date, _, _| calendar.borrow_mut().push(date)),
            )
    }
}

type PickerLogs = (
    Rc<RefCell<Vec<Option<Date>>>>,
    Rc<RefCell<Vec<Option<Time>>>>,
    Rc<RefCell<Vec<Option<Date>>>>,
);

fn open_pickers(cx: &mut TestAppContext) -> (PickerLogs, &mut VisualTestContext) {
    reduce_motion(cx);
    let logs: PickerLogs = Default::default();
    let view_logs = logs.clone();
    let (_, cx) = support::open(cx, move || PickerHost {
        dates: view_logs.0,
        times: view_logs.1,
        calendar: view_logs.2,
    });
    (logs, cx)
}

fn face(id: &str) -> ElementId {
    ElementId::from((ElementId::from(SharedString::from(id.to_owned())), "face"))
}

#[gpui::test]
fn picker_faces_follow_the_theme_widths(cx: &mut TestAppContext) {
    let (_, cx) = open_pickers(cx);
    let theme = cx.update(|_, cx| gpui_winui_core::theme(cx).clone());
    let face = bounds(cx, face("dp"));
    // `FlyoutButton MinWidth="{StaticResource DatePickerThemeMinWidth}"`.
    assert_eq!(
        face.size.width,
        px(theme.double(keys::DATE_PICKER_THEME_MIN_WIDTH) as f32)
    );
    let time = bounds(cx, self::face("tp"));
    assert_eq!(
        time.size.width,
        px(theme.double(keys::TIME_PICKER_THEME_MIN_WIDTH) as f32)
    );
}

#[gpui::test]
fn date_picker_flyout_keyboard_and_accept(cx: &mut TestAppContext) {
    let ((dates, _, _), cx) = open_pickers(cx);
    let face_bounds = bounds(cx, face("dp"));
    click(cx, face_bounds.center());
    redraw(cx);
    assert_eq!(snapshot(cx, face("dp")).expanded(), Some(true));
    // The month column has focus: Down moves to the next month, Right to the day.
    press(cx, "down");
    press(cx, "right");
    press(cx, "down");
    press(cx, "enter");
    redraw(cx);
    let today = Date::today();
    // The month column loops within the year; the day column within the month.
    let month = today.month() % 12 + 1;
    let length = days_in_month(today.year(), month);
    let expected = Date::clamped(today.year(), month, today.day().min(length) % length + 1);
    assert_eq!(&*dates.borrow(), &[Some(expected)]);
    assert_eq!(snapshot(cx, face("dp")).expanded(), Some(false));
}

#[gpui::test]
fn date_picker_dismiss_keeps_the_value(cx: &mut TestAppContext) {
    let ((dates, _, _), cx) = open_pickers(cx);
    tap(cx, face("dp"));
    redraw(cx);
    press(cx, "down");
    let dismiss = ElementId::from((ElementId::from("dp"), "dismiss"));
    let dismiss = find(cx, dismiss).map(|button| button.bounds());
    let dismiss = dismiss.expect("dismiss button");
    cx.simulate_click(dismiss.center(), Modifiers::none());
    redraw(cx);
    assert!(dates.borrow().is_empty());
}

#[gpui::test]
fn time_picker_minute_increment(cx: &mut TestAppContext) {
    let ((_, times, _), cx) = open_pickers(cx);
    tap(cx, face("tp"));
    redraw(cx);
    // Hour column: Home goes to 0; the minute column steps by 15.
    press(cx, "home");
    press(cx, "right");
    press(cx, "home");
    press(cx, "down");
    press(cx, "down");
    press(cx, "enter");
    assert_eq!(&*times.borrow(), &[Time::new(0, 30)]);
}

#[gpui::test]
fn calendar_date_picker_picks_and_closes(cx: &mut TestAppContext) {
    let ((_, _, picked), cx) = open_pickers(cx);
    tap(cx, face("cdp"));
    redraw(cx);
    let first = Date::today().first_of_month();
    let day = day_id("cdp-calendar", first);
    let day_bounds = bounds(cx, day.clone());
    // The flyout opens below the picker.
    assert!(day_bounds.top() > bounds(cx, face("cdp")).bottom());
    click(cx, day_bounds.center());
    redraw(cx);
    assert_eq!(&*picked.borrow(), &[Some(first)]);
    assert!(find(cx, day).is_none());
}

/// Enter on the Dismiss button dismisses; it does not accept the picked date.
#[gpui::test]
fn enter_on_the_dismiss_button_keeps_the_value(cx: &mut TestAppContext) {
    let ((dates, _, _), cx) = open_pickers(cx);
    tap(cx, face("dp"));
    redraw(cx);
    press(cx, "down");
    let dismiss = ElementId::from((ElementId::from("dp"), "dismiss"));
    for _ in 0..8 {
        if snapshot(cx, dismiss.clone()).focused() == Some(true) {
            break;
        }
        press(cx, "tab");
    }
    assert_eq!(snapshot(cx, dismiss).focused(), Some(true));
    press(cx, "enter");
    redraw(cx);
    assert!(dates.borrow().is_empty());
    assert_eq!(snapshot(cx, face("dp")).expanded(), Some(false));
}

struct SetPickers;

impl Render for SetPickers {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let date = Date::clamped(2026, 7, 4);
        div()
            .child(DatePicker::new("dp").selected_date(Some(date)))
            .child(TimePicker::new("tp").selected_time(Time::new(9, 5)))
            .child(CalendarDatePicker::new("cdp").date(Some(date)))
            .child(DatePicker::new("empty"))
    }
}

/// The automation peers of the pickers report the selected date or time.
#[gpui::test]
fn picker_faces_report_their_value(cx: &mut TestAppContext) {
    reduce_motion(cx);
    let (_, cx) = support::open(cx, || SetPickers);
    let value = |cx: &mut VisualTestContext, id: &str| {
        snapshot(cx, face(id))
            .value()
            .unwrap_or_default()
            .to_owned()
    };
    let date = value(cx, "dp");
    assert!(date.contains("July") && date.contains("2026"), "{date}");
    let time = value(cx, "tp");
    assert!(time.contains('9') && time.contains("05"), "{time}");
    assert!(value(cx, "cdp").contains("2026"));
    assert_eq!(value(cx, "empty"), "");
}

/// `CalendarViewDayItemAutomationPeer` says which day is today, and a horizontal wheel
/// does not scroll the months.
#[gpui::test]
fn today_is_named_and_a_horizontal_wheel_is_ignored(cx: &mut TestAppContext) {
    let (_, cx) = open_calendar(cx, CalendarViewSelectionMode::Single, None);
    let today = Date::today();
    let day = snapshot(cx, day_id("cal", today));
    assert!(day.label().is_some_and(|label| label.ends_with("today")));
    let header = ElementId::from((ElementId::from("cal"), "header"));
    let month = snapshot(cx, header.clone()).label().map(str::to_owned);
    cx.simulate_event(gpui::ScrollEvent {
        position: day.bounds().center(),
        delta: gpui::ScrollDelta::Pixels(gpui::point(px(-500.0), px(0.0))),
        ..Default::default()
    });
    redraw(cx);
    redraw(cx);
    assert_eq!(snapshot(cx, header).label().map(str::to_owned), month);
}
