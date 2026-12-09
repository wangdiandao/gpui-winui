//! Draws core primitives for side-by-side comparison with WinUI 3 Gallery.

use gpui::{
    App, AppContext, Bounds, Context, IntoElement, ParentElement, Render, Styled, Window,
    WindowBounds, WindowOptions, canvas, div, px, size,
};
use gpui_winui_core::{
    SystemBackdrop, WinUiRoot,
    focus::paint_focus_visual,
    paint::{BackgroundSizing, Chrome, hsla},
    resources::{Brush, StyleKey, Thickness, keys, styles},
    text::{TextSpec, TypeRamp},
    theme,
};

struct Preview;

fn button(
    style: StyleKey,
    label: &'static str,
    focused: bool,
    window: &mut Window,
    cx: &App,
) -> impl IntoElement {
    let theme = theme(cx);
    let style = theme.control_style("Button", Some(style));
    let brush = |name: &str| {
        style
            .get(name)
            .and_then(|v| v.brush())
            .unwrap_or(Brush::Solid(Default::default()))
    };
    let padding = style
        .get("Padding")
        .and_then(|v| v.thickness())
        .unwrap_or_default();
    let chrome = Chrome {
        background: brush("Background"),
        background_sizing: match style.get("BackgroundSizing").and_then(|v| v.literal()) {
            Some("OuterBorderEdge") => BackgroundSizing::OuterBorderEdge,
            _ => BackgroundSizing::InnerBorderEdge,
        },
        border_brush: brush("BorderBrush"),
        border_thickness: style
            .get("BorderThickness")
            .and_then(|v| v.thickness())
            .unwrap_or(Thickness::uniform(1.0)),
        corner_radius: style
            .get("CornerRadius")
            .and_then(|v| v.corner_radius())
            .unwrap_or_default(),
    };
    let foreground = brush("Foreground").representative_color();
    let text = TextSpec::control(theme);
    let line_height = text.line_height(window);
    let radius = chrome.corner_radius;
    let focus_theme = theme.clone();
    div()
        .relative()
        .child(
            canvas(
                |b, _, _| b,
                move |bounds: Bounds<_>, _, window, _| {
                    chrome.paint(bounds, window);
                    if focused {
                        paint_focus_visual(
                            bounds,
                            radius,
                            Thickness::uniform(-3.0),
                            &focus_theme,
                            window,
                        );
                    }
                },
            )
            .absolute()
            .inset_0()
            .size_full(),
        )
        .pl(px(padding.left))
        .pt(px(padding.top))
        .pr(px(padding.right))
        .pb(px(padding.bottom))
        .font(text.font())
        .text_size(text.size)
        .line_height(line_height)
        .text_color(hsla(foreground))
        .child(label)
}

impl Render for Preview {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = theme(cx).clone();
        let ramp = |ramp: TypeRamp, label: &'static str, window: &Window| {
            let spec = TextSpec::ramp(&theme, ramp);
            div()
                .font(spec.font())
                .text_size(spec.size)
                .line_height(spec.line_height(window))
                .child(label)
        };
        div()
            .size_full()
            .p(px(36.0))
            .flex()
            .flex_col()
            .gap(px(16.0))
            .child(ramp(TypeRamp::TitleLarge, "Button", window))
            .child(
                div()
                    .flex()
                    .gap(px(16.0))
                    .child(button(
                        styles::DEFAULT_BUTTON_STYLE,
                        "Standard XAML button",
                        false,
                        window,
                        cx,
                    ))
                    .child(button(
                        styles::ACCENT_BUTTON_STYLE,
                        "Accent style button",
                        false,
                        window,
                        cx,
                    ))
                    .child(button(
                        styles::DEFAULT_BUTTON_STYLE,
                        "Focused",
                        true,
                        window,
                        cx,
                    )),
            )
            .child(ramp(TypeRamp::Caption, "Caption 12", window))
            .child(ramp(
                TypeRamp::Body,
                "Body 14 — The quick brown fox 中文字体",
                window,
            ))
            .child(ramp(TypeRamp::BodyStrong, "Body Strong 14", window))
            .child(ramp(TypeRamp::Subtitle, "Subtitle 20", window))
            .child(ramp(TypeRamp::Title, "Title 28", window))
            .child(
                div()
                    .text_color(hsla(theme.color(keys::TEXT_FILL_COLOR_SECONDARY_BRUSH)))
                    .child("Secondary text"),
            )
    }
}

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        gpui_winui_core::init(cx);
        let bounds = Bounds::centered(None, size(px(760.0), px(520.0)), cx);
        WinUiRoot::open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            SystemBackdrop::Mica,
            cx,
            |_, cx| cx.new(|_| Preview),
        )
        .detach();
        cx.activate(true);
    });
}
