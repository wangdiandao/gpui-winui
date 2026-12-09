//! WinUI 3 `ColorPicker` with 2D color spectrum (`Box` / `Ring`), Hue/Value & Alpha sliders,
//! collapsible RGB/HSV/Hex details (`is_more_button_visible`), and live preview swatch.

use std::{cell::Cell, f32::consts::TAU, rc::Rc};

use gpui::{
    AccessibleAction, App, AppContext as _, Axis, BorderStyle, Bounds, Corners, Edges, ElementId,
    Entity, Focusable as _, InteractiveElement, IntoElement, KeyDownEvent, MouseButton,
    ParentElement, PathBuilder, Pixels, Point, RenderOnce, Role, SharedString,
    StatefulInteractiveElement, Styled, Subscription, Window, canvas, div, linear_color_stop,
    linear_gradient, point, px, quad, size, transparent_black,
};
use gpui_base::{
    A11yDisabledExt as _, TestSupportExt as _,
    input::{Input, InputAccessibility, InputEvent, InputState},
    slider::{SliderEvent, SliderState},
};
use gpui_winui_components::display::Icon;
use gpui_winui_foundation::{
    Argb, ColorRole, ControlColors, Density, Direction, ElevationBorder, ElevationBorderRole,
    FocusVisual, RangeThumb, ThemeMode, TypeRole, argb_to_hsla, current_winui_strings,
    current_winui_theme, range_semantics, resolve_color_role, text_style,
};
use gpui_winui_icons::IconName;

use crate::support::{
    PointerState, animated_control_colors, attach_pointer_tracking, paint_control_chrome,
};

use super::color_math::{Hsv, argb_to_hsv, format_hex, hsv_to_argb, parse_hex};

/// Numeric channel editing model displayed in [`ColorPicker`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ColorChannelMode {
    /// Red, Green, Blue (`0..=255`).
    #[default]
    Rgb,
    /// Hue (`0..=360`), Saturation (`0..=100`), Value (`0..=100`).
    Hsv,
}

/// Geometry shape of the 2D HSV color spectrum in [`ColorPicker`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ColorSpectrumShape {
    /// Rectangular 2D Saturation × Value gradient box paired with a Hue rainbow slider (default).
    #[default]
    Box,
    /// Circular Hue (angle) × Saturation (radius) color wheel paired with a Value brightness slider.
    Ring,
}

fn row_for_direction<E: Styled>(el: E, direction: Direction) -> E {
    match direction {
        Direction::Ltr => el.flex().flex_row(),
        Direction::Rtl => el.flex().flex_row_reverse(),
    }
}

type ColorChangeCallback = Rc<dyn Fn(&Argb, &mut Window, &mut App)>;

struct ColorPickerInternal {
    hsv: Hsv,
    alpha: u8,
    last_color: Argb,
    mode: ColorChannelMode,
    more_expanded: bool,
    dragging_spectrum: bool,
    dragging_hue: bool,
    dragging_value: bool,
    dragging_alpha: bool,
    spectrum_bounds: Rc<Cell<Bounds<Pixels>>>,
    hue_bounds: Rc<Cell<Bounds<Pixels>>>,
    value_bounds: Rc<Cell<Bounds<Pixels>>>,
    alpha_bounds: Rc<Cell<Bounds<Pixels>>>,
    hue_slider: Entity<SliderState>,
    value_slider: Entity<SliderState>,
    alpha_slider: Entity<SliderState>,
    hex_input: Entity<InputState>,
    c1_input: Entity<InputState>,
    c2_input: Entity<InputState>,
    c3_input: Entity<InputState>,
    alpha_input: Entity<InputState>,
    on_change: Rc<std::cell::RefCell<Option<ColorChangeCallback>>>,
    alpha_enabled: Rc<Cell<bool>>,
    suppress_sync: Rc<Cell<bool>>,
    _subs: Vec<Subscription>,
}

impl ColorPickerInternal {
    fn new(
        initial: Argb,
        alpha_enabled: bool,
        mode: ColorChannelMode,
        window: &mut Window,
        cx: &mut gpui::Context<Self>,
    ) -> Self {
        let hsv = argb_to_hsv(initial);
        let alpha = if alpha_enabled { initial.alpha() } else { 255 };
        let on_change: Rc<std::cell::RefCell<Option<ColorChangeCallback>>> =
            Rc::new(std::cell::RefCell::new(None));
        let alpha_enabled_cell = Rc::new(Cell::new(alpha_enabled));
        let suppress_sync = Rc::new(Cell::new(false));

        let hue_slider = cx.new(|_| {
            SliderState::new()
                .min(0.0)
                .max(360.0)
                .step(1.0)
                .default_value(hsv.h)
        });
        let value_slider = cx.new(|_| {
            SliderState::new()
                .min(0.0)
                .max(100.0)
                .step(1.0)
                .default_value((hsv.v * 100.0).round())
        });
        let alpha_slider = cx.new(|_| {
            SliderState::new()
                .min(0.0)
                .max(100.0)
                .step(1.0)
                .default_value((f32::from(alpha) / 255.0 * 100.0).round())
        });

        let hex_input = cx.new(|cx| {
            InputState::new(window, cx).default_value(format_hex(initial, alpha_enabled))
        });
        let (v1, v2, v3) = channel_strings(initial, hsv, mode);
        let c1_input = cx.new(|cx| InputState::new(window, cx).default_value(v1));
        let c2_input = cx.new(|cx| InputState::new(window, cx).default_value(v2));
        let c3_input = cx.new(|cx| InputState::new(window, cx).default_value(v3));
        let alpha_input = cx.new(|cx| {
            InputState::new(window, cx).default_value(format!(
                "{}",
                (f32::from(alpha) / 255.0 * 100.0).round() as u8
            ))
        });

        let mut subs = Vec::new();

        // Hue slider subscription
        subs.push(cx.subscribe_in(
            &hue_slider,
            window,
            |this, slider, event: &SliderEvent, window, cx| {
                if this.suppress_sync.get() {
                    return;
                }
                if let SliderEvent::Change(_) = event {
                    let next_h = slider.read(cx).value().start().clamp(0.0, 360.0);
                    this.hsv.h = next_h;
                    this.commit_current(window, cx);
                }
            },
        ));

        // Value (brightness) slider subscription (used in Ring mode)
        subs.push(cx.subscribe_in(
            &value_slider,
            window,
            |this, slider, event: &SliderEvent, window, cx| {
                if this.suppress_sync.get() {
                    return;
                }
                if let SliderEvent::Change(_) = event {
                    let next_v = slider.read(cx).value().start().clamp(0.0, 100.0) / 100.0;
                    this.hsv.v = next_v;
                    this.commit_current(window, cx);
                }
            },
        ));

        // Alpha slider subscription
        subs.push(cx.subscribe_in(
            &alpha_slider,
            window,
            |this, slider, event: &SliderEvent, window, cx| {
                if this.suppress_sync.get() {
                    return;
                }
                if let SliderEvent::Change(_) = event {
                    let pct = slider.read(cx).value().start().clamp(0.0, 100.0);
                    this.alpha = (pct / 100.0 * 255.0).round() as u8;
                    this.commit_current(window, cx);
                }
            },
        ));

        // Hex input subscription
        subs.push(cx.subscribe_in(
            &hex_input,
            window,
            |this, input, event: &InputEvent, window, cx| {
                if this.suppress_sync.get() {
                    return;
                }
                if matches!(event, InputEvent::PressEnter { .. } | InputEvent::Blur) {
                    let raw = input.read(cx).value();
                    if let Some(parsed) =
                        parse_hex(raw.as_str(), this.alpha, this.alpha_enabled.get())
                    {
                        this.apply_argb(parsed, window, cx);
                    }
                }
            },
        ));

        // Channel 1/2/3 & Alpha input subscriptions
        for (idx, entity) in [
            (0usize, c1_input.clone()),
            (1usize, c2_input.clone()),
            (2usize, c3_input.clone()),
            (3usize, alpha_input.clone()),
        ] {
            subs.push(cx.subscribe_in(
                &entity,
                window,
                move |this, input, event: &InputEvent, window, cx| {
                    if this.suppress_sync.get() {
                        return;
                    }
                    if matches!(event, InputEvent::PressEnter { .. } | InputEvent::Blur) {
                        let raw = input.read(cx).value();
                        if let Ok(num) = raw.trim().parse::<i32>() {
                            this.apply_channel_edit(idx, num, window, cx);
                        }
                    }
                },
            ));
        }

        Self {
            hsv,
            alpha,
            last_color: initial,
            mode,
            more_expanded: false,
            dragging_spectrum: false,
            dragging_hue: false,
            dragging_value: false,
            dragging_alpha: false,
            spectrum_bounds: Rc::new(Cell::new(Bounds::default())),
            hue_bounds: Rc::new(Cell::new(Bounds::default())),
            value_bounds: Rc::new(Cell::new(Bounds::default())),
            alpha_bounds: Rc::new(Cell::new(Bounds::default())),
            hue_slider,
            value_slider,
            alpha_slider,
            hex_input,
            c1_input,
            c2_input,
            c3_input,
            alpha_input,
            on_change,
            alpha_enabled: alpha_enabled_cell,
            suppress_sync,
            _subs: subs,
        }
    }

    fn current_argb(&self) -> Argb {
        let a = if self.alpha_enabled.get() {
            self.alpha
        } else {
            255
        };
        hsv_to_argb(self.hsv, a)
    }

    fn sync_from_external(
        &mut self,
        color: Argb,
        alpha_enabled: bool,
        window: &mut Window,
        cx: &mut gpui::Context<Self>,
    ) {
        self.alpha_enabled.set(alpha_enabled);
        let effective = if alpha_enabled {
            color
        } else {
            Argb::from_rgba(color.red(), color.green(), color.blue(), 255)
        };
        if effective == self.last_color {
            return;
        }
        let next_hsv = argb_to_hsv(effective);
        // Preserve existing hue when the color is achromatic (s == 0 or v == 0).
        self.hsv = Hsv {
            h: if next_hsv.s <= 0.001 || next_hsv.v <= 0.001 {
                self.hsv.h
            } else {
                next_hsv.h
            },
            s: next_hsv.s,
            v: next_hsv.v,
        };
        self.alpha = effective.alpha();
        self.last_color = effective;
        self.sync_widgets(window, cx);
    }

    fn sync_widgets(&mut self, window: &mut Window, cx: &mut gpui::Context<Self>) {
        self.suppress_sync.set(true);
        let color = self.current_argb();
        let alpha_enabled = self.alpha_enabled.get();
        self.hue_slider
            .update(cx, |s, cx| s.set_value(self.hsv.h, window, cx));
        let value_pct = (self.hsv.v * 100.0).round();
        self.value_slider
            .update(cx, |s, cx| s.set_value(value_pct, window, cx));
        let alpha_pct = (f32::from(self.alpha) / 255.0 * 100.0).round();
        self.alpha_slider
            .update(cx, |s, cx| s.set_value(alpha_pct, window, cx));
        self.hex_input.update(cx, |i, cx| {
            i.set_value(format_hex(color, alpha_enabled), window, cx)
        });
        let (v1, v2, v3) = channel_strings(color, self.hsv, self.mode);
        self.c1_input
            .update(cx, |i, cx| i.set_value(v1, window, cx));
        self.c2_input
            .update(cx, |i, cx| i.set_value(v2, window, cx));
        self.c3_input
            .update(cx, |i, cx| i.set_value(v3, window, cx));
        self.alpha_input.update(cx, |i, cx| {
            i.set_value(format!("{}", alpha_pct as u8), window, cx)
        });
        self.suppress_sync.set(false);
    }

    fn commit_current(&mut self, window: &mut Window, cx: &mut gpui::Context<Self>) {
        let color = self.current_argb();
        self.last_color = color;
        self.sync_widgets(window, cx);
        let cb = self.on_change.borrow().clone();
        if let Some(cb) = cb {
            cb(&color, window, cx);
        }
        cx.notify();
    }

    fn apply_argb(&mut self, color: Argb, window: &mut Window, cx: &mut gpui::Context<Self>) {
        let next_hsv = argb_to_hsv(color);
        self.hsv = Hsv {
            h: if next_hsv.s <= 0.001 || next_hsv.v <= 0.001 {
                self.hsv.h
            } else {
                next_hsv.h
            },
            s: next_hsv.s,
            v: next_hsv.v,
        };
        self.alpha = if self.alpha_enabled.get() {
            color.alpha()
        } else {
            255
        };
        self.commit_current(window, cx);
    }

    fn apply_channel_edit(
        &mut self,
        idx: usize,
        val: i32,
        window: &mut Window,
        cx: &mut gpui::Context<Self>,
    ) {
        if idx == 3 {
            let pct = val.clamp(0, 100) as f32;
            self.alpha = (pct / 100.0 * 255.0).round() as u8;
            self.commit_current(window, cx);
            return;
        }
        match self.mode {
            ColorChannelMode::Rgb => {
                let cur = self.current_argb();
                let clamped = val.clamp(0, 255) as u8;
                let next = match idx {
                    0 => Argb::from_rgba(clamped, cur.green(), cur.blue(), cur.alpha()),
                    1 => Argb::from_rgba(cur.red(), clamped, cur.blue(), cur.alpha()),
                    _ => Argb::from_rgba(cur.red(), cur.green(), clamped, cur.alpha()),
                };
                self.apply_argb(next, window, cx);
            }
            ColorChannelMode::Hsv => {
                match idx {
                    0 => self.hsv.h = val.clamp(0, 360) as f32,
                    1 => self.hsv.s = val.clamp(0, 100) as f32 / 100.0,
                    _ => self.hsv.v = val.clamp(0, 100) as f32 / 100.0,
                }
                self.commit_current(window, cx);
            }
        }
    }

    fn set_sv_from_position(
        &mut self,
        position: Point<Pixels>,
        is_rtl: bool,
        window: &mut Window,
        cx: &mut gpui::Context<Self>,
    ) {
        let bounds = self.spectrum_bounds.get();
        if bounds.size.width <= px(0.0) || bounds.size.height <= px(0.0) {
            return;
        }
        let raw_x = ((position.x - bounds.origin.x) / bounds.size.width).clamp(0.0, 1.0);
        let s = if is_rtl { 1.0 - raw_x } else { raw_x };
        let v = 1.0 - ((position.y - bounds.origin.y) / bounds.size.height).clamp(0.0, 1.0);
        self.hsv.s = s;
        self.hsv.v = v;
        self.commit_current(window, cx);
    }

    fn set_ring_hs_from_position(
        &mut self,
        position: Point<Pixels>,
        is_rtl: bool,
        window: &mut Window,
        cx: &mut gpui::Context<Self>,
    ) {
        let bounds = self.spectrum_bounds.get();
        if bounds.size.width <= px(0.0) || bounds.size.height <= px(0.0) {
            return;
        }
        let radius = (f32::from(bounds.size.width.min(bounds.size.height)) * 0.5 - 2.0).max(1.0);
        let cx_px = f32::from(bounds.origin.x) + f32::from(bounds.size.width) * 0.5;
        let cy_px = f32::from(bounds.origin.y) + f32::from(bounds.size.height) * 0.5;
        let raw_dx = f32::from(position.x) - cx_px;
        let dx = if is_rtl { -raw_dx } else { raw_dx };
        let dy = f32::from(position.y) - cy_px;
        let dist = (dx * dx + dy * dy).sqrt();
        let sat = (dist / radius).clamp(0.0, 1.0);
        let hue = dy.atan2(dx).to_degrees().rem_euclid(360.0);
        self.hsv.h = hue;
        self.hsv.s = sat;
        self.commit_current(window, cx);
    }

    fn set_hue_from_position(
        &mut self,
        position: Point<Pixels>,
        is_rtl: bool,
        window: &mut Window,
        cx: &mut gpui::Context<Self>,
    ) {
        let bounds = self.hue_bounds.get();
        if bounds.size.width <= px(0.0) {
            return;
        }
        let raw_x = ((position.x - bounds.origin.x) / bounds.size.width).clamp(0.0, 1.0);
        let ratio = if is_rtl { 1.0 - raw_x } else { raw_x };
        self.hsv.h = (ratio * 360.0).round().clamp(0.0, 360.0);
        self.commit_current(window, cx);
    }

    fn set_value_from_position(
        &mut self,
        position: Point<Pixels>,
        is_rtl: bool,
        window: &mut Window,
        cx: &mut gpui::Context<Self>,
    ) {
        let bounds = self.value_bounds.get();
        if bounds.size.width <= px(0.0) {
            return;
        }
        let raw_x = ((position.x - bounds.origin.x) / bounds.size.width).clamp(0.0, 1.0);
        let ratio = if is_rtl { 1.0 - raw_x } else { raw_x };
        self.hsv.v = ratio.clamp(0.0, 1.0);
        self.commit_current(window, cx);
    }

    fn set_alpha_from_position(
        &mut self,
        position: Point<Pixels>,
        is_rtl: bool,
        window: &mut Window,
        cx: &mut gpui::Context<Self>,
    ) {
        let bounds = self.alpha_bounds.get();
        if bounds.size.width <= px(0.0) {
            return;
        }
        let raw_x = ((position.x - bounds.origin.x) / bounds.size.width).clamp(0.0, 1.0);
        let ratio = if is_rtl { 1.0 - raw_x } else { raw_x };
        self.alpha = (ratio * 255.0).round().clamp(0.0, 255.0) as u8;
        self.commit_current(window, cx);
    }
}

fn channel_strings(color: Argb, hsv: Hsv, mode: ColorChannelMode) -> (String, String, String) {
    match mode {
        ColorChannelMode::Rgb => (
            format!("{}", color.red()),
            format!("{}", color.green()),
            format!("{}", color.blue()),
        ),
        ColorChannelMode::Hsv => (
            format!("{}", hsv.h.round() as u16),
            format!("{}", (hsv.s * 100.0).round() as u8),
            format!("{}", (hsv.v * 100.0).round() as u8),
        ),
    }
}

/// WinUI 3 `ColorPicker` with smooth 2D HSV color spectrum ([`ColorSpectrumShape::Box`] or
/// [`ColorSpectrumShape::Ring`]), live color preview swatch, Hue / Value & Alpha sliders,
/// collapsible RGB / HSV / Hex details (`is_more_button_visible`), and editable numeric inputs.
#[derive(IntoElement)]
pub struct ColorPicker {
    id: ElementId,
    color: Argb,
    spectrum_shape: ColorSpectrumShape,
    is_alpha_enabled: bool,
    is_hex_input_visible: bool,
    is_color_channel_text_input_visible: bool,
    is_color_preview_visible: bool,
    is_more_button_visible: bool,
    is_more_expanded: Option<bool>,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    on_change: Option<ColorChangeCallback>,
}

impl ColorPicker {
    /// Creates a new WinUI 3 [`ColorPicker`] defaulting to Windows 11 blue (`#0078D4`) and
    /// [`ColorSpectrumShape::Box`].
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            color: Argb::from_rgb(0x00, 0x78, 0xD4),
            spectrum_shape: ColorSpectrumShape::Box,
            is_alpha_enabled: false,
            is_hex_input_visible: true,
            is_color_channel_text_input_visible: true,
            is_color_preview_visible: true,
            is_more_button_visible: false,
            is_more_expanded: None,
            disabled: false,
            accessibility_label: None,
            accessibility_id: None,
            on_change: None,
        }
    }

    /// Sets the controlled selected [`Argb`] color.
    pub fn color(mut self, color: Argb) -> Self {
        self.color = color;
        self
    }

    /// Selects [`ColorSpectrumShape::Box`] (default) or [`ColorSpectrumShape::Ring`].
    pub fn color_spectrum_shape(mut self, shape: ColorSpectrumShape) -> Self {
        self.spectrum_shape = shape;
        self
    }

    /// Enables or disables the Alpha/Opacity slider, input, and `#AARRGGBB` hex editing.
    pub fn is_alpha_enabled(mut self, enabled: bool) -> Self {
        self.is_alpha_enabled = enabled;
        self
    }

    /// Shows or hides the editable Hex color input field.
    pub fn is_hex_input_visible(mut self, visible: bool) -> Self {
        self.is_hex_input_visible = visible;
        self
    }

    /// Shows or hides the RGB / HSV numeric channel inputs and mode toggle.
    pub fn is_color_channel_text_input_visible(mut self, visible: bool) -> Self {
        self.is_color_channel_text_input_visible = visible;
        self
    }

    /// Shows or hides the live color preview swatch bar.
    pub fn is_color_preview_visible(mut self, visible: bool) -> Self {
        self.is_color_preview_visible = visible;
        self
    }

    /// Shows or hides the WinUI 3 "More / Less" button that collapses and expands the RGB/HSV/Hex
    /// numeric channel editor (default `false`).
    pub fn is_more_button_visible(mut self, visible: bool) -> Self {
        self.is_more_button_visible = visible;
        self
    }

    /// Optionally controls whether the collapsible details section is expanded when
    /// [`Self::is_more_button_visible`] is `true`.
    pub fn is_more_expanded(mut self, expanded: bool) -> Self {
        self.is_more_expanded = Some(expanded);
        self
    }

    /// Disables all interactive spectrum, slider, and text-input controls.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the Windows UIA accessible name for the color picker region and child control prefixes.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` for the color picker container and child control prefixes.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Callback invoked with the updated [`Argb`] whenever the user drags the spectrum, adjusts
    /// Hue/Value/Alpha sliders, or commits Hex/RGB/HSV edits.
    pub fn on_change(mut self, handler: impl Fn(&Argb, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

/// Paints a smooth anti-aliased HSV circular color wheel (Hue = angle, Saturation = radius, at `v`).
fn paint_hsv_ring(
    bounds: Bounds<Pixels>,
    v: f32,
    is_rtl: bool,
    control_stroke: gpui::Hsla,
    window: &mut Window,
) {
    let min_side = f32::from(bounds.size.width.min(bounds.size.height));
    let radius = (min_side * 0.5 - 2.0).max(1.0);
    let cx = f32::from(bounds.origin.x) + f32::from(bounds.size.width) * 0.5;
    let cy = f32::from(bounds.origin.y) + f32::from(bounds.size.height) * 0.5;

    let sectors: usize = 72;
    let rings: usize = 12;

    for ring_idx in 0..rings {
        let r0 = radius * (ring_idx as f32) / (rings as f32);
        let r1 = radius * ((ring_idx + 1) as f32) / (rings as f32);
        let sat = ((ring_idx as f32) + 0.5) / (rings as f32);

        for sec_idx in 0..sectors {
            let a0 = TAU * (sec_idx as f32) / (sectors as f32);
            // Slight overlap (0.008 rad) eliminates hairline seams between wedges.
            let a1 = TAU * ((sec_idx + 1) as f32) / (sectors as f32) + 0.008;
            let mid_deg = ((sec_idx as f32) + 0.5) * (360.0 / sectors as f32);
            let fill = argb_to_hsla(hsv_to_argb(Hsv::new(mid_deg, sat, v), 255));

            let x_sign = if is_rtl { -1.0 } else { 1.0 };
            let p0 = point(px(cx + x_sign * r0 * a0.cos()), px(cy + r0 * a0.sin()));
            let p1 = point(px(cx + x_sign * r1 * a0.cos()), px(cy + r1 * a0.sin()));
            let p2 = point(px(cx + x_sign * r1 * a1.cos()), px(cy + r1 * a1.sin()));
            let p3 = point(px(cx + x_sign * r0 * a1.cos()), px(cy + r0 * a1.sin()));

            let mut pb = PathBuilder::fill();
            pb.move_to(p0);
            pb.line_to(p1);
            pb.line_to(p2);
            pb.line_to(p3);
            pb.close();
            if let Ok(path) = pb.build() {
                window.paint_path(path, fill);
            }
        }
    }

    // Smooth circular perimeter border.
    let diameter = px(radius * 2.0);
    window.paint_quad(quad(
        Bounds::new(
            point(px(cx - radius), px(cy - radius)),
            size(diameter, diameter),
        ),
        Corners::all(px(radius)),
        transparent_black(),
        Edges::all(px(1.0)),
        control_stroke,
        BorderStyle::Solid,
    ));
}

fn paint_checkerboard(bounds: Bounds<Pixels>, tile: Pixels, window: &mut Window) {
    let light: gpui::Hsla = gpui::rgb(0xE0E0E0).into();
    let dark: gpui::Hsla = gpui::rgb(0xB8B8B8).into();
    let cols = ((bounds.size.width / tile).ceil() as usize).max(1);
    let rows = ((bounds.size.height / tile).ceil() as usize).max(1);
    for r in 0..rows {
        for c in 0..cols {
            let x = bounds.origin.x + tile * (c as f32);
            let y = bounds.origin.y + tile * (r as f32);
            let w = (bounds.origin.x + bounds.size.width - x).min(tile);
            let h = (bounds.origin.y + bounds.size.height - y).min(tile);
            if w <= px(0.0) || h <= px(0.0) {
                continue;
            }
            window.paint_quad(quad(
                Bounds::new(point(x, y), size(w, h)),
                Corners::all(px(0.0)),
                if (r + c) % 2 == 0 { light } else { dark },
                Edges::all(px(0.0)),
                transparent_black(),
                BorderStyle::Solid,
            ));
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_channel_field(
    id: ElementId,
    label: &str,
    a11y_label: SharedString,
    a11y_id: Option<SharedString>,
    state: &Entity<InputState>,
    width: Pixels,
    disabled: bool,
    theme: &gpui_winui_foundation::WinUiTheme,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let height = px(theme.layout.metrics().control_height);
    let focused = !disabled && state.read(cx).focus_handle(cx).is_focused(window);
    let bg = resolve_color_role(
        if disabled {
            ColorRole::ControlFillDisabled
        } else if focused {
            ColorRole::ControlFillInputActive
        } else {
            ColorRole::ControlFillDefault
        },
        theme,
    );
    let fg = resolve_color_role(
        if disabled {
            ColorRole::TextFillDisabled
        } else {
            ColorRole::TextFillPrimary
        },
        theme,
    );
    let sec = resolve_color_role(ColorRole::TextFillSecondary, theme);
    let border = ElevationBorder::resolve(
        if focused {
            ElevationBorderRole::TextControlFocused
        } else {
            ElevationBorderRole::TextControl
        },
        theme,
        disabled,
    );
    let focus_visual = FocusVisual::from_theme(theme);
    let focus_visible = focused && window.last_input_was_keyboard();

    state.update(cx, |input, cx| {
        input.set_disabled(disabled, cx);
        let mut a11y = InputAccessibility::new(Some(Role::TextInput)).with_label(Some(a11y_label));
        if let Some(ref aid) = a11y_id {
            a11y = a11y.with_accessibility_id(Some(aid.clone()));
        }
        input.set_accessibility(a11y);
    });

    div()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .child(
            text_style(div(), TypeRole::Caption, window, cx)
                .text_color(sec)
                .child(label.to_owned()),
        )
        .child(
            div()
                .id(id)
                .relative()
                .w(width)
                .h(height)
                .px(px(8.0))
                .rounded(px(4.0))
                .bg(bg)
                .text_color(fg)
                .flex()
                .items_center()
                .child(
                    text_style(div().flex_1().min_w_0(), TypeRole::Body, window, cx)
                        .child(Input::new(state)),
                )
                .child(
                    canvas(
                        move |b, _, _| b,
                        move |b, _, w, _| {
                            let corners = Corners::all(px(4.0));
                            border.paint(b, corners, w);
                            if focus_visible {
                                focus_visual.paint(b, corners, w);
                            }
                        },
                    )
                    .absolute()
                    .inset_0(),
                ),
        )
}

impl RenderOnce for ColorPicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = (*current_winui_theme(window, cx)).clone();
        let strings = current_winui_strings(window, cx);
        let direction = theme.layout.direction;
        let compact = theme.layout.density == Density::Compact;
        let is_rtl = direction == Direction::Rtl;
        let is_hc = theme.mode() == ThemeMode::HighContrast;
        let disabled = self.disabled;
        let alpha_enabled = self.is_alpha_enabled;
        let spectrum_shape = self.spectrum_shape;

        let internal = window.use_keyed_state((self.id.clone(), "cp-state"), cx, |window, cx| {
            ColorPickerInternal::new(self.color, alpha_enabled, ColorChannelMode::Rgb, window, cx)
        });

        internal.update(cx, |st, cx| {
            *st.on_change.borrow_mut() = self.on_change.clone();
            st.sync_from_external(self.color, alpha_enabled, window, cx);
        });

        let snapshot = internal.read(cx);
        let hsv = snapshot.hsv;
        let alpha = snapshot.alpha;
        let current_argb = snapshot.current_argb();
        let mode = snapshot.mode;
        let more_expanded = self.is_more_expanded.unwrap_or(snapshot.more_expanded);
        let spectrum_bounds = snapshot.spectrum_bounds.clone();
        let hue_bounds = snapshot.hue_bounds.clone();
        let value_bounds = snapshot.value_bounds.clone();
        let alpha_bounds = snapshot.alpha_bounds.clone();
        let hue_slider_entity = snapshot.hue_slider.clone();
        let value_slider_entity = snapshot.value_slider.clone();
        let alpha_slider_entity = snapshot.alpha_slider.clone();
        let hex_input = snapshot.hex_input.clone();
        let c1_input = snapshot.c1_input.clone();
        let c2_input = snapshot.c2_input.clone();
        let c3_input = snapshot.c3_input.clone();
        let alpha_input = snapshot.alpha_input.clone();

        let label_prefix = self
            .accessibility_label
            .clone()
            .unwrap_or_else(|| SharedString::from(strings.select_color.as_ref().to_owned()));
        let a11y_prefix = self.accessibility_id.clone();
        let make_a11y_id = |suffix: &str| -> Option<SharedString> {
            a11y_prefix
                .as_ref()
                .map(|p| SharedString::from(format!("{p}.{suffix}")))
        };

        let bg = resolve_color_role(ColorRole::CardBackgroundFillDefault, &theme);
        let border_color = resolve_color_role(ColorRole::CardStrokeDefault, &theme);
        let control_stroke = resolve_color_role(ColorRole::ControlStrokeDefault, &theme);
        let thumb_outer_fill = resolve_color_role(ColorRole::ControlSolidFillDefault, &theme);
        let focus_visual = FocusVisual::from_theme(&theme);

        let spectrum_w = match spectrum_shape {
            ColorSpectrumShape::Box => px(if compact { 216.0 } else { 256.0 }),
            ColorSpectrumShape::Ring => px(if compact { 188.0 } else { 220.0 }),
        };
        let spectrum_h = match spectrum_shape {
            ColorSpectrumShape::Box => px(if compact { 164.0 } else { 200.0 }),
            ColorSpectrumShape::Ring => px(if compact { 188.0 } else { 220.0 }),
        };
        let preview_w = px(if compact { 32.0 } else { 40.0 });
        let track_h = px(if compact { 12.0 } else { 14.0 });
        let pad = px(if compact { 10.0 } else { 14.0 });
        let border_w = px(if is_hc { 2.0 } else { 1.0 });
        // WinUI sizes the sliders and the More row to the spectrum + preview column (~312–340
        // epx overall) rather than stretching them across the host container. The column must
        // still fit the widest details row (three or four 64px channel fields + 8px gaps).
        let spectrum_row_w = if self.is_color_preview_visible {
            spectrum_w + px(10.0) + preview_w
        } else {
            spectrum_w
        };
        let details_min_w = px(if alpha_enabled { 280.0 } else { 232.0 });
        let content_w = spectrum_row_w.max(details_min_w);

        // 1. 2D Color Spectrum (continuous smooth GPU Box gradient or anti-aliased Ring wheel)
        let spectrum_focus = window
            .use_keyed_state((self.id.clone(), "cp-spec-focus"), cx, |_, cx| {
                cx.focus_handle()
            })
            .read(cx)
            .clone();
        let spec_focus_visible =
            !disabled && spectrum_focus.is_focused(window) && window.last_input_was_keyboard();
        let pure_hue_hsla = argb_to_hsla(hsv_to_argb(Hsv::new(hsv.h, 1.0, 1.0), 255));

        let spectrum_canvas = canvas(
            {
                let bounds_cell = spectrum_bounds.clone();
                move |bounds, _window, _cx| {
                    bounds_cell.set(bounds);
                    bounds
                }
            },
            move |bounds, _, window, _cx| {
                let outer_r = px(8.0);
                let inner_r = px(6.0);
                let (cx_pt, cy_pt) = match spectrum_shape {
                    ColorSpectrumShape::Box => {
                        // Mathematically exact continuous HSV Box spectrum:
                        // Layer 1: horizontal white -> pure hue (S axis at V = 1).
                        let (left_c, right_c) = if is_rtl {
                            (pure_hue_hsla, gpui::white())
                        } else {
                            (gpui::white(), pure_hue_hsla)
                        };
                        window.paint_quad(quad(
                            bounds,
                            Corners::all(px(4.0)),
                            linear_gradient(
                                90.0,
                                linear_color_stop(left_c, 0.0),
                                linear_color_stop(right_c, 1.0),
                            ),
                            Edges::all(px(0.0)),
                            transparent_black(),
                            BorderStyle::Solid,
                        ));
                        // Layer 2: vertical transparent -> black (V axis).
                        window.paint_quad(quad(
                            bounds,
                            Corners::all(px(4.0)),
                            linear_gradient(
                                180.0,
                                linear_color_stop(gpui::black().opacity(0.0), 0.0),
                                linear_color_stop(gpui::black(), 1.0),
                            ),
                            Edges::all(px(1.0)),
                            control_stroke,
                            BorderStyle::Solid,
                        ));

                        let ix = if is_rtl { 1.0 - hsv.s } else { hsv.s };
                        let iy = 1.0 - hsv.v;
                        let thumb_inset = outer_r + px(1.0);
                        let usable_w = (bounds.size.width - thumb_inset * 2.0).max(px(0.0));
                        let usable_h = (bounds.size.height - thumb_inset * 2.0).max(px(0.0));
                        (
                            bounds.origin.x + thumb_inset + usable_w * ix,
                            bounds.origin.y + thumb_inset + usable_h * iy,
                        )
                    }
                    ColorSpectrumShape::Ring => {
                        paint_hsv_ring(bounds, hsv.v, is_rtl, control_stroke, window);
                        let min_side = f32::from(bounds.size.width.min(bounds.size.height));
                        let max_r = (min_side * 0.5 - f32::from(outer_r) - 3.0).max(1.0);
                        let center_x =
                            f32::from(bounds.origin.x) + f32::from(bounds.size.width) * 0.5;
                        let center_y =
                            f32::from(bounds.origin.y) + f32::from(bounds.size.height) * 0.5;
                        let angle = hsv.h.to_radians();
                        let x_sign = if is_rtl { -1.0 } else { 1.0 };
                        (
                            px(center_x + x_sign * max_r * hsv.s * angle.cos()),
                            px(center_y + max_r * hsv.s * angle.sin()),
                        )
                    }
                };

                // Selection indicator circle
                window.paint_quad(quad(
                    Bounds::new(
                        point(cx_pt - outer_r, cy_pt - outer_r),
                        size(outer_r * 2.0, outer_r * 2.0),
                    ),
                    Corners::all(outer_r),
                    transparent_black(),
                    Edges::all(px(2.0)),
                    gpui::white(),
                    BorderStyle::Solid,
                ));
                window.paint_quad(quad(
                    Bounds::new(
                        point(cx_pt - inner_r, cy_pt - inner_r),
                        size(inner_r * 2.0, inner_r * 2.0),
                    ),
                    Corners::all(inner_r),
                    argb_to_hsla(hsv_to_argb(hsv, 255)),
                    Edges::all(px(1.5)),
                    gpui::black(),
                    BorderStyle::Solid,
                ));
                if spec_focus_visible {
                    let focus_radius = match spectrum_shape {
                        ColorSpectrumShape::Box => px(4.0),
                        ColorSpectrumShape::Ring => bounds.size.width.min(bounds.size.height) * 0.5,
                    };
                    focus_visual.paint(bounds, Corners::all(focus_radius), window);
                }
            },
        )
        .w_full()
        .h_full();

        let spectrum_value_text = match spectrum_shape {
            ColorSpectrumShape::Box => SharedString::from(format!(
                "Saturation {}%, Value {}%",
                (hsv.s * 100.0).round() as u8,
                (hsv.v * 100.0).round() as u8
            )),
            ColorSpectrumShape::Ring => SharedString::from(format!(
                "Hue {}°, Saturation {}%",
                hsv.h.round() as u16,
                (hsv.s * 100.0).round() as u8
            )),
        };

        let mut spectrum_box = div()
            .id((self.id.clone(), "spectrum"))
            .test_support()
            .role(Role::Slider)
            .aria_label(SharedString::from(format!("{label_prefix} Spectrum")))
            .aria_value(spectrum_value_text)
            .w(spectrum_w)
            .h(spectrum_h)
            .rounded(px(4.0))
            .overflow_hidden()
            .child(spectrum_canvas);

        if let Some(aid) = make_a11y_id("spectrum") {
            spectrum_box = spectrum_box.accessibility_id(aid);
        }

        if !disabled {
            let st_down = internal.clone();
            let st_move = internal.clone();
            let st_up = internal.clone();
            let st_up_out = internal.clone();
            let st_key = internal.clone();
            let focus_for_down = spectrum_focus.clone();

            spectrum_box = spectrum_box
                .track_focus(&spectrum_focus)
                .cursor_crosshair()
                .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                    cx.stop_propagation();
                    focus_for_down.focus(window, cx);
                    st_down.update(cx, |s, cx| {
                        s.dragging_spectrum = true;
                        match spectrum_shape {
                            ColorSpectrumShape::Box => {
                                s.set_sv_from_position(event.position, is_rtl, window, cx);
                            }
                            ColorSpectrumShape::Ring => {
                                s.set_ring_hs_from_position(event.position, is_rtl, window, cx);
                            }
                        }
                    });
                })
                .on_mouse_move(move |event, window, cx| {
                    if event.dragging() && st_move.read(cx).dragging_spectrum {
                        st_move.update(cx, |s, cx| match spectrum_shape {
                            ColorSpectrumShape::Box => {
                                s.set_sv_from_position(event.position, is_rtl, window, cx);
                            }
                            ColorSpectrumShape::Ring => {
                                s.set_ring_hs_from_position(event.position, is_rtl, window, cx);
                            }
                        });
                    }
                })
                .on_mouse_up(MouseButton::Left, move |_, _, cx| {
                    st_up.update(cx, |s, _| s.dragging_spectrum = false);
                })
                .on_mouse_up_out(MouseButton::Left, move |_, _, cx| {
                    st_up_out.update(cx, |s, _| s.dragging_spectrum = false);
                })
                .on_key_down(move |event, window, cx| {
                    if event.keystroke.modifiers.modified() {
                        return;
                    }
                    let dir = if is_rtl { -1.0 } else { 1.0 };
                    match spectrum_shape {
                        ColorSpectrumShape::Box => {
                            let step = 0.05f32;
                            let delta = match event.keystroke.key.as_str() {
                                "left" => Some((-step * dir, 0.0)),
                                "right" => Some((step * dir, 0.0)),
                                "up" => Some((0.0, step)),
                                "down" => Some((0.0, -step)),
                                _ => None,
                            };
                            if let Some((ds, dv)) = delta {
                                cx.stop_propagation();
                                st_key.update(cx, |s, cx| {
                                    s.hsv.s = (s.hsv.s + ds).clamp(0.0, 1.0);
                                    s.hsv.v = (s.hsv.v + dv).clamp(0.0, 1.0);
                                    s.commit_current(window, cx);
                                });
                            }
                        }
                        ColorSpectrumShape::Ring => {
                            let delta = match event.keystroke.key.as_str() {
                                "left" => Some((-5.0 * dir, 0.0)),
                                "right" => Some((5.0 * dir, 0.0)),
                                "up" => Some((0.0, 0.05f32)),
                                "down" => Some((0.0, -0.05f32)),
                                _ => None,
                            };
                            if let Some((dh, ds)) = delta {
                                cx.stop_propagation();
                                st_key.update(cx, |s, cx| {
                                    s.hsv.h = (s.hsv.h + dh).rem_euclid(360.0);
                                    s.hsv.s = (s.hsv.s + ds).clamp(0.0, 1.0);
                                    s.commit_current(window, cx);
                                });
                            }
                        }
                    }
                });
        }

        // 2. Live Color Preview Swatch
        let preview_swatch = if self.is_color_preview_visible {
            let preview_color = argb_to_hsla(current_argb);
            Some(
                div()
                    .id((self.id.clone(), "preview"))
                    .test_support()
                    .w(preview_w)
                    .h(spectrum_h)
                    .rounded(px(4.0))
                    .overflow_hidden()
                    .child(
                        canvas(
                            move |b, _, _| b,
                            move |bounds, _, window, _| {
                                if alpha_enabled {
                                    paint_checkerboard(bounds, px(8.0), window);
                                }
                                window.paint_quad(quad(
                                    bounds,
                                    Corners::all(px(4.0)),
                                    preview_color,
                                    Edges::all(px(1.0)),
                                    control_stroke,
                                    BorderStyle::Solid,
                                ));
                            },
                        )
                        .w_full()
                        .h_full(),
                    ),
            )
        } else {
            None
        };

        // 3. Primary Channel Slider: Hue rainbow slider (Box) OR Value brightness slider (Ring)
        let primary_slider = match spectrum_shape {
            ColorSpectrumShape::Box => {
                let hue_focus = window
                    .use_keyed_state((self.id.clone(), "cp-hue-focus"), cx, |_, cx| {
                        cx.focus_handle()
                    })
                    .read(cx)
                    .clone();
                let hue_focus_visible =
                    !disabled && hue_focus.is_focused(window) && window.last_input_was_keyboard();
                let hue_ratio = (hsv.h / 360.0).clamp(0.0, 1.0);

                let hue_canvas = canvas(
                    {
                        let cell = hue_bounds.clone();
                        move |b, _, _| {
                            cell.set(b);
                            b
                        }
                    },
                    move |bounds, _, window, _| {
                        let stops = [
                            gpui::rgb(0xFF0000),
                            gpui::rgb(0xFFFF00),
                            gpui::rgb(0x00FF00),
                            gpui::rgb(0x00FFFF),
                            gpui::rgb(0x0000FF),
                            gpui::rgb(0xFF00FF),
                            gpui::rgb(0xFF0000),
                        ];
                        // Six two-stop segments approximate the continuous hue ramp. Each segment
                        // is snapped to whole device pixels and overlaps its right neighbour by
                        // 1px so anti-aliased quad edges blend into the adjacent hue instead of
                        // the card background (visible light seams otherwise). Only the outer
                        // corners of the first/last segment are rounded so inner joins stay
                        // square.
                        let track_left = f32::from(bounds.origin.x);
                        let track_right = track_left + f32::from(bounds.size.width);
                        let seg_w = f32::from(bounds.size.width) / 6.0;
                        let radius = track_h * 0.5;
                        for i in 0..6usize {
                            let (left_c, right_c) = if is_rtl {
                                (stops[6 - i], stops[5 - i])
                            } else {
                                (stops[i], stops[i + 1])
                            };
                            let start = if i == 0 {
                                track_left
                            } else {
                                (track_left + seg_w * (i as f32)).floor()
                            };
                            let end = if i == 5 {
                                track_right
                            } else {
                                ((track_left + seg_w * ((i + 1) as f32)).ceil() + 1.0)
                                    .min(track_right)
                            };
                            let seg_bounds = Bounds::new(
                                point(px(start), bounds.origin.y + px(3.0)),
                                size(px((end - start).max(0.0)), track_h),
                            );
                            let corners = Corners {
                                top_left: if i == 0 { radius } else { px(0.0) },
                                bottom_left: if i == 0 { radius } else { px(0.0) },
                                top_right: if i == 5 { radius } else { px(0.0) },
                                bottom_right: if i == 5 { radius } else { px(0.0) },
                            };
                            window.paint_quad(quad(
                                seg_bounds,
                                corners,
                                linear_gradient(
                                    90.0,
                                    linear_color_stop(left_c, 0.0),
                                    linear_color_stop(right_c, 1.0),
                                ),
                                Edges::all(px(0.0)),
                                transparent_black(),
                                BorderStyle::Solid,
                            ));
                        }
                        let thumb_x = bounds.origin.x
                            + bounds.size.width
                                * (if is_rtl { 1.0 - hue_ratio } else { hue_ratio });
                        let thumb_y = bounds.origin.y + bounds.size.height * 0.5;
                        let r = px(9.0);
                        window.paint_quad(quad(
                            Bounds::new(point(thumb_x - r, thumb_y - r), size(r * 2.0, r * 2.0)),
                            Corners::all(r),
                            thumb_outer_fill,
                            Edges::all(px(1.0)),
                            control_stroke,
                            BorderStyle::Solid,
                        ));
                        let inner_r = px(5.0);
                        window.paint_quad(quad(
                            Bounds::new(
                                point(thumb_x - inner_r, thumb_y - inner_r),
                                size(inner_r * 2.0, inner_r * 2.0),
                            ),
                            Corners::all(inner_r),
                            pure_hue_hsla,
                            Edges::all(px(0.0)),
                            transparent_black(),
                            BorderStyle::Solid,
                        ));
                        if hue_focus_visible {
                            focus_visual.paint(bounds, Corners::all(px(6.0)), window);
                        }
                    },
                )
                .w_full()
                .h_full();

                let mut hue_slider = div()
                    .id((self.id.clone(), "hue-slider"))
                    .w_full()
                    .h(px(20.0))
                    .child(hue_canvas);

                if !disabled {
                    let st_down = internal.clone();
                    let st_move = internal.clone();
                    let st_up = internal.clone();
                    let st_up_out = internal.clone();
                    hue_slider = range_semantics(
                        hue_slider,
                        &hue_slider_entity,
                        RangeThumb::Start,
                        Axis::Horizontal,
                        cx,
                    )
                    .track_focus(&hue_focus)
                    .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                        cx.stop_propagation();
                        st_down.update(cx, |s, cx| {
                            s.dragging_hue = true;
                            s.set_hue_from_position(event.position, is_rtl, window, cx);
                        });
                    })
                    .on_mouse_move(move |event, window, cx| {
                        if event.dragging() && st_move.read(cx).dragging_hue {
                            st_move.update(cx, |s, cx| {
                                s.set_hue_from_position(event.position, is_rtl, window, cx);
                            });
                        }
                    })
                    .on_mouse_up(MouseButton::Left, move |_, _, cx| {
                        st_up.update(cx, |s, _| s.dragging_hue = false);
                    })
                    .on_mouse_up_out(MouseButton::Left, move |_, _, cx| {
                        st_up_out.update(cx, |s, _| s.dragging_hue = false);
                    });
                } else {
                    hue_slider = hue_slider.role(Role::Slider);
                }
                hue_slider =
                    hue_slider.aria_label(SharedString::from(format!("{label_prefix} Hue")));
                if let Some(aid) = make_a11y_id("hue") {
                    hue_slider = hue_slider.accessibility_id(aid);
                }
                hue_slider.test_support().a11y_disabled(disabled)
            }
            ColorSpectrumShape::Ring => {
                let val_focus = window
                    .use_keyed_state((self.id.clone(), "cp-val-focus"), cx, |_, cx| {
                        cx.focus_handle()
                    })
                    .read(cx)
                    .clone();
                let val_focus_visible =
                    !disabled && val_focus.is_focused(window) && window.last_input_was_keyboard();
                let full_val_hsla = argb_to_hsla(hsv_to_argb(Hsv::new(hsv.h, hsv.s, 1.0), 255));
                let cur_val_hsla = argb_to_hsla(hsv_to_argb(hsv, 255));
                let val_ratio = hsv.v.clamp(0.0, 1.0);

                let val_canvas = canvas(
                    {
                        let cell = value_bounds.clone();
                        move |b, _, _| {
                            cell.set(b);
                            b
                        }
                    },
                    move |bounds, _, window, _| {
                        let track_bounds = Bounds::new(
                            point(bounds.origin.x, bounds.origin.y + px(3.0)),
                            size(bounds.size.width, track_h),
                        );
                        let (start_c, end_c) = if is_rtl {
                            (full_val_hsla, gpui::black())
                        } else {
                            (gpui::black(), full_val_hsla)
                        };
                        window.paint_quad(quad(
                            track_bounds,
                            Corners::all(px(6.0)),
                            linear_gradient(
                                90.0,
                                linear_color_stop(start_c, 0.0),
                                linear_color_stop(end_c, 1.0),
                            ),
                            Edges::all(px(1.0)),
                            control_stroke,
                            BorderStyle::Solid,
                        ));
                        let thumb_x = bounds.origin.x
                            + bounds.size.width
                                * (if is_rtl { 1.0 - val_ratio } else { val_ratio });
                        let thumb_y = bounds.origin.y + bounds.size.height * 0.5;
                        let r = px(9.0);
                        window.paint_quad(quad(
                            Bounds::new(point(thumb_x - r, thumb_y - r), size(r * 2.0, r * 2.0)),
                            Corners::all(r),
                            thumb_outer_fill,
                            Edges::all(px(1.0)),
                            control_stroke,
                            BorderStyle::Solid,
                        ));
                        let inner_r = px(5.0);
                        window.paint_quad(quad(
                            Bounds::new(
                                point(thumb_x - inner_r, thumb_y - inner_r),
                                size(inner_r * 2.0, inner_r * 2.0),
                            ),
                            Corners::all(inner_r),
                            cur_val_hsla,
                            Edges::all(px(0.0)),
                            transparent_black(),
                            BorderStyle::Solid,
                        ));
                        if val_focus_visible {
                            focus_visual.paint(bounds, Corners::all(px(6.0)), window);
                        }
                    },
                )
                .w_full()
                .h_full();

                let mut val_slider = div()
                    .id((self.id.clone(), "value-slider"))
                    .w_full()
                    .h(px(20.0))
                    .child(val_canvas);

                if !disabled {
                    let st_down = internal.clone();
                    let st_move = internal.clone();
                    let st_up = internal.clone();
                    let st_up_out = internal.clone();
                    val_slider = range_semantics(
                        val_slider,
                        &value_slider_entity,
                        RangeThumb::Start,
                        Axis::Horizontal,
                        cx,
                    )
                    .track_focus(&val_focus)
                    .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                        cx.stop_propagation();
                        st_down.update(cx, |s, cx| {
                            s.dragging_value = true;
                            s.set_value_from_position(event.position, is_rtl, window, cx);
                        });
                    })
                    .on_mouse_move(move |event, window, cx| {
                        if event.dragging() && st_move.read(cx).dragging_value {
                            st_move.update(cx, |s, cx| {
                                s.set_value_from_position(event.position, is_rtl, window, cx);
                            });
                        }
                    })
                    .on_mouse_up(MouseButton::Left, move |_, _, cx| {
                        st_up.update(cx, |s, _| s.dragging_value = false);
                    })
                    .on_mouse_up_out(MouseButton::Left, move |_, _, cx| {
                        st_up_out.update(cx, |s, _| s.dragging_value = false);
                    });
                } else {
                    val_slider = val_slider.role(Role::Slider);
                }
                val_slider =
                    val_slider.aria_label(SharedString::from(format!("{label_prefix} Value")));
                if let Some(aid) = make_a11y_id("value") {
                    val_slider = val_slider.accessibility_id(aid);
                }
                val_slider.test_support().a11y_disabled(disabled)
            }
        };

        // 4. Optional Alpha Slider
        let alpha_slider_el = if alpha_enabled {
            let alpha_focus = window
                .use_keyed_state((self.id.clone(), "cp-alpha-focus"), cx, |_, cx| {
                    cx.focus_handle()
                })
                .read(cx)
                .clone();
            let alpha_focus_visible =
                !disabled && alpha_focus.is_focused(window) && window.last_input_was_keyboard();
            let opaque_rgb = argb_to_hsla(Argb::from_rgb(
                current_argb.red(),
                current_argb.green(),
                current_argb.blue(),
            ));
            let alpha_ratio = f32::from(alpha) / 255.0;

            let alpha_canvas = canvas(
                {
                    let cell = alpha_bounds.clone();
                    move |b, _, _| {
                        cell.set(b);
                        b
                    }
                },
                move |bounds, _, window, _| {
                    let track_bounds = Bounds::new(
                        point(bounds.origin.x, bounds.origin.y + px(3.0)),
                        size(bounds.size.width, track_h),
                    );
                    paint_checkerboard(track_bounds, px(6.0), window);
                    let (start_c, end_c) = if is_rtl {
                        (opaque_rgb, opaque_rgb.opacity(0.0))
                    } else {
                        (opaque_rgb.opacity(0.0), opaque_rgb)
                    };
                    window.paint_quad(quad(
                        track_bounds,
                        Corners::all(px(6.0)),
                        linear_gradient(
                            90.0,
                            linear_color_stop(start_c, 0.0),
                            linear_color_stop(end_c, 1.0),
                        ),
                        Edges::all(px(1.0)),
                        control_stroke,
                        BorderStyle::Solid,
                    ));
                    let thumb_x = bounds.origin.x
                        + bounds.size.width
                            * (if is_rtl {
                                1.0 - alpha_ratio
                            } else {
                                alpha_ratio
                            });
                    let thumb_y = bounds.origin.y + bounds.size.height * 0.5;
                    let r = px(9.0);
                    window.paint_quad(quad(
                        Bounds::new(point(thumb_x - r, thumb_y - r), size(r * 2.0, r * 2.0)),
                        Corners::all(r),
                        thumb_outer_fill,
                        Edges::all(px(1.0)),
                        control_stroke,
                        BorderStyle::Solid,
                    ));
                    let inner_r = px(5.0);
                    window.paint_quad(quad(
                        Bounds::new(
                            point(thumb_x - inner_r, thumb_y - inner_r),
                            size(inner_r * 2.0, inner_r * 2.0),
                        ),
                        Corners::all(inner_r),
                        argb_to_hsla(current_argb),
                        Edges::all(px(0.0)),
                        transparent_black(),
                        BorderStyle::Solid,
                    ));
                    if alpha_focus_visible {
                        focus_visual.paint(bounds, Corners::all(px(6.0)), window);
                    }
                },
            )
            .w_full()
            .h_full();

            let mut slider_div = div()
                .id((self.id.clone(), "alpha-slider"))
                .w_full()
                .h(px(20.0))
                .child(alpha_canvas);

            if !disabled {
                let st_down = internal.clone();
                let st_move = internal.clone();
                let st_up = internal.clone();
                let st_up_out = internal.clone();
                slider_div = range_semantics(
                    slider_div,
                    &alpha_slider_entity,
                    RangeThumb::Start,
                    Axis::Horizontal,
                    cx,
                )
                .track_focus(&alpha_focus)
                .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                    cx.stop_propagation();
                    st_down.update(cx, |s, cx| {
                        s.dragging_alpha = true;
                        s.set_alpha_from_position(event.position, is_rtl, window, cx);
                    });
                })
                .on_mouse_move(move |event, window, cx| {
                    if event.dragging() && st_move.read(cx).dragging_alpha {
                        st_move.update(cx, |s, cx| {
                            s.set_alpha_from_position(event.position, is_rtl, window, cx);
                        });
                    }
                })
                .on_mouse_up(MouseButton::Left, move |_, _, cx| {
                    st_up.update(cx, |s, _| s.dragging_alpha = false);
                })
                .on_mouse_up_out(MouseButton::Left, move |_, _, cx| {
                    st_up_out.update(cx, |s, _| s.dragging_alpha = false);
                });
            } else {
                slider_div = slider_div.role(Role::Slider);
            }
            slider_div =
                slider_div.aria_label(SharedString::from(format!("{label_prefix} Opacity")));
            if let Some(aid) = make_a11y_id("alpha") {
                slider_div = slider_div.accessibility_id(aid);
            }
            Some(slider_div.test_support().a11y_disabled(disabled))
        } else {
            None
        };

        let has_detail_inputs =
            self.is_hex_input_visible || self.is_color_channel_text_input_visible;
        let show_details = has_detail_inputs && (!self.is_more_button_visible || more_expanded);

        // 4b. Optional WinUI 3 "More / Less" button toggling RGB/HSV/Hex channel details
        let more_button_el = if self.is_more_button_visible && has_detail_inputs {
            let more_focus = window
                .use_keyed_state((self.id.clone(), "cp-more-focus"), cx, |_, cx| {
                    cx.focus_handle()
                })
                .read(cx)
                .clone();
            let more_focus_visible =
                !disabled && more_focus.is_focused(window) && window.last_input_was_keyboard();
            let more_id: ElementId = (self.id.clone(), "more-button").into();
            let more_interactive = !disabled && self.is_more_expanded.is_none();
            let more_pointer = PointerState::use_state(&more_id, window, cx);
            let (more_hovered, more_pressed) =
                PointerState::snapshot(&more_pointer, !more_interactive, cx);
            let more_colors = animated_control_colors(
                &more_id,
                ControlColors::subtle(&theme, false, false, false),
                ControlColors::subtle(&theme, true, false, false),
                ControlColors::subtle(&theme, false, true, false),
                ControlColors::subtle(&theme, false, false, true),
                more_hovered,
                more_pressed,
                disabled,
                &theme,
                window,
                cx,
            );
            let btn_text = if more_expanded {
                SharedString::from(strings.collapse.as_ref().to_owned())
            } else {
                SharedString::from(strings.expand.as_ref().to_owned())
            };
            let chevron = if more_expanded {
                IconName::ChevronUp
            } else {
                IconName::ChevronDown
            };

            let mut btn = row_for_direction(
                div()
                    .id(more_id)
                    .test_support()
                    .relative()
                    .role(Role::Button)
                    .aria_label(SharedString::from(format!("{label_prefix} {btn_text}")))
                    .aria_expanded(more_expanded)
                    .w_full()
                    .h(px(theme.layout.metrics().control_height))
                    .px(px(8.0))
                    .rounded(px(4.0))
                    .bg(more_colors.background)
                    .text_color(more_colors.foreground)
                    .items_center()
                    .justify_between()
                    .gap(px(6.0)),
                direction,
            )
            .child(text_style(div(), TypeRole::Body, window, cx).child(btn_text))
            .child(
                Icon::new(chevron)
                    .size(px(12.0))
                    .color(more_colors.foreground),
            );

            if let Some(aid) = make_a11y_id("more") {
                btn = btn.accessibility_id(aid);
            }
            if more_interactive {
                // One shared state transition for pointer, keyboard and every UIA pattern:
                // `aria_expanded` hides UIA Invoke, so desktop automation reaches this button
                // through ExpandCollapse (Expand/Collapse) rather than Click, and gpui has no
                // fallback for those actions.
                let set_expanded = {
                    let st = internal.clone();
                    Rc::new(
                        move |target: Option<bool>, window: &mut Window, cx: &mut App| {
                            st.update(cx, |s, cx| {
                                let next = target.unwrap_or(!s.more_expanded);
                                if s.more_expanded != next {
                                    s.more_expanded = next;
                                    cx.notify();
                                }
                            });
                            window.refresh();
                        },
                    )
                };
                let on_click = set_expanded.clone();
                let on_a11y_click = set_expanded.clone();
                let on_expand = set_expanded.clone();
                let on_collapse = set_expanded.clone();
                let on_key = set_expanded;
                btn = attach_pointer_tracking(btn, more_pointer, false)
                    .track_focus(&more_focus)
                    .on_click(move |_, window, cx| {
                        cx.stop_propagation();
                        on_click(None, window, cx);
                    })
                    .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                        on_a11y_click(None, window, cx);
                    })
                    .on_a11y_action(AccessibleAction::Expand, move |_, window, cx| {
                        on_expand(Some(true), window, cx);
                    })
                    .on_a11y_action(AccessibleAction::Collapse, move |_, window, cx| {
                        on_collapse(Some(false), window, cx);
                    })
                    .on_key_down(move |event: &KeyDownEvent, window, cx| {
                        if !event.keystroke.modifiers.modified()
                            && matches!(event.keystroke.key.as_str(), "enter" | "space")
                        {
                            cx.stop_propagation();
                            on_key(None, window, cx);
                        }
                    });
            }
            if more_focus_visible {
                btn = btn.child(
                    canvas(
                        move |b, _, _| b,
                        move |b, _, w, _| focus_visual.paint(b, Corners::all(px(4.0)), w),
                    )
                    .absolute()
                    .inset_0(),
                );
            }
            Some(btn.a11y_disabled(disabled))
        } else {
            None
        };

        // 5. RGB / HSV Mode Switcher + Hex & Channel Inputs
        let mut inputs_section = div().flex().flex_col().gap(px(8.0)).w_full();

        if show_details {
            let mut top_row =
                row_for_direction(div().items_end().justify_between().gap(px(8.0)), direction);

            if self.is_color_channel_text_input_visible {
                let make_mode_btn = |target: ColorChannelMode,
                                     text: &'static str,
                                     suffix: &str,
                                     window: &mut Window,
                                     cx: &mut App| {
                    let active = mode == target;
                    let btn_id: ElementId = (
                        self.id.clone(),
                        SharedString::from(format!("mode-{suffix}")),
                    )
                        .into();
                    let btn_pointer = PointerState::use_state(&btn_id, window, cx);
                    let (btn_hovered, btn_pressed) =
                        PointerState::snapshot(&btn_pointer, disabled, cx);
                    let (rest_c, hover_c, press_c, disabled_c) = if active {
                        (
                            ControlColors::accent(&theme, false, false, false),
                            ControlColors::accent(&theme, true, false, false),
                            ControlColors::accent(&theme, false, true, false),
                            ControlColors::accent(&theme, false, false, true),
                        )
                    } else {
                        (
                            ControlColors::standard(&theme, false, false, false),
                            ControlColors::standard(&theme, true, false, false),
                            ControlColors::standard(&theme, false, true, false),
                            ControlColors::standard(&theme, false, false, true),
                        )
                    };
                    let colors = animated_control_colors(
                        &btn_id,
                        rest_c,
                        hover_c,
                        press_c,
                        disabled_c,
                        btn_hovered,
                        btn_pressed,
                        disabled,
                        &theme,
                        window,
                        cx,
                    );
                    let st = internal.clone();
                    let st_a11y = internal.clone();
                    let mut btn = div()
                        .id(btn_id)
                        .test_support()
                        .relative()
                        .role(Role::Tab)
                        .aria_label(SharedString::from(format!("{label_prefix} {text} Mode")))
                        .aria_selected(active)
                        .h(px(theme.layout.metrics().control_height))
                        .px(px(10.0))
                        .rounded(px(4.0))
                        .bg(colors.background)
                        .text_color(colors.foreground)
                        .flex()
                        .items_center()
                        .justify_center();

                    if let Some(aid) = make_a11y_id(&format!("mode.{suffix}")) {
                        btn = btn.accessibility_id(aid);
                    }
                    if !disabled {
                        btn = attach_pointer_tracking(btn, btn_pointer, false)
                            .focusable()
                            .on_click(move |_, window, cx| {
                                cx.stop_propagation();
                                st.update(cx, |s, cx| {
                                    s.mode = target;
                                    s.sync_widgets(window, cx);
                                    cx.notify();
                                });
                                window.refresh();
                            })
                            .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                                st_a11y.update(cx, |s, cx| {
                                    s.mode = target;
                                    s.sync_widgets(window, cx);
                                    cx.notify();
                                });
                                window.refresh();
                            });
                    }
                    btn.child(text_style(div(), TypeRole::Body, window, cx).child(text))
                        .child(paint_control_chrome(
                            Some(colors.border),
                            Corners::all(px(4.0)),
                            None,
                        ))
                        .a11y_disabled(disabled)
                };

                let rgb_btn = make_mode_btn(ColorChannelMode::Rgb, "RGB", "rgb", window, cx);
                let hsv_btn = make_mode_btn(ColorChannelMode::Hsv, "HSV", "hsv", window, cx);
                top_row = top_row.child(
                    row_for_direction(div().gap(px(4.0)), direction)
                        .child(rgb_btn)
                        .child(hsv_btn),
                );
            }

            if self.is_hex_input_visible {
                top_row = top_row.child(render_channel_field(
                    (self.id.clone(), "hex-field").into(),
                    "Hex",
                    SharedString::from(format!("{label_prefix} Hex")),
                    make_a11y_id("hex"),
                    &hex_input,
                    px(110.0),
                    disabled,
                    &theme,
                    window,
                    cx,
                ));
            }

            inputs_section = inputs_section.child(top_row);
        }

        if show_details && self.is_color_channel_text_input_visible {
            let (l1, l2, l3) = match mode {
                ColorChannelMode::Rgb => ("Red", "Green", "Blue"),
                ColorChannelMode::Hsv => ("Hue", "Sat %", "Val %"),
            };
            let mut ch_row = row_for_direction(div().items_end().gap(px(8.0)), direction)
                .child(render_channel_field(
                    (self.id.clone(), "c1-field").into(),
                    l1,
                    SharedString::from(format!("{label_prefix} {l1}")),
                    make_a11y_id("c1"),
                    &c1_input,
                    px(64.0),
                    disabled,
                    &theme,
                    window,
                    cx,
                ))
                .child(render_channel_field(
                    (self.id.clone(), "c2-field").into(),
                    l2,
                    SharedString::from(format!("{label_prefix} {l2}")),
                    make_a11y_id("c2"),
                    &c2_input,
                    px(64.0),
                    disabled,
                    &theme,
                    window,
                    cx,
                ))
                .child(render_channel_field(
                    (self.id.clone(), "c3-field").into(),
                    l3,
                    SharedString::from(format!("{label_prefix} {l3}")),
                    make_a11y_id("c3"),
                    &c3_input,
                    px(64.0),
                    disabled,
                    &theme,
                    window,
                    cx,
                ));

            if alpha_enabled {
                ch_row = ch_row.child(render_channel_field(
                    (self.id.clone(), "alpha-field").into(),
                    "Opacity",
                    SharedString::from(format!("{label_prefix} Opacity Input")),
                    make_a11y_id("opacity"),
                    &alpha_input,
                    px(64.0),
                    disabled,
                    &theme,
                    window,
                    cx,
                ));
            }

            inputs_section = inputs_section.child(ch_row);
        }

        let mut spectrum_row = row_for_direction(div().gap(px(10.0)), direction)
            .child(spectrum_box.a11y_disabled(disabled));
        if let Some(swatch) = preview_swatch {
            spectrum_row = spectrum_row.child(swatch);
        }

        let mut root = div()
            .id(self.id)
            .test_support()
            .role(Role::Group)
            .aria_label(label_prefix)
            .p(pad)
            .w(content_w + pad * 2.0 + border_w * 2.0)
            .rounded(px(8.0))
            .bg(bg)
            .border(border_w)
            .border_color(border_color)
            .flex()
            .flex_col()
            .gap(px(12.0))
            .flex_shrink_0()
            .child(spectrum_row)
            .child(primary_slider);

        if let Some(a_slider) = alpha_slider_el {
            root = root.child(a_slider);
        }

        if let Some(more_btn) = more_button_el {
            root = root.child(more_btn);
        }

        if show_details {
            root = root.child(inputs_section);
        }

        if let Some(aid) = self.accessibility_id {
            root = root.accessibility_id(aid);
        }

        root.a11y_disabled(disabled)
    }
}
