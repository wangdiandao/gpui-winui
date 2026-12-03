//! WinUI 3 Gallery showcase binary (`gpui-winui-gallery [story-id]`).

use gpui::{AppContext as _, Bounds, QuitMode, WindowBounds, WindowOptions, px, size};
use gpui_winui::{WinUiRoot, WinUiTheme, system_accent_palette, system_theme_mode};
use gpui_winui_story::shell::GalleryShell;

fn parse_story_arg() -> Option<String> {
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--story" {
            return args.next();
        }
        if let Some(id) = arg.strip_prefix("--story=") {
            return Some(id.to_owned());
        }
        if !arg.starts_with('-') {
            return Some(arg);
        }
    }
    None
}

fn main() {
    let initial_story = parse_story_arg();

    gpui_platform::application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(move |cx| {
            let mode = system_theme_mode(cx);
            let accent = system_accent_palette();
            let theme = WinUiTheme::with_accent(mode, accent);
            gpui_winui::init(theme, cx);

            let bounds = Bounds::centered(None, size(px(1200.0), px(800.0)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..WindowOptions::default()
            };

            let story_for_window = initial_story.clone();
            WinUiRoot::open_window(options, cx, move |window, cx| {
                window.set_window_title("GPUI WinUI 3 Gallery");
                cx.new(|cx| GalleryShell::new(story_for_window.as_deref(), window, cx))
            })
            .expect("open WinUI 3 Gallery window");
        });
}
