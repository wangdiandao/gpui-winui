//! Window helpers shared by the windowing samples: WinUI `Window` defaults on
//! GPUI windows.

use gpui::{
    AnyElement, App, Bounds, IntoElement, ParentElement, Pixels, Size, Styled, TitlebarOptions,
    Window, WindowBounds, WindowOptions, div, px,
};
use gpui_winui::{
    Button, Symbol, SymbolIcon, ToolTip, ToolTipService, active_theme, paint::hsla, theme::keys,
};

/// A `Window` with the system title bar (`ExtendsContentIntoTitleBar = false`) and
/// a client area of `size` (centered on the display, or at the system default).
pub fn window_options(
    title: impl Into<gpui::SharedString>,
    size: Option<Size<Pixels>>,
    cx: &App,
) -> WindowOptions {
    WindowOptions {
        window_bounds: size.map(|size| WindowBounds::Windowed(Bounds::centered(None, size, cx))),
        titlebar: Some(TitlebarOptions {
            title: Some(title.into()),
            appears_transparent: false,
            ..Default::default()
        }),
        ..Default::default()
    }
}

/// `StackPanel HorizontalAlignment="Center" VerticalAlignment="Center"` filling a
/// window.
pub fn centered(spacing: f32) -> gpui::Div {
    div()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(spacing))
}

/// A `Width="200"` button.
pub fn wide_button(button: Button) -> gpui::Div {
    div().w(px(200.0)).child(button.stretch(true))
}

/// Wraps `element` in `ToolTipService.ToolTip` with a wrapping text.
pub fn with_tool_tip(
    id: &'static str,
    text: &'static str,
    element: impl IntoElement,
) -> AnyElement {
    ToolTipService::new(id, ToolTip::new(text), element).into_any_element()
}

/// A button whose content is a centered, wrapping `TextBlock`.
pub fn wrapped(text: &'static str) -> AnyElement {
    div().w_full().text_center().child(text).into_any_element()
}

/// The `Close` button of the sample windows: a `Cancel` symbol and "Close" in
/// `SystemFillColorCriticalBrush`, `Margin="0,16,0,0"`.
pub fn close_button(id: &'static str, cx: &App) -> gpui::Div {
    let critical = active_theme(cx).color(keys::SYSTEM_FILL_COLOR_CRITICAL_BRUSH);
    wide_button(
        Button::new(id)
            .accessibility_label("Close")
            .content(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .child(
                        div()
                            .mr(px(4.0))
                            .child(SymbolIcon::new(Symbol::Cancel).foreground(critical)),
                    )
                    .child(div().text_color(hsla(critical)).child("Close"))
                    .into_any_element(),
            )
            .on_click(|_, window, _| window.remove_window()),
    )
    .mt(px(16.0))
}

/// Runs `f` on `window` after `delay` (`Task.Delay(...).ContinueWith(...)`).
pub fn after(
    delay: std::time::Duration,
    window: &mut Window,
    cx: &mut App,
    f: impl FnOnce(&mut Window, &mut App) + 'static,
) {
    window
        .spawn(cx, async move |cx| {
            cx.background_executor().timer(delay).await;
            cx.update(f).ok();
        })
        .detach();
}
