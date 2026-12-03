//! WinUI 3 `ColorPicker` with 2D color spectrum, Hue & Alpha sliders, RGB/HSV/Hex inputs, and preview swatch.

use std::{cell::Cell, rc::Rc};

use gpui::{
    AccessibleAction, App, AppContext as _, Axis, BorderStyle, Bounds, Corners, Edges, ElementId,
    Entity, Focusable as _, InteractiveElement, IntoElement, MouseButton, ParentElement, Pixels,
    Point, RenderOnce, Role, SharedString, StatefulInteractiveElement, Styled, Subscription,
    Window, canvas, div, linear_color_stop, linear_gradient, point, px, quad, size,
    transparent_black,
};
use gpui_base::{
    A11yDisabledExt as _, LogicalStyledExt as _, TestSupportExt as _,
    input::{Input, InputAccessibility, InputEvent, InputState},
    slider::{SliderEvent, SliderState},
};
use gpui_winui_foundation::{
    Argb, ColorRole, ControlColors, Density, ElevationBorder, ElevationBorderRole, FocusVisual,
    RangeThumb, ThemeMode, TypeRole, argb_to_hsla, current_winui_theme, range_semantics,
    resolve_color_role, text_style,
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

type ColorChangeCallback = Rc<dyn Fn(&Argb, &mut Window, &mut App)>;

struct ColorPickerInternal {
    hsv: Hsv,
    alpha: u8,
    last_color: Argb,
    mode: ColorChannelMode,
    dragging_spectrum: bool,
    dragging_hue: bool,
    dragging_alpha: bool,
    spectrum_bounds: Rc<Cell<Bounds<Pixels>>>,
    hue_bounds: Rc<Cell<Bounds<Pixels>>>,
    alpha_bounds: Rc<Cell<Bounds<Pixels>>>,
    hue_slider: Entity<SliderState>,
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
            dragging_spectrum: false,
            dragging_hue: false,
            dragging_alpha: false,
            spectrum_bounds: Rc::new(Cell::new(Bounds::default())),
            hue_bounds: Rc::new(Cell::new(Bounds::default())),
            alpha_bounds: Rc::new(Cell::new(Bounds::default())),
            hue_slider,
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

/// WinUI 3 `ColorPicker` with 2D HSV color spectrum, live color preview swatch,
/// Hue & Alpha sliders, RGB / HSV mode selector, and editable Hex / channel inputs.
#[derive(IntoElement)]
pub struct ColorPicker {
    id: ElementId,
    color: Argb,
    is_alpha_enabled: bool,
    is_hex_input_visible: bool,
    is_color_channel_text_input_visible: bool,
    is_color_preview_visible: bool,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    on_change: Option<ColorChangeCallback>,
}

impl ColorPicker {
    /// Creates a new WinUI 3 [`ColorPicker`] defaulting to Windows 11 blue (`#0078D4`).
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            color: Argb::from_rgb(0x00, 0x78, 0xD4),
            is_alpha_enabled: false,
            is_hex_input_visible: true,
            is_color_channel_text_input_visible: true,
            is_color_preview_visible: true,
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
    /// Hue/Alpha sliders, or commits Hex/RGB/HSV edits.
    pub fn on_change(mut self, handler: impl Fn(&Argb, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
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
        let compact = theme.layout.density == Density::Compact;
        let is_rtl = theme.layout.direction == gpui_winui_foundation::Direction::Rtl;
        let is_hc = theme.mode() == ThemeMode::HighContrast;
        let disabled = self.disabled;
        let alpha_enabled = self.is_alpha_enabled;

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
        let spectrum_bounds = snapshot.spectrum_bounds.clone();
        let hue_bounds = snapshot.hue_bounds.clone();
        let alpha_bounds = snapshot.alpha_bounds.clone();
        let hue_slider_entity = snapshot.hue_slider.clone();
        let alpha_slider_entity = snapshot.alpha_slider.clone();
        let hex_input = snapshot.hex_input.clone();
        let c1_input = snapshot.c1_input.clone();
        let c2_input = snapshot.c2_input.clone();
        let c3_input = snapshot.c3_input.clone();
        let alpha_input = snapshot.alpha_input.clone();

        let label_prefix = self
            .accessibility_label
            .clone()
            .unwrap_or_else(|| SharedString::new_static("Color Picker"));
        let a11y_prefix = self.accessibility_id.clone();
        let make_a11y_id = |suffix: &str| -> Option<SharedString> {
            a11y_prefix
                .as_ref()
                .map(|p| SharedString::from(format!("{p}.{suffix}")))
        };

        let bg = resolve_color_role(ColorRole::CardBackgroundFillDefault, &theme);
        let border_color = resolve_color_role(ColorRole::CardStrokeDefault, &theme);
        let control_stroke = resolve_color_role(ColorRole::ControlStrokeDefault, &theme);
        let focus_visual = FocusVisual::from_theme(&theme);

        let spectrum_w = px(if compact { 216.0 } else { 256.0 });
        let spectrum_h = px(if compact { 164.0 } else { 200.0 });
        let preview_w = px(if compact { 32.0 } else { 40.0 });
        let track_h = px(if compact { 12.0 } else { 14.0 });
        let pad = px(if compact { 10.0 } else { 14.0 });

        // 1. 2D Color Spectrum Box
        let spectrum_focus = window
            .use_keyed_state((self.id.clone(), "cp-spec-focus"), cx, |_, cx| {
                cx.focus_handle()
            })
            .read(cx)
            .clone();
        let spec_focus_visible =
            !disabled && spectrum_focus.is_focused(window) && window.last_input_was_keyboard();

        let spectrum_canvas = canvas(
            {
                let bounds_cell = spectrum_bounds.clone();
                move |bounds, _window, _cx| {
                    bounds_cell.set(bounds);
                    bounds
                }
            },
            move |bounds, _, window, _cx| {
                let steps = 20usize;
                let cell_w = bounds.size.width / (steps as f32);
                let cell_h = bounds.size.height / (steps as f32);
                for row in 0..steps {
                    let v = 1.0 - (row as f32 + 0.5) / (steps as f32);
                    for col in 0..steps {
                        let raw_s = (col as f32 + 0.5) / (steps as f32);
                        let s = if is_rtl { 1.0 - raw_s } else { raw_s };
                        let fill = argb_to_hsla(hsv_to_argb(Hsv::new(hsv.h, s, v), 255));
                        let cell_bounds = Bounds::new(
                            point(
                                bounds.origin.x + cell_w * (col as f32),
                                bounds.origin.y + cell_h * (row as f32),
                            ),
                            size(cell_w + px(0.5), cell_h + px(0.5)),
                        );
                        window.paint_quad(quad(
                            cell_bounds,
                            Corners::all(px(0.0)),
                            fill,
                            Edges::all(px(0.0)),
                            transparent_black(),
                            BorderStyle::Solid,
                        ));
                    }
                }
                // Perimeter border
                window.paint_quad(quad(
                    bounds,
                    Corners::all(px(4.0)),
                    transparent_black(),
                    Edges::all(px(1.0)),
                    control_stroke,
                    BorderStyle::Solid,
                ));
                // Selection indicator circle (inset by outer radius + 1px border so it never clips at 0%/100%)
                let ix = if is_rtl { 1.0 - hsv.s } else { hsv.s };
                let iy = 1.0 - hsv.v;
                let outer_r = px(8.0);
                let inner_r = px(6.0);
                let thumb_inset = outer_r + px(1.0);
                let usable_w = (bounds.size.width - thumb_inset * 2.0).max(px(0.0));
                let usable_h = (bounds.size.height - thumb_inset * 2.0).max(px(0.0));
                let cx_pt = bounds.origin.x + thumb_inset + usable_w * ix;
                let cy_pt = bounds.origin.y + thumb_inset + usable_h * iy;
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
                    focus_visual.paint(bounds, Corners::all(px(4.0)), window);
                }
            },
        )
        .w_full()
        .h_full();

        let mut spectrum_box = div()
            .id((self.id.clone(), "spectrum"))
            .test_support()
            .role(Role::Slider)
            .aria_label(SharedString::from(format!("{label_prefix} Spectrum")))
            .aria_value(SharedString::from(format!(
                "Saturation {}%, Value {}%",
                (hsv.s * 100.0).round() as u8,
                (hsv.v * 100.0).round() as u8
            )))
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
                        s.set_sv_from_position(event.position, is_rtl, window, cx);
                    });
                })
                .on_mouse_move(move |event, window, cx| {
                    if event.dragging() && st_move.read(cx).dragging_spectrum {
                        st_move.update(cx, |s, cx| {
                            s.set_sv_from_position(event.position, is_rtl, window, cx);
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
                    let step = 0.05f32;
                    let dir = if is_rtl { -1.0 } else { 1.0 };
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

        // 3. Hue Slider (rainbow track + RangeValue UIA semantics + pointer drag)
        let hue_focus = window
            .use_keyed_state((self.id.clone(), "cp-hue-focus"), cx, |_, cx| {
                cx.focus_handle()
            })
            .read(cx)
            .clone();
        let hue_focus_visible =
            !disabled && hue_focus.is_focused(window) && window.last_input_was_keyboard();
        let pure_hue_hsla = argb_to_hsla(hsv_to_argb(Hsv::new(hsv.h, 1.0, 1.0), 255));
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
                let seg_w = bounds.size.width / 6.0;
                for i in 0..6usize {
                    let (left_c, right_c) = if is_rtl {
                        (stops[6 - i], stops[5 - i])
                    } else {
                        (stops[i], stops[i + 1])
                    };
                    let seg_bounds = Bounds::new(
                        point(
                            bounds.origin.x + seg_w * (i as f32),
                            bounds.origin.y + px(3.0),
                        ),
                        size(seg_w + px(0.5), track_h),
                    );
                    window.paint_quad(quad(
                        seg_bounds,
                        Corners::all(if i == 0 || i == 5 { px(6.0) } else { px(0.0) }),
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
                    + bounds.size.width * (if is_rtl { 1.0 - hue_ratio } else { hue_ratio });
                let thumb_y = bounds.origin.y + bounds.size.height * 0.5;
                let r = px(9.0);
                window.paint_quad(quad(
                    Bounds::new(point(thumb_x - r, thumb_y - r), size(r * 2.0, r * 2.0)),
                    Corners::all(r),
                    pure_hue_hsla,
                    Edges::all(px(2.5)),
                    gpui::white(),
                    BorderStyle::Solid,
                ));
                window.paint_quad(quad(
                    Bounds::new(point(thumb_x - r, thumb_y - r), size(r * 2.0, r * 2.0)),
                    Corners::all(r),
                    transparent_black(),
                    Edges::all(px(1.0)),
                    control_stroke,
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
            .cursor_pointer()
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
        hue_slider = hue_slider.aria_label(SharedString::from(format!("{label_prefix} Hue")));
        if let Some(aid) = make_a11y_id("hue") {
            hue_slider = hue_slider.accessibility_id(aid);
        }
        let hue_slider = hue_slider.test_support();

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
                        argb_to_hsla(current_argb),
                        Edges::all(px(2.5)),
                        gpui::white(),
                        BorderStyle::Solid,
                    ));
                    window.paint_quad(quad(
                        Bounds::new(point(thumb_x - r, thumb_y - r), size(r * 2.0, r * 2.0)),
                        Corners::all(r),
                        transparent_black(),
                        Edges::all(px(1.0)),
                        control_stroke,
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
                .cursor_pointer()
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

        // 5. RGB / HSV Mode Switcher + Hex & Channel Inputs
        let mut inputs_section = div().flex().flex_col().gap(px(8.0)).w_full();

        if self.is_hex_input_visible || self.is_color_channel_text_input_visible {
            let mut top_row = div()
                .flex_row_dir(cx)
                .items_end()
                .justify_between()
                .gap(px(8.0));

            if self.is_color_channel_text_input_visible {
                let make_mode_btn = |target: ColorChannelMode, text: &'static str, suffix: &str| {
                    let active = mode == target;
                    let colors = if active {
                        ControlColors::accent(&theme, false, false, disabled)
                    } else {
                        ControlColors::standard(&theme, false, false, disabled)
                    };
                    let hover_colors = if active {
                        ControlColors::accent(&theme, true, false, disabled)
                    } else {
                        ControlColors::standard(&theme, true, false, disabled)
                    };
                    let st = internal.clone();
                    let st_a11y = internal.clone();
                    let mut btn = div()
                        .id((
                            self.id.clone(),
                            SharedString::from(format!("mode-{suffix}")),
                        ))
                        .test_support()
                        .role(Role::Tab)
                        .aria_label(SharedString::from(format!("{label_prefix} {text} Mode")))
                        .aria_selected(active)
                        .h(px(theme.layout.metrics().control_height))
                        .px(px(10.0))
                        .rounded(px(4.0))
                        .bg(colors.background)
                        .text_color(colors.foreground)
                        .border(colors.border.stroke_width)
                        .border_color(colors.border.top)
                        .flex()
                        .items_center()
                        .justify_center();

                    if let Some(aid) = make_a11y_id(&format!("mode.{suffix}")) {
                        btn = btn.accessibility_id(aid);
                    }
                    if !disabled {
                        btn = btn
                            .focusable()
                            .cursor_pointer()
                            .hover(move |s| s.bg(hover_colors.background))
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
                        .a11y_disabled(disabled)
                };

                top_row = top_row.child(
                    div()
                        .flex_row_dir(cx)
                        .gap(px(4.0))
                        .child(make_mode_btn(ColorChannelMode::Rgb, "RGB", "rgb"))
                        .child(make_mode_btn(ColorChannelMode::Hsv, "HSV", "hsv")),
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

        if self.is_color_channel_text_input_visible {
            let (l1, l2, l3) = match mode {
                ColorChannelMode::Rgb => ("Red", "Green", "Blue"),
                ColorChannelMode::Hsv => ("Hue", "Sat %", "Val %"),
            };
            let mut ch_row = div()
                .flex_row_dir(cx)
                .items_end()
                .gap(px(8.0))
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

        let mut spectrum_row = div()
            .flex_row_dir(cx)
            .gap(px(10.0))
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
            .rounded(px(8.0))
            .bg(bg)
            .border(px(if is_hc { 2.0 } else { 1.0 }))
            .border_color(border_color)
            .flex()
            .flex_col()
            .gap(px(12.0))
            .flex_shrink_0()
            .child(spectrum_row)
            .child(hue_slider.a11y_disabled(disabled));

        if let Some(a_slider) = alpha_slider_el {
            root = root.child(a_slider);
        }

        if self.is_hex_input_visible || self.is_color_channel_text_input_visible {
            root = root.child(inputs_section);
        }

        if let Some(aid) = self.accessibility_id {
            root = root.accessibility_id(aid);
        }

        root.a11y_disabled(disabled)
    }
}
