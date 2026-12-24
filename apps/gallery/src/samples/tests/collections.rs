//! Collections page behavior.

use gpui::{
    ElementId, Modifiers, MouseButton, SharedString, TestAppContext, VisualTestContext, px, size,
};
use gpui_base::test_support::ElementSnapshot;

use super::support::{bounds, click, find, open, press, redraw};

fn item(cx: &mut VisualTestContext, list: &'static str, index: usize) -> ElementSnapshot {
    let child = SharedString::from(format!("item-{index}"));
    find(cx, (ElementId::from(list), child))
}

/// `ContactDeleteMenuItem_Click`: deleting a contact above the selected one keeps the
/// selection on the same contact.
#[gpui::test]
fn list_view_delete_keeps_the_selected_contact(cx: &mut TestAppContext) {
    let cx = open(cx, "ListView", size(px(1100.0), px(8000.0)));
    let third = item(cx, "ContextMenuList", 2).bounds().center();
    cx.simulate_click(third, Modifiers::none());
    redraw(cx);
    assert_eq!(item(cx, "ContextMenuList", 2).selected(), Some(true));

    let first = item(cx, "ContextMenuList", 0).bounds().center();
    cx.simulate_mouse_down(first, MouseButton::Right, Modifiers::none());
    cx.simulate_mouse_up(first, MouseButton::Right, Modifiers::none());
    redraw(cx);
    press(cx, "down");
    press(cx, "enter");
    assert_eq!(item(cx, "ContextMenuList", 1).selected(), Some(true));
    assert_eq!(item(cx, "ContextMenuList", 2).selected(), Some(false));
}

/// `OnFilterChanged`: a selected contact stays selected at its new place in the list, and
/// loses the selection when it is filtered out.
#[gpui::test]
fn list_view_filter_keeps_the_selected_contact(cx: &mut TestAppContext) {
    let cx = open(cx, "ListView", size(px(1100.0), px(8000.0)));
    // The third contact is Vance DeLeon.
    let third = item(cx, "FilteredListView", 2).bounds().center();
    cx.simulate_click(third, Modifiers::none());
    redraw(cx);
    click(cx, "FilterByLastName");
    cx.simulate_input("DeLeon");
    redraw(cx);
    assert_eq!(item(cx, "FilteredListView", 0).selected(), Some(true));
    press(cx, "secondary-a");
    cx.simulate_input("Ross");
    redraw(cx);
    assert_eq!(item(cx, "FilteredListView", 0).selected(), Some(false));
}

/// The tables shrink to a narrow window and scroll their columns.
#[gpui::test]
fn table_view_fits_a_narrow_window(cx: &mut TestAppContext) {
    let cx = open(cx, "TableView", size(px(460.0), px(3000.0)));
    for table in ["BasicTable", "FilteringGroupingTable", "CustomColumnsTable"] {
        let bounds = bounds(cx, table);
        assert!(bounds.right() <= px(460.0), "{table} {bounds:?}");
    }
}
