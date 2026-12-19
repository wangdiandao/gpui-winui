//! Port of WinUI-Gallery `Samples/Windowing/WindowingPage.xaml(.cs)`.

use gpui::{
    AnyView, App, AppContext, Bounds, Context, IntoElement, ParentElement, Render, SharedString,
    Styled, TitlebarOptions, Window, WindowBounds, WindowOptions, div, prelude::FluentBuilder as _,
    px, size,
};
use gpui_winui::{
    AppWindow, Button, InfoBar, InfoBarSeverity, NumberBox, SpinButtonPlacement, SystemBackdrop,
    TitleBar, ValidationMode, WinUiRoot,
};

use super::support::window_options;
use crate::{control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| WindowingPage {
        values: [640.0, 480.0, 320.0, 240.0, 960.0, 720.0],
        validation: None,
    })
    .into()
}

/// `ClientWidthInput`, `ClientHeightInput`, `MinimumWidthInput`,
/// `MinimumHeightInput`, `MaximumWidthInput`, and `MaximumHeightInput`.
const INPUTS: [(&str, &str, &str); 6] = [
    ("WindowingClientWidth", "Width", "Client width in DIPs"),
    ("WindowingClientHeight", "Height", "Client height in DIPs"),
    (
        "WindowingMinimumWidth",
        "MinWidth",
        "Minimum client width in DIPs",
    ),
    (
        "WindowingMinimumHeight",
        "MinHeight",
        "Minimum client height in DIPs",
    ),
    (
        "WindowingMaximumWidth",
        "MaxWidth",
        "Maximum client width in DIPs",
    ),
    (
        "WindowingMaximumHeight",
        "MaxHeight",
        "Maximum client height in DIPs",
    ),
];

struct WindowingPage {
    values: [f64; 6],
    /// `SizeValidationInfoBar.Message` while the InfoBar is open.
    validation: Option<SharedString>,
}

/// `CreateNewWindow_Click`: a Mica window that extends into the title bar, with a
/// 500 by 500 physical-pixel client area (`AppWindow.ResizeClient`).
fn create_new_window(window: &mut Window, cx: &mut App) {
    let scale = window.scale_factor();
    let client = size(px(500.0 / scale), px(500.0 / scale));
    WinUiRoot::open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, client, cx))),
            titlebar: Some(TitlebarOptions {
                appears_transparent: true,
                ..Default::default()
            }),
            ..Default::default()
        },
        SystemBackdrop::Mica,
        cx,
        |_, cx| cx.new(|_| ChildWindow),
    )
    .detach();
}

struct ChildWindow;

impl Render for ChildWindow {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .child("New child window!")
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .child(TitleBar::new("titleBar").window_title_bar(true)),
            )
    }
}

/// The content of `CreateSampleWindow`: a wrapping `TextBlock` with `Margin="24"`.
struct MessageWindow(SharedString);

impl Render for MessageWindow {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().p(px(24.0)).child(self.0.clone())
    }
}

impl WindowingPage {
    /// `OpenConfiguredWindow_Click`.
    fn open_configured_window(&mut self, cx: &mut Context<Self>) {
        let [width, height, min_width, min_height, max_width, max_height] = self.values;
        if self.values.iter().any(|value| !value.is_finite()) {
            self.validation = Some("Enter a value for every dimension.".into());
            cx.notify();
            return;
        }
        if min_width > width || width > max_width || min_height > height || height > max_height {
            self.validation =
                Some("Width and Height must be within their minimum and maximum limits.".into());
            cx.notify();
            return;
        }
        self.validation = None;
        cx.notify();

        let message = format!(
            "Initial client area: {width} by {height} DIPs. Width is constrained to {min_width} to {max_width} DIPs and height to {min_height} to {max_height} DIPs. Try resizing this window."
        );
        let mut options = window_options(
            "Window client size and constraints (experimental)",
            Some(size(px(width as f32), px(height as f32))),
            cx,
        );
        options.window_min_size = Some(size(px(min_width as f32), px(min_height as f32)));
        WinUiRoot::open_window(options, SystemBackdrop::Mica, cx, move |window, cx| {
            // `MaxWidth` and `MaxHeight` limit the client area in DIPs.
            let scale = window.scale_factor();
            let (frame_width, frame_height) = AppWindow::frame_extent(window);
            AppWindow::set_preferred_maximum_size(
                window,
                Some((
                    (max_width as f32 * scale).round() as i32 + frame_width,
                    (max_height as f32 * scale).round() as i32 + frame_height,
                )),
            );
            // `presenter.IsMaximizable = false`.
            AppWindow::set_maximizable(window, false);
            cx.new(|_| MessageWindow(message.into()))
        })
        .detach();
    }

    fn options(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mut rows = div().flex().flex_col().gap(px(12.0));
        for row in 0..3 {
            let mut line = div().flex().flex_row().gap(px(12.0));
            for column in 0..2 {
                let index = row * 2 + column;
                let (id, header, label) = INPUTS[index];
                let entity = cx.entity();
                line = line.child(
                    div().flex_1().min_w_0().whitespace_nowrap().child(
                        NumberBox::new(id)
                            .header(header)
                            .accessibility_label(label)
                            .minimum(1.0)
                            .maximum(10000.0)
                            .small_change(10.0)
                            .spin_button_placement(SpinButtonPlacement::Compact)
                            .validation_mode(ValidationMode::InvalidInputOverwritten)
                            .value(self.values[index])
                            .on_value_changed(move |value, _, cx| {
                                entity.update(cx, |page, cx| {
                                    page.values[index] = value;
                                    cx.notify();
                                })
                            }),
                    ),
                );
            }
            rows = rows.child(line);
        }
        rows
    }
}

impl Render for WindowingPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let open = cx.entity();
        let close = cx.entity();
        div()
            .mt(px(16.0))
            .flex()
            .flex_col()
            .child(div().mb(px(8.0)).child(
                "Create top-level XAML windows and configure their client-area size. Each example opens a separate window.",
            ))
            .child(
                ControlExample::new(
                    "windowing-1",
                    sample_definition!("Windowing/CreateMultipleWindows.txt"),
                )
                .example(
                    div()
                        .flex()
                        .flex_col()
                        .items_start()
                        .gap(px(12.0))
                        .child("This stable example uses AppWindow.ResizeClient to request a 500 by 500 physical-pixel client area.")
                        .child(
                            Button::new("WindowingCreateWindow")
                                .accessibility_label("Create a top-level window")
                                .content("Create new Window")
                                .on_click(|_, window, cx| create_new_window(window, cx)),
                        ),
                )
                .source(include_str!("window.rs")),
            )
            .child(
                ControlExample::new(
                    "windowing-2",
                    sample_definition!("Windowing/WindowSizing.txt"),
                )
                .experimental()
                .stretch()
                .example(
                    div()
                        .flex()
                        .flex_col()
                        .items_start()
                        .gap(px(12.0))
                        .child("Configure the initial, minimum, and maximum client-area dimensions in device-independent pixels (DIPs). The initial size must be within the minimum and maximum limits.")
                        .when_some(self.validation.clone(), |panel, message| panel.child(
                            div().w_full().child(
                                InfoBar::new("SizeValidationInfoBar")
                                    .title("Check the window dimensions")
                                    .message(message)
                                    .severity(InfoBarSeverity::Error)
                                    .closable(true)
                                    .is_open(true)
                                    .on_close(move |_, cx| {
                                        close.update(cx, |page, cx| {
                                            page.validation = None;
                                            cx.notify();
                                        })
                                    }),
                            ),
                        ))
                        .child(
                            Button::new("WindowingOpenConfiguredWindow")
                                .accessibility_label(
                                    "Open a window with the configured client size and constraints",
                                )
                                .content("Open configured window")
                                .on_click(move |_, _, cx| {
                                    open.update(cx, |page, cx| page.open_configured_window(cx))
                                }),
                        ),
                )
                .options(self.options(cx)),
            )
    }
}
