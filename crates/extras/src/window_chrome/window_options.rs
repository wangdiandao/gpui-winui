//! `WindowOptions` helper for WinUI 3 custom title bar + Mica/MicaAlt backdrop windows.

use gpui::{
    SharedString, TitlebarOptions, WindowBackgroundAppearance, WindowDecorations, WindowOptions,
    point, px,
};
use gpui_winui_theme::MaterialBackdrop;

/// Configures [`WindowOptions`] for a WinUI 3 custom [`super::TitleBar`] window with
/// transparent system title bar chrome, macOS traffic light positioning, Linux client-side
/// decorations, and the requested Fluent [`MaterialBackdrop`] (`Mica`, `MicaAlt`, `Acrylic`, or `Solid`).
pub fn title_bar_window_options(
    title: Option<impl Into<SharedString>>,
    backdrop: MaterialBackdrop,
    mut base: WindowOptions,
) -> WindowOptions {
    let title = title.map(Into::into);
    base.titlebar = Some(TitlebarOptions {
        title,
        appears_transparent: true,
        traffic_light_position: Some(point(px(14.0), px(16.0))),
    });
    base.window_decorations = Some(WindowDecorations::Client);
    base.window_background = match backdrop {
        MaterialBackdrop::Mica => WindowBackgroundAppearance::MicaBackdrop,
        MaterialBackdrop::MicaAlt => WindowBackgroundAppearance::MicaAltBackdrop,
        MaterialBackdrop::Acrylic => WindowBackgroundAppearance::Blurred,
        MaterialBackdrop::Solid => WindowBackgroundAppearance::Opaque,
    };
    base
}
