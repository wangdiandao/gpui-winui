//! Port of WinUI-Gallery `Samples/AppWindowTitleBar/AppWindowTitleBarPage.xaml(.cs)`
//! with the sample windows it opens (`AppWindowTitleBarWindow`,
//! `AppWindowTitleBarExtendWindow`, and `AppWindowTitleBarThemeWindow`) and the
//! Gallery's `ColorSelector` control.

use std::path::Path;

use gpui::{
    AnyView, App, AppContext, Context, Entity, InteractiveElement, IntoElement, ParentElement,
    Render, Role, SharedString, StatefulInteractiveElement, Styled, Subscription, TitlebarOptions,
    Window, WindowOptions, div, img, px,
};
use gpui_winui::{
    AppBarSeparator, AppWindow, AppWindowTitleBar, Button, CheckBox, ColorPicker,
    ColorSpectrumShape, ComboBox, Flyout, FlyoutPlacementMode, SplitButton, SystemBackdrop,
    TitleBarColors, TitleBarHeightOption, TitleBarTheme, ToggleState, WinUiRoot, active_theme,
    common::pointer::retained_focus,
    paint::hsla,
    theme::{Color, CornerRadius, Thickness, keys},
};

use crate::{
    catalog::GALLERY_ROOT,
    control_example::{ControlExample, horizontal_stack},
    sample_definition,
    ui::focusable,
};

/// The `ColorSelector`s of the first example: name and initial color, in the
/// order of `AppWindowTitleBarWindow`'s properties.
const COLORS: [(&str, u32); 12] = [
    ("BackgroundColor", 0xFFF2_F6FA),
    ("ForegroundColor", 0xFF1E_2933),
    ("ButtonBackgroundColor", 0xFF3B_82F6),
    ("ButtonForegroundColor", 0xFFFF_FFFF),
    ("ButtonHoverBackgroundColor", 0xFF25_63EB),
    ("ButtonHoverForegroundColor", 0xFFFF_FFFF),
    ("InactiveBackgroundColor", 0xFFE5_EAF0),
    ("InactiveForegroundColor", 0xFF6B_7280),
    ("ButtonInactiveBackgroundColor", 0xFFCB_D5E1),
    ("ButtonInactiveForegroundColor", 0xFF47_5569),
    ("ButtonPressedBackgroundColor", 0xFF1D_4ED8),
    ("ButtonPressedForegroundColor", 0xFFFF_FFFF),
];

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| AppWindowTitleBarPage {
        colors: COLORS.map(|(_, argb)| Color::from_argb(argb)),
        extend: true,
        height: 0,
        theme: 1,
        open: [false; 3],
    })
    .into()
}

struct AppWindowTitleBarPage {
    colors: [Color; 12],
    /// `ExtendContentCheckBox`.
    extend: bool,
    /// `HeightComboBox.SelectedIndex`.
    height: usize,
    /// `ThemeComboBox.SelectedIndex`.
    theme: usize,
    /// Whether each example's window is open (its "Show window" is disabled).
    open: [bool; 3],
}

impl AppWindowTitleBarPage {
    fn title_bar_colors(&self) -> TitleBarColors {
        let c = |index: usize| Some(self.colors[index]);
        TitleBarColors {
            background: c(0),
            foreground: c(1),
            button_background: c(2),
            button_foreground: c(3),
            button_hover_background: c(4),
            button_hover_foreground: c(5),
            inactive_background: c(6),
            inactive_foreground: c(7),
            button_inactive_background: c(8),
            button_inactive_foreground: c(9),
            button_pressed_background: c(10),
            button_pressed_foreground: c(11),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Sample {
    Colors,
    Extend,
    Theme,
}

/// A sample window: its title bar follows the page's options while it is open.
struct SampleWindow {
    page: Entity<AppWindowTitleBarPage>,
    sample: Sample,
    _observe: Subscription,
    _release: Subscription,
}

impl Render for SampleWindow {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page = self.page.read(cx);
        let icon = img(Path::new(GALLERY_ROOT).join("Assets/Tiles/GalleryIcon.ico")).size_full();
        let (text, bar) = match self.sample {
            Sample::Colors => (
                "This is a sample window to demonstrate AppWindowTitleBar color customization.",
                AppWindowTitleBar::new("titleBar", "AppWindowTitleBarWindow")
                    .colors(page.title_bar_colors()),
            ),
            Sample::Extend => (
                "This is a sample window to demonstrate content extending into the title bar area and title bar height options.",
                AppWindowTitleBar::new("titleBar", "AppWindowTitleBarExtendWindow")
                    .colors(TitleBarColors {
                        button_background: Some(Color::TRANSPARENT),
                        ..Default::default()
                    })
                    .extends_content_into_title_bar(page.extend)
                    .preferred_height_option(TitleBarHeightOption::ALL[page.height]),
            ),
            Sample::Theme => (
                "This is a sample window to demonstrate AppWindowTitleBar theme customization.",
                AppWindowTitleBar::new("titleBar", "AppWindowTitleBarThemeHeightWindow")
                    .preferred_theme(TitleBarTheme::ALL[page.theme]),
            ),
        };
        let extends = self.sample == Sample::Extend && page.extend;
        let bar = bar.icon(icon);
        let content = div()
            .flex_1()
            .min_h_0()
            .flex()
            .items_center()
            .justify_center()
            .p(px(20.0))
            .text_size(px(16.0))
            .text_center()
            .child(div().min_w_0().child(text));
        let root = div().size_full().relative().flex().flex_col();
        if extends {
            root.child(content)
                .child(div().absolute().top_0().left_0().right_0().child(bar))
        } else {
            root.child(bar).child(content)
        }
    }
}

/// Opens a sample window: always on top, not resizable, 600 by 400 pixels.
fn open_window(
    page: Entity<AppWindowTitleBarPage>,
    sample: Sample,
    title: &'static str,
    cx: &mut App,
) {
    let options = WindowOptions {
        titlebar: Some(TitlebarOptions {
            title: Some(title.into()),
            appears_transparent: true,
            ..Default::default()
        }),
        ..Default::default()
    };
    WinUiRoot::open_window(options, SystemBackdrop::Mica, cx, move |window, cx| {
        AppWindow::set_always_on_top(window, true);
        AppWindow::set_resizable(window, false);
        AppWindow::resize(window, 600, 400);
        cx.new(|cx| SampleWindow {
            _observe: cx.observe(&page, |_, _, cx| cx.notify()),
            _release: cx.on_release({
                let page = page.clone();
                move |_, cx| {
                    // `Window_Closed`: enable the button again.
                    page.update(cx, |page, cx| {
                        page.open[sample as usize] = false;
                        cx.notify();
                    })
                }
            }),
            page,
            sample,
        })
    })
    .detach();
}

/// The Gallery's `ColorSelector`: a split button showing the color, with a
/// `ColorPicker` in its flyout.
fn color_selector(
    page: &Entity<AppWindowTitleBarPage>,
    index: usize,
    color: Color,
) -> impl IntoElement {
    let name = COLORS[index].0;
    let page = page.clone();
    div().mt(px(2.0)).mb(px(8.0)).child(
        SplitButton::new(name)
            .accessibility_label(name)
            .padding(Thickness::uniform(0.0))
            .content(
                // `CurrentColor`: Width="64" Height="32" CornerRadius="4,0,0,4".
                div()
                    .w(px(64.0))
                    .h(px(32.0))
                    .rounded_l(px(4.0))
                    .bg(hsla(color))
                    .into_any_element(),
            )
            .flyout(
                Flyout::new(SharedString::from(format!("{name}Flyout")))
                    .placement(FlyoutPlacementMode::Bottom)
                    .content(move |_, _, _| {
                        ColorPicker::new(SharedString::from(format!("{name}Picker")))
                            .color(color)
                            .color_spectrum_shape(ColorSpectrumShape::Ring)
                            .alpha_enabled(false)
                            .alpha_slider_visible(true)
                            .alpha_text_input_visible(false)
                            .color_channel_text_input_visible(false)
                            .color_slider_visible(true)
                            .hex_input_visible(false)
                            .more_button_visible(false)
                            .on_change(move |color, _, cx| {
                                page.update(cx, |page, cx| {
                                    page.colors[index] = color;
                                    cx.notify();
                                })
                            })
                    }),
            ),
    )
}

fn show_button(
    id: &'static str,
    page: &Entity<AppWindowTitleBarPage>,
    sample: Sample,
    title: &'static str,
    open: bool,
) -> impl IntoElement {
    let page = page.clone();
    Button::new(id)
        .content("Show window")
        .disabled(open)
        .on_click(move |_, _, cx| {
            page.update(cx, |page, cx| {
                page.open[sample as usize] = true;
                cx.notify();
            });
            open_window(page.clone(), sample, title, cx);
        })
}

impl Render for AppWindowTitleBarPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page = cx.entity();
        let link = hsla(active_theme(cx).color(keys::ACCENT_TEXT_FILL_COLOR_PRIMARY_BRUSH));
        let column = |range: std::ops::Range<usize>| {
            let mut column = div().flex().flex_col().gap(px(8.0));
            for index in range {
                column = column.child(COLORS[index].0).child(color_selector(
                    &page,
                    index,
                    self.colors[index],
                ));
            }
            column
        };
        let color_options = div()
            .flex()
            .flex_row()
            .gap(px(16.0))
            .child(column(0..6))
            .child(AppBarSeparator::new("ColorSeparator"))
            .child(column(6..12));

        let focus = retained_focus("TitleBarLink-focus", window, cx);
        let title_bar_link = focusable(
            div()
                .id("TitleBarLink")
                .relative()
                .text_color(link)
                .cursor_pointer()
                .child("TitleBar")
                .on_click(|_, window, cx| crate::shell::navigate("TitleBar", window, cx)),
            &focus,
            Role::Link,
            "TitleBar",
            CornerRadius::default(),
            window,
            cx,
        );

        let extend = page.clone();
        let height = page.clone();
        let theme = page.clone();
        div()
            .flex()
            .flex_col()
            .child(
                div()
                    .mt(px(8.0))
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .child("For the default title bar and basic scenarios, use the ")
                    .child(title_bar_link)
                    .child(" control."),
            )
            .child(
                ControlExample::new(
                    "app-window-title-bar-1",
                    sample_definition!("AppWindowTitleBar/AppwindowtitlebarColorCustomization.txt"),
                )
                .example(horizontal_stack().child(show_button(
                    "ShowWindowButton",
                    &page,
                    Sample::Colors,
                    "AppWindowTitleBarWindow",
                    self.open[0],
                )))
                .options(color_options)
                .wide_options()
                .source(include_str!("app_window_title_bar.rs")),
            )
            .child(
                ControlExample::new(
                    "app-window-title-bar-2",
                    sample_definition!(
                        "AppWindowTitleBar/ExtendingContentAppwindowtitlebarArea.txt"
                    ),
                )
                .example(horizontal_stack().child(show_button(
                    "ShowExtendButton",
                    &page,
                    Sample::Extend,
                    "AppWindowTitleBarExtendWindow",
                    self.open[1],
                )))
                .options(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(8.0))
                        .child(
                            div().mb(px(12.0)).child(
                                CheckBox::new("ExtendContentCheckBox")
                                    .content("Extend content into title bar")
                                    .checked(if self.extend {
                                        ToggleState::Checked
                                    } else {
                                        ToggleState::Unchecked
                                    })
                                    .on_change(move |state, _, cx| {
                                        extend.update(cx, |page, cx| {
                                            page.extend = state == ToggleState::Checked;
                                            cx.notify();
                                        })
                                    }),
                            ),
                        )
                        .child(
                            ComboBox::new("HeightComboBox")
                                .header("TitleBarHeightOption")
                                .width(200.0)
                                .items(TitleBarHeightOption::ALL.map(TitleBarHeightOption::name))
                                .selected_index(Some(self.height))
                                .on_selection_changed(move |index, _, cx| {
                                    height.update(cx, |page, cx| {
                                        page.height = index.unwrap_or(0);
                                        cx.notify();
                                    })
                                }),
                        ),
                ),
            )
            .child(
                ControlExample::new(
                    "app-window-title-bar-3",
                    sample_definition!(
                        "AppWindowTitleBar/AppwindowtitlebarPreferredThemeHeight.txt"
                    ),
                )
                .example(horizontal_stack().child(show_button(
                    "ShowThemeHeightButton",
                    &page,
                    Sample::Theme,
                    "AppWindowTitleBarThemeHeightWindow",
                    self.open[2],
                )))
                .options(
                    ComboBox::new("ThemeComboBox")
                        .header("TitleBarTheme")
                        .width(200.0)
                        .items(TitleBarTheme::ALL.map(TitleBarTheme::name))
                        .selected_index(Some(self.theme))
                        .on_selection_changed(move |index, _, cx| {
                            theme.update(cx, |page, cx| {
                                page.theme = index.unwrap_or(1);
                                cx.notify();
                            })
                        }),
                ),
            )
    }
}
