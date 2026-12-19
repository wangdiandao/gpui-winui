//! Windowing controls: `TitleBar` and `AppWindowTitleBar`.

mod app_window_title_bar;
mod title_bar;

pub use app_window_title_bar::{
    AppWindowTitleBar, TitleBarColors, TitleBarHeightOption, TitleBarTheme,
};
pub use title_bar::{TitleBar, TitleBarContentAlignment};
