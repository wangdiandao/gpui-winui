//! Sample page behavior.

use gpui::{Modifiers, TestAppContext, px, size};

use super::support::{bounds, click, find, open, press, redraw};

/// `ComboBoxPage`: picking a listed size applies it.
#[gpui::test]
fn combo_box_font_size_applies_a_picked_item(cx: &mut TestAppContext) {
    let cx = open(cx, "ComboBox", size(px(900.0), px(2000.0)));
    assert_eq!(find(cx, "Combo3").label(), Some("Font Size"));
    let face = bounds(cx, "Combo3");
    // The drop-down glyph at the right edge opens the list.
    cx.simulate_click(
        gpui::point(face.right() - px(18.0), face.center().y),
        Modifiers::none(),
    );
    redraw(cx);
    click(cx, "combo-item-4");
    press(cx, "ctrl-a");
    press(cx, "ctrl-c");
    let text = cx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(text.as_deref(), Some("12"));
}

/// `SplitButtonPage`: the text next to the button can be edited.
#[gpui::test]
fn split_button_text_is_editable(cx: &mut TestAppContext) {
    let cx = open(cx, "SplitButton", size(px(900.0), px(2000.0)));
    click(cx, "myRichEditBox");
    press(cx, "ctrl-a");
    cx.simulate_input("Hello");
    redraw(cx);
    assert_eq!(find(cx, "myRichEditBox").value(), Some("Hello"));
}
