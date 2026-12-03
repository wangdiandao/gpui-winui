//! WinUI 3 Gallery showcase binary (`gpui-winui-gallery [route-or-story-id]`).

use gpui::{AppContext as _, Bounds, QuitMode, WindowBounds, WindowOptions, px, size};
use gpui_winui::{
    MaterialBackdrop, WinUiRoot, WinUiTheme, system_accent_palette, system_theme_mode,
    title_bar_window_options,
};
use gpui_winui_story::shell::GalleryShell;

fn parse_initial_route_arg() -> Option<String> {
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--story" || arg == "--route" {
            return args.next();
        }
        if let Some(id) = arg
            .strip_prefix("--story=")
            .or_else(|| arg.strip_prefix("--route="))
        {
            return Some(id.to_owned());
        }
        if !arg.starts_with('-') {
            return Some(arg);
        }
    }
    None
}

fn main() {
    let initial_route = parse_initial_route_arg();

    gpui_platform::application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(move |cx| {
            let mode = system_theme_mode(cx);
            let accent = system_accent_palette();
            let backdrop = MaterialBackdrop::Mica;
            let theme = WinUiTheme::with_accent(mode, accent).backdrop(backdrop);
            gpui_winui::init(theme, cx);

            let bounds = Bounds::centered(None, size(px(1280.0), px(860.0)), cx);
            let options = title_bar_window_options(
                Some("WinUI 3 Gallery"),
                backdrop,
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..WindowOptions::default()
                },
            );

            let route_for_window = initial_route.clone();
            WinUiRoot::open_window(options, cx, move |window, cx| {
                window.set_window_title("WinUI 3 Gallery");
                cx.new(|cx| GalleryShell::new(route_for_window.as_deref(), window, cx))
            })
            .expect("open WinUI 3 Gallery window");
        });
}
