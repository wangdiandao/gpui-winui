//! WinUI 3 custom window chrome (`TitleBar`, `CaptionButtons`, `title_bar_window_options`).
//!
//! This module intentionally has **zero dependency on `gpui-winui-components`** so minimal
//! windows can enable `--no-default-features --features window-chrome` without pulling in core
//! component families.

mod caption_buttons;
mod platform;
mod title_bar;
mod window_options;

pub use caption_buttons::{CAPTION_BUTTON_WIDTH, CaptionButtonAction, CaptionButtons};
pub use title_bar::{
    MACOS_TRAFFIC_LIGHT_INSET, TITLE_BAR_COMPACT_HEIGHT, TITLE_BAR_STANDARD_HEIGHT, TitleBar,
    TitleBarHeight,
};
pub use window_options::title_bar_window_options;
