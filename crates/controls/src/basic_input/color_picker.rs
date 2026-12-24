//! `ColorPicker`.
//!
//! Port of `DefaultColorPickerStyle` in `controls/dev/ColorPicker/ColorPicker.xaml`,
//! `ColorSpectrum.xaml`, and `ColorPickerSliderStyle` (microsoft-ui-xaml
//! `winui3/release/2.5.4-experimental`), with the behavior of `ColorPicker.cpp` and
//! `ColorSpectrum.cpp`. The default (vertical) layout stacks the `ColorSpectrum`
//! (hue on x and saturation on y in a box, or hue by angle and saturation by radius
//! in a ring) beside the `ColorPreviewRectangle`, then the value slider, the alpha
//! slider, the optional "More" toggle, and the text entry grid (red, green, blue,
//! opacity, and hex), whose `ColorRepresentationComboBox` switches the channel boxes
//! between RGB and HSV.

use std::{cell::RefCell, rc::Rc};

use gpui::{
    App, AppContext as _, Bounds, DispatchPhase, Div, ElementId, Entity, FocusHandle,
    Focusable as _, InteractiveElement, IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, ParentElement, PathBuilder, Pixels, Point, RenderOnce, Role, Stateful,
    StatefulInteractiveElement, Styled, Subscription, WeakEntity, Window, canvas, div,
    linear_color_stop, linear_gradient, point, prelude::FluentBuilder as _, px, size,
};
use gpui_base::{
    TestSupportExt,
    input::{Input, InputAccessibility, InputEvent, InputState},
};
use gpui_winui_core::{
    focus::paint_focus_visual,
    icons::glyphs,
    paint::{BackgroundSizing, Chrome, hsla},
    text::TextSpec,
    theme,
};
use gpui_winui_theme::{Brush, Color, CornerRadius, Theme, Thickness, keys};

use crate::{
    basic_input::{ToggleButton, ToggleState},
    common::{pointer::keyboard_focused, presenter::chrome_layer_with_focus, style::StateKeys},
};

/// `ColorSpectrum` MinWidth/MinHeight in the template: the spectrum, the 12px gap,
/// and the 44px preview fill `ColorPickerVerticalOrientationMinWidth`.
const SPECTRUM_SIZE: f32 = 256.0;
/// `ColorPreviewRectangleGrid` Width and Margin.
const PREVIEW_WIDTH: f32 = 44.0;
const PREVIEW_MARGIN: f32 = 12.0;
/// `SelectionEllipsePanel` size and the `SelectionEllipse` StrokeThickness.
const SELECTION_SIZE: f32 = 16.0;
const SELECTION_STROKE: f32 = 2.0;
/// Slider background `Rectangle` Height.
const SLIDER_BAR_HEIGHT: f32 = 12.0;
/// `ColorSpectrumGrid` and `AlphaSliderGrid` bottom margin; `ThirdDimensionSliderGrid` is 6.
const SECTION_GAP: f32 = 16.0;
const THIRD_DIMENSION_GAP: f32 = 6.0;
/// The focus visual of the sliders, as `Slider` without a `FocusVisualMargin` draws it.
const SLIDER_FOCUS_MARGIN: Thickness = Thickness::uniform(-3.0);
/// `RootGrid` Padding="0,4".
const ROOT_PADDING: f32 = 4.0;
/// Text boxes: Width="120", `HexTextBox` Width="132", label column gap 8, row margin 12.
const TEXT_BOX_WIDTH: f32 = 120.0;
const HEX_BOX_WIDTH: f32 = 132.0;
/// `ColorRepresentationComboBox Width="120"`.
const COMBO_BOX_WIDTH: f32 = 120.0;
const LABEL_GAP: f32 = 8.0;
const ROW_GAP: f32 = 12.0;
/// `MoreButton` MinHeight/MinWidth and `MoreGlyph` FontSize/Margin.
const MORE_MIN_HEIGHT: f32 = 32.0;
const MORE_MIN_WIDTH: f32 = 120.0;
const MORE_GLYPH_SIZE: f32 = 12.0;
const MORE_GLYPH_GAP: f32 = 8.0;
/// Checkerboard cell size of the alpha backgrounds (`ColorPicker::CreateCheckeredBackgroundAsync`).
const CHECKER_SIZE: f32 = 4.0;
/// Columns of the box spectrum and wedges of the ring spectrum.
const SPECTRUM_STEPS: usize = 120;

/// `ColorSpectrum.Shape`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ColorSpectrumShape {
    /// `Box` (the default).
    #[default]
    Box,
    /// `Ring`.
    Ring,
}

/// Hue (0..360), saturation, and value (0..1).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Hsv {
    h: f32,
    s: f32,
    v: f32,
}

impl Hsv {
    fn from_rgb(color: Color) -> Self {
        let (r, g, b) = (
            f32::from(color.r) / 255.0,
            f32::from(color.g) / 255.0,
            f32::from(color.b) / 255.0,
        );
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let delta = max - min;
        let h = if delta == 0.0 {
            0.0
        } else if max == r {
            60.0 * ((g - b) / delta).rem_euclid(6.0)
        } else if max == g {
            60.0 * ((b - r) / delta + 2.0)
        } else {
            60.0 * ((r - g) / delta + 4.0)
        };
        let s = if max == 0.0 { 0.0 } else { delta / max };
        Self { h, s, v: max }
    }

    /// `color`, keeping the hue of a gray and the saturation of black
    /// (`ColorPicker::OnColorChanged`).
    fn with_rgb(self, color: Color) -> Self {
        let mut hsv = Self::from_rgb(color);
        if hsv.s == 0.0 || hsv.v == 0.0 {
            hsv.h = self.h;
        }
        if hsv.v == 0.0 {
            hsv.s = self.s;
        }
        hsv
    }

    fn to_rgb(self, alpha: u8) -> Color {
        let c = self.v * self.s;
        let h = (self.h.rem_euclid(360.0)) / 60.0;
        let x = c * (1.0 - (h % 2.0 - 1.0).abs());
        let (r, g, b) = match h as u32 {
            0 => (c, x, 0.0),
            1 => (x, c, 0.0),
            2 => (0.0, c, x),
            3 => (0.0, x, c),
            4 => (x, 0.0, c),
            _ => (c, 0.0, x),
        };
        let m = self.v - c;
        let channel = |value: f32| ((value + m) * 255.0).round().clamp(0.0, 255.0) as u8;
        Color {
            a: alpha,
            r: channel(r),
            g: channel(g),
            b: channel(b),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Drag {
    Spectrum,
    Value,
    Alpha,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Channel {
    Red,
    Green,
    Blue,
    Hue,
    Saturation,
    Value,
    Alpha,
    Hex,
}

impl Channel {
    /// The `AutomationName*TextBox` strings.
    fn label(self) -> &'static str {
        match self {
            Self::Red => "Red",
            Self::Green => "Green",
            Self::Blue => "Blue",
            Self::Hue => "Hue",
            Self::Saturation => "Saturation",
            Self::Value => "Value (Brightness)",
            Self::Alpha => "Opacity",
            Self::Hex => "RGB hex",
        }
    }

    /// Whether an edit of `edited` leaves the text of `self` alone (`ColorUpdateReason`).
    fn shares_edit(self, edited: Self) -> bool {
        let group = |channel| match channel {
            Self::Red | Self::Green | Self::Blue => 0,
            Self::Hue | Self::Saturation | Self::Value => 1,
            Self::Alpha => 2,
            Self::Hex => 3,
        };
        group(self) == group(edited)
    }
}

type ChangeHandler = Rc<dyn Fn(Color, &mut Window, &mut App) + 'static>;

struct PickerState {
    hsv: Hsv,
    alpha: u8,
    /// The color and `IsAlphaEnabled` the text boxes show.
    shown: Option<(Color, Hsv, bool)>,
    expanded: bool,
    drag: Option<Drag>,
    spectrum: Option<Bounds<Pixels>>,
    value_bar: Option<Bounds<Pixels>>,
    alpha_bar: Option<Bounds<Pixels>>,
    inputs: Vec<(Channel, Entity<InputState>)>,
    _subscriptions: Vec<Subscription>,
    handler: Rc<RefCell<Option<ChangeHandler>>>,
    alpha_enabled: bool,
    /// `ColorRepresentationComboBox`: `HSVComboBoxItem` is selected.
    hsv_representation: bool,
    /// The text box being edited, whose text the user owns until it loses focus.
    editing: Option<Channel>,
    /// The tab stops: `ColorSpectrum`, `ThirdDimensionSlider`, and `AlphaSlider`.
    spectrum_focus: FocusHandle,
    value_focus: FocusHandle,
    alpha_focus: FocusHandle,
}

impl PickerState {
    /// `UpdateColorControls`: writes the current color into the text boxes, except those
    /// `keep` names.
    fn update_text(&self, keep: impl Fn(Channel) -> bool, window: &mut Window, cx: &mut App) {
        let color = self.hsv.to_rgb(self.alpha);
        for (channel, input) in &self.inputs {
            if !keep(*channel) {
                let text = channel_text(*channel, color, self.hsv, self.alpha_enabled);
                input.update(cx, |input, cx| {
                    if input.value() != text {
                        input.set_value(text, window, cx);
                    }
                });
            }
        }
    }
}

fn hex(color: Color, alpha: bool) -> String {
    if alpha {
        format!(
            "#{:02X}{:02X}{:02X}{:02X}",
            color.a, color.r, color.g, color.b
        )
    } else {
        format!("#{:02X}{:02X}{:02X}", color.r, color.g, color.b)
    }
}

fn channel_text(channel: Channel, color: Color, hsv: Hsv, alpha_enabled: bool) -> String {
    // UpdateColorControls: hue in degrees, saturation and value in percent.
    let percent = |value: f32| (value * 100.0).round().to_string();
    match channel {
        Channel::Red => color.r.to_string(),
        Channel::Green => color.g.to_string(),
        Channel::Blue => color.b.to_string(),
        Channel::Hue => (hsv.h.round() as u32 % 360).to_string(),
        Channel::Saturation => percent(hsv.s),
        Channel::Value => percent(hsv.v),
        Channel::Alpha => format!("{}%", (f32::from(color.a) / 255.0 * 100.0).round()),
        Channel::Hex => hex(color, alpha_enabled),
    }
}

/// Parses the text of `channel` into a new color, as the text box handlers of
/// `ColorPicker.cpp` do: `None` for text that is not a value in the channel's range.
fn parse_channel(channel: Channel, text: &str, hsv: Hsv, alpha: u8) -> Option<(Hsv, u8)> {
    let text = text.trim();
    let color = hsv.to_rgb(alpha);
    let byte = || text.parse::<u8>().ok();
    let number = |text: &str, max: u16| {
        let value = text.parse::<u16>().ok().filter(|value| *value <= max)?;
        Some(f32::from(value))
    };
    let color = match channel {
        Channel::Red => Color {
            r: byte()?,
            ..color
        },
        Channel::Green => Color {
            g: byte()?,
            ..color
        },
        Channel::Blue => Color {
            b: byte()?,
            ..color
        },
        // OnHueTextChanging / OnSaturationTextChanging / OnValueTextChanging: hue in
        // 0..=359, saturation and value in 0..=100.
        Channel::Hue => {
            let h = number(text, 359)?;
            return Some((Hsv { h, ..hsv }, alpha));
        }
        Channel::Saturation => {
            let s = number(text, 100)? / 100.0;
            return Some((Hsv { s, ..hsv }, alpha));
        }
        Channel::Value => {
            let v = number(text, 100)? / 100.0;
            return Some((Hsv { v, ..hsv }, alpha));
        }
        Channel::Alpha => {
            let percent = number(text.trim_end_matches('%').trim(), 100)?;
            return Some((hsv, (percent / 100.0 * 255.0).round() as u8));
        }
        Channel::Hex => {
            let digits = text.trim_start_matches('#');
            let value = u32::from_str_radix(digits, 16).ok()?;
            match digits.len() {
                6 => Color {
                    a: color.a,
                    ..Color::from_argb(0xFF00_0000 | value)
                },
                8 => Color::from_argb(value),
                _ => return None,
            }
        }
    };
    Some((hsv.with_rgb(color), color.a))
}

/// A WinUI `ColorPicker`: picks a color from a spectrum, with sliders, or as text.
///
/// The picker is controlled: pass the current [`color`](Self::color) and store the color
/// that [`on_change`](Self::on_change) receives.
///
/// ```
/// # use gpui::{App, IntoElement, Window};
/// use gpui_winui_controls::basic_input::ColorPicker;
/// use gpui_winui_theme::Color;
///
/// # fn view(accent: Color, set: impl Fn(Color, &mut Window, &mut App) + 'static) -> impl IntoElement {
/// ColorPicker::new("accent").color(accent).alpha_enabled(true).on_change(set)
/// # }
/// ```
#[derive(IntoElement)]
pub struct ColorPicker {
    id: ElementId,
    color: Color,
    shape: ColorSpectrumShape,
    alpha_enabled: bool,
    alpha_slider_visible: bool,
    alpha_text_input_visible: bool,
    color_slider_visible: bool,
    color_channel_text_input_visible: bool,
    hex_input_visible: bool,
    more_button_visible: bool,
    on_change: Option<ChangeHandler>,
}

impl ColorPicker {
    /// Creates a picker showing white.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            color: Color::from_argb(0xFFFF_FFFF),
            shape: ColorSpectrumShape::Box,
            alpha_enabled: false,
            alpha_slider_visible: true,
            alpha_text_input_visible: true,
            color_slider_visible: true,
            color_channel_text_input_visible: true,
            hex_input_visible: true,
            more_button_visible: false,
            on_change: None,
        }
    }

    /// Sets `Color`.
    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    /// Sets `ColorSpectrumShape`.
    pub fn color_spectrum_shape(mut self, shape: ColorSpectrumShape) -> Self {
        self.shape = shape;
        self
    }

    /// Sets `IsAlphaEnabled`.
    pub fn alpha_enabled(mut self, enabled: bool) -> Self {
        self.alpha_enabled = enabled;
        self
    }

    /// Sets `IsAlphaSliderVisible`.
    pub fn alpha_slider_visible(mut self, visible: bool) -> Self {
        self.alpha_slider_visible = visible;
        self
    }

    /// Sets `IsAlphaTextInputVisible`.
    pub fn alpha_text_input_visible(mut self, visible: bool) -> Self {
        self.alpha_text_input_visible = visible;
        self
    }

    /// Sets `IsColorSliderVisible`.
    pub fn color_slider_visible(mut self, visible: bool) -> Self {
        self.color_slider_visible = visible;
        self
    }

    /// Sets `IsColorChannelTextInputVisible`.
    pub fn color_channel_text_input_visible(mut self, visible: bool) -> Self {
        self.color_channel_text_input_visible = visible;
        self
    }

    /// Sets `IsHexInputVisible`.
    pub fn hex_input_visible(mut self, visible: bool) -> Self {
        self.hex_input_visible = visible;
        self
    }

    /// Sets `IsMoreButtonVisible`.
    pub fn more_button_visible(mut self, visible: bool) -> Self {
        self.more_button_visible = visible;
        self
    }

    /// Handles `ColorChanged`: receives the requested color.
    pub fn on_change(mut self, handler: impl Fn(Color, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

fn request(state: &Entity<PickerState>, hsv: Hsv, alpha: u8, window: &mut Window, cx: &mut App) {
    let color = hsv.to_rgb(alpha);
    let (changed, handler) = state.update(cx, |state, cx| {
        // The hue and saturation of a gray or black change without changing the color.
        let changed = state.hsv.to_rgb(state.alpha) != color;
        state.hsv = hsv;
        state.alpha = alpha;
        cx.notify();
        (changed, state.handler.borrow().clone())
    });
    if let Some(handler) = handler.filter(|_| changed) {
        handler(color, window, cx);
    }
}

/// `ColorSpectrum::OnKeyDown` and `ColorPickerSlider::OnKeyDown`: the color an arrow key
/// moves `part` to, by 1 or, with Ctrl, by 30 degrees or 10 percent.
fn step_part(part: Drag, key: &str, large: bool, hsv: Hsv, alpha: u8) -> Option<(Hsv, u8)> {
    let forward = match key {
        "left" | "down" => -1.0,
        "right" | "up" => 1.0,
        _ => return None,
    };
    let percent = if large { 10.0 } else { 1.0 } * forward;
    // The spectrum wraps from one edge to the other.
    let wrap = |value: f32, step: f32, max: f32| match value + step {
        next if next < 0.0 && value <= 0.0 => max,
        next if next > max && value >= max => 0.0,
        next => next.clamp(0.0, max),
    };
    Some(match (part, key) {
        (Drag::Spectrum, "left" | "right") => {
            let step = if large { 30.0 } else { 1.0 } * forward;
            let h = wrap(hsv.h, step, 359.0);
            (Hsv { h, ..hsv }, alpha)
        }
        (Drag::Spectrum, _) => {
            let s = wrap(hsv.s * 100.0, percent, 100.0) / 100.0;
            (Hsv { s, ..hsv }, alpha)
        }
        (Drag::Value, _) => {
            let v = (hsv.v * 100.0 + percent).clamp(0.0, 100.0) / 100.0;
            (Hsv { v, ..hsv }, alpha)
        }
        (Drag::Alpha, _) => {
            let value = (f32::from(alpha) / 2.55).round() + percent;
            (hsv, (value.clamp(0.0, 100.0) * 2.55).round() as u8)
        }
    })
}

/// What assistive technology reads for `part`: its text, its number, and its maximum.
fn part_value(part: Drag, hsv: Hsv, alpha: u8) -> (String, f64, f64) {
    let percent = |value: f32| f64::from((value * 100.0).round());
    match part {
        // `ColorSpectrumAutomationPeer::Value` reads the whole color; the number is the hue.
        Drag::Spectrum => (
            format!(
                "Hue {}, Saturation {}, Value {}",
                hsv.h.round(),
                percent(hsv.s),
                percent(hsv.v)
            ),
            f64::from(hsv.h.round()),
            359.0,
        ),
        Drag::Value => (percent(hsv.v).to_string(), percent(hsv.v), 100.0),
        Drag::Alpha => {
            let value = percent(f32::from(alpha) / 255.0);
            (format!("{value}%"), value, 100.0)
        }
    }
}

/// Makes `element` the tab stop of `part`.
fn focusable(
    element: Stateful<Div>,
    part: Drag,
    label: &'static str,
    focus: &FocusHandle,
    state: &Entity<PickerState>,
    cx: &App,
) -> impl IntoElement + Styled + use<> {
    let (text, number, max) = {
        let state = state.read(cx);
        part_value(part, state.hsv, state.alpha)
    };
    let state = state.clone();
    element
        .track_focus(focus)
        .role(Role::Slider)
        .aria_label(label)
        .aria_value(text)
        .aria_numeric_value(number)
        .aria_min_numeric_value(0.0)
        .aria_max_numeric_value(max)
        .test_support()
        .on_key_down(move |event, window, cx| {
            let modifiers = event.keystroke.modifiers;
            if modifiers.alt || modifiers.shift || modifiers.platform {
                return;
            }
            let (hsv, alpha) = {
                let state = state.read(cx);
                (state.hsv, state.alpha)
            };
            let key = event.keystroke.key.as_str();
            if let Some((hsv, alpha)) = step_part(part, key, modifiers.control, hsv, alpha) {
                cx.stop_propagation();
                request(&state, hsv, alpha, window, cx);
            }
        })
}

fn fraction(bar: Bounds<Pixels>, position: Point<Pixels>) -> f32 {
    let width = f32::from(bar.size.width);
    if width <= 0.0 {
        return 0.0;
    }
    (f32::from(position.x - bar.origin.x) / width).clamp(0.0, 1.0)
}

/// `ColorSpectrum::UpdateColorFromPoint`.
fn spectrum_at(
    bounds: Bounds<Pixels>,
    position: Point<Pixels>,
    shape: ColorSpectrumShape,
    hsv: Hsv,
) -> Hsv {
    let width = f32::from(bounds.size.width).max(1.0);
    let height = f32::from(bounds.size.height).max(1.0);
    let x = f32::from(position.x - bounds.origin.x);
    let y = f32::from(position.y - bounds.origin.y);
    match shape {
        ColorSpectrumShape::Box => Hsv {
            h: (x / width).clamp(0.0, 1.0) * 360.0,
            s: 1.0 - (y / height).clamp(0.0, 1.0),
            v: hsv.v,
        },
        ColorSpectrumShape::Ring => {
            let radius = width.min(height) / 2.0;
            let (dx, dy) = (x - radius, y - radius);
            let distance = (dx * dx + dy * dy).sqrt();
            // theta = hue + 180°, r = saturation.
            let angle = dy.atan2(dx).to_degrees() - 180.0;
            Hsv {
                h: angle.rem_euclid(360.0),
                s: (distance / radius).clamp(0.0, 1.0),
                v: hsv.v,
            }
        }
    }
}

fn paint_checker(bounds: Bounds<Pixels>, color: Color, window: &mut Window) {
    let (cols, rows) = (
        (f32::from(bounds.size.width) / CHECKER_SIZE).ceil() as usize,
        (f32::from(bounds.size.height) / CHECKER_SIZE).ceil() as usize,
    );
    for row in 0..rows {
        for col in (row % 2..cols).step_by(2) {
            let origin = point(
                bounds.origin.x + px(col as f32 * CHECKER_SIZE),
                bounds.origin.y + px(row as f32 * CHECKER_SIZE),
            );
            let cell = Bounds {
                origin,
                size: size(
                    px(CHECKER_SIZE).min(bounds.origin.x + bounds.size.width - origin.x),
                    px(CHECKER_SIZE).min(bounds.origin.y + bounds.size.height - origin.y),
                ),
            };
            window.paint_quad(gpui::fill(cell, hsla(color)));
        }
    }
}

fn paint_gradient_bar(
    bounds: Bounds<Pixels>,
    from: Color,
    to: Color,
    radius: f32,
    window: &mut Window,
) {
    window.paint_quad(
        gpui::fill(
            bounds,
            linear_gradient(
                90.0,
                linear_color_stop(hsla(from), 0.0),
                linear_color_stop(hsla(to), 1.0),
            ),
        )
        .corner_radii(px(radius)),
    );
}

fn paint_spectrum(bounds: Bounds<Pixels>, shape: ColorSpectrumShape, v: f32, window: &mut Window) {
    let gray = Hsv { h: 0.0, s: 0.0, v }.to_rgb(255);
    match shape {
        ColorSpectrumShape::Box => {
            let step = bounds.size.width / SPECTRUM_STEPS as f32;
            for index in 0..SPECTRUM_STEPS {
                let hue = (index as f32 + 0.5) / SPECTRUM_STEPS as f32 * 360.0;
                let top = Hsv { h: hue, s: 1.0, v }.to_rgb(255);
                let column = Bounds {
                    origin: point(bounds.origin.x + step * index as f32, bounds.origin.y),
                    size: size(step + px(0.5), bounds.size.height),
                };
                window.paint_quad(gpui::fill(
                    column,
                    linear_gradient(
                        180.0,
                        linear_color_stop(hsla(top), 0.0),
                        linear_color_stop(hsla(gray), 1.0),
                    ),
                ));
            }
        }
        ColorSpectrumShape::Ring => {
            let radius = bounds.size.width.min(bounds.size.height) / 2.0;
            let center = bounds.center();
            for index in 0..SPECTRUM_STEPS {
                let start = index as f32 / SPECTRUM_STEPS as f32 * 360.0;
                let end = (index + 1) as f32 / SPECTRUM_STEPS as f32 * 360.0 + 0.5;
                let hue = (start + end) / 2.0;
                // theta = hue + 180°.
                let at = |degrees: f32| {
                    let radians = (degrees + 180.0).to_radians();
                    point(
                        center.x + radius * radians.cos(),
                        center.y + radius * radians.sin(),
                    )
                };
                let mut path = PathBuilder::fill();
                path.move_to(center);
                path.line_to(at(start));
                path.line_to(at(end));
                path.close();
                let outer = Hsv { h: hue, s: 1.0, v }.to_rgb(255);
                // The wedge runs from the center outward along the hue direction.
                let angle = (hue + 180.0 + 90.0).rem_euclid(360.0);
                if let Ok(path) = path.build() {
                    window.paint_path(
                        path,
                        linear_gradient(
                            angle,
                            linear_color_stop(hsla(gray), 0.5),
                            linear_color_stop(hsla(outer), 1.0),
                        ),
                    );
                }
            }
        }
    }
}

fn text_box(
    input: &Entity<InputState>,
    width: f32,
    theme: &Theme,
    focused: bool,
    window: &Window,
) -> impl IntoElement + use<> {
    // TextBox chrome: TextControl* brushes, TextControlThemePadding, and the thicker
    // bottom border of the focused state.
    let state = if focused { "Focused" } else { "" };
    let named = |prefix: &str| theme.brush(crate::common::style::key(&format!("{prefix}{state}")));
    let padding = theme.thickness(keys::TEXT_CONTROL_THEME_PADDING);
    let border = if focused {
        theme.thickness(keys::TEXT_CONTROL_BORDER_THEME_THICKNESS_FOCUSED)
    } else {
        theme.thickness(keys::TEXT_CONTROL_BORDER_THEME_THICKNESS)
    };
    let text = TextSpec::control(theme);
    div()
        .relative()
        .flex_none()
        .w(px(width))
        .min_h(px(theme.double(keys::TEXT_CONTROL_THEME_MIN_HEIGHT) as f32))
        .pl(px(padding.left + border.left))
        .pt(px(padding.top + border.top))
        .pr(px(padding.right + border.right))
        .pb(px(padding.bottom + border.bottom))
        .font(text.font())
        .text_size(text.size)
        .line_height(text.line_height(window))
        .text_color(hsla(named("TextControlForeground").representative_color()))
        .child(chrome_layer_with_focus(
            Chrome {
                background: named("TextControlBackground"),
                background_sizing: BackgroundSizing::InnerBorderEdge,
                border_brush: named("TextControlBorderBrush"),
                border_thickness: border,
                corner_radius: theme.corner_radius(keys::CONTROL_CORNER_RADIUS),
            },
            None,
            theme,
        ))
        .child(Input::new(input))
}

impl RenderOnce for ColorPicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx).clone();
        let id = self.id.clone();
        let state = window.use_keyed_state((id.clone(), "state"), cx, |window, cx| {
            let picker: WeakEntity<PickerState> = cx.entity().downgrade();
            let mut inputs = Vec::new();
            let mut subscriptions = Vec::new();
            for channel in [
                Channel::Red,
                Channel::Green,
                Channel::Blue,
                Channel::Hue,
                Channel::Saturation,
                Channel::Value,
                Channel::Alpha,
                Channel::Hex,
            ] {
                let input = cx.new(|cx| {
                    let mut input = InputState::new(window, cx).default_value(channel_text(
                        channel,
                        self.color,
                        Hsv::from_rgb(self.color),
                        self.alpha_enabled,
                    ));
                    input.set_accessibility(
                        InputAccessibility::new(Some(Role::TextInput))
                            .with_label(Some(channel.label().into())),
                    );
                    input
                });
                let picker = picker.clone();
                subscriptions.push(window.subscribe(
                    &input,
                    cx,
                    move |input, event: &InputEvent, window, cx| {
                        let Some(picker) = picker.upgrade() else {
                            return;
                        };
                        match event {
                            // OnRgbTextChanging and the others: valid text applies as it
                            // is typed.
                            InputEvent::Change => {
                                let text = input.read(cx).value();
                                let parsed = picker.update(cx, |state, _| {
                                    state.editing = Some(channel);
                                    // Without IsAlphaEnabled the color stays opaque.
                                    parse_channel(channel, &text, state.hsv, state.alpha).filter(
                                        |(_, alpha)| state.alpha_enabled || *alpha == state.alpha,
                                    )
                                });
                                if let Some((hsv, alpha)) = parsed {
                                    request(&picker, hsv, alpha, window, cx);
                                }
                            }
                            // OnTextBoxLostFocus: every box shows the current color again.
                            InputEvent::Blur => picker.update(cx, |state, cx| {
                                state.editing = None;
                                state.update_text(|_| false, window, cx);
                            }),
                            _ => {}
                        }
                    },
                ));
                inputs.push((channel, input));
            }
            PickerState {
                hsv: Hsv::from_rgb(self.color),
                alpha: self.color.a,
                shown: None,
                expanded: false,
                drag: None,
                spectrum: None,
                value_bar: None,
                alpha_bar: None,
                inputs,
                _subscriptions: subscriptions,
                handler: Rc::default(),
                alpha_enabled: self.alpha_enabled,
                hsv_representation: false,
                editing: None,
                spectrum_focus: cx.focus_handle().tab_stop(true),
                value_focus: cx.focus_handle().tab_stop(true),
                alpha_focus: cx.focus_handle().tab_stop(true),
            }
        });

        // Sync the retained HSV with the requested color, keeping the hue when the
        // color is gray (ColorPicker::OnColorChanged).
        let color = if self.alpha_enabled {
            self.color
        } else {
            Color {
                a: 255,
                ..self.color
            }
        };
        let inputs = state.update(cx, |state, cx| {
            *state.handler.borrow_mut() = self.on_change.clone();
            if state.hsv.to_rgb(color.a) != color {
                state.hsv = state.hsv.with_rgb(color);
            }
            state.alpha = color.a;
            let shown = (color, state.hsv, self.alpha_enabled);
            if state.shown != Some(shown) {
                state.shown = Some(shown);
                state.alpha_enabled = self.alpha_enabled;
                let editing = state.editing;
                state.update_text(
                    |channel| editing.is_some_and(|edited| channel.shares_edit(edited)),
                    window,
                    cx,
                );
            }
            state.inputs.clone()
        });

        let (hsv, alpha, expanded) = {
            let state = state.read(cx);
            (state.hsv, state.alpha, state.expanded)
        };
        let shape = self.shape;
        let corner = theme.corner_radius(keys::CONTROL_CORNER_RADIUS).top_left;
        let slider_corner = theme
            .corner_radius(keys::COLOR_PICKER_SLIDER_CORNER_RADIUS)
            .top_left;
        let border_brush = theme.brush(keys::COLOR_PICKER_BORDER_BRUSH);
        let checker = theme.color(keys::SYSTEM_LIST_LOW_COLOR);

        // ColorSpectrum + selection ellipse.
        let (spectrum_focus, value_focus, alpha_focus) = {
            let state = state.read(cx);
            (
                state.spectrum_focus.clone(),
                state.value_focus.clone(),
                state.alpha_focus.clone(),
            )
        };
        let spectrum_focused = keyboard_focused(&spectrum_focus, window);
        let paint_state = state.clone();
        let spectrum_border = border_brush.clone();
        let spectrum = div()
            .id((id.clone(), "spectrum"))
            .relative()
            .flex_none()
            .size(px(SPECTRUM_SIZE))
            .child(
                canvas(
                    |bounds, _, _| bounds,
                    move |bounds: Bounds<Pixels>, _, window, cx| {
                        paint_state.update(cx, |state, _| state.spectrum = Some(bounds));
                        paint_spectrum(bounds, shape, hsv.v, window);
                        let radius = match shape {
                            ColorSpectrumShape::Box => corner,
                            ColorSpectrumShape::Ring => f32::from(bounds.size.width) / 2.0,
                        };
                        Chrome {
                            background: Brush::Solid(Color::TRANSPARENT),
                            background_sizing: BackgroundSizing::InnerBorderEdge,
                            border_brush: spectrum_border.clone(),
                            border_thickness: Thickness::uniform(1.0),
                            corner_radius: CornerRadius::uniform(radius),
                        }
                        .paint(bounds, window);
                        let (x, y) = match shape {
                            ColorSpectrumShape::Box => (
                                hsv.h / 360.0 * f32::from(bounds.size.width),
                                (1.0 - hsv.s) * f32::from(bounds.size.height),
                            ),
                            ColorSpectrumShape::Ring => {
                                let r = f32::from(bounds.size.width) / 2.0;
                                let theta = (hsv.h + 180.0).to_radians();
                                (r + theta.cos() * r * hsv.s, r + theta.sin() * r * hsv.s)
                            }
                        };
                        // SelectionEllipseLight/Dark: a dark stroke on light colors.
                        let light = Hsv {
                            h: hsv.h,
                            s: hsv.s,
                            v: hsv.v,
                        }
                        .to_rgb(255);
                        let luminance = 0.2126 * f32::from(light.r)
                            + 0.7152 * f32::from(light.g)
                            + 0.0722 * f32::from(light.b);
                        let (stroke, focus_stroke) = {
                            let (black, white) =
                                (Color::from_argb(0xFF00_0000), Color::from_argb(0xFFFF_FFFF));
                            if luminance > 127.0 {
                                (black, white)
                            } else {
                                (white, black)
                            }
                        };
                        let ellipse = Bounds {
                            origin: point(
                                bounds.origin.x + px(x - SELECTION_SIZE / 2.0),
                                bounds.origin.y + px(y - SELECTION_SIZE / 2.0),
                            ),
                            size: size(px(SELECTION_SIZE), px(SELECTION_SIZE)),
                        };
                        // SizingGrid clips the selection ellipse to the spectrum.
                        window.with_content_mask(Some(gpui::ContentMask { bounds }), |window| {
                            Chrome {
                                background: Brush::Solid(Color::TRANSPARENT),
                                background_sizing: BackgroundSizing::InnerBorderEdge,
                                border_brush: Brush::Solid(stroke),
                                border_thickness: Thickness::uniform(SELECTION_STROKE),
                                corner_radius: CornerRadius::uniform(SELECTION_SIZE / 2.0),
                            }
                            .paint(ellipse, window);
                            if spectrum_focused {
                                // FocusEllipse: Margin="-2" around the selection ellipse.
                                Chrome {
                                    background: Brush::Solid(Color::TRANSPARENT),
                                    background_sizing: BackgroundSizing::InnerBorderEdge,
                                    border_brush: Brush::Solid(focus_stroke),
                                    border_thickness: Thickness::uniform(SELECTION_STROKE),
                                    corner_radius: CornerRadius::uniform(
                                        SELECTION_SIZE / 2.0 + SELECTION_STROKE,
                                    ),
                                }
                                .paint(ellipse.dilate(px(SELECTION_STROKE)), window)
                            }
                        });
                    },
                )
                .absolute()
                .inset_0()
                .size_full(),
            );

        let spectrum = focusable(
            spectrum,
            Drag::Spectrum,
            "Color picker",
            &spectrum_focus,
            &state,
            cx,
        );

        // ColorPreviewRectangle over its checkered background.
        let preview_color = hsv.to_rgb(alpha);
        let preview_border = border_brush.clone();
        let preview = div()
            .flex_none()
            .w(px(PREVIEW_WIDTH))
            .h(px(SPECTRUM_SIZE))
            .ml(px(PREVIEW_MARGIN))
            .child(
                canvas(
                    |bounds, _, _| bounds,
                    move |bounds: Bounds<Pixels>, _, window, _| {
                        window.with_content_mask(Some(gpui::ContentMask { bounds }), |window| {
                            paint_checker(bounds, checker, window);
                        });
                        Chrome {
                            background: Brush::Solid(preview_color),
                            background_sizing: BackgroundSizing::OuterBorderEdge,
                            border_brush: preview_border.clone(),
                            border_thickness: Thickness::uniform(1.0),
                            corner_radius: CornerRadius::uniform(corner),
                        }
                        .paint(bounds, window);
                    },
                )
                .size_full(),
            );

        let slider = |part: Drag, from: Color, to: Color, value: f32, checkered: bool| {
            let paint_state = state.clone();
            let (label, focus) = match part {
                Drag::Alpha => ("Opacity", &alpha_focus),
                _ => ("Value (Brightness)", &value_focus),
            };
            let focused = keyboard_focused(focus, window);
            let focus_theme = theme.clone();
            let thumb_background = StateKeys::named("ColorPickerSliderThumbBackground")
                .brush(&theme, gpui_winui_core::visual_state::CommonState::Normal);
            let outer = theme.brush(keys::SLIDER_OUTER_THUMB_BACKGROUND);
            let thumb_border = theme.brush(keys::SLIDER_THUMB_BORDER_BRUSH);
            let thumb_radius = theme
                .corner_radius(keys::SLIDER_THUMB_CORNER_RADIUS)
                .top_left;
            let thumb = theme.double(keys::SLIDER_HORIZONTAL_THUMB_WIDTH) as f32;
            let inner = theme.double(keys::COLOR_PICKER_SLIDER_INNER_THUMB_WIDTH) as f32;
            let slider = div()
                .id((id.clone(), format!("{part:?}")))
                .relative()
                .w_full()
                .h(px(theme.double(keys::SLIDER_HORIZONTAL_HEIGHT) as f32))
                .child(
                    canvas(
                        |bounds, _, _| bounds,
                        move |bounds: Bounds<Pixels>, _, window, cx| {
                            let bar = Bounds {
                                origin: point(
                                    bounds.origin.x,
                                    bounds.center().y - px(SLIDER_BAR_HEIGHT / 2.0),
                                ),
                                size: size(bounds.size.width, px(SLIDER_BAR_HEIGHT)),
                            };
                            let track = Bounds {
                                origin: point(bar.origin.x + px(thumb / 2.0), bar.origin.y),
                                size: size(bar.size.width - px(thumb), bar.size.height),
                            };
                            paint_state.update(cx, |state, _| match part {
                                Drag::Value => state.value_bar = Some(track),
                                Drag::Alpha => state.alpha_bar = Some(track),
                                Drag::Spectrum => {}
                            });
                            if focused {
                                paint_focus_visual(
                                    bounds,
                                    CornerRadius::uniform(corner),
                                    SLIDER_FOCUS_MARGIN,
                                    &focus_theme,
                                    window,
                                );
                            }
                            if checkered {
                                window.with_content_mask(
                                    Some(gpui::ContentMask { bounds: bar }),
                                    |window| paint_checker(bar, checker, window),
                                );
                            }
                            paint_gradient_bar(bar, from, to, slider_corner, window);
                            let center =
                                point(track.origin.x + track.size.width * value, bar.center().y);
                            Chrome {
                                background: outer.clone(),
                                background_sizing: BackgroundSizing::InnerBorderEdge,
                                border_brush: thumb_border.clone(),
                                border_thickness: Thickness::uniform(1.0),
                                corner_radius: CornerRadius::uniform(thumb_radius),
                            }
                            .paint(
                                Bounds {
                                    origin: point(
                                        center.x - px(thumb / 2.0),
                                        center.y - px(thumb / 2.0),
                                    ),
                                    size: size(px(thumb), px(thumb)),
                                },
                                window,
                            );
                            Chrome {
                                background: thumb_background.clone(),
                                background_sizing: BackgroundSizing::OuterBorderEdge,
                                border_brush: Brush::Solid(Color::TRANSPARENT),
                                border_thickness: Thickness::default(),
                                corner_radius: CornerRadius::uniform(inner / 2.0),
                            }
                            .paint(
                                Bounds {
                                    origin: point(
                                        center.x - px(inner / 2.0),
                                        center.y - px(inner / 2.0),
                                    ),
                                    size: size(px(inner), px(inner)),
                                },
                                window,
                            );
                        },
                    )
                    .absolute()
                    .inset_0()
                    .size_full(),
                );
            focusable(slider, part, label, focus, &state, cx)
        };

        let full = Hsv { v: 1.0, ..hsv }.to_rgb(255);
        let opaque = hsv.to_rgb(255);
        let value_slider = self.color_slider_visible.then(|| {
            slider(
                Drag::Value,
                Color::from_argb(0xFF00_0000),
                full,
                hsv.v,
                false,
            )
            .mb(px(THIRD_DIMENSION_GAP))
        });
        let alpha_slider = (self.alpha_enabled && self.alpha_slider_visible).then(|| {
            slider(
                Drag::Alpha,
                Color { a: 0, ..opaque },
                opaque,
                f32::from(alpha) / 255.0,
                true,
            )
        });

        // Pointer input: press on a part starts a drag; moves anywhere follow it.
        let down_state = state.clone();
        let up_state = state.clone();
        let input_area = div()
            .id((id.clone(), "input"))
            .flex()
            .flex_col()
            .on_mouse_down(
                MouseButton::Left,
                move |event: &MouseDownEvent, window, cx| {
                    let (spectrum, value_bar, alpha_bar, hsv, alpha) = {
                        let state = down_state.read(cx);
                        (
                            state.spectrum,
                            state.value_bar,
                            state.alpha_bar,
                            state.hsv,
                            state.alpha,
                        )
                    };
                    let hit = |bar: Option<Bounds<Pixels>>, grow: f32| {
                        bar.is_some_and(|bar| {
                            let bar = bar.dilate(px(grow));
                            bar.contains(&event.position)
                        })
                    };
                    let drag = if hit(spectrum, 0.0) {
                        Drag::Spectrum
                    } else if hit(value_bar, 10.0) {
                        Drag::Value
                    } else if hit(alpha_bar, 10.0) {
                        Drag::Alpha
                    } else {
                        return;
                    };
                    down_state.update(cx, |state, cx| {
                        state.drag = Some(drag);
                        // The next frame captures the pointer.
                        cx.notify();
                    });
                    apply_drag(
                        &down_state,
                        drag,
                        event.position,
                        shape,
                        hsv,
                        alpha,
                        window,
                        cx,
                    );
                },
            )
            .on_mouse_up(MouseButton::Left, move |_: &MouseUpEvent, _, cx| {
                up_state.update(cx, |state, _| state.drag = None);
            })
            .child(
                div()
                    .flex()
                    .flex_row()
                    .mb(px(SECTION_GAP))
                    .child(spectrum)
                    .child(preview),
            )
            .children(value_slider)
            .children(alpha_slider.map(|slider| slider.mb(px(SECTION_GAP))));

        // Global drag tracking while a slider or the spectrum is captured.
        let capture_state = state.clone();
        let capture = canvas(
            |_, _, _| (),
            move |_, _, window, cx| {
                if capture_state.read(cx).drag.is_none() {
                    return;
                }
                let moved = capture_state.clone();
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                    if phase != DispatchPhase::Bubble || !event.dragging() {
                        return;
                    }
                    let (drag, hsv, alpha) = {
                        let state = moved.read(cx);
                        (state.drag, state.hsv, state.alpha)
                    };
                    if let Some(drag) = drag {
                        apply_drag(&moved, drag, event.position, shape, hsv, alpha, window, cx);
                    }
                });
                let released = capture_state.clone();
                window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                    if phase == DispatchPhase::Bubble && event.button == MouseButton::Left {
                        released.update(cx, |state, cx| {
                            state.drag = None;
                            cx.notify();
                        });
                    }
                });
            },
        )
        .absolute()
        .size_0();

        // MoreButton: a transparent ToggleButton with "More"/"Less" and a chevron.
        let text_entry_visible = !self.more_button_visible || expanded;
        let more = self.more_button_visible.then(|| {
            let toggle = state.clone();
            let symbol = TextSpec::symbol(&theme, MORE_GLYPH_SIZE);
            let glyph = if expanded {
                glyphs::CHEVRON_UP
            } else {
                glyphs::CHEVRON_DOWN
            };
            div().flex().flex_row().justify_end().mb(px(ROW_GAP)).child(
                ToggleButton::new((id.clone(), "more"))
                    .checked(expanded)
                    .padding(Thickness::default())
                    .min_h(px(MORE_MIN_HEIGHT))
                    .min_w(px(MORE_MIN_WIDTH))
                    .content(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .child(if expanded { "Less" } else { "More" })
                            .child(
                                div()
                                    .ml(px(MORE_GLYPH_GAP))
                                    .font(symbol.font())
                                    .text_size(symbol.size)
                                    .child(glyph.char().to_string()),
                            )
                            .into_any_element(),
                    )
                    .on_change(move |next: ToggleState, _, cx| {
                        toggle.update(cx, |state, cx| {
                            state.expanded = next.is_checked();
                            cx.notify();
                        })
                    }),
            )
        });

        let focused =
            |input: &Entity<InputState>| input.read(cx).focus_handle(cx).is_focused(window);
        let input_of = |channel: Channel| {
            inputs
                .iter()
                .find(|(c, _)| *c == channel)
                .map(|(_, input)| input.clone())
                .expect("every channel has an input")
        };
        let label_column =
            theme.double(keys::COLOR_PICKER_TEXT_INPUT_HORIZONTAL_ORIENTATION_MARGIN) as f32;
        let row = |channel: Channel, label: &'static str, top: f32| {
            let input = input_of(channel);
            let is_focused = focused(&input);
            div()
                .flex()
                .flex_row()
                .items_center()
                .mt(px(top))
                .child(text_box(&input, TEXT_BOX_WIDTH, &theme, is_focused, window))
                .child(div().ml(px(LABEL_GAP)).min_w(px(label_column)).child(label))
        };
        let text_entry = text_entry_visible.then(|| {
            let hex_input = input_of(Channel::Hex);
            let hex_focused = focused(&hex_input);
            let hsv_representation = state.read(cx).hsv_representation;
            let mut channels = div().flex().flex_col();
            if self.color_channel_text_input_visible {
                channels = if hsv_representation {
                    channels
                        .child(row(Channel::Hue, "Hue", ROW_GAP))
                        .child(row(Channel::Saturation, "Saturation", ROW_GAP))
                        .child(row(Channel::Value, "Value", ROW_GAP))
                } else {
                    channels
                        .child(row(Channel::Red, "Red", ROW_GAP))
                        .child(row(Channel::Green, "Green", ROW_GAP))
                        .child(row(Channel::Blue, "Blue", ROW_GAP))
                };
            }
            // ColorRepresentationComboBox Width="120": RGB or HSV
            // (ColorChannelTextInputCollapsed hides it with the channel boxes).
            let representation = self.color_channel_text_input_visible.then(|| {
                let state = state.clone();
                super::ComboBox::new((id.clone(), "ColorRepresentationComboBox"))
                    .width(COMBO_BOX_WIDTH)
                    .accessibility_label("Color model")
                    .items(["RGB", "HSV"])
                    .selected_index(Some(usize::from(hsv_representation)))
                    .on_selection_changed(move |index, _, cx| {
                        state.update(cx, |state, cx| {
                            state.hsv_representation = index == Some(1);
                            cx.notify();
                        })
                    })
            });
            if self.alpha_enabled && self.alpha_text_input_visible {
                channels = channels.child(row(Channel::Alpha, "Opacity", ROW_GAP));
            }
            // TextEntryGrid: row 0 holds the ColorRepresentationComboBox (column 0)
            // and the HexTextBox right-aligned in column 2; the channel inputs follow.
            let has_representation = representation.is_some();
            let hex = self
                .hex_input_visible
                .then(|| text_box(&hex_input, HEX_BOX_WIDTH, &theme, hex_focused, window));
            div()
                .flex()
                .flex_col()
                .w_full()
                .when(has_representation || hex.is_some(), |grid| {
                    grid.child(
                        div()
                            .flex()
                            .flex_row()
                            .items_start()
                            // HexTextBox HorizontalAlignment="Right" in column 2, or
                            // "Left" in column 0 when the channel inputs are collapsed.
                            .when(has_representation, |row| row.justify_between())
                            .children(representation)
                            .children(hex),
                    )
                })
                .child(channels)
        });

        let text = TextSpec::control(&theme);
        div()
            .id(id)
            .relative()
            .flex()
            .flex_col()
            .flex_none()
            .min_w(px(
                theme.double(keys::COLOR_PICKER_VERTICAL_ORIENTATION_MIN_WIDTH) as f32,
            ))
            .max_w(px(
                theme.double(keys::COLOR_PICKER_VERTICAL_ORIENTATION_MAX_WIDTH) as f32,
            ))
            .py(px(ROOT_PADDING))
            .font(text.font())
            .text_size(text.size)
            .line_height(text.line_height(window))
            .text_color(hsla(theme.color(keys::TEXT_FILL_COLOR_PRIMARY_BRUSH)))
            .child(capture)
            .child(input_area)
            .children(more)
            .children(text_entry)
    }
}

#[allow(clippy::too_many_arguments)]
fn apply_drag(
    state: &Entity<PickerState>,
    drag: Drag,
    position: Point<Pixels>,
    shape: ColorSpectrumShape,
    hsv: Hsv,
    alpha: u8,
    window: &mut Window,
    cx: &mut App,
) {
    let (spectrum, value_bar, alpha_bar) = {
        let state = state.read(cx);
        (state.spectrum, state.value_bar, state.alpha_bar)
    };
    match drag {
        Drag::Spectrum => {
            if let Some(bounds) = spectrum {
                let next = spectrum_at(bounds, position, shape, hsv);
                request(state, next, alpha, window, cx);
            }
        }
        Drag::Value => {
            if let Some(bar) = value_bar {
                let next = Hsv {
                    v: fraction(bar, position),
                    ..hsv
                };
                request(state, next, alpha, window, cx);
            }
        }
        Drag::Alpha => {
            if let Some(bar) = alpha_bar {
                let alpha = (fraction(bar, position) * 255.0).round() as u8;
                request(state, hsv, alpha, window, cx);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hsv_round_trips() {
        for argb in [
            0xFFFF_0000,
            0xFF00_FF00,
            0xFF12_34AB,
            0xFFFF_FFFF,
            0xFF00_0000,
        ] {
            let color = Color::from_argb(argb);
            assert_eq!(Hsv::from_rgb(color).to_rgb(255), color);
        }
    }

    const WHITE: Hsv = Hsv {
        h: 0.0,
        s: 0.0,
        v: 1.0,
    };

    fn parse(channel: Channel, text: &str, hsv: Hsv) -> Option<Color> {
        parse_channel(channel, text, hsv, 255).map(|(hsv, alpha)| hsv.to_rgb(alpha))
    }

    #[test]
    fn parses_text_inputs() {
        assert_eq!(
            parse(Channel::Red, "18", WHITE),
            Some(Color::from_argb(0xFF12_FFFF))
        );
        assert_eq!(
            parse(Channel::Hex, "#0000FF", WHITE),
            Some(Color::from_argb(0xFF00_00FF))
        );
        assert_eq!(parse(Channel::Alpha, "50%", WHITE).map(|c| c.a), Some(128));
        assert_eq!(parse(Channel::Hex, "#12", WHITE), None);
        // Values out of range are not applied.
        assert_eq!(parse(Channel::Red, "256", WHITE), None);
        assert_eq!(parse(Channel::Hue, "360", WHITE), None);
        assert_eq!(parse(Channel::Alpha, "101", WHITE), None);
        assert_eq!(
            hex(Color::from_argb(0xFFFF_FFFF), false),
            "#FFFFFF".to_owned()
        );
    }

    #[test]
    fn hsv_text_inputs() {
        let white = Color::from_argb(0xFFFF_FFFF);
        // The template defaults: Hue "0", Saturation "0", Value "100".
        assert_eq!(channel_text(Channel::Hue, white, WHITE, false), "0");
        assert_eq!(channel_text(Channel::Saturation, white, WHITE, false), "0");
        assert_eq!(channel_text(Channel::Value, white, WHITE, false), "100");
        let red = Hsv { s: 1.0, ..WHITE };
        assert_eq!(
            parse(Channel::Hue, "120", red),
            Some(Color::from_argb(0xFF00_FF00))
        );
        assert_eq!(
            parse(Channel::Value, "0", red),
            Some(Color::from_argb(0xFF00_0000))
        );
        assert_eq!(parse(Channel::Hue, "x", red), None);
        // The hue of white is kept for a later saturation.
        let (green_white, _) = parse_channel(Channel::Hue, "120", WHITE, 255).unwrap();
        assert_eq!(
            parse(Channel::Saturation, "100", green_white),
            Some(Color::from_argb(0xFF00_FF00))
        );
    }

    #[test]
    fn arrow_keys_move_a_part() {
        let step = |part, key, large| step_part(part, key, large, WHITE, 255);
        let (hsv, _) = step(Drag::Spectrum, "right", false).unwrap();
        assert_eq!(hsv.h, 1.0);
        // The spectrum wraps; the sliders stop.
        let (hsv, _) = step(Drag::Spectrum, "left", false).unwrap();
        assert_eq!(hsv.h, 359.0);
        let (hsv, _) = step(Drag::Spectrum, "up", true).unwrap();
        assert_eq!(hsv.s, 0.1);
        let (hsv, _) = step(Drag::Value, "right", false).unwrap();
        assert_eq!(hsv.v, 1.0);
        let (_, alpha) = step(Drag::Alpha, "left", false).unwrap();
        assert_eq!(alpha, 252);
        assert_eq!(step(Drag::Alpha, "home", false), None);
    }
}
