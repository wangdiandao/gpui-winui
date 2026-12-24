//! Status and info page behavior.

use gpui::{ElementId, TestAppContext, px, size};

use super::support::{bounds, click, open};

fn part(name: &'static str) -> ElementId {
    (ElementId::from("nvSample1"), name).into()
}

/// `nvSample1`: the pane toggle button closes and opens the pane.
#[gpui::test]
fn info_badge_navigation_pane_toggles(cx: &mut TestAppContext) {
    let cx = open(cx, "InfoBadge", size(px(1100.0), px(3000.0)));
    let open_width = bounds(cx, part("InboxPage")).size.width;
    click(cx, part("toggle"));
    let closed_width = bounds(cx, part("InboxPage")).size.width;
    assert!(closed_width < open_width);
    click(cx, part("toggle"));
    assert_eq!(bounds(cx, part("InboxPage")).size.width, open_width);
}
