//! Every registered page.

use gpui::{TestAppContext, px, size};
use gpui_winui::{RequestedTheme, set_requested_theme};

use super::support::{open, redraw};
use crate::samples;

/// Opens every page in the narrowest and a wide window, in both themes.
#[gpui::test]
fn every_page_draws(cx: &mut TestAppContext) {
    for (id, _) in samples::pages() {
        let cx = open(cx, id, size(px(500.0), px(500.0)));
        cx.update(|_, cx| set_requested_theme(RequestedTheme::Light, cx));
        redraw(cx);
        cx.update(|_, cx| set_requested_theme(RequestedTheme::Dark, cx));
        cx.simulate_resize(size(px(1400.0), px(3000.0)));
        redraw(cx);
    }
}
