use std::rc::Rc;

use gpui::{App, Global};
use gpui_winui_theme::WinUiStrings;

struct ActiveWinUiStrings(Rc<WinUiStrings>);

impl Global for ActiveWinUiStrings {}

pub(crate) fn init_default_strings(cx: &mut App) {
    if !cx.has_global::<ActiveWinUiStrings>() {
        cx.set_global(ActiveWinUiStrings(Rc::new(WinUiStrings::default())));
    }
}

pub(crate) fn app_strings_handle(cx: &App) -> Rc<WinUiStrings> {
    cx.try_global::<ActiveWinUiStrings>()
        .map(|strings| strings.0.clone())
        .unwrap_or_else(|| Rc::new(WinUiStrings::default()))
}

/// Returns the application-wide [`WinUiStrings`] table.
pub fn winui_strings(cx: &App) -> WinUiStrings {
    (*app_strings_handle(cx)).clone()
}

/// Replaces the application-wide [`WinUiStrings`] table and refreshes windows.
pub fn set_winui_strings(strings: WinUiStrings, cx: &mut App) {
    if cx
        .try_global::<ActiveWinUiStrings>()
        .is_some_and(|current| *current.0 == strings)
    {
        return;
    }
    cx.set_global(ActiveWinUiStrings(Rc::new(strings)));
    cx.refresh_windows();
}
