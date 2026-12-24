//! WinUI 3 Gallery, ported to GPUI WinUI.
//!
//! Arguments: `--item <UniqueId>` opens an item page, `--theme light|dark` sets the
//! requested theme, `--default-accent` uses the default Windows accent colors instead of
//! the system's, `--size <width>x<height>` sets the window size.

#[doc = include_str!("../../../README.md")]
#[cfg(doctest)]
pub struct ReadmeDoctests;

pub mod catalog;
pub mod control_example;
pub mod copy_button;
pub mod highlight;
pub mod item_page;
pub mod page_frame;
pub mod page_header;
pub mod pages;
pub mod project;
pub mod resources;
pub mod sample_pages;
pub mod sample_theme;
pub mod samples;
pub mod settings;
pub mod shell;
pub mod symbols;
pub mod ui;

use gpui::{App, AppContext, Bounds, TitlebarOptions, WindowBounds, WindowOptions, px, size};
use gpui_winui::{RequestedTheme, SystemBackdrop, WinUiRoot, set_requested_theme};

struct Args {
    item: Option<String>,
    theme: Option<RequestedTheme>,
    default_accent: bool,
    size: (f32, f32),
}

fn args() -> Args {
    let mut args = Args {
        item: None,
        theme: None,
        default_accent: false,
        size: (1400.0, 900.0),
    };
    let mut iter = std::env::args().skip(1);
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--item" => args.item = iter.next(),
            "--theme" => {
                args.theme = match iter.next().as_deref() {
                    Some("light") => Some(RequestedTheme::Light),
                    Some("dark") => Some(RequestedTheme::Dark),
                    _ => None,
                }
            }
            "--default-accent" => args.default_accent = true,
            "--size" => {
                let parsed = iter.next().and_then(|s| {
                    let (w, h) = s.split_once('x')?;
                    Some((w.parse().ok()?, h.parse().ok()?))
                });
                if let Some(size) = parsed {
                    args.size = size;
                }
            }
            _ => {}
        }
    }
    args
}

/// Runs the Gallery with the process arguments.
pub fn run() {
    let args = args();
    gpui_platform::application().run(move |cx: &mut App| {
        gpui_winui::init(cx);
        settings::init(cx);
        if let Some(theme) = args.theme {
            set_requested_theme(theme, cx);
        }
        if args.default_accent {
            gpui_winui::set_accent_colors(Some(Default::default()), cx);
        }
        let bounds = Bounds::centered(None, size(px(args.size.0), px(args.size.1)), cx);
        let item = args.item.clone();
        WinUiRoot::open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                // `MainWindow.SetWindowProperties`: MinWidth, MinHeight.
                window_min_size: Some(size(px(640.0), px(500.0))),
                // `ExtendsContentIntoTitleBar = true`: the TitleBar control draws the caption.
                titlebar: Some(TitlebarOptions {
                    title: Some(project::APP_TITLE_NAME.into()),
                    appears_transparent: true,
                    ..Default::default()
                }),
                ..Default::default()
            },
            SystemBackdrop::Mica,
            cx,
            move |window, cx| cx.new(|cx| shell::Shell::new(item, window, cx)),
        )
        .detach();
        cx.activate(true);
    });
}
