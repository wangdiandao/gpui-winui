//! Headless UI integration tests for `date_time`, `color_picker`, `rich_text`, and `window_chrome`.

use std::{cell::RefCell, rc::Rc};

use gpui::{
    AppContext as _, Context, ElementId, IntoElement, ParentElement as _, Render, Role, Styled,
    TestAppContext, Window, WindowBackgroundAppearance, WindowDecorations, WindowOptions, div,
    point, px,
};
use gpui_winui_extras::{
    CaptionButtonAction, CaptionButtons, ColorPicker, MarkdownView, RichParagraph, RichSpan,
    RichTextBlock, TitleBar, TitleBarHeight,
    color_picker::{argb_to_hsv, format_hex, hsv_to_argb, parse_hex},
    date_time::{
        CalendarDatePicker, CalendarSelectionMode, CalendarView, ClockIdentifier, Date, DatePicker,
        Time, TimePicker, Weekday,
    },
    rich_text::winui_markdown_style,
    title_bar_window_options,
};
use gpui_winui_foundation::{
    Argb, ColorRole, Direction, MaterialBackdrop, ThemeMode, TypeRole, WinUiRoot, WinUiTheme,
    resolve_color_role, set_winui_theme,
    test::{TestQueryExt as _, TestWindowExt as _},
};
use gpui_winui_icons::IconName;

fn eid(a: &'static str, b: &'static str) -> ElementId {
    (ElementId::from(a), b).into()
}

fn eid3(a: &'static str, b: &'static str, c: &'static str) -> ElementId {
    (eid(a, b), c).into()
}

// ---------------------------------------------------------------------------
// 1. CalendarView: Single & Multiple selection, Blackout dates, Month/Year/Decade zoom
// ---------------------------------------------------------------------------

struct CalendarHarness {
    mode: CalendarSelectionMode,
    selected: Vec<Date>,
    last_single: Option<Date>,
}

impl Render for CalendarHarness {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().p(px(16.0)).child(
            CalendarView::new("test-cal")
                .selection_mode(self.mode)
                .selected_dates(self.selected.clone())
                .display_date(Date::constant(2026, 4, 15))
                .today(Date::constant(2026, 4, 10))
                .is_date_blackout(|d| matches!(d.weekday(), Weekday::Saturday | Weekday::Sunday))
                .accessibility_label("Test Calendar")
                .accessibility_id("test.cal")
                .on_select(cx.listener(|this, date: &Date, _, cx| {
                    this.last_single = Some(*date);
                    cx.notify();
                }))
                .on_selected_dates_change(cx.listener(|this, dates: &[Date], _, cx| {
                    this.selected = dates.to_vec();
                    cx.notify();
                })),
        )
    }
}

#[gpui::test]
fn calendar_view_zoom_selection_and_blackout(cx: &mut TestAppContext) {
    cx.update(|cx| WinUiRoot::init(WinUiTheme::light(), cx));

    let harness_entity = Rc::new(RefCell::new(None));
    let capture = harness_entity.clone();
    let window = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, move |_w, cx| {
                let entity = cx.new(|_| CalendarHarness {
                    mode: CalendarSelectionMode::Multiple,
                    selected: vec![Date::constant(2026, 4, 15)],
                    last_single: None,
                });
                *capture.borrow_mut() = Some(entity.clone());
                entity
            })
        })
        .expect("open calendar window");

    let entity = harness_entity.borrow().clone().unwrap();

    cx.update_window(window.into(), |_, window, cx| {
        window.render_frame(cx);

        // Click weekday April 16, 2026 (Thursday) -> adds to multiple selection and exposes Toggle state.
        window.click(eid("test-cal", "day-2026-04-16"), cx);
        assert_eq!(
            entity.read(cx).last_single,
            Some(Date::constant(2026, 4, 16))
        );
        assert_eq!(
            entity.read(cx).selected,
            vec![Date::constant(2026, 4, 15), Date::constant(2026, 4, 16)]
        );
        assert_eq!(
            window.find(eid("test-cal", "day-2026-04-16")).checked(),
            Some(true)
        );

        // Weekend April 18, 2026 (Saturday) is blacked out -> disabled in a11y & unclickable.
        let sat = window.find(eid("test-cal", "day-2026-04-18"));
        assert_eq!(
            sat.disabled(),
            Some(true),
            "Blackout Saturday must report disabled"
        );
        window.click(eid("test-cal", "day-2026-04-18"), cx);
        assert_eq!(
            entity.read(cx).last_single,
            Some(Date::constant(2026, 4, 16)),
            "Blackout date must not trigger on_select"
        );

        // Zoom Month -> Year -> Decade -> pick 2027 -> pick August -> Month view shows August 2027.
        window.click(eid("test-cal", "header-zoom"), cx);
        assert!(window.try_find(eid("test-cal", "month-8")).is_some());

        window.click(eid("test-cal", "header-zoom"), cx);
        assert!(window.try_find(eid("test-cal", "year-2027")).is_some());

        window.click(eid("test-cal", "year-2027"), cx);
        assert!(window.try_find(eid("test-cal", "month-8")).is_some());

        window.click(eid("test-cal", "month-8"), cx);
        assert!(window.try_find(eid("test-cal", "day-2027-08-12")).is_some());
    })
    .expect("calendar assertions");
}

// ---------------------------------------------------------------------------
// 2. CalendarDatePicker: trigger -> anchored CalendarView flyout -> select -> closes
// ---------------------------------------------------------------------------

struct CalendarDatePickerHarness {
    date: Option<Date>,
}

impl Render for CalendarDatePickerHarness {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().p(px(24.0)).child(
            CalendarDatePicker::new("test-cdp")
                .header("Trip Date")
                .placeholder("Select trip date")
                .date(self.date)
                .today(Date::constant(2026, 5, 1))
                .accessibility_label("Trip Date Picker")
                .accessibility_id("test.cdp")
                .on_change(cx.listener(|this, date: &Date, _, cx| {
                    this.date = Some(*date);
                    cx.notify();
                })),
        )
    }
}

#[gpui::test]
fn calendar_date_picker_opens_flyout_and_selects_date(cx: &mut TestAppContext) {
    cx.update(|cx| WinUiRoot::init(WinUiTheme::light(), cx));

    let slot = Rc::new(RefCell::new(None));
    let capture = slot.clone();
    let window = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, move |_w, cx| {
                let entity = cx.new(|_| CalendarDatePickerHarness {
                    date: Some(Date::constant(2026, 5, 10)),
                });
                *capture.borrow_mut() = Some(entity.clone());
                entity
            })
        })
        .expect("open cdp window");

    let entity = slot.borrow().clone().unwrap();

    cx.update_window(window.into(), |_, window, cx| {
        window.render_frame(cx);
        let trigger = window.find("test-cdp");
        assert_eq!(trigger.role(), Some(Role::ComboBox));
        assert_eq!(trigger.expanded(), Some(false));

        // Click trigger to open flyout.
        window.click("test-cdp", cx);
        assert_eq!(window.find("test-cdp").expanded(), Some(true));

        // Pick May 22, 2026 in anchored CalendarView.
        window.click(eid3("test-cdp", "calendar", "day-2026-05-22"), cx);
        assert_eq!(entity.read(cx).date, Some(Date::constant(2026, 5, 22)));
        assert_eq!(window.find("test-cdp").expanded(), Some(false));
    })
    .expect("cdp assertions");
}

// ---------------------------------------------------------------------------
// 3. DatePicker: 3-column looping selector flyout with Accept / Dismiss
// ---------------------------------------------------------------------------

struct DatePickerHarness {
    date: Option<Date>,
    commits: usize,
}

impl Render for DatePickerHarness {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().p(px(24.0)).child(
            DatePicker::new("test-dp")
                .header("Launch Date")
                .date(self.date)
                .min_year(2020)
                .max_year(2030)
                .accessibility_label("Launch Date Picker")
                .accessibility_id("test.dp")
                .on_change(cx.listener(|this, date: &Date, _, cx| {
                    this.date = Some(*date);
                    this.commits += 1;
                    cx.notify();
                })),
        )
    }
}

#[gpui::test]
fn date_picker_looping_columns_accept_and_dismiss(cx: &mut TestAppContext) {
    cx.update(|cx| WinUiRoot::init(WinUiTheme::light(), cx));

    let slot = Rc::new(RefCell::new(None));
    let capture = slot.clone();
    let window = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, move |_w, cx| {
                let entity = cx.new(|_| DatePickerHarness {
                    date: Some(Date::constant(2026, 6, 10)),
                    commits: 0,
                });
                *capture.borrow_mut() = Some(entity.clone());
                entity
            })
        })
        .expect("open dp window");

    let entity = slot.borrow().clone().unwrap();

    cx.update_window(window.into(), |_, window, cx| {
        window.render_frame(cx);

        // Open flyout, step Month +1 (July), Day +1 (11), click Accept.
        window.click("test-dp", cx);
        window.click(eid3("test-dp", "col-month", "down"), cx);
        window.click(eid3("test-dp", "col-day", "down"), cx);
        window.click(eid3("test-dp", "actions", "accept"), cx);

        assert_eq!(entity.read(cx).date, Some(Date::constant(2026, 7, 11)));
        assert_eq!(entity.read(cx).commits, 1);

        // Re-open, step Year +1, click Dismiss -> no commit.
        window.click("test-dp", cx);
        window.click(eid3("test-dp", "col-year", "down"), cx);
        window.click(eid3("test-dp", "actions", "dismiss"), cx);

        assert_eq!(entity.read(cx).date, Some(Date::constant(2026, 7, 11)));
        assert_eq!(entity.read(cx).commits, 1);
    })
    .expect("dp assertions");
}

// ---------------------------------------------------------------------------
// 4. TimePicker: 12-hour & 24-hour clocks + minute_increment
// ---------------------------------------------------------------------------

struct TimePickerHarness {
    time_12h: Option<Time>,
    time_24h: Option<Time>,
}

impl Render for TimePickerHarness {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .p(px(24.0))
            .flex()
            .flex_col()
            .gap(px(16.0))
            .child(
                TimePicker::new("test-tp-12")
                    .header("12h Meeting")
                    .clock_identifier(ClockIdentifier::TwelveHour)
                    .minute_increment(15)
                    .time(self.time_12h)
                    .accessibility_label("12h Time Picker")
                    .accessibility_id("test.tp12")
                    .on_change(cx.listener(|this, t: &Time, _, cx| {
                        this.time_12h = Some(*t);
                        cx.notify();
                    })),
            )
            .child(
                TimePicker::new("test-tp-24")
                    .header("24h Window")
                    .clock_identifier(ClockIdentifier::TwentyFourHour)
                    .minute_increment(5)
                    .time(self.time_24h)
                    .accessibility_label("24h Time Picker")
                    .accessibility_id("test.tp24")
                    .on_change(cx.listener(|this, t: &Time, _, cx| {
                        this.time_24h = Some(*t);
                        cx.notify();
                    })),
            )
    }
}

#[gpui::test]
fn time_picker_12h_and_24h_with_minute_increment(cx: &mut TestAppContext) {
    cx.update(|cx| WinUiRoot::init(WinUiTheme::light(), cx));

    let slot = Rc::new(RefCell::new(None));
    let capture = slot.clone();
    let window = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, move |_w, cx| {
                let entity = cx.new(|_| TimePickerHarness {
                    time_12h: Some(Time::constant(14, 30, 0, 0)), // 2:30 PM
                    time_24h: Some(Time::constant(9, 15, 0, 0)),  // 09:15
                });
                *capture.borrow_mut() = Some(entity.clone());
                entity
            })
        })
        .expect("open tp window");

    let entity = slot.borrow().clone().unwrap();

    cx.update_window(window.into(), |_, window, cx| {
        window.render_frame(cx);

        // 12h: 2:30 PM -> hour +1 (3), minute +15 (45), toggle AM/PM (AM) -> 03:45.
        window.click("test-tp-12", cx);
        window.click(eid3("test-tp-12", "col-hour", "down"), cx);
        window.click(eid3("test-tp-12", "col-minute", "down"), cx);
        window.click(eid3("test-tp-12", "col-period", "down"), cx);
        window.click(eid3("test-tp-12", "actions", "accept"), cx);
        assert_eq!(entity.read(cx).time_12h, Some(Time::constant(3, 45, 0, 0)));

        // 24h: 09:15 -> minute +5 (20) -> 09:20, and no AM/PM column exists.
        window.click("test-tp-24", cx);
        assert!(
            window
                .try_find(eid3("test-tp-24", "col-period", "down"))
                .is_none()
        );
        window.click(eid3("test-tp-24", "col-minute", "down"), cx);
        window.click(eid3("test-tp-24", "actions", "accept"), cx);
        assert_eq!(entity.read(cx).time_24h, Some(Time::constant(9, 20, 0, 0)));
    })
    .expect("tp assertions");
}

// ---------------------------------------------------------------------------
// 5. ColorPicker: HSV math, spectrum click, Hue/Alpha sliders, RGB/HSV toggle, disabled
// ---------------------------------------------------------------------------

struct ColorPickerHarness {
    color: Argb,
    changes: usize,
    disabled: bool,
}

impl Render for ColorPickerHarness {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().p(px(16.0)).child(
            ColorPicker::new("test-cp")
                .color(self.color)
                .is_alpha_enabled(true)
                .disabled(self.disabled)
                .accessibility_label("Test ColorPicker")
                .accessibility_id("test.cp")
                .on_change(cx.listener(|this, argb: &Argb, _, cx| {
                    this.color = *argb;
                    this.changes += 1;
                    cx.notify();
                })),
        )
    }
}

#[test]
fn color_math_roundtrips_and_hex_parsing() {
    let win_blue = Argb::from_rgba(0x00, 0x78, 0xD4, 0xCC);
    let hsv = argb_to_hsv(win_blue);
    let rebuilt = hsv_to_argb(hsv, 0xCC);
    assert!((i16::from(rebuilt.red()) - i16::from(win_blue.red())).abs() <= 1);
    assert!((i16::from(rebuilt.green()) - i16::from(win_blue.green())).abs() <= 1);
    assert!((i16::from(rebuilt.blue()) - i16::from(win_blue.blue())).abs() <= 1);
    assert_eq!(rebuilt.alpha(), 0xCC);

    assert_eq!(format_hex(win_blue, false), "#0078D4");
    assert_eq!(format_hex(win_blue, true), "#CC0078D4");
    assert_eq!(
        parse_hex("#0078D4", 255, false),
        Some(Argb::from_rgb(0x00, 0x78, 0xD4))
    );
    assert_eq!(parse_hex("#CC0078D4", 255, true), Some(win_blue));
    assert_eq!(
        parse_hex("#F0A", 255, false),
        Some(Argb::from_rgb(0xFF, 0x00, 0xAA))
    );
    assert_eq!(parse_hex("not-hex", 255, false), None);
}

#[gpui::test]
fn color_picker_spectrum_sliders_and_modes(cx: &mut TestAppContext) {
    cx.update(|cx| WinUiRoot::init(WinUiTheme::light(), cx));

    let slot = Rc::new(RefCell::new(None));
    let capture = slot.clone();
    let window = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, move |_w, cx| {
                let entity = cx.new(|_| ColorPickerHarness {
                    color: Argb::from_rgba(0x00, 0x78, 0xD4, 0xFF),
                    changes: 0,
                    disabled: false,
                });
                *capture.borrow_mut() = Some(entity.clone());
                entity
            })
        })
        .expect("open cp window");

    let entity = slot.borrow().clone().unwrap();

    cx.update_window(window.into(), |_, window, cx| {
        window.render_frame(cx);

        // Click top-left corner of spectrum -> near white (low saturation, high value).
        window.click_at(eid("test-cp", "spectrum"), point(px(4.0), px(4.0)), cx);
        assert!(entity.read(cx).changes >= 1);
        let near_white = entity.read(cx).color;
        assert!(near_white.red() > 220 && near_white.green() > 220 && near_white.blue() > 220);

        // Click mid-left of alpha slider -> reduces alpha below 200.
        window.click_at(
            eid("test-cp", "alpha-slider"),
            point(px(30.0), px(10.0)),
            cx,
        );
        assert!(entity.read(cx).color.alpha() < 200);

        // Switch to HSV channel mode (Role::Tab + aria_selected for SelectionItemPattern).
        window.click(eid("test-cp", "mode-hsv"), cx);
        let hsv_tab = window.find(eid("test-cp", "mode-hsv"));
        assert_eq!(hsv_tab.role(), Some(Role::Tab));
        assert_eq!(hsv_tab.selected(), Some(true));

        // Disabled picker reports disabled state in UIA snapshot.
        entity.update(cx, |h, cx| {
            h.disabled = true;
            cx.notify();
        });
        window.render_frame(cx);
        assert_eq!(
            window.find(eid("test-cp", "hue-slider")).disabled(),
            Some(true)
        );
    })
    .expect("cp assertions");
}

// ---------------------------------------------------------------------------
// 6. RichTextBlock & MarkdownView: rendering across themes + style tokens
// ---------------------------------------------------------------------------

struct RichTextHarness;

impl Render for RichTextHarness {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .p(px(16.0))
            .flex()
            .flex_col()
            .gap(px(16.0))
            .child(
                RichTextBlock::new("test-rtb")
                    .accessibility_label("Test RichTextBlock")
                    .accessibility_id("test.rtb")
                    .paragraph(RichParagraph::heading(TypeRole::Subtitle, "Rich Heading"))
                    .paragraph(
                        RichParagraph::new()
                            .span(RichSpan::new("Hello "))
                            .span(RichSpan::bold("Fluent"))
                            .span(RichSpan::new(" "))
                            .span(RichSpan::code("WinUI")),
                    ),
            )
            .child(
                MarkdownView::new(
                    "test-md",
                    "# Markdown Title\n\nVisit [Microsoft](https://learn.microsoft.com).\n\n> Quoted note",
                )
                .accessibility_label("Test MarkdownView")
                .accessibility_id("test.md"),
            )
    }
}

#[gpui::test]
fn rich_text_block_and_markdown_view_render_across_themes(cx: &mut TestAppContext) {
    cx.update(|cx| WinUiRoot::init(WinUiTheme::light(), cx));

    let window = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, |_w, cx| {
                cx.new(|_| RichTextHarness)
            })
        })
        .expect("open rich text window");

    cx.update_window(window.into(), |_, window, cx| {
        window.render_frame(cx);

        let rtb = window.find("test-rtb");
        assert_eq!(rtb.role(), Some(Role::Group));
        assert!(rtb.bounds().size.height > px(0.0));
        let rtb_val = rtb.value().unwrap_or_default();
        assert!(rtb_val.contains("Rich Heading"));
        assert!(rtb_val.contains("Hello Fluent WinUI"));

        assert_eq!(window.find("test-md").role(), Some(Role::Group));
        let md_text: String = window
            .texts()
            .into_iter()
            .map(|t| t.text().to_owned())
            .collect::<Vec<_>>()
            .join(" ");
        assert!(md_text.contains("Markdown Title"));
        assert!(md_text.contains("Quoted note"));

        // Verify MarkdownView style maps AccentTextFillPrimary onto links.
        let dark = WinUiTheme::dark();
        let style = winui_markdown_style(&dark, false, cx);
        assert_eq!(
            style.link(),
            resolve_color_role(ColorRole::AccentTextFillPrimary, &dark)
        );

        // Switch to Dark + RTL + HighContrast and re-render cleanly.
        set_winui_theme(WinUiTheme::dark().direction(Direction::Rtl), cx);
        window.render_frame(cx);
        set_winui_theme(WinUiTheme::high_contrast(), cx);
        window.render_frame(cx);
        assert_eq!(
            gpui_winui_foundation::current_winui_theme(window, cx).mode(),
            ThemeMode::HighContrast
        );
    })
    .expect("rich text assertions");
}

// ---------------------------------------------------------------------------
// 7. TitleBar, CaptionButtons, and title_bar_window_options
// ---------------------------------------------------------------------------

struct ChromeHarness {
    back_clicks: usize,
    actions: Vec<CaptionButtonAction>,
    maximized: bool,
}

impl Render for ChromeHarness {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(
                TitleBar::new("tb-std")
                    .height(TitleBarHeight::Standard)
                    .show_back_button(true)
                    .back_accessibility_label("Std Back")
                    .back_accessibility_id("test.tb.back")
                    .on_back(cx.listener(|this, _, _, cx| {
                        this.back_clicks += 1;
                        cx.notify();
                    }))
                    .icon(IconName::Home)
                    .title("Fluent App")
                    .subtitle("Beta")
                    .drag_region(false)
                    .show_caption_buttons(true)
                    .preview_caption_buttons(true)
                    .maximized(self.maximized)
                    .caption_accessibility_label("Std")
                    .caption_accessibility_id("test.tb.caption")
                    .on_caption_action(cx.listener(|this, action: &CaptionButtonAction, _, cx| {
                        if matches!(
                            *action,
                            CaptionButtonAction::Maximize | CaptionButtonAction::Restore
                        ) {
                            this.maximized = !this.maximized;
                        }
                        this.actions.push(*action);
                        cx.notify();
                    }))
                    .accessibility_label("Standard TitleBar")
                    .accessibility_id("test.tb.std"),
            )
            .child(
                TitleBar::new("tb-compact")
                    .compact()
                    .title("Compact Window")
                    .drag_region(false)
                    .show_caption_buttons(true)
                    .preview_caption_buttons(true)
                    .accessibility_label("Compact TitleBar")
                    .accessibility_id("test.tb.compact"),
            )
            .child(
                CaptionButtons::new("cb-disabled")
                    .disabled(true)
                    .preview_mode(true)
                    .accessibility_label("Disabled")
                    .accessibility_id("test.cb.disabled"),
            )
    }
}

#[test]
fn title_bar_window_options_sets_transparent_titlebar_and_backdrop() {
    let mica = title_bar_window_options(
        Some("WinUI Demo"),
        MaterialBackdrop::Mica,
        WindowOptions::default(),
    );
    let tb = mica.titlebar.expect("titlebar options populated");
    assert!(tb.appears_transparent);
    assert_eq!(tb.title.as_deref(), Some("WinUI Demo"));
    assert!(tb.traffic_light_position.is_some());
    assert_eq!(
        mica.window_background,
        WindowBackgroundAppearance::MicaBackdrop
    );
    assert_eq!(mica.window_decorations, Some(WindowDecorations::Client));

    let mica_alt = title_bar_window_options(
        None::<&str>,
        MaterialBackdrop::MicaAlt,
        WindowOptions::default(),
    );
    assert_eq!(
        mica_alt.window_background,
        WindowBackgroundAppearance::MicaAltBackdrop
    );

    let solid = title_bar_window_options(
        None::<&str>,
        MaterialBackdrop::Solid,
        WindowOptions::default(),
    );
    assert_eq!(solid.window_background, WindowBackgroundAppearance::Opaque);
}

#[gpui::test]
fn title_bar_heights_back_button_and_caption_actions(cx: &mut TestAppContext) {
    cx.update(|cx| WinUiRoot::init(WinUiTheme::light(), cx));

    let slot = Rc::new(RefCell::new(None));
    let capture = slot.clone();
    let window = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, move |_w, cx| {
                let entity = cx.new(|_| ChromeHarness {
                    back_clicks: 0,
                    actions: Vec::new(),
                    maximized: false,
                });
                *capture.borrow_mut() = Some(entity.clone());
                entity
            })
        })
        .expect("open chrome window");

    let entity = slot.borrow().clone().unwrap();

    cx.update_window(window.into(), |_, window, cx| {
        window.render_frame(cx);

        // Standard TitleBar is 48 epx tall; Compact TitleBar is 32 epx tall.
        assert_eq!(window.find("tb-std").bounds().size.height, px(48.0));
        assert_eq!(window.find("tb-compact").bounds().size.height, px(32.0));

        // Back button click.
        window.click(eid("tb-std", "back"), cx);
        assert_eq!(entity.read(cx).back_clicks, 1);

        // Caption button clicks: Minimize -> Maximize -> Restore -> Close.
        window.click(eid3("tb-std", "caption-buttons", "minimize"), cx);
        window.click(eid3("tb-std", "caption-buttons", "maximize"), cx);
        window.click(eid3("tb-std", "caption-buttons", "maximize"), cx);
        window.click(eid3("tb-std", "caption-buttons", "close"), cx);

        assert_eq!(
            entity.read(cx).actions,
            vec![
                CaptionButtonAction::Minimize,
                CaptionButtonAction::Maximize,
                CaptionButtonAction::Restore,
                CaptionButtonAction::Close,
            ]
        );

        // Disabled CaptionButtons report disabled in UIA snapshot.
        assert_eq!(
            window.find(eid("cb-disabled", "close")).disabled(),
            Some(true)
        );
    })
    .expect("chrome assertions");
}
