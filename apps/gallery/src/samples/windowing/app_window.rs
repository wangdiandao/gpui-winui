//! Port of WinUI-Gallery `Samples/AppWindow/AppWindowPage.xaml(.cs)` with the
//! sample windows it opens (`SampleWindow1` to `SampleWindow7` and `ModalWindow`).

use std::{path::Path, time::Duration};

use gpui::{
    AnyView, App, AppContext, Context, Entity, FontWeight, IntoElement, ParentElement, Render,
    SharedString, Styled, Subscription, Window, WindowKind, div, px, size,
};
use gpui_winui::{
    AppWindow, Button, ButtonStyle, ComboBox, InfoBar, InfoBarSeverity, NumberBox, Paragraph,
    RichTextBlock, Run, SpinButtonPlacement, SystemBackdrop, TextBox, ToggleSwitch, WinUiRoot,
    text::TypeRamp,
};

use super::support::{
    after, centered, close_button, wide_button, window_options, with_tool_tip, wrapped,
};
use crate::{
    catalog::GALLERY_ROOT, control_example::ControlExample, sample_definition, ui::ramp_text,
};

const COMPACT_SIZES: [&str; 3] = ["Small", "Medium", "Large"];

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| AppWindowPage {
        title: "This is a title".into(),
        window_size: [800.0, 500.0],
        position: [50.0, 50.0],
        presenter: [false, true, true, true, true, true],
        limits: [400.0, 400.0, 1000.0, 1000.0],
        compact_size: 0,
    })
    .into()
}

/// The `ToggleSwitch` options of the `OverlappedPresenter` example: header and
/// tool tip.
const PRESENTER_OPTIONS: [(&str, &str); 6] = [
    (
        "IsAlwaysOnTop",
        "Keeps the window above all other windows when enabled.",
    ),
    (
        "IsMaximizable",
        "Controls the visibility and enable state of the maximize button.",
    ),
    (
        "IsMinimizable",
        "Controls the visibility and enable state of the minimize button.",
    ),
    (
        "IsResizable",
        "Allows resizing the window by dragging its edges.",
    ),
    (
        "HasBorder",
        "Determines if the window has a visible outer border.",
    ),
    (
        "HasTitleBar",
        "Specifies whether the window includes a system title bar.",
    ),
];
const HAS_BORDER: usize = 4;
const HAS_TITLE_BAR: usize = 5;

#[derive(Clone)]
struct AppWindowPage {
    title: SharedString,
    window_size: [f64; 2],
    position: [f64; 2],
    presenter: [bool; 6],
    limits: [f64; 4],
    compact_size: usize,
}

fn gallery_icon() -> std::path::PathBuf {
    Path::new(GALLERY_ROOT).join("Assets/Tiles/GalleryIcon.ico")
}

/// A semibold `TextBlock`.
fn label(text: &'static str) -> impl IntoElement {
    div().font_weight(FontWeight::SEMIBOLD).child(text)
}

/// The `Margin="0,16,0,-16"` / `"0,24,0,-16"` section headings.
fn heading(text: &'static str, top: f32, window: &mut Window, cx: &App) -> impl IntoElement {
    ramp_text(TypeRamp::Subtitle, text, window, cx)
        .mt(px(top))
        .mb(px(-16.0))
}

/// A `StackPanel Spacing="8"` with a wrapping description and a button.
fn described(text: &'static str, button: Button) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .items_start()
        .gap(px(8.0))
        .child(text)
        .child(button)
}

impl AppWindowPage {
    fn number_box(
        &self,
        id: &'static str,
        header: &'static str,
        range: (f64, f64),
        value: f64,
        set: fn(&mut Self, f64),
        cx: &mut Context<Self>,
    ) -> NumberBox {
        let entity = cx.entity();
        NumberBox::new(id)
            .header(header)
            .minimum(range.0)
            .maximum(range.1)
            .small_change(10.0)
            .large_change(100.0)
            .spin_button_placement(SpinButtonPlacement::Inline)
            .value(value)
            .on_value_changed(move |value, _, cx| {
                entity.update(cx, |page, cx| {
                    set(page, value);
                    cx.notify();
                })
            })
    }

    fn general_options(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let title = cx.entity();
        let pair = |a: NumberBox, b: NumberBox| {
            div()
                .flex()
                .flex_row()
                .child(div().mr(px(8.0)).child(a))
                .child(b)
        };
        div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(label("Window title"))
            .child(
                TextBox::new("WindowTitle")
                    .placeholder("Enter window title")
                    .text(self.title.clone())
                    .on_text_changed(move |text, _, cx| {
                        let text = text.clone();
                        title.update(cx, |page, cx| {
                            page.title = text;
                            cx.notify();
                        })
                    }),
            )
            .child(label("Window size"))
            .child(pair(
                self.number_box(
                    "WindowWidth",
                    "Width",
                    (200.0, 1000.0),
                    self.window_size[0],
                    |page, value| page.window_size[0] = value,
                    cx,
                ),
                self.number_box(
                    "WindowHeight",
                    "Height",
                    (200.0, 700.0),
                    self.window_size[1],
                    |page, value| page.window_size[1] = value,
                    cx,
                ),
            ))
            .child(label("Window postion"))
            .child(pair(
                self.number_box(
                    "XPoint",
                    "X",
                    (0.0, 800.0),
                    self.position[0],
                    |page, value| page.position[0] = value,
                    cx,
                ),
                self.number_box(
                    "YPoint",
                    "Y",
                    (0.0, 300.0),
                    self.position[1],
                    |page, value| page.position[1] = value,
                    cx,
                ),
            ))
    }

    fn presenter_options(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mut panel = div().flex().flex_col().gap(px(8.0));
        for (index, (header, tip)) in PRESENTER_OPTIONS.into_iter().enumerate() {
            let entity = cx.entity();
            panel = panel.child(with_tool_tip(
                tip,
                tip,
                ToggleSwitch::new(header)
                    .header(header)
                    .is_on(self.presenter[index])
                    .off_content("false")
                    .on_content("true")
                    .on_change(move |on, _, cx| {
                        entity.update(cx, |page, cx| {
                            page.presenter[index] = on;
                            // `HasBorder_Toggled` and `HasTitleBar_Toggled`.
                            if index == HAS_BORDER && !on {
                                page.presenter[HAS_TITLE_BAR] = false;
                            }
                            if index == HAS_TITLE_BAR && on {
                                page.presenter[HAS_BORDER] = true;
                            }
                            cx.notify();
                        })
                    }),
            ));
        }
        panel
    }

    fn limit_options(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mut panel = div().flex().flex_col().gap(px(8.0));
        for (index, (id, header)) in [
            ("MinWidthBox", "PreferredMinimumWidth"),
            ("MinHeightBox", "PreferredMinimumHeight"),
            ("MaxWidthBox", "PreferredMaximumWidth"),
            ("MaxHeightBox", "PreferredMaximumHeight"),
        ]
        .into_iter()
        .enumerate()
        {
            let entity = cx.entity();
            panel = panel.child(
                NumberBox::new(id)
                    .header(header)
                    .value(self.limits[index])
                    .on_value_changed(move |value, _, cx| {
                        entity.update(cx, |page, cx| {
                            page.limits[index] = value;
                            cx.notify();
                        })
                    }),
            );
        }
        panel
    }

    fn compact_options(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let size = COMPACT_SIZES[self.compact_size];
        let percentage = ["5%", "15%", "25%"][self.compact_size];
        div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(
                ComboBox::new("InitialSize")
                    .header("InitialSize")
                    .width(150.0)
                    .items(COMPACT_SIZES)
                    .selected_index(Some(self.compact_size))
                    .on_selection_change(move |index, _, cx| {
                        entity.update(cx, |page, cx| {
                            page.compact_size = index.unwrap_or(0);
                            cx.notify();
                        })
                    }),
            )
            .child(div().w(px(250.0)).child(format!(
                "{size}: Window size is approximately {percentage} of the display's work area."
            )))
    }
}

/// Opens a sample window: Mica, the system title bar, and the Gallery icon.
fn open(
    title: &str,
    client: Option<gpui::Size<gpui::Pixels>>,
    cx: &mut App,
    build: impl FnOnce(&mut Window, &mut App) -> AnyView + 'static,
) {
    let options = window_options(title.to_owned(), client, cx);
    open_with(options, cx, build);
}

fn open_with(
    options: gpui::WindowOptions,
    cx: &mut App,
    build: impl FnOnce(&mut Window, &mut App) -> AnyView + 'static,
) {
    WinUiRoot::open_window(options, SystemBackdrop::Mica, cx, move |window, cx| {
        AppWindow::set_icon(window, &gallery_icon());
        let view = build(window, cx);
        cx.new(|_| Host(view))
    })
    .detach();
}

/// Hosts a sample window's view.
struct Host(AnyView);

impl Render for Host {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(self.0.clone())
    }
}

/// `SampleWindow1`.
struct SampleWindow1;

impl Render for SampleWindow1 {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        centered(8.0)
            .child(with_tool_tip(
                "Hide-tip",
                "Hides the window from all UX representations in the system but keeps the object alive.",
                wide_button(
                    Button::new("Hide")
                        .content("Hide")
                        .on_click(|_, window, _| AppWindow::set_visible(window, false)),
                ),
            ))
            .child(with_tool_tip(
                "Show-tip",
                "Hides and then shows the window and activates it after 3 seconds.",
                wide_button(Button::new("Show").content(wrapped(
                    "Hide and show the window after 3 seconds",
                )).on_click(|_, window, cx| {
                    AppWindow::set_visible(window, false);
                    after(Duration::from_secs(3), window, cx, |window, _| {
                        AppWindow::set_visible(window, true)
                    });
                })),
            ))
            .child(with_tool_tip(
                "Close-tip",
                "Closes the window and releases all resources.",
                close_button("Close", cx),
            ))
    }
}

/// `SampleWindow2`.
struct SampleWindow2;

impl Render for SampleWindow2 {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        centered(8.0).child(
            ramp_text(
                TypeRamp::Title,
                "This is a centred sample window",
                window,
                cx,
            )
            .text_center(),
        )
    }
}

/// `SampleWindow3`: an `OverlappedPresenter` with the page's options.
struct SampleWindow3 {
    _bounds: Subscription,
}

impl Render for SampleWindow3 {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // `SampleWindow3_SizeChanged`.
        let maximized = window.is_maximized();
        centered(10.0)
            .child(wide_button(
                Button::new("MaximizeRestoreBtn")
                    .content(if maximized { "Restore" } else { "Maximize" })
                    .on_click(|_, window, _| {
                        if window.is_maximized() {
                            AppWindow::restore(window);
                        } else {
                            window.zoom_window();
                        }
                    }),
            ))
            .child(minimize_button())
            .child(minimize_restore_button())
            .child(close_button("CloseBtn", cx))
    }
}

fn minimize_button() -> impl IntoElement {
    wide_button(
        Button::new("MinimizeBtn")
            .content("Minimize")
            .on_click(|_, window, _| window.minimize_window()),
    )
}

fn minimize_restore_button() -> impl IntoElement {
    wide_button(
        Button::new("RestoreBtn")
            .content(wrapped("Minimize and restore the window after 3 seconds"))
            .on_click(|_, window, cx| {
                window.minimize_window();
                after(Duration::from_secs(3), window, cx, |window, _| {
                    AppWindow::restore(window)
                });
            }),
    )
}

/// `SampleWindow4`.
struct SampleWindow4;

impl Render for SampleWindow4 {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        centered(10.0)
            .child(minimize_button())
            .child(minimize_restore_button())
            .child(close_button("CloseBtn", cx))
    }
}

/// `ModalWindow`.
struct ModalWindow;

impl Render for ModalWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        centered(8.0)
            .child(ramp_text(TypeRamp::Title, "Modal Window", window, cx).text_center())
            .child(
                div().text_center().child(
                    "This is a modal window created using AppWindow with OverlappedPresenter.",
                ),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(8.0))
                    .child(
                        div().w(px(80.0)).child(
                            Button::new("OK")
                                .style(ButtonStyle::Accent)
                                .stretch(true)
                                .content("OK")
                                .on_click(|_, window, _| window.remove_window()),
                        ),
                    )
                    .child(
                        div().w(px(80.0)).child(
                            Button::new("Cancel")
                                .stretch(true)
                                .content("Cancel")
                                .on_click(|_, window, _| window.remove_window()),
                        ),
                    ),
            )
    }
}

/// `SampleWindow6`.
struct SampleWindow6;

impl Render for SampleWindow6 {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        centered(8.0)
            .child(
                ramp_text(
                    TypeRamp::Title,
                    "This window is running in Fullscreen mode",
                    window,
                    cx,
                )
                .text_center(),
            )
            .child(close_button("Close", cx).mt(px(0.0)))
    }
}

/// `SampleWindow7`.
struct SampleWindow7;

impl Render for SampleWindow7 {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        centered(8.0).child(
            div()
                .text_center()
                .child("This window is set to CompactOverlay (Picture-in-Picture) mode."),
        )
    }
}

impl AppWindowPage {
    /// `ShowSampleWindow1`.
    fn show_window_1(&self, cx: &mut App) {
        let [width, height] = self.window_size.map(|v| v as i32);
        let [x, y] = self.position.map(|v| v as i32);
        open(&self.title, None, cx, move |window, cx| {
            AppWindow::resize(window, width, height);
            AppWindow::move_to(window, x, y);
            cx.new(|_| SampleWindow1).into()
        });
    }

    /// `ShowSampleWindow2`: centered in the display's work area.
    fn show_window_2(cx: &mut App) {
        open("", None, cx, |window, cx| {
            let area = AppWindow::work_area(window);
            let rect = AppWindow::rect(window);
            AppWindow::move_to(
                window,
                (area.width - rect.width) / 2,
                (area.height - rect.height) / 2,
            );
            cx.new(|_| SampleWindow2).into()
        });
    }

    /// `ShowSampleWindow3`.
    fn show_window_3(&self, cx: &mut App) {
        let [
            on_top,
            maximizable,
            minimizable,
            resizable,
            border,
            title_bar,
        ] = self.presenter;
        open("", None, cx, move |window, cx| {
            AppWindow::set_always_on_top(window, on_top);
            AppWindow::set_maximizable(window, maximizable);
            AppWindow::set_minimizable(window, minimizable);
            AppWindow::set_resizable(window, resizable);
            AppWindow::set_border_and_title_bar(window, border, title_bar);
            cx.new(|cx| SampleWindow3 {
                _bounds: cx.observe_window_bounds(window, |_, _, cx| cx.notify()),
            })
            .into()
        });
    }

    /// `ShowSampleWindow4`.
    fn show_window_4(&self, cx: &mut App) {
        let [min_width, min_height, max_width, max_height] = self.limits.map(|v| v as i32);
        open("", None, cx, move |window, cx| {
            AppWindow::resize(window, 800, 500);
            AppWindow::set_preferred_minimum_size(window, Some((min_width, min_height)));
            AppWindow::set_preferred_maximum_size(window, Some((max_width, max_height)));
            AppWindow::set_maximizable(window, false);
            cx.new(|_| SampleWindow4).into()
        });
    }

    /// `ShowSampleWindow5`: a modal window owned by the Gallery window,
    /// 400 by 300 DIPs.
    fn show_modal(cx: &mut App) {
        let mut options = window_options("", Some(size(px(400.0), px(300.0))), cx);
        options.kind = WindowKind::Dialog;
        options.is_minimizable = false;
        options.is_resizable = false;
        open_with(options, cx, |window, cx| {
            // `OverlappedPresenter.CreateForDialog` sizes the whole window.
            let scale = window.scale_factor();
            AppWindow::resize(window, (400.0 * scale) as i32, (300.0 * scale) as i32);
            cx.new(|_| ModalWindow).into()
        });
    }

    /// `ShowSampleWindow6`: `AppWindowPresenterKind.FullScreen`.
    fn show_window_6(cx: &mut App) {
        open("", None, cx, |window, cx| {
            window.toggle_fullscreen();
            cx.new(|_| SampleWindow6).into()
        });
    }

    /// `ShowSampleWindow7`: `CompactOverlayPresenter`, always on top and sized to
    /// a share of the display's work area.
    fn show_window_7(&self, cx: &mut App) {
        let share: f32 = [0.05, 0.15, 0.25][self.compact_size];
        open("", None, cx, move |window, cx| {
            let area = AppWindow::work_area(window);
            let scale = share.sqrt();
            AppWindow::set_maximizable(window, false);
            AppWindow::set_minimizable(window, false);
            AppWindow::set_always_on_top(window, true);
            AppWindow::resize(
                window,
                (area.width as f32 * scale) as i32,
                (area.height as f32 * scale) as i32,
            );
            cx.new(|_| SampleWindow7).into()
        });
    }
}

fn on_page(
    page: &Entity<AppWindowPage>,
    f: fn(&AppWindowPage, &mut App),
) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static {
    let page = page.clone();
    move |_, _, cx| {
        let state = page.read(cx).clone();
        f(&state, cx);
    }
}

impl Render for AppWindowPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page = cx.entity();
        let warning = RichTextBlock::new("OverlappedWarning")
            .text_selection_enabled(false)
            .paragraph(Paragraph::new([
                Run::new("For an "),
                Run::new("AppWindow").bold(),
                Run::new(" with "),
                Run::new("OverlappedPresenter").bold(),
                Run::new(", if the title bar ("),
                Run::new("HasTitleBar = true").bold(),
                Run::new(") is enabled, the window must have a border ("),
                Run::new("HasBorder = true").bold(),
                Run::new("). Setting "),
                Run::new("HasBorder").bold(),
                Run::new(" to "),
                Run::new("false").bold(),
                Run::new(" while "),
                Run::new("HasTitleBar").bold(),
                Run::new(" is "),
                Run::new("true").bold(),
                Run::new(" will result in a fatal error."),
            ]));
        div()
            .flex()
            .flex_col()
            .child(heading("General usage of AppWindow", 16.0, window, cx))
            .child(
                ControlExample::new(
                    "app-window-1",
                    sample_definition!("AppWindow/CreatingCustomizingAppwindowWindow.txt"),
                )
                .example(
                    Button::new("ShowSampleWindow1")
                        .content("Show window")
                        .on_click(on_page(&page, AppWindowPage::show_window_1)),
                )
                .options(self.general_options(cx))
                .source(include_str!("app_window.rs")),
            )
            .child(
                ControlExample::new(
                    "app-window-2",
                    sample_definition!("AppWindow/CenteringAppwindowScreenAvailable.txt"),
                )
                .example(
                    Button::new("ShowSampleWindow2")
                        .content("Show centered sample window")
                        .on_click(|_, _, cx| AppWindowPage::show_window_2(cx)),
                ),
            )
            .child(heading("AppWindow Presenters", 24.0, window, cx))
            .child(
                ControlExample::new(
                    "app-window-3",
                    sample_definition!("AppWindow/AppwindowOverlapedpresenter.txt"),
                )
                .stretch()
                .example(
                    div()
                        .flex()
                        .flex_col()
                        .items_start()
                        .gap(px(8.0))
                        .child("OverlappedPresenter is the default presenter for AppWindow, providing a standard resizable window with system buttons. It is used for typical app windows and can be customized to control resizing and button visibility.")
                        .child(
                            div().w_full().child(
                                InfoBar::new("OverlappedInfoBar")
                                    .title("Warning")
                                    .severity(InfoBarSeverity::Warning)
                                    .closable(false)
                                    .is_open(true)
                                    .content(div().mt(px(-16.0)).mr(px(16.0)).mb(px(16.0)).child(warning)),
                            ),
                        )
                        .child(
                            Button::new("ShowSampleWindow3")
                                .content("Show window")
                                .on_click(on_page(&page, AppWindowPage::show_window_3)),
                        ),
                )
                .options(self.presenter_options(cx)),
            )
            .child(
                ControlExample::new(
                    "app-window-4",
                    sample_definition!("AppWindow/AppWindowSettingMinimumMaximumWidth.txt"),
                )
                .example(described(
                    "The minimum and maximum width and height can be set on an AppWindow. When setting the maximum width or height, it's recommended to disable the window maximization.",
                    Button::new("ShowSampleWindow4")
                        .content("Show window")
                        .on_click(on_page(&page, AppWindowPage::show_window_4)),
                ))
                .options(self.limit_options(cx)),
            )
            .child(
                ControlExample::new(
                    "app-window-5",
                    sample_definition!("AppWindow/ModalWindowOverlappedpresenterAppwindow.txt"),
                )
                .example(
                    div()
                        .flex()
                        .flex_col()
                        .items_start()
                        .child("A modal window is a separate window that blocks interaction with its owner window until it is closed, often used for critical actions like confirmations, authentication, or settings. Unlike a ContentDialog, which is a lightweight pop-up within the same window, a modal window is a fully independent window, making it suitable for multi-window applications or scenarios requiring more flexibility in layout and behavior.")
                        .child(
                            div().mt(px(8.0)).child(
                                Button::new("ShowSampleWindow5")
                                    .content("Show modal window")
                                    .on_click(|_, _, cx| AppWindowPage::show_modal(cx)),
                            ),
                        ),
                ),
            )
            .child(
                ControlExample::new(
                    "app-window-6",
                    sample_definition!("AppWindow/AppwindowFullscreenpresenter.txt"),
                )
                .example(described(
                    "The FullScreenPresenter makes an AppWindow cover the entire screen, removing the title bar and system UI to create an immersive experience. To ensure usability, an exit mechanism, such as handling the Escape key or close button, should be included, and fullscreen mode should be used in scenarios like media playback or focused tasks.",
                    Button::new("ShowSampleWindow6")
                        .content("Show window (Fullscreen mode)")
                        .on_click(|_, _, cx| AppWindowPage::show_window_6(cx)),
                )),
            )
            .child(
                ControlExample::new(
                    "app-window-7",
                    sample_definition!("AppWindow/AppwindowCompactoverlaypresenter.txt"),
                )
                .example(described(
                    "CompactOverlayPresenter (Picture-in-Picture mode) keeps an AppWindow always on top while using minimal screen space. To ensure a good user experience, the window should have a small yet functional size (e.g., for media players or floating tools).",
                    Button::new("ShowSampleWindow7")
                        .content("Show window (Picture-in-Picture mode)")
                        .on_click(on_page(&page, AppWindowPage::show_window_7)),
                ))
                .options(self.compact_options(cx)),
            )
    }
}
