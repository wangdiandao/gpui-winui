//! Accessible names and held input of the basic input controls.

mod support;

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

use gpui::{
    AnyElement, Context, IntoElement, Modifiers, MouseButton, Render, Role, TestAppContext, Window,
    div, point, prelude::*, px,
};
use gpui_winui_controls::basic_input::{
    Button, CheckBox, ComboBox, DropDownButton, HyperlinkButton, RadioButton, RadioButtons,
    RepeatButton, Slider, SplitButton, ToggleButton, ToggleSplitButton, ToggleState, ToggleSwitch,
};
use support::{bounds, open, redraw, snapshot};

type Build = Box<dyn Fn() -> Vec<AnyElement>>;

struct Page(Build);

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().flex().flex_col().children((self.0)())
    }
}

fn page(build: impl Fn() -> Vec<AnyElement> + 'static) -> impl FnOnce() -> Page {
    move || Page(Box::new(build))
}

/// The automation peers name a control after its text content or header.
#[gpui::test]
fn text_content_and_headers_name_the_controls(cx: &mut TestAppContext) {
    let (_, cx) = open(
        cx,
        page(|| {
            vec![
                Button::new("button").content("Save").into_any_element(),
                HyperlinkButton::new("link")
                    .content("Read more")
                    .into_any_element(),
                DropDownButton::new("drop-down")
                    .content("Email")
                    .into_any_element(),
                RepeatButton::new("repeat")
                    .content("Faster")
                    .into_any_element(),
                ToggleButton::new("toggle")
                    .content("Bold")
                    .into_any_element(),
                SplitButton::new("split")
                    .content("Paste")
                    .into_any_element(),
                ToggleSplitButton::new("toggle-split")
                    .content("Bullets")
                    .into_any_element(),
                CheckBox::new("check").content("Agree").into_any_element(),
                RadioButton::new("radio").content("Red").into_any_element(),
                RadioButtons::new("group")
                    .header("Color")
                    .items(["Red", "Blue"])
                    .into_any_element(),
                ToggleSwitch::new("switch")
                    .header("Wi-Fi")
                    .into_any_element(),
                ComboBox::new("combo").header("Font").into_any_element(),
                Slider::new("slider").header("Volume").into_any_element(),
            ]
        }),
    );
    for (id, name) in [
        ("button", "Save"),
        ("link", "Read more"),
        ("drop-down", "Email"),
        ("repeat", "Faster"),
        ("toggle", "Bold"),
        ("split", "Paste"),
        ("toggle-split", "Bullets"),
        ("check", "Agree"),
        ("radio", "Red"),
        ("switch", "Wi-Fi"),
        ("combo", "Font"),
        ("slider", "Volume"),
    ] {
        assert_eq!(snapshot(cx, id).label(), Some(name), "{id}");
    }
}

#[gpui::test]
fn an_explicit_accessible_name_wins(cx: &mut TestAppContext) {
    let (_, cx) = open(
        cx,
        page(|| {
            vec![
                Button::new("button")
                    .content("+")
                    .accessibility_label("Name")
                    .into_any_element(),
                HyperlinkButton::new("link")
                    .content("+")
                    .accessibility_label("Name")
                    .into_any_element(),
                DropDownButton::new("drop-down")
                    .content("+")
                    .accessibility_label("Name")
                    .into_any_element(),
                RepeatButton::new("repeat")
                    .content("+")
                    .accessibility_label("Name")
                    .into_any_element(),
                ToggleButton::new("toggle")
                    .content("+")
                    .accessibility_label("Name")
                    .into_any_element(),
                SplitButton::new("split")
                    .content("+")
                    .accessibility_label("Name")
                    .into_any_element(),
                CheckBox::new("check")
                    .content("+")
                    .accessibility_label("Name")
                    .into_any_element(),
                RadioButton::new("radio")
                    .content("+")
                    .accessibility_label("Name")
                    .into_any_element(),
                RadioButtons::new("group")
                    .header("+")
                    .accessibility_label("Name")
                    .into_any_element(),
                ToggleSwitch::new("switch")
                    .header("+")
                    .accessibility_label("Name")
                    .into_any_element(),
                ComboBox::new("combo")
                    .header("+")
                    .accessibility_label("Name")
                    .into_any_element(),
                Slider::new("slider")
                    .header("+")
                    .accessibility_label("Name")
                    .into_any_element(),
            ]
        }),
    );
    for id in [
        "button",
        "link",
        "drop-down",
        "repeat",
        "toggle",
        "split",
        "check",
        "radio",
        "switch",
        "combo",
        "slider",
    ] {
        assert_eq!(snapshot(cx, id).label(), Some("Name"), "{id}");
    }
}

/// `ToggleSwitchAutomationPeer::GetNameCore` adds custom on and off content.
#[gpui::test]
fn a_toggle_switch_name_includes_custom_content(cx: &mut TestAppContext) {
    let (_, cx) = open(
        cx,
        page(|| {
            vec![
                ToggleSwitch::new("switch")
                    .header("Work")
                    .off_content("Do work")
                    .on_content("Working")
                    .is_on(true)
                    .into_any_element(),
            ]
        }),
    );
    assert_eq!(snapshot(cx, "switch").label(), Some("Work Working"));
}

#[gpui::test]
fn toggle_buttons_expose_their_state(cx: &mut TestAppContext) {
    let (_, cx) = open(
        cx,
        page(|| {
            vec![
                ToggleButton::new("on").checked(true).into_any_element(),
                ToggleButton::new("mixed")
                    .checked(ToggleState::Indeterminate)
                    .into_any_element(),
                ToggleButton::new("off").disabled(true).into_any_element(),
            ]
        }),
    );
    let on = snapshot(cx, "on");
    assert_eq!((on.role(), on.checked()), (Some(Role::Button), Some(true)));
    assert_eq!(snapshot(cx, "mixed").indeterminate(), Some(true));
    let off = snapshot(cx, "off");
    assert_eq!((off.checked(), off.disabled()), (Some(false), Some(true)));
}

/// `RepeatButton::OnIsEnabledChanged` stops the timer.
#[gpui::test]
fn a_repeat_button_disabled_while_held_stops(cx: &mut TestAppContext) {
    let clicks = Rc::new(Cell::new(0));
    let disabled = Rc::new(Cell::new(false));
    let (view_clicks, view_disabled) = (clicks.clone(), disabled.clone());
    let (view, cx) = open(
        cx,
        page(move || {
            let clicks = view_clicks.clone();
            vec![
                RepeatButton::new("repeat")
                    .content("Up")
                    .disabled(view_disabled.get())
                    .on_click(move |_, _| clicks.set(clicks.get() + 1))
                    .into_any_element(),
            ]
        }),
    );
    let center = bounds(cx, "repeat").center();
    cx.simulate_mouse_move(center, None, Modifiers::none());
    cx.simulate_mouse_down(center, MouseButton::Left, Modifiers::none());
    redraw(cx);
    cx.executor().advance_clock(Duration::from_millis(600));
    redraw(cx);
    assert!(clicks.get() > 1);
    disabled.set(true);
    view.update(cx, |_, cx| cx.notify());
    redraw(cx);
    let held = clicks.get();
    cx.executor().advance_clock(Duration::from_millis(600));
    redraw(cx);
    assert_eq!(clicks.get(), held);
}

/// A slider that is disabled while it is dragged ends the drag, also after it is enabled
/// again.
#[gpui::test]
fn a_slider_disabled_while_dragged_stops(cx: &mut TestAppContext) {
    let values = Rc::new(RefCell::new(Vec::new()));
    let disabled = Rc::new(Cell::new(false));
    let (view_values, view_disabled) = (values.clone(), disabled.clone());
    let (view, cx) = open(
        cx,
        page(move || {
            let values = view_values.clone();
            vec![
                Slider::new("slider")
                    .w(px(200.0))
                    .disabled(view_disabled.get())
                    .on_change(move |value, _, _| values.borrow_mut().push(value))
                    .into_any_element(),
            ]
        }),
    );
    let slider = bounds(cx, "slider");
    let at = |x: f32| point(slider.left() + px(x), slider.center().y);
    let drag = |cx: &mut gpui::VisualTestContext, x: f32| {
        cx.simulate_mouse_move(at(x), Some(MouseButton::Left), Modifiers::none());
        redraw(cx);
    };
    cx.simulate_mouse_down(at(50.0), MouseButton::Left, Modifiers::none());
    redraw(cx);
    drag(cx, 100.0);
    let dragged = values.borrow().len();
    assert_eq!(dragged, 2);
    for state in [true, false] {
        disabled.set(state);
        view.update(cx, |_, cx| cx.notify());
        redraw(cx);
        drag(cx, 150.0);
        assert_eq!(values.borrow().len(), dragged);
    }
}

/// Limits and values that are not numbers, and a maximum below the minimum, still render.
#[gpui::test]
fn a_slider_with_an_odd_range_renders(cx: &mut TestAppContext) {
    let (_, cx) = open(
        cx,
        page(|| {
            vec![
                Slider::new("slider")
                    .range(10.0, 5.0)
                    .value(f64::NAN)
                    .tick_frequency(1.0e-9)
                    .into_any_element(),
                Slider::new("infinite")
                    .range(f64::NEG_INFINITY, f64::NAN)
                    .tick_frequency(1.0e-9)
                    .into_any_element(),
            ]
        }),
    );
    let center = bounds(cx, "infinite").center();
    support::click(cx, center);
    support::press(cx, "right");
}
