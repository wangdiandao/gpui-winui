#![cfg(all(
    feature = "color-picker",
    feature = "settings",
    feature = "window-chrome",
    feature = "date-time",
    feature = "test-support",
))]

//! QA regression tests for ColorPicker, SettingsExpander, TitleBar, CalendarView, and TimePicker.

use std::{cell::RefCell, rc::Rc};

use gpui::{
    AppContext as _, Bounds, Context, ElementId, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, Role, StatefulInteractiveElement as _, Styled, TestAppContext,
    Window, WindowBounds, WindowOptions, div, point, px, size,
};
use gpui_base::TestSupportExt as _;
use gpui_winui_extras::{
    ColorPicker, ColorSpectrumShape, SettingsExpander, SettingsExpanderItem, TitleBar,
    TitleBarHeight,
    date_time::{CalendarSelectionMode, CalendarView, ClockIdentifier, Date, Time, TimePicker},
};
use gpui_winui_foundation::{Argb, WinUiRoot, WinUiTheme, test::TestWindowExt as _};
use gpui_winui_icons::IconName;

fn eid(a: &'static str, b: &'static str) -> ElementId {
    (ElementId::from(a), b).into()
}

fn eid3(a: &'static str, b: &'static str, c: &'static str) -> ElementId {
    (eid(a, b), c).into()
}

fn window_options_sized(width: f32, height: f32) -> WindowOptions {
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::new(
            point(px(0.0), px(0.0)),
            size(px(width), px(height)),
        ))),
        ..WindowOptions::default()
    }
}

// ---------------------------------------------------------------------------
// Defect A: ColorPicker — constrained width + More expand/collapse toggle
// ---------------------------------------------------------------------------

struct ColorPickerQaHarness {
    color: Argb,
}

impl Render for ColorPickerQaHarness {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Wide container simulating a Gallery preview card (~900px) that would stretch
        // unconstrained flex_col children across its full width.
        div().w_full().h_full().p(px(16.0)).flex().flex_col().child(
            ColorPicker::new("qa-cp")
                .color(self.color)
                .color_spectrum_shape(ColorSpectrumShape::Box)
                .is_alpha_enabled(true)
                .is_more_button_visible(true)
                .accessibility_label("QA ColorPicker")
                .accessibility_id("qa.cp")
                .on_change(cx.listener(|this, next: &Argb, _, cx| {
                    this.color = *next;
                    cx.notify();
                })),
        )
    }
}

#[gpui::test]
fn color_picker_constrains_slider_and_more_widths_and_toggles_details(cx: &mut TestAppContext) {
    cx.update(|cx| WinUiRoot::init(WinUiTheme::light(), cx));

    let window = cx
        .update(|cx| {
            WinUiRoot::open_window(window_options_sized(960.0, 680.0), cx, |_w, cx| {
                cx.new(|_| ColorPickerQaHarness {
                    color: Argb::from_rgba(0x00, 0x78, 0xD4, 0xFF),
                })
            })
        })
        .expect("open color picker window");

    cx.update_window(window.into(), |_, window, cx| {
        window.render_frame(cx);

        let root_b = window.find("qa-cp").bounds();
        let spectrum_b = window.find(eid("qa-cp", "spectrum")).bounds();
        let preview_b = window.find(eid("qa-cp", "preview")).bounds();
        let hue_b = window.find(eid("qa-cp", "hue-slider")).bounds();
        let alpha_b = window.find(eid("qa-cp", "alpha-slider")).bounds();
        let more_snap = window.find(eid("qa-cp", "more-button"));
        let more_b = more_snap.bounds();

        let spectrum_column_w = (preview_b.origin.x + preview_b.size.width) - spectrum_b.origin.x;

        // Root must stay in WinUI's ~312–340 epx range instead of stretching to 928px.
        assert!(
            root_b.size.width >= px(300.0) && root_b.size.width <= px(350.0),
            "ColorPicker root width {:?} should be constrained near 312–340px",
            root_b.size.width
        );
        // Sliders and More row match the spectrum + preview column width.
        assert!(
            (hue_b.size.width - spectrum_column_w).abs() <= px(2.0),
            "Hue slider width {:?} must match spectrum+preview width {:?}",
            hue_b.size.width,
            spectrum_column_w
        );
        assert!(
            (alpha_b.size.width - spectrum_column_w).abs() <= px(2.0),
            "Alpha slider width {:?} must match spectrum+preview width {:?}",
            alpha_b.size.width,
            spectrum_column_w
        );
        assert!(
            (more_b.size.width - spectrum_column_w).abs() <= px(2.0),
            "More row width {:?} must match spectrum+preview width {:?}",
            more_b.size.width,
            spectrum_column_w
        );

        // More button starts collapsed and expands/collapses the RGB/HSV/Hex details.
        assert_eq!(more_snap.role(), Some(Role::Button));
        assert_eq!(more_snap.expanded(), Some(false));
        assert!(window.try_find(eid("qa-cp", "mode-rgb")).is_none());

        window.click(eid("qa-cp", "more-button"), cx);
        assert_eq!(
            window.find(eid("qa-cp", "more-button")).expanded(),
            Some(true)
        );
        assert!(window.try_find(eid("qa-cp", "mode-rgb")).is_some());
        assert!(window.try_find(eid("qa-cp", "mode-hsv")).is_some());

        window.click(eid("qa-cp", "more-button"), cx);
        assert_eq!(
            window.find(eid("qa-cp", "more-button")).expanded(),
            Some(false)
        );
        assert!(window.try_find(eid("qa-cp", "mode-rgb")).is_none());
    })
    .expect("color picker QA assertions");
}

// ---------------------------------------------------------------------------
// Defect B: SettingsExpander — `[icon][title/desc]...[content][chevron]` order
// ---------------------------------------------------------------------------

struct SettingsExpanderQaHarness {
    expanded: bool,
    header_btn_clicks: usize,
}

impl Render for SettingsExpanderQaHarness {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().w_full().h_full().p(px(16.0)).child(
            SettingsExpander::new("qa-se", "Network & proxy")
                .description("Configure outbound proxy and TLS")
                .header_icon(IconName::Settings)
                .header_content(
                    div()
                        .id("qa-se-action")
                        .test_support()
                        .role(Role::Button)
                        .aria_label("Quick toggle")
                        .w(px(72.0))
                        .h(px(28.0))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.header_btn_clicks += 1;
                            cx.notify();
                        }))
                        .child("Toggle"),
                )
                .expanded(self.expanded)
                .on_expanded_change(cx.listener(|this, next: &bool, _, cx| {
                    this.expanded = *next;
                    cx.notify();
                }))
                .item(SettingsExpanderItem::new("qa-se-item", "Manual proxy")),
        )
    }
}

#[gpui::test]
fn settings_expander_places_header_content_left_of_chevron_and_isolates_clicks(
    cx: &mut TestAppContext,
) {
    cx.update(|cx| WinUiRoot::init(WinUiTheme::light(), cx));

    let slot: Rc<RefCell<Option<gpui::Entity<SettingsExpanderQaHarness>>>> =
        Rc::new(RefCell::new(None));
    let capture = slot.clone();
    let window = cx
        .update(|cx| {
            WinUiRoot::open_window(window_options_sized(640.0, 400.0), cx, |_w, cx| {
                let entity = cx.new(|_| SettingsExpanderQaHarness {
                    expanded: false,
                    header_btn_clicks: 0,
                });
                *capture.borrow_mut() = Some(entity.clone());
                entity
            })
        })
        .expect("open settings expander window");
    let entity = slot.borrow().clone().unwrap();

    cx.update_window(window.into(), |_, window, cx| {
        window.render_frame(cx);

        let card_b = window.find("qa-se").bounds();
        let trigger_snap = window.find("qa-se-trigger");
        let trigger_b = trigger_snap.bounds();
        let content_b = window.find("qa-se-header-content").bounds();
        let chevron_b = window.find("qa-se-chevron").bounds();

        // Whole header row is the toggle trigger (no vertical split between trigger and content).
        assert!(
            trigger_b.size.width >= card_b.size.width - px(4.0),
            "trigger width {:?} should span card width {:?}",
            trigger_b.size.width,
            card_b.size.width
        );
        // Trailing header_content must sit strictly to the LEFT of the far-right chevron in LTR.
        let content_right = content_b.origin.x + content_b.size.width;
        assert!(
            content_right <= chevron_b.origin.x,
            "header_content right {:?} must be <= chevron left {:?}",
            content_right,
            chevron_b.origin.x
        );
        let chevron_right = chevron_b.origin.x + chevron_b.size.width;
        let trigger_right = trigger_b.origin.x + trigger_b.size.width;
        assert!(
            chevron_right <= trigger_right && (trigger_right - chevron_right) <= px(20.0),
            "chevron right {:?} should sit at far right of trigger {:?}",
            chevron_right,
            trigger_right
        );

        assert_eq!(trigger_snap.role(), Some(Role::Button));
        assert_eq!(trigger_snap.expanded(), Some(false));

        // Clicking a control inside header_content invokes it WITHOUT toggling the expander.
        window.click("qa-se-action", cx);
        assert_eq!(entity.read(cx).header_btn_clicks, 1);
        assert!(!entity.read(cx).expanded);
        assert_eq!(window.find("qa-se-trigger").expanded(), Some(false));

        // Clicking the header trigger expands it.
        window.click("qa-se-trigger", cx);
        assert!(entity.read(cx).expanded);
        assert_eq!(window.find("qa-se-trigger").expanded(), Some(true));
    })
    .expect("settings expander QA assertions");
}

// ---------------------------------------------------------------------------
// Defect C: TitleBar — RightHeader never overlaps Content in narrow windows
// ---------------------------------------------------------------------------

struct NarrowTitleBarQaHarness {
    std_right_clicks: usize,
    compact_right_clicks: usize,
}

impl Render for NarrowTitleBarQaHarness {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .w_full()
            .h_full()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(
                TitleBar::new("qa-tb-std")
                    .height(TitleBarHeight::Standard)
                    .icon(IconName::Window)
                    .title("Contoso Studio")
                    .show_back_button(true)
                    .is_pane_toggle_button_visible(true)
                    .content(
                        div()
                            .id("qa-tb-std-search")
                            .test_support()
                            .w(px(360.0))
                            .h(px(30.0))
                            .child("Search everything..."),
                    )
                    .right_header(
                        div()
                            .id("qa-tb-std-right-btn")
                            .test_support()
                            .role(Role::Button)
                            .aria_label("Standard Right Action")
                            .w(px(72.0))
                            .h(px(28.0))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.std_right_clicks += 1;
                                cx.notify();
                            }))
                            .child("Profile"),
                    )
                    .show_caption_buttons(true)
                    .preview_caption_buttons(true)
                    .drag_region(false)
                    .accessibility_id("qa.tb.std"),
            )
            .child(
                TitleBar::new("qa-tb-compact")
                    .height(TitleBarHeight::Compact)
                    .icon(IconName::Window)
                    .title("Compact App")
                    .show_back_button(true)
                    .content(
                        div()
                            .id("qa-tb-compact-search")
                            .test_support()
                            .w(px(360.0))
                            .h(px(24.0))
                            .child("Search..."),
                    )
                    .right_header(
                        div()
                            .id("qa-tb-compact-right-btn")
                            .test_support()
                            .role(Role::Button)
                            .aria_label("Compact Right Action")
                            .w(px(64.0))
                            .h(px(24.0))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.compact_right_clicks += 1;
                                cx.notify();
                            }))
                            .child("User"),
                    )
                    .show_caption_buttons(true)
                    .preview_caption_buttons(true)
                    .drag_region(false)
                    .accessibility_id("qa.tb.compact"),
            )
    }
}

#[gpui::test]
fn title_bar_narrow_window_never_overlaps_content_right_header_and_captions(
    cx: &mut TestAppContext,
) {
    cx.update(|cx| WinUiRoot::init(WinUiTheme::light(), cx));

    let slot: Rc<RefCell<Option<gpui::Entity<NarrowTitleBarQaHarness>>>> =
        Rc::new(RefCell::new(None));
    let capture = slot.clone();
    let window = cx
        .update(|cx| {
            WinUiRoot::open_window(window_options_sized(520.0, 240.0), cx, |_w, cx| {
                let entity = cx.new(|_| NarrowTitleBarQaHarness {
                    std_right_clicks: 0,
                    compact_right_clicks: 0,
                });
                *capture.borrow_mut() = Some(entity.clone());
                entity
            })
        })
        .expect("open narrow titlebar window");
    let entity = slot.borrow().clone().unwrap();

    cx.update_window(window.into(), |_, window, cx| {
        window.render_frame(cx);

        for (tb_id, expected_h, right_min_w) in [
            ("qa-tb-std", px(48.0), px(72.0)),
            ("qa-tb-compact", px(32.0), px(64.0)),
        ] {
            let bar_b = window.find(tb_id).bounds();
            assert_eq!(bar_b.size.height, expected_h);

            let drag_b = window.find(eid(tb_id, "drag-region")).bounds();
            let content_b = window.find(eid(tb_id, "content")).bounds();
            let right_b = window.find(eid(tb_id, "right-header")).bounds();
            let captions_b = window.find(eid(tb_id, "caption-buttons")).bounds();

            assert!(
                drag_b.origin.x + drag_b.size.width <= right_b.origin.x + px(0.5),
                "{tb_id}: middle region right {:?} overlaps right_header left {:?}",
                drag_b.origin.x + drag_b.size.width,
                right_b.origin.x
            );
            assert!(
                content_b.origin.x + content_b.size.width <= right_b.origin.x + px(0.5),
                "{tb_id}: content right {:?} overlaps right_header left {:?}",
                content_b.origin.x + content_b.size.width,
                right_b.origin.x
            );
            assert!(
                right_b.origin.x + right_b.size.width <= captions_b.origin.x + px(0.5),
                "{tb_id}: right_header right {:?} overlaps captions left {:?}",
                right_b.origin.x + right_b.size.width,
                captions_b.origin.x
            );
            assert!(
                right_b.size.width >= right_min_w,
                "{tb_id}: right_header shrunk below expected width {:?} (got {:?})",
                right_min_w,
                right_b.size.width
            );
            assert!(
                captions_b.size.width >= px(46.0 * 3.0) - px(1.0),
                "{tb_id}: caption buttons shrunk to {:?}",
                captions_b.size.width
            );
        }

        // RightHeader controls remain unobstructed and clickable in both heights.
        window.click("qa-tb-std-right-btn", cx);
        window.click("qa-tb-compact-right-btn", cx);
        assert_eq!(entity.read(cx).std_right_clicks, 1);
        assert_eq!(entity.read(cx).compact_right_clicks, 1);
    })
    .expect("narrow titlebar QA assertions");
}

// ---------------------------------------------------------------------------
// Defect D: CalendarView — GridCell/SelectionItem role + ~300px compact width
// ---------------------------------------------------------------------------

struct CalendarQaHarness {
    selected: Vec<Date>,
}

impl Render for CalendarQaHarness {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().w_full().h_full().p(px(16.0)).flex().flex_col().child(
            CalendarView::new("qa-cal")
                .selection_mode(CalendarSelectionMode::Single)
                .selected_dates(self.selected.clone())
                .display_date(Date::constant(2026, 4, 15))
                .today(Date::constant(2026, 4, 10))
                .accessibility_label("QA Calendar")
                .accessibility_id("qa.cal")
                .on_selected_dates_change(cx.listener(|this, dates: &[Date], _, cx| {
                    this.selected = dates.to_vec();
                    cx.notify();
                })),
        )
    }
}

#[gpui::test]
fn calendar_view_exposes_selectable_grid_cells_and_constrains_width(cx: &mut TestAppContext) {
    cx.update(|cx| WinUiRoot::init(WinUiTheme::light(), cx));

    let slot: Rc<RefCell<Option<gpui::Entity<CalendarQaHarness>>>> = Rc::new(RefCell::new(None));
    let capture = slot.clone();
    let window = cx
        .update(|cx| {
            WinUiRoot::open_window(window_options_sized(900.0, 540.0), cx, |_w, cx| {
                let entity = cx.new(|_| CalendarQaHarness {
                    selected: vec![Date::constant(2026, 4, 15)],
                });
                *capture.borrow_mut() = Some(entity.clone());
                entity
            })
        })
        .expect("open calendar QA window");
    let entity = slot.borrow().clone().unwrap();

    cx.update_window(window.into(), |_, window, cx| {
        window.render_frame(cx);

        let cal_b = window.find("qa-cal").bounds();
        assert!(
            cal_b.size.width >= px(280.0) && cal_b.size.width <= px(320.0),
            "CalendarView width {:?} must be constrained to WinUI's ~300 epx",
            cal_b.size.width
        );

        // Header next chevron aligns above the 7-column day grid (Saturday 2026-04-18 is column 7).
        let next_b = window.find(eid("qa-cal", "next")).bounds();
        let last_col_b = window.find(eid("qa-cal", "day-2026-04-18")).bounds();
        let next_right = next_b.origin.x + next_b.size.width;
        let grid_right = last_col_b.origin.x + last_col_b.size.width;
        assert!(
            (next_right - grid_right).abs() <= px(12.0),
            "header next chevron right {:?} should align above day grid right {:?}",
            next_right,
            grid_right
        );

        // Day cells expose GridCell + aria_selected (NOT Toggle switch / checked()).
        let day16_before = window.find(eid("qa-cal", "day-2026-04-16"));
        assert_eq!(day16_before.role(), Some(Role::GridCell));
        assert_eq!(day16_before.checked(), None);
        assert_eq!(day16_before.selected(), Some(false));

        window.click(eid("qa-cal", "day-2026-04-16"), cx);
        assert_eq!(entity.read(cx).selected, vec![Date::constant(2026, 4, 16)]);
        let day16_after = window.find(eid("qa-cal", "day-2026-04-16"));
        assert_eq!(day16_after.selected(), Some(true));
        assert_eq!(
            window.find(eid("qa-cal", "day-2026-04-15")).selected(),
            Some(false)
        );
    })
    .expect("calendar QA assertions");
}

// ---------------------------------------------------------------------------
// Defect E: TimePicker — non-looping 2-item AM/PM column
// ---------------------------------------------------------------------------

struct TimePickerQaHarness {
    time: Option<Time>,
}

impl Render for TimePickerQaHarness {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().w_full().h_full().p(px(24.0)).child(
            TimePicker::new("qa-tp")
                .clock_identifier(ClockIdentifier::TwelveHour)
                .time(self.time)
                .accessibility_label("QA TimePicker")
                .accessibility_id("qa.tp")
                .on_change(cx.listener(|this, t: &Time, _, cx| {
                    this.time = Some(*t);
                    cx.notify();
                })),
        )
    }
}

#[gpui::test]
fn time_picker_ampm_column_is_bounded_two_item_list(cx: &mut TestAppContext) {
    cx.update(|cx| WinUiRoot::init(WinUiTheme::light(), cx));

    let slot: Rc<RefCell<Option<gpui::Entity<TimePickerQaHarness>>>> = Rc::new(RefCell::new(None));
    let capture = slot.clone();
    let window = cx
        .update(|cx| {
            WinUiRoot::open_window(window_options_sized(520.0, 420.0), cx, |_w, cx| {
                let entity = cx.new(|_| TimePickerQaHarness {
                    time: Some(Time::constant(9, 0, 0, 0)), // 9:00 AM
                });
                *capture.borrow_mut() = Some(entity.clone());
                entity
            })
        })
        .expect("open time picker QA window");
    let entity = slot.borrow().clone().unwrap();

    cx.update_window(window.into(), |_, window, cx| {
        window.render_frame(cx);

        window.click("qa-tp", cx);

        // At AM: nothing above (`prev` absent, `up` disabled); PM sits below (`next` present).
        assert_eq!(window.find(eid("qa-tp", "col-period")).value(), Some("AM"));
        assert!(
            window
                .try_find(eid3("qa-tp", "col-period", "prev"))
                .is_none()
        );
        assert_eq!(
            window.find(eid3("qa-tp", "col-period", "up")).disabled(),
            Some(true)
        );
        assert_eq!(
            window.find(eid3("qa-tp", "col-period", "next")).label(),
            Some("PM")
        );
        assert_ne!(
            window.find(eid3("qa-tp", "col-period", "down")).disabled(),
            Some(true)
        );

        // Stepping up from AM must NOT wrap to PM.
        window.click(eid3("qa-tp", "col-period", "up"), cx);
        assert_eq!(window.find(eid("qa-tp", "col-period")).value(), Some("AM"));

        // Stepping down from AM moves to PM.
        window.click(eid3("qa-tp", "col-period", "down"), cx);
        assert_eq!(window.find(eid("qa-tp", "col-period")).value(), Some("PM"));
        assert!(
            window
                .try_find(eid3("qa-tp", "col-period", "next"))
                .is_none()
        );
        assert_eq!(
            window.find(eid3("qa-tp", "col-period", "down")).disabled(),
            Some(true)
        );
        assert_eq!(
            window.find(eid3("qa-tp", "col-period", "prev")).label(),
            Some("AM")
        );

        // Stepping down again from PM must NOT wrap back to AM.
        window.click(eid3("qa-tp", "col-period", "down"), cx);
        assert_eq!(window.find(eid("qa-tp", "col-period")).value(), Some("PM"));

        // Keyboard verification directly on col-period (already focused after clicking down):
        // Down stays PM, Up goes AM, Up stays AM.
        window.press("down", cx);
        assert_eq!(window.find(eid("qa-tp", "col-period")).value(), Some("PM"));
        window.press("up", cx);
        assert_eq!(window.find(eid("qa-tp", "col-period")).value(), Some("AM"));
        window.press("up", cx);
        assert_eq!(window.find(eid("qa-tp", "col-period")).value(), Some("AM"));

        // Clicking visible "PM" row directly selects PM and commits 21:00.
        window.click(eid3("qa-tp", "col-period", "next"), cx);
        assert_eq!(window.find(eid("qa-tp", "col-period")).value(), Some("PM"));
        window.click(eid3("qa-tp", "actions", "accept"), cx);
        assert_eq!(entity.read(cx).time, Some(Time::constant(21, 0, 0, 0)));
    })
    .expect("time picker QA assertions");
}
