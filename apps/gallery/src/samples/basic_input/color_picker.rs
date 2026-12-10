//! Port of WinUI-Gallery `Samples/ColorPicker/ColorPickerPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div, px,
};
use gpui_winui::{
    CheckBox, ColorPicker, ColorSpectrumShape, RadioButtons, ToggleState, active_theme,
    paint::{BackgroundSizing, Chrome},
    theme::{Brush, Color, CornerRadius, Thickness, keys},
};

use crate::{control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| ColorPickerPage {
        color: Color::from_argb(0xFFFF_FFFF),
        more_button: false,
        color_slider: true,
        color_channel_input: true,
        hex_input: true,
        alpha: false,
        alpha_slider: true,
        alpha_text_input: true,
        shape: 0,
    })
    .into()
}

struct ColorPickerPage {
    color: Color,
    more_button: bool,
    color_slider: bool,
    color_channel_input: bool,
    hex_input: bool,
    alpha: bool,
    alpha_slider: bool,
    alpha_text_input: bool,
    shape: usize,
}

impl Render for ColorPickerPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let check = |id: &'static str,
                     label: &'static str,
                     checked: bool,
                     disabled: bool,
                     apply: fn(&mut ColorPickerPage, bool)| {
            let entity = entity.clone();
            CheckBox::new(id)
                .content(label)
                .checked(checked)
                .disabled(disabled)
                .on_change(move |state: ToggleState, _, cx| {
                    entity.update(cx, |page, cx| {
                        apply(page, state.is_checked());
                        cx.notify();
                    })
                })
        };
        let picked = entity.clone();
        let shape = entity.clone();
        let theme = active_theme(cx).clone();
        // previewRect: Height="100" Margin="0,12,0,0", Stroke TextControlBorderBrush.
        let preview = Chrome {
            background: Brush::Solid(self.color),
            background_sizing: BackgroundSizing::OuterBorderEdge,
            border_brush: theme.brush(keys::TEXT_CONTROL_BORDER_BRUSH),
            border_thickness: Thickness::uniform(1.0),
            corner_radius: CornerRadius::default(),
        };
        div().flex().flex_col().child(
            ControlExample::new(
                "colorpicker-1",
                sample_definition!("ColorPicker/ColorPickerProperties.txt"),
            )
            .example(
                ColorPicker::new("colorPicker")
                    .color(self.color)
                    .color_spectrum_shape(if self.shape == 0 {
                        ColorSpectrumShape::Box
                    } else {
                        ColorSpectrumShape::Ring
                    })
                    .alpha_enabled(self.alpha)
                    .alpha_slider_visible(self.alpha_slider)
                    .alpha_text_input_visible(self.alpha_text_input)
                    .color_channel_text_input_visible(self.color_channel_input)
                    .color_slider_visible(self.color_slider)
                    .hex_input_visible(self.hex_input)
                    .more_button_visible(self.more_button)
                    .on_change(move |color, _, cx| {
                        picked.update(cx, |page, cx| {
                            page.color = color;
                            cx.notify();
                        })
                    }),
            )
            .options(
                div()
                    .w(px(250.0))
                    .mt(px(-5.0))
                    .flex()
                    .flex_col()
                    .child(check(
                        "moreBtn",
                        "IsMoreButtonVisible",
                        self.more_button,
                        false,
                        |page, on| page.more_button = on,
                    ))
                    .child(check(
                        "colorSlider",
                        "IsColorSliderVisible",
                        self.color_slider,
                        false,
                        |page, on| page.color_slider = on,
                    ))
                    .child(check(
                        "colorChannelInput",
                        "IsColorChannelTextInputVisible",
                        self.color_channel_input,
                        false,
                        |page, on| page.color_channel_input = on,
                    ))
                    .child(check(
                        "hexInput",
                        "IsHexInputVisible",
                        self.hex_input,
                        false,
                        |page, on| page.hex_input = on,
                    ))
                    .child(check(
                        "alpha",
                        "Alpha Enabled",
                        self.alpha,
                        false,
                        |page, on| page.alpha = on,
                    ))
                    .child(check(
                        "alphaSlider",
                        "IsAlphaSliderVisible",
                        self.alpha_slider,
                        !self.alpha,
                        |page, on| page.alpha_slider = on,
                    ))
                    .child(check(
                        "alphaTextInput",
                        "IsAlphaTextInputVisible",
                        self.alpha_text_input,
                        !self.alpha,
                        |page, on| page.alpha_text_input = on,
                    ))
                    .child(
                        RadioButtons::new("ColorSpectrumShapeRadioButtons")
                            .header("Colorspectrum shape")
                            .items(["Box", "Ring"])
                            .selected_index(Some(self.shape))
                            .on_change(move |index, _, cx| {
                                shape.update(cx, |page, cx| {
                                    page.shape = index;
                                    cx.notify();
                                })
                            }),
                    )
                    .child(
                        div()
                            .mt(px(12.0))
                            .flex()
                            .flex_col()
                            .child("ColorPicker applied on a Rectangle")
                            .child(
                                div().mt(px(12.0)).h(px(100.0)).w_full().child(
                                    gpui::canvas(
                                        |bounds, _, _| bounds,
                                        move |bounds, _, window, _| preview.paint(bounds, window),
                                    )
                                    .size_full(),
                                ),
                            ),
                    ),
            )
            .source(include_str!("color_picker.rs")),
        )
    }
}
