//! `ColorPicker` behavior.

use gpui::{
    AppContext, Context, ElementId, IntoElement, Modifiers, Render, TestAppContext,
    VisualTestContext, Window, div, prelude::*, px, size,
};
use gpui_base::{Root, test_support::ElementSnapshot};
use gpui_winui_controls::basic_input::ColorPicker;
use gpui_winui_theme::Color;

struct View {
    color: Color,
    changes: usize,
}

impl Render for View {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        div()
            .p(px(20.0))
            .child(
                ColorPicker::new("picker")
                    .color(self.color)
                    .on_change(move |color, _, cx| {
                        view.update(cx, |view, cx| {
                            view.color = color;
                            view.changes += 1;
                            cx.notify();
                        })
                    }),
            )
    }
}

fn open(cx: &mut TestAppContext, argb: u32) -> (gpui::Entity<View>, &mut VisualTestContext) {
    cx.update(gpui_winui_core::init);
    let mut view = None;
    let (_root, cx) = cx.add_window_view(|window, cx| {
        let entity = cx.new(|_| View {
            color: Color::from_argb(argb),
            changes: 0,
        });
        view = Some(entity.clone());
        Root::new(entity, window, cx)
    });
    cx.simulate_resize(size(px(500.0), px(800.0)));
    cx.update(|window, _| window.activate_window());
    redraw(cx);
    (view.unwrap(), cx)
}

fn redraw(cx: &mut VisualTestContext) {
    for _ in 0..2 {
        cx.run_until_parked();
        cx.update(|window, cx| window.draw(cx).clear(cx));
    }
}

/// The text boxes from top to bottom: hex, red, green, and blue.
fn text_boxes(cx: &mut VisualTestContext) -> Vec<ElementSnapshot> {
    let mut boxes = cx.update(|window, _| gpui_base::test_support::snapshots(window));
    boxes.retain(|element| {
        element.path().last() == Some(&ElementId::from("input-state")) && element.value().is_some()
    });
    boxes.sort_by_key(|input| input.bounds().top());
    boxes
}

fn texts(cx: &mut VisualTestContext) -> Vec<String> {
    text_boxes(cx)
        .iter()
        .map(|input| input.value().unwrap_or_default().to_owned())
        .collect()
}

fn replace(cx: &mut VisualTestContext, index: usize, text: &str) {
    let center = text_boxes(cx)[index].bounds().center();
    cx.simulate_click(center, Modifiers::none());
    redraw(cx);
    cx.simulate_keystrokes("secondary-a");
    cx.simulate_input(text);
    redraw(cx);
}

/// The text box handlers apply valid text while it is typed; leaving a box restores the
/// text of the current color without changing the color.
#[gpui::test]
fn text_applies_while_typing(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, 0xFF12_3456);
    assert_eq!(texts(cx), ["#123456", "18", "52", "86"]);
    replace(cx, 1, "200");
    let color = view.read_with(cx, |view, _| view.color);
    assert_eq!(color, Color::from_argb(0xFFC8_3456));
    assert_eq!(texts(cx), ["#C83456", "200", "52", "86"]);

    // Out of range: not applied, and rolled back when the box loses the focus.
    replace(cx, 1, "999");
    let changes = view.read_with(cx, |view, _| view.changes);
    assert_eq!(texts(cx)[1], "999");
    let green = text_boxes(cx)[2].bounds().center();
    cx.simulate_click(green, Modifiers::none());
    redraw(cx);
    let after = view.read_with(cx, |view, _| (view.color, view.changes));
    assert_eq!(texts(cx)[1], after.0.r.to_string());
    assert_eq!(after.1, changes);
}

/// `ColorSpectrum::OnKeyDown`: the arrow keys move the hue and the saturation.
#[gpui::test]
fn the_spectrum_takes_arrow_keys(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, 0xFFFF_0000);
    cx.simulate_keystrokes("tab ctrl-right ctrl-right");
    redraw(cx);
    let color = view.read_with(cx, |view, _| view.color);
    assert_eq!(color, Color::from_argb(0xFFFF_FF00));
}

/// Dragging over the spectrum raises `ColorChanged` once for each move.
#[gpui::test]
fn a_spectrum_drag_changes_the_color_once_per_move(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, 0xFFFF_0000);
    let start = gpui::point(px(100.0), px(100.0));
    let left = gpui::MouseButton::Left;
    cx.simulate_mouse_down(start, left, Modifiers::none());
    redraw(cx);
    let pressed = view.read_with(cx, |view, _| view.changes);
    assert_eq!(pressed, 1);
    let next = gpui::point(px(150.0), px(140.0));
    cx.simulate_mouse_move(next, Some(left), Modifiers::none());
    redraw(cx);
    assert_eq!(view.read_with(cx, |view, _| view.changes), pressed + 1);
    cx.simulate_mouse_up(next, left, Modifiers::none());
    redraw(cx);
    cx.simulate_mouse_move(start, None, Modifiers::none());
    redraw(cx);
    assert_eq!(view.read_with(cx, |view, _| view.changes), pressed + 1);
}
