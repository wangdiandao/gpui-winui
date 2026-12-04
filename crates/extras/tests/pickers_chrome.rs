//! Headless UI integration tests for `date_time`, `color_picker`, `rich_text`, and `window_chrome`.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use gpui::{
    AppContext as _, Context, ElementId, FocusHandle, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, Role, StatefulInteractiveElement as _, Styled, TestAppContext,
    Window, WindowBackgroundAppearance, WindowDecorations, WindowOptions, div, point, px,
};
use gpui_base::TestSupportExt as _;
use gpui_winui_extras::{
    AppBarButton, AppBarElementContainer, CaptionButtonAction, CaptionButtons, ColorPicker,
    ColorSpectrumShape, CommandBar, CommandBarButtonItem, CommandBarItem, DefaultLabelPosition,
    MarkdownView, RichParagraph, RichSpan, RichTextBlock, StandardUICommand, StandardUICommandKind,
    TitleBar, TitleBarHeight, XamlUICommand,
    color_picker::{argb_to_hsv, format_hex, hsv_to_argb, parse_hex},
    date_time::{
        CalendarDatePicker, CalendarSelectionMode, CalendarView, ClockIdentifier, Date, DatePicker,
        Time, TimePicker, Weekday,
    },
    rich_text::winui_markdown_style,
    title_bar_window_options,
};
use gpui_winui_foundation::{
    Argb, ColorRole, Direction, MaterialBackdrop, ThemeMode, TypeRole, WinUiRoot, WinUiStrings,
    WinUiTheme, resolve_color_role, set_winui_strings, set_winui_theme,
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

        // Click weekday April 16, 2026 (Thursday) -> adds to multiple selection and exposes SelectionItem state.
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
            window.find(eid("test-cal", "day-2026-04-16")).selected(),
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

        // 12h: 2:30 PM -> hour +1 (3), minute +15 (45), step AM/PM up (PM -> AM) -> 03:45.
        window.click("test-tp-12", cx);
        window.click(eid3("test-tp-12", "col-hour", "down"), cx);
        window.click(eid3("test-tp-12", "col-minute", "down"), cx);
        window.click(eid3("test-tp-12", "col-period", "up"), cx);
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

// ---------------------------------------------------------------------------
// 8. StandardUICommand & XamlUICommand: all 19 kinds, localization, can_execute, binding
// ---------------------------------------------------------------------------

struct CommandBindingHarness {
    can_save: bool,
    save_runs: Rc<Cell<usize>>,
    custom_runs: Rc<Cell<usize>>,
}

impl Render for CommandBindingHarness {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let can_save = self.can_save;
        let save_runs = self.save_runs.clone();
        let save_cmd = StandardUICommand::new(StandardUICommandKind::Save)
            .can_execute(can_save)
            .on_execute(move |_, _, _| {
                save_runs.set(save_runs.get() + 1);
            });

        let custom_runs = self.custom_runs.clone();
        let custom_cmd = XamlUICommand::new("Export PDF")
            .icon(IconName::Print)
            .description("Exports document to PDF")
            .keyboard_accelerator("Ctrl+E")
            .can_execute_fn(move |_| can_save)
            .on_execute(move |_, _, _| {
                custom_runs.set(custom_runs.get() + 1);
            });

        div()
            .size_full()
            .p(px(16.0))
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(AppBarButton::from_standard_command(
                "abb-std-save",
                save_cmd.clone(),
            ))
            .child(AppBarButton::from_command(
                "abb-xaml-export",
                custom_cmd.clone(),
            ))
            .child(
                CommandBar::new("cmd-bar-bound")
                    .primary_command(CommandBarItem::standard_command("cb-save", save_cmd))
                    .primary_command(CommandBarItem::command("cb-export", custom_cmd)),
            )
    }
}

#[test]
fn standard_ui_command_covers_all_19_kinds_with_icons_and_strings() {
    assert_eq!(StandardUICommandKind::ALL.len(), 19);
    let strings = WinUiStrings {
        save: "Guardar".into(),
        print: "Imprimir".into(),
        ..WinUiStrings::default()
    };

    for &kind in StandardUICommandKind::ALL {
        let lbl = kind.default_label(&strings);
        assert!(!lbl.is_empty(), "empty label for {kind:?}");
        // Verify SVG icon resolves for every StandardUICommandKind.
        assert!(!kind.default_icon().svg_bytes(false).is_empty());
    }

    assert_eq!(
        StandardUICommandKind::Save.default_label(&strings).as_ref(),
        "Guardar"
    );
    assert_eq!(
        StandardUICommandKind::Print
            .default_label(&strings)
            .as_ref(),
        "Imprimir"
    );
    assert_eq!(StandardUICommandKind::Print.default_icon(), IconName::Print);
    assert_eq!(StandardUICommandKind::Stop.default_icon(), IconName::Stop);
    assert_eq!(
        StandardUICommandKind::SelectAll.default_icon(),
        IconName::SelectAll
    );
    assert_eq!(
        StandardUICommandKind::Copy.default_keyboard_accelerator(),
        Some("Ctrl+C")
    );
    assert_eq!(
        StandardUICommandKind::Refresh.default_keyboard_accelerator(),
        Some("F5")
    );
}

#[gpui::test]
fn xaml_and_standard_ui_commands_bind_to_app_bar_and_command_bar(cx: &mut TestAppContext) {
    cx.update(|cx| {
        WinUiRoot::init(WinUiTheme::light(), cx);
        let localized = WinUiStrings {
            save: "Guardar".into(),
            ..WinUiStrings::default()
        };
        set_winui_strings(localized, cx);
    });

    let save_runs = Rc::new(Cell::new(0usize));
    let custom_runs = Rc::new(Cell::new(0usize));
    let slot = Rc::new(RefCell::new(None));
    let capture = slot.clone();
    let sr = save_runs.clone();
    let cr = custom_runs.clone();

    let window = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, move |_w, cx| {
                let entity = cx.new(|_| CommandBindingHarness {
                    can_save: false,
                    save_runs: sr.clone(),
                    custom_runs: cr.clone(),
                });
                *capture.borrow_mut() = Some(entity.clone());
                entity
            })
        })
        .expect("open command window");

    let entity = slot.borrow().clone().unwrap();

    cx.update_window(window.into(), |_, window, cx| {
        window.render_frame(cx);

        // Localized WinUiStrings label ("Guardar") propagates to StandardUICommand.
        let std_btn = window.find("abb-std-save");
        assert_eq!(std_btn.label(), Some("Guardar"));
        assert_eq!(std_btn.disabled(), Some(true));
        assert_eq!(window.find("abb-xaml-export").disabled(), Some(true));
        assert_eq!(
            window
                .find(ElementId::Name("cmd-bar-bound-btn-cb-save".into()))
                .disabled(),
            Some(true)
        );

        // Disabled commands do not execute on click.
        window.click("abb-std-save", cx);
        window.click("abb-xaml-export", cx);
        assert_eq!(save_runs.get(), 0);
        assert_eq!(custom_runs.get(), 0);

        // Enable commands and invoke via both AppBarButton and CommandBar.
        entity.update(cx, |h, cx| {
            h.can_save = true;
            cx.notify();
        });
        window.render_frame(cx);

        assert_ne!(window.find("abb-std-save").disabled(), Some(true));
        window.click("abb-std-save", cx);
        window.click("abb-xaml-export", cx);
        window.click(ElementId::Name("cmd-bar-bound-btn-cb-save".into()), cx);
        window.click(ElementId::Name("cmd-bar-bound-btn-cb-export".into()), cx);

        assert_eq!(save_runs.get(), 2);
        assert_eq!(custom_runs.get(), 2);
    })
    .expect("command binding assertions");
}

// ---------------------------------------------------------------------------
// 9. CommandBar: AppBarElementContainer, responsive width overflow, and is_open
// ---------------------------------------------------------------------------

struct CommandBarResponsiveHarness {
    bar_width: f32,
    is_open: bool,
    open_changes: Vec<bool>,
    custom_clicks: usize,
    overflow_clicks: usize,
    secondary_clicks: usize,
}

impl Render for CommandBarResponsiveHarness {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let custom_click = cx.listener(|this, _, _, cx| {
            this.custom_clicks += 1;
            cx.notify();
        });

        let custom_control = AppBarElementContainer::new(
            "custom-badge-host",
            div()
                .id("custom-badge-btn")
                .test_support()
                .role(Role::Button)
                .aria_label("Custom Status Chip")
                .px(px(8.0))
                .h(px(28.0))
                .flex()
                .items_center()
                .cursor_pointer()
                .on_click(custom_click)
                .child("LIVE"),
        )
        .min_width(px(64.0));

        div().size_full().p(px(12.0)).child(
            div().w(px(self.bar_width)).child(
                CommandBar::new("dyn-cb")
                    .default_label_position(DefaultLabelPosition::Collapsed)
                    .is_open(self.is_open)
                    .on_is_open_change(cx.listener(|this, &open: &bool, _, cx| {
                        this.is_open = open;
                        this.open_changes.push(open);
                        cx.notify();
                    }))
                    .primary_command(CommandBarItem::element(custom_control))
                    .primary_command(CommandBarItem::Button(
                        CommandBarButtonItem::new("p1", "Alpha").icon(IconName::Add),
                    ))
                    .primary_command(CommandBarItem::Button(
                        CommandBarButtonItem::new("p2", "Beta").icon(IconName::Edit),
                    ))
                    .primary_command(CommandBarItem::Button(
                        CommandBarButtonItem::new("p3", "Gamma").icon(IconName::Share),
                    ))
                    .primary_command(CommandBarItem::Button(
                        CommandBarButtonItem::new("p4", "Delta")
                            .icon(IconName::Delete)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.overflow_clicks += 1;
                                cx.notify();
                            })),
                    ))
                    .secondary_command(CommandBarItem::Button(
                        CommandBarButtonItem::new("sec-settings", "Settings")
                            .icon(IconName::Settings)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.secondary_clicks += 1;
                                cx.notify();
                            })),
                    )),
            ),
        )
    }
}

#[gpui::test]
fn command_bar_element_container_dynamic_overflow_and_is_open(cx: &mut TestAppContext) {
    cx.update(|cx| WinUiRoot::init(WinUiTheme::light(), cx));

    let slot = Rc::new(RefCell::new(None));
    let capture = slot.clone();
    let window = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, move |_w, cx| {
                let entity = cx.new(|_| CommandBarResponsiveHarness {
                    bar_width: 210.0,
                    is_open: false,
                    open_changes: Vec::new(),
                    custom_clicks: 0,
                    overflow_clicks: 0,
                    secondary_clicks: 0,
                });
                *capture.borrow_mut() = Some(entity.clone());
                entity
            })
        })
        .expect("open command bar window");

    let entity = slot.borrow().clone().unwrap();

    cx.update_window(window.into(), |_, window, cx| {
        // First frame measures bar width (210 epx); second frame applies dynamic overflow.
        window.render_frame(cx);
        window.render_frame(cx);

        // AppBarElementContainer renders interactive custom child inline.
        assert!(window.try_find("custom-badge-btn").is_some());
        window.click("custom-badge-btn", cx);
        assert_eq!(entity.read(cx).custom_clicks, 1);

        // At 210 epx width without `max_visible_primary`, trailing primary `p4` ("Delta")
        // overflows into the `...` button.
        assert!(
            window
                .try_find(ElementId::Name("dyn-cb-btn-p4".into()))
                .is_none(),
            "p4 should dynamically overflow at 210 epx width"
        );
        let more_btn = window.find(ElementId::Name("dyn-cb-more-btn".into()));
        assert_eq!(more_btn.expanded(), Some(false));
        let closed_btn_h = window
            .find(ElementId::Name("dyn-cb-btn-p1".into()))
            .bounds()
            .size
            .height;

        // Clicking `...` toggles `is_open = true`, expands Collapsed primary labels, and reveals
        // both overflowed primary ("Delta") and secondary ("Settings") items.
        window.click(ElementId::Name("dyn-cb-more-btn".into()), cx);
        window.render_frame(cx);
        assert!(entity.read(cx).is_open);
        assert_eq!(entity.read(cx).open_changes, vec![true]);
        let open_btn_h = window
            .find(ElementId::Name("dyn-cb-btn-p1".into()))
            .bounds()
            .size
            .height;
        assert!(
            open_btn_h > closed_btn_h,
            "is_open=true must expand Collapsed primary button labels (closed={closed_btn_h:?}, open={open_btn_h:?})"
        );
        assert!(
            window
                .try_find(ElementId::Name("dyn-cb-ovf-sec-p4".into()))
                .is_some(),
            "overflowed primary p4 must appear inside More menu"
        );
        assert!(
            window
                .try_find(ElementId::Name("dyn-cb-ovf-sec-sec-settings".into()))
                .is_some(),
            "secondary item must appear inside More menu"
        );

        // Invoke overflowed primary item -> fires callback & closes is_open.
        window.click(ElementId::Name("dyn-cb-ovf-sec-p4".into()), cx);
        assert_eq!(entity.read(cx).overflow_clicks, 1);
        assert!(!entity.read(cx).is_open);

        // Widen bar to 640 epx -> all primary items fit inline with no overflow.
        entity.update(cx, |h, cx| {
            h.bar_width = 640.0;
            cx.notify();
        });
        window.render_frame(cx);
        window.render_frame(cx);
        assert!(
            window
                .try_find(ElementId::Name("dyn-cb-btn-p4".into()))
                .is_some(),
            "p4 should fit inline once bar widens to 640 epx"
        );
    })
    .expect("command bar responsive assertions");
}

// ---------------------------------------------------------------------------
// 10. ColorPicker: ColorSpectrumShape::Ring & is_more_button_visible details toggle
// ---------------------------------------------------------------------------

struct RingColorPickerHarness {
    color: Argb,
    changes: usize,
}

impl Render for RingColorPickerHarness {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().p(px(16.0)).child(
            ColorPicker::new("ring-cp")
                .color(self.color)
                .color_spectrum_shape(ColorSpectrumShape::Ring)
                .is_more_button_visible(true)
                .is_alpha_enabled(true)
                .accessibility_label("Ring ColorPicker")
                .accessibility_id("test.ringcp")
                .on_change(cx.listener(|this, argb: &Argb, _, cx| {
                    this.color = *argb;
                    this.changes += 1;
                    cx.notify();
                })),
        )
    }
}

#[gpui::test]
fn color_picker_ring_spectrum_and_more_button_toggle(cx: &mut TestAppContext) {
    cx.update(|cx| WinUiRoot::init(WinUiTheme::light(), cx));

    let slot = Rc::new(RefCell::new(None));
    let capture = slot.clone();
    let window = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, move |_w, cx| {
                let entity = cx.new(|_| RingColorPickerHarness {
                    color: Argb::from_rgba(0x00, 0x78, 0xD4, 0xFF),
                    changes: 0,
                });
                *capture.borrow_mut() = Some(entity.clone());
                entity
            })
        })
        .expect("open ring cp window");

    let entity = slot.borrow().clone().unwrap();

    cx.update_window(window.into(), |_, window, cx| {
        window.render_frame(cx);

        // With `is_more_button_visible(true)`, RGB/HSV/Hex inputs start collapsed.
        let more = window.find(eid("ring-cp", "more-button"));
        assert_eq!(more.role(), Some(Role::Button));
        assert_eq!(more.expanded(), Some(false));
        assert!(window.try_find(eid("ring-cp", "mode-rgb")).is_none());
        assert!(window.try_find(eid("ring-cp", "mode-hsv")).is_none());

        // Clicking `more-button` expands the RGB/HSV/Hex details section.
        window.click(eid("ring-cp", "more-button"), cx);
        assert_eq!(
            window.find(eid("ring-cp", "more-button")).expanded(),
            Some(true)
        );
        assert!(window.try_find(eid("ring-cp", "mode-rgb")).is_some());
        assert!(window.try_find(eid("ring-cp", "mode-hsv")).is_some());

        // Clicking center of the Ring spectrum selects low-saturation white-ish color.
        let spec_bounds = window.find(eid("ring-cp", "spectrum")).bounds();
        window.click_at(
            eid("ring-cp", "spectrum"),
            point(spec_bounds.size.width / 2.0, spec_bounds.size.height / 2.0),
            cx,
        );
        let center_hsv = argb_to_hsv(entity.read(cx).color);
        assert!(
            center_hsv.s < 0.15,
            "ring center should have low saturation, got {}",
            center_hsv.s
        );

        // Clicking near right rim of the Ring spectrum selects high saturation.
        window.click_at(
            eid("ring-cp", "spectrum"),
            point(
                spec_bounds.size.width - px(4.0),
                spec_bounds.size.height / 2.0,
            ),
            cx,
        );
        let rim_hsv = argb_to_hsv(entity.read(cx).color);
        assert!(
            rim_hsv.s > 0.75,
            "ring rim should have high saturation, got {}",
            rim_hsv.s
        );

        // Value slider in Ring mode reduces brightness cleanly.
        assert!(window.try_find(eid("ring-cp", "value-slider")).is_some());
        window.click_at(
            eid("ring-cp", "value-slider"),
            point(px(20.0), px(10.0)),
            cx,
        );
        let dark_hsv = argb_to_hsv(entity.read(cx).color);
        assert!(
            dark_hsv.v < 0.35,
            "left side of value-slider should produce low value, got {}",
            dark_hsv.v
        );

        // Collapse details again via `more-button`.
        window.click(eid("ring-cp", "more-button"), cx);
        assert_eq!(
            window.find(eid("ring-cp", "more-button")).expanded(),
            Some(false)
        );
        assert!(window.try_find(eid("ring-cp", "mode-hsv")).is_none());
    })
    .expect("ring cp assertions");
}

// ---------------------------------------------------------------------------
// 11. CalendarView: full keyboard grid navigation (LTR + RTL) & WinUiStrings
// ---------------------------------------------------------------------------

struct CalendarKeyboardHarness {
    focus: FocusHandle,
    selected: Option<Date>,
}

impl Render for CalendarKeyboardHarness {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().p(px(16.0)).child(
            CalendarView::new("kb-cal")
                .track_focus(&self.focus)
                .selection_mode(CalendarSelectionMode::Single)
                .selected_date(self.selected)
                .display_date(Date::constant(2026, 4, 15))
                .today(Date::constant(2026, 4, 15))
                .on_select(cx.listener(|this, date: &Date, _, cx| {
                    this.selected = Some(*date);
                    cx.notify();
                })),
        )
    }
}

#[gpui::test]
fn calendar_view_keyboard_grid_nav_rtl_and_localized_strings(cx: &mut TestAppContext) {
    cx.update(|cx| {
        WinUiRoot::init(WinUiTheme::light(), cx);
        let mut strings = WinUiStrings::default();
        let months = std::sync::Arc::make_mut(&mut strings.month_names);
        months[3] = "Abril".into();
        months[4] = "Mayo".into();
        set_winui_strings(strings, cx);
    });

    let slot = Rc::new(RefCell::new(None));
    let capture = slot.clone();
    let window = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, move |_w, cx| {
                let focus = cx.focus_handle();
                let entity = cx.new(|_| CalendarKeyboardHarness {
                    focus,
                    selected: Some(Date::constant(2026, 4, 15)),
                });
                *capture.borrow_mut() = Some(entity.clone());
                entity
            })
        })
        .expect("open kb cal window");

    let entity = slot.borrow().clone().unwrap();

    cx.update_window(window.into(), |_, window, cx| {
        window.render_frame(cx);

        // Localized month name ("Abril 2026") renders in header button accessible label.
        let header_label = window
            .find(eid("kb-cal", "header-zoom"))
            .label()
            .unwrap_or_default()
            .to_owned();
        assert!(
            header_label.contains("Abril 2026"),
            "expected localized header containing 'Abril 2026', got '{header_label}'"
        );

        // Focus calendar grid (starts on 2026-04-15, Wednesday).
        let focus = entity.read(cx).focus.clone();
        focus.focus(window, cx);
        window.render_frame(cx);

        // Right (+1 -> Apr 16), Down (+7 -> Apr 23), Left (-1 -> Apr 22), Enter -> selects Apr 22.
        window.press("right", cx);
        window.press("down", cx);
        window.press("left", cx);
        window.press("enter", cx);
        assert_eq!(entity.read(cx).selected, Some(Date::constant(2026, 4, 22)));

        // Up (-7 -> Apr 15), Home (first day of month: Apr 1), Space -> selects Apr 1.
        window.press("up", cx);
        window.press("home", cx);
        window.press("space", cx);
        assert_eq!(entity.read(cx).selected, Some(Date::constant(2026, 4, 1)));

        // End (last day of month: Apr 30), PageDown (May 30), Enter -> selects 2026-05-30.
        window.press("end", cx);
        window.press("pagedown", cx);
        window.press("enter", cx);
        assert_eq!(entity.read(cx).selected, Some(Date::constant(2026, 5, 30)));

        // Switch to RTL: Left moves +1 day (May 31), PageUp moves back a month (Apr 30).
        set_winui_theme(WinUiTheme::light().direction(Direction::Rtl), cx);
        window.render_frame(cx);
        window.press("left", cx);
        window.press("pageup", cx);
        window.press("enter", cx);
        assert_eq!(entity.read(cx).selected, Some(Date::constant(2026, 4, 30)));
    })
    .expect("calendar keyboard assertions");
}

// ---------------------------------------------------------------------------
// 12. CalendarDatePicker, DatePicker & TimePicker: keyboard nav + WinUiStrings
// ---------------------------------------------------------------------------

struct PickersKeyboardHarness {
    cdp_date: Option<Date>,
    dp_date: Option<Date>,
    tp_time: Option<Time>,
}

impl Render for PickersKeyboardHarness {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .p(px(20.0))
            .flex()
            .flex_col()
            .gap(px(16.0))
            .child(
                CalendarDatePicker::new("kb-cdp")
                    .date(self.cdp_date)
                    .today(Date::constant(2026, 6, 10))
                    .on_change(cx.listener(|this, d: &Date, _, cx| {
                        this.cdp_date = Some(*d);
                        cx.notify();
                    })),
            )
            .child(
                DatePicker::new("kb-dp")
                    .date(self.dp_date)
                    .min_year(2020)
                    .max_year(2030)
                    .on_change(cx.listener(|this, d: &Date, _, cx| {
                        this.dp_date = Some(*d);
                        cx.notify();
                    })),
            )
            .child(
                TimePicker::new("kb-tp")
                    .clock_identifier(ClockIdentifier::TwelveHour)
                    .minute_increment(15)
                    .time(self.tp_time)
                    .on_change(cx.listener(|this, t: &Time, _, cx| {
                        this.tp_time = Some(*t);
                        cx.notify();
                    })),
            )
    }
}

#[gpui::test]
fn pickers_keyboard_navigation_and_localized_strings(cx: &mut TestAppContext) {
    cx.update(|cx| {
        WinUiRoot::init(WinUiTheme::light(), cx);
        let strings = WinUiStrings {
            select_date: "Elegir fecha".into(),
            select_time: "Elegir hora".into(),
            am: "a.m.".into(),
            pm: "p.m.".into(),
            ..WinUiStrings::default()
        };
        set_winui_strings(strings, cx);
    });

    let slot = Rc::new(RefCell::new(None));
    let capture = slot.clone();
    let window = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, move |_w, cx| {
                let entity = cx.new(|_| PickersKeyboardHarness {
                    cdp_date: None,
                    dp_date: Some(Date::constant(2026, 6, 10)),
                    tp_time: Some(Time::constant(14, 30, 0, 0)), // 2:30 p.m.
                });
                *capture.borrow_mut() = Some(entity.clone());
                entity
            })
        })
        .expect("open kb pickers window");

    let entity = slot.borrow().clone().unwrap();

    cx.update_window(window.into(), |_, window, cx| {
        window.render_frame(cx);

        // Localized placeholder & AM/PM strings appear in accessible values.
        assert_eq!(window.find("kb-cdp").value(), Some("Elegir fecha"));
        assert_eq!(window.find("kb-tp").value(), Some("2:30 p.m."));

        // CalendarDatePicker keyboard flow: click trigger to focus/open, Escape closes,
        // Down re-opens & focuses grid, Right (+1 day from today 2026-06-10 -> 2026-06-11), Enter selects.
        window.click("kb-cdp", cx);
        assert_eq!(window.find("kb-cdp").expanded(), Some(true));
        window.press("escape", cx);
        assert_eq!(window.find("kb-cdp").expanded(), Some(false));
        assert_eq!(entity.read(cx).cdp_date, None);

        window.press("down", cx);
        assert_eq!(window.find("kb-cdp").expanded(), Some(true));
        window.press("right", cx);
        window.press("enter", cx);
        assert_eq!(entity.read(cx).cdp_date, Some(Date::constant(2026, 6, 11)));
        assert_eq!(window.find("kb-cdp").expanded(), Some(false));

        // DatePicker keyboard flow: open -> Escape restores focus -> Down opens & focuses Month ->
        // Down (July), Right (Day), Down (11), Enter commits 2026-07-11.
        window.click("kb-dp", cx);
        window.press("escape", cx);
        window.press("down", cx);
        window.press("down", cx);
        window.press("right", cx);
        window.press("down", cx);
        window.press("enter", cx);
        assert_eq!(entity.read(cx).dp_date, Some(Date::constant(2026, 7, 11)));

        // Re-open with Space, step month, Escape dismisses without changing date.
        window.press("space", cx);
        window.press("down", cx);
        window.press("escape", cx);
        assert_eq!(entity.read(cx).dp_date, Some(Date::constant(2026, 7, 11)));

        // TimePicker keyboard flow: click/escape to focus trigger -> Enter opens & focuses Hour ->
        // Down (+1h -> 3 PM), Right (Minute), Down (+15m -> 45), Right (Period), Up (p.m. -> a.m.), Enter -> 03:45.
        window.click("kb-tp", cx);
        assert_eq!(
            window.find("kb-tp").expanded(),
            Some(true),
            "tp should open on click"
        );
        window.press("escape", cx);
        assert_eq!(
            window.find("kb-tp").expanded(),
            Some(false),
            "tp should close on escape"
        );
        window.press("enter", cx);
        assert_eq!(
            window.find("kb-tp").expanded(),
            Some(true),
            "tp should open on enter"
        );
        assert!(
            window.try_find(eid("kb-tp", "col-hour")).is_some(),
            "col-hour should exist when tp is open"
        );
        window.press("down", cx);
        assert_eq!(
            window.find(eid("kb-tp", "col-hour")).value(),
            Some("3"),
            "down should step hour from 2 to 3"
        );
        window.press("right", cx);
        window.press("down", cx);
        window.press("right", cx);
        window.press("up", cx);
        window.press("enter", cx);
        assert_eq!(
            window.find("kb-tp").expanded(),
            Some(false),
            "enter should close tp"
        );
        assert_eq!(entity.read(cx).tp_time, Some(Time::constant(3, 45, 0, 0)));
        assert_eq!(window.find("kb-tp").value(), Some("3:45 a.m."));
    })
    .expect("picker keyboard assertions");
}

// ---------------------------------------------------------------------------
// 13. TitleBar: pane toggle button, left/right headers, and TabView chrome integration
// ---------------------------------------------------------------------------

struct ExtendedTitleBarHarness {
    pane_open: bool,
    pane_toggles: usize,
    left_clicks: usize,
    right_clicks: usize,
    tab_clicks: usize,
}

impl Render for ExtendedTitleBarHarness {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(
                TitleBar::new("tb-ext")
                    .height(TitleBarHeight::Standard)
                    .show_back_button(true)
                    .is_pane_toggle_button_visible(true)
                    .is_pane_open(self.pane_open)
                    .pane_toggle_accessibility_id("test.tb.pane")
                    .on_pane_toggle_requested(cx.listener(|this, _, _, cx| {
                        this.pane_open = !this.pane_open;
                        this.pane_toggles += 1;
                        cx.notify();
                    }))
                    .left_header(
                        div()
                            .id("tb-left-btn")
                            .test_support()
                            .role(Role::Button)
                            .aria_label("Left Action")
                            .px(px(6.0))
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.left_clicks += 1;
                                cx.notify();
                            }))
                            .child("Left"),
                    )
                    .title("App Workspace")
                    .right_header(
                        div()
                            .id("tb-right-btn")
                            .test_support()
                            .role(Role::Button)
                            .aria_label("Account Menu")
                            .px(px(6.0))
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.right_clicks += 1;
                                cx.notify();
                            }))
                            .child("User"),
                    )
                    .drag_region(false)
                    .show_caption_buttons(true)
                    .preview_caption_buttons(true),
            )
            .child(
                TitleBar::new("tb-tabs")
                    .height(TitleBarHeight::Standard)
                    .tab_strip(
                        div()
                            .id("tb-tab-1")
                            .test_support()
                            .role(Role::Tab)
                            .aria_label("Tab 1")
                            .px(px(12.0))
                            .h(px(36.0))
                            .flex()
                            .items_center()
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.tab_clicks += 1;
                                cx.notify();
                            }))
                            .child("Document 1"),
                    )
                    .drag_region(false)
                    .show_caption_buttons(true)
                    .preview_caption_buttons(true),
            )
    }
}

#[gpui::test]
fn title_bar_pane_toggle_header_slots_and_tab_view_integration(cx: &mut TestAppContext) {
    cx.update(|cx| WinUiRoot::init(WinUiTheme::light(), cx));

    let slot = Rc::new(RefCell::new(None));
    let capture = slot.clone();
    let window = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, move |_w, cx| {
                let entity = cx.new(|_| ExtendedTitleBarHarness {
                    pane_open: false,
                    pane_toggles: 0,
                    left_clicks: 0,
                    right_clicks: 0,
                    tab_clicks: 0,
                });
                *capture.borrow_mut() = Some(entity.clone());
                entity
            })
        })
        .expect("open extended title bar window");

    let entity = slot.borrow().clone().unwrap();

    cx.update_window(window.into(), |_, window, cx| {
        window.render_frame(cx);

        // Pane toggle button reports Role::Button, aria_expanded=false, and toggles via click.
        let pane_btn = window.find(eid("tb-ext", "pane-toggle"));
        assert_eq!(pane_btn.role(), Some(Role::Button));
        assert_eq!(pane_btn.expanded(), Some(false));
        assert_eq!(pane_btn.label(), Some("Open navigation"));

        window.click(eid("tb-ext", "pane-toggle"), cx);
        assert_eq!(entity.read(cx).pane_toggles, 1);
        assert!(entity.read(cx).pane_open);
        assert_eq!(
            window.find(eid("tb-ext", "pane-toggle")).expanded(),
            Some(true)
        );
        assert_eq!(
            window.find(eid("tb-ext", "pane-toggle")).label(),
            Some("Close navigation")
        );

        // LeftHeader and RightHeader interactive custom slots render & handle clicks.
        assert!(window.try_find(eid("tb-ext", "left-header")).is_some());
        assert!(window.try_find(eid("tb-ext", "right-header")).is_some());
        window.click("tb-left-btn", cx);
        window.click("tb-right-btn", cx);
        assert_eq!(entity.read(cx).left_clicks, 1);
        assert_eq!(entity.read(cx).right_clicks, 1);

        // TabView chrome integration mode hosts tab strip bottom-flush and preserves >= 48 epx drag strip.
        assert!(window.try_find(eid("tb-tabs", "tab-strip-host")).is_some());
        let drag_strip = window.find(eid("tb-tabs", "tab-drag-strip"));
        assert!(
            drag_strip.bounds().size.width >= px(48.0),
            "TabView integration must reserve >= 48 epx drag strip"
        );
        window.click("tb-tab-1", cx);
        assert_eq!(entity.read(cx).tab_clicks, 1);
    })
    .expect("extended title bar assertions");
}
