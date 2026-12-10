//! Port of WinUI-Gallery `Samples/Popup/PopupPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, canvas,
    div, px,
};
use gpui_winui::{
    Button, NumberBox, Popup, SpinButtonPlacement, ToggleSwitch, active_theme,
    paint::{BackgroundSizing, Chrome},
    text::TextSpec,
    theme::{Thickness, keys},
};

use crate::{control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| PopupPage {
        open: false,
        // IsLightDismissEnabledToggleSwitch IsOn="True".
        light_dismiss: true,
        vertical_offset: 0.0,
        horizontal_offset: 200.0,
    })
    .into()
}

struct PopupPage {
    open: bool,
    light_dismiss: bool,
    vertical_offset: f64,
    horizontal_offset: f64,
}

impl Render for PopupPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = active_theme(cx).clone();
        let entity = cx.entity();
        let set_open = |open: bool| {
            let entity = entity.clone();
            move |cx: &mut App| {
                entity.update(cx, |page, cx| {
                    page.open = open;
                    cx.notify();
                })
            }
        };
        let show = set_open(true);
        let close = set_open(false);
        let closed = set_open(false);
        // The Popup's Grid: MinWidth="240" Padding="16", AcrylicBackgroundFillColorDefaultBrush,
        // SurfaceStrokeColorDefaultBrush, BorderThickness="1", OverlayCornerRadius.
        let chrome = Chrome {
            background: theme.brush(keys::ACRYLIC_BACKGROUND_FILL_COLOR_DEFAULT_BRUSH),
            background_sizing: BackgroundSizing::InnerBorderEdge,
            border_brush: theme.brush(keys::SURFACE_STROKE_COLOR_DEFAULT_BRUSH),
            border_thickness: Thickness::uniform(1.0),
            corner_radius: theme.corner_radius(keys::OVERLAY_CORNER_RADIUS),
        };
        let title = TextSpec::control(&theme).with_size(16.0);
        let popup_child = div()
            .relative()
            .min_w(px(240.0))
            .p(px(16.0 + 1.0))
            .child(
                canvas(|b, _, _| b, move |b, _, window, _| chrome.paint(b, window))
                    .absolute()
                    .inset_0()
                    .size_full(),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_start()
                    .gap(px(8.0))
                    .child(
                        div()
                            .font(title.font())
                            .text_size(title.size)
                            .line_height(title.line_height(window))
                            .child("Simple Popup"),
                    )
                    .child(
                        Button::new("ClosePopup")
                            .content("Close")
                            .on_click(move |_, _, cx| close(cx)),
                    ),
            );
        div().flex().flex_col().child(
            ControlExample::new(
                "popup-1",
                sample_definition!("Popup/PopupOffsetPositioning.txt"),
            )
            .example(
                // `Grid x:Name="Output"`: the Button and the Popup share one cell.
                div()
                    .relative()
                    .child(
                        Button::new("ShowPopup")
                            .content("Show Popup (using Offset)")
                            .on_click(move |_, _, cx| show(cx)),
                    )
                    .child(
                        div().absolute().top_0().left_0().child(
                            Popup::new("StandardPopup")
                                .open(self.open)
                                .light_dismiss(self.light_dismiss)
                                .horizontal_offset(self.horizontal_offset as f32)
                                .vertical_offset(self.vertical_offset as f32)
                                .on_closed(move |_, cx| closed(cx))
                                .child(popup_child),
                        ),
                    ),
            )
            .options({
                let vertical = entity.clone();
                let horizontal = entity.clone();
                let dismiss = entity.clone();
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(
                        ToggleSwitch::new("IsLightDismissEnabledToggleSwitch")
                            .header("IsLightDismissEnabled")
                            .off_content("False")
                            .on_content("True")
                            .is_on(self.light_dismiss)
                            .on_change(move |on, _, cx| {
                                dismiss.update(cx, |page, cx| {
                                    page.light_dismiss = on;
                                    cx.notify();
                                })
                            }),
                    )
                    .child(
                        NumberBox::new("VerticalOffset")
                            .header("VerticalOffset")
                            .large_change(100.0)
                            .maximum(100.0)
                            .minimum(-100.0)
                            .small_change(10.0)
                            .spin_button_placement(SpinButtonPlacement::Inline)
                            .value(self.vertical_offset)
                            .on_value_changed(move |value, _, cx| {
                                vertical.update(cx, |page, cx| {
                                    page.vertical_offset = value;
                                    cx.notify();
                                })
                            }),
                    )
                    .child(
                        NumberBox::new("HorizontalOffset")
                            .header("HorizontalOffset")
                            .large_change(100.0)
                            .maximum(500.0)
                            .minimum(-100.0)
                            .small_change(10.0)
                            .spin_button_placement(SpinButtonPlacement::Inline)
                            .value(self.horizontal_offset)
                            .on_value_changed(move |value, _, cx| {
                                horizontal.update(cx, |page, cx| {
                                    page.horizontal_offset = value;
                                    cx.notify();
                                })
                            }),
                    )
            })
            .source(include_str!("popup.rs")),
        )
    }
}
