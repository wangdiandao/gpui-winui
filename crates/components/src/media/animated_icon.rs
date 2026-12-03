use std::{f32::consts::TAU, rc::Rc};

use gpui::{
    App, Bounds, ElementId, Hsla, InteractiveElement as _, IntoElement, MouseButton,
    ParentElement as _, PathBuilder, Pixels, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, Styled, Window, canvas, div, point, px,
};
use gpui_base::TestSupportExt as _;
use gpui_winui_foundation::{
    ColorRole, ColorSpec, Direction, EasingCurve, MotionDuration, animate_with_status,
    current_winui_theme, resolve_color_role, resolve_color_spec,
};
use gpui_winui_icons::IconName;

use crate::display::Icon;

/// Semantic interaction state driven into a WinUI 3 [`AnimatedIcon`]
/// (`AnimatedIcon.State` visual state contract).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AnimatedIconState {
    /// Resting idle keyframe (`hover = 0.0`, `press = 0.0`).
    #[default]
    Normal,
    /// Pointer hover keyframe (`hover = 1.0`, `press = 0.0`).
    PointerOver,
    /// Active pressed keyframe (`hover = 1.0`, `press = 1.0`).
    Pressed,
    /// Renders the static fallback icon rather than animated keyframes.
    Fallback,
}

impl AnimatedIconState {
    /// Returns the `(hover_target, press_target)` scalar targets in `0.0..=1.0`.
    #[must_use]
    pub const fn targets(self) -> (f32, f32) {
        match self {
            Self::Normal | Self::Fallback => (0.0, 0.0),
            Self::PointerOver => (1.0, 0.0),
            Self::Pressed => (1.0, 1.0),
        }
    }
}

/// Custom procedural vector visual rendered inside [`AnimatedIcon`].
pub trait AnimatedIconVisual: 'static {
    /// Paints the icon geometry into `bounds` using interpolated `hover_progress` (`0.0..=1.0`)
    /// and `press_progress` (`0.0..=1.0`).
    #[allow(clippy::too_many_arguments)]
    fn paint(
        &self,
        bounds: Bounds<Pixels>,
        hover_progress: f32,
        press_progress: f32,
        state: AnimatedIconState,
        color: Hsla,
        mirrored: bool,
        window: &mut Window,
    );

    /// Returns whether this visual should horizontally mirror in RTL layouts by default.
    fn default_mirror_in_rtl(&self) -> bool {
        false
    }

    /// Returns an optional static Fluent [`IconName`] used when [`AnimatedIconState::Fallback`] is active.
    fn fallback_icon(&self) -> Option<IconName> {
        None
    }
}

type CustomVisualFn =
    Box<dyn Fn(Bounds<Pixels>, f32, f32, AnimatedIconState, Hsla, bool, &mut Window) + 'static>;

struct ClosureAnimatedIconVisual {
    paint: CustomVisualFn,
    fallback: Option<IconName>,
    mirror_in_rtl: bool,
}

impl AnimatedIconVisual for ClosureAnimatedIconVisual {
    fn paint(
        &self,
        bounds: Bounds<Pixels>,
        hover_progress: f32,
        press_progress: f32,
        state: AnimatedIconState,
        color: Hsla,
        mirrored: bool,
        window: &mut Window,
    ) {
        (self.paint)(
            bounds,
            hover_progress,
            press_progress,
            state,
            color,
            mirrored,
            window,
        );
    }

    fn default_mirror_in_rtl(&self) -> bool {
        self.mirror_in_rtl
    }

    fn fallback_icon(&self) -> Option<IconName> {
        self.fallback
    }
}

/// Built-in Fluent procedural vector animation sources matching WinUI 3's
/// `Microsoft.UI.Xaml.Controls.AnimatedVisuals` plus custom [`AnimatedIconVisual`] support.
#[derive(Clone)]
pub enum AnimatedIconSource {
    /// `AnimatedChevronDownSmallVisualSource`: downward chevron that nudges down on hover/press.
    ChevronDownSmall,
    /// `AnimatedGlobalNavigationButtonVisualSource`: 3 horizontal hamburger bars with staggered contraction.
    GlobalNavigationButton,
    /// `AnimatedBackVisualSource`: directional back arrow (mirrors in RTL) with horizontal kickback.
    Back,
    /// `AnimatedSearchVisualSource`: magnifying glass with subtle ring expansion & handle tilt.
    Search,
    /// `AnimatedSettingsVisualSource`: Fluent gear rotating smoothly on hover and press.
    Settings,
    /// `AnimatedCheckMarkVisualSource`: two-segment checkmark stroke reveal and press emphasis.
    CheckMark,
    /// Caller-supplied procedural [`AnimatedIconVisual`] implementation.
    Custom(Rc<dyn AnimatedIconVisual>),
}

impl AnimatedIconSource {
    /// Creates a custom [`AnimatedIconSource`] from any [`AnimatedIconVisual`] implementation.
    pub fn custom(visual: impl AnimatedIconVisual) -> Self {
        Self::Custom(Rc::new(visual))
    }

    /// Creates a custom [`AnimatedIconSource`] directly from a painting closure.
    pub fn from_fn(
        paint: impl Fn(Bounds<Pixels>, f32, f32, AnimatedIconState, Hsla, bool, &mut Window) + 'static,
    ) -> Self {
        Self::Custom(Rc::new(ClosureAnimatedIconVisual {
            paint: Box::new(paint),
            fallback: None,
            mirror_in_rtl: false,
        }))
    }

    /// Returns whether this built-in or custom source should mirror horizontally in RTL by default.
    #[must_use]
    pub fn default_mirror_in_rtl(&self) -> bool {
        match self {
            Self::Back => true,
            Self::ChevronDownSmall
            | Self::GlobalNavigationButton
            | Self::Search
            | Self::Settings
            | Self::CheckMark => false,
            Self::Custom(visual) => visual.default_mirror_in_rtl(),
        }
    }

    /// Returns the static fallback [`IconName`] for this source.
    #[must_use]
    pub fn fallback_icon(&self) -> IconName {
        match self {
            Self::ChevronDownSmall => IconName::ChevronDown,
            Self::GlobalNavigationButton => IconName::Navigation,
            Self::Back => IconName::Back,
            Self::Search => IconName::Search,
            Self::Settings => IconName::Settings,
            Self::CheckMark => IconName::Checkmark,
            Self::Custom(visual) => visual.fallback_icon().unwrap_or(IconName::Animation),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn paint(
        &self,
        bounds: Bounds<Pixels>,
        hover: f32,
        press: f32,
        state: AnimatedIconState,
        color: Hsla,
        mirrored: bool,
        window: &mut Window,
    ) {
        if bounds.size.width <= px(0.0) || bounds.size.height <= px(0.0) {
            return;
        }
        match self {
            Self::ChevronDownSmall => paint_chevron_down(bounds, hover, press, color, window),
            Self::GlobalNavigationButton => {
                paint_global_nav(bounds, hover, press, color, mirrored, window)
            }
            Self::Back => paint_back_arrow(bounds, hover, press, color, mirrored, window),
            Self::Search => paint_search(bounds, hover, press, color, mirrored, window),
            Self::Settings => paint_settings_gear(bounds, hover, press, color, window),
            Self::CheckMark => paint_checkmark(bounds, hover, press, color, window),
            Self::Custom(visual) => {
                visual.paint(bounds, hover, press, state, color, mirrored, window);
            }
        }
    }
}

#[derive(Clone, Copy, Default)]
struct InteractivePointer {
    hovered: bool,
    pressed: bool,
}

/// WinUI 3 state-driven Fluent [`AnimatedIcon`] (`Microsoft.UI.Xaml.Controls.AnimatedIcon`).
///
/// Renders smooth procedural vector keyframes between [`AnimatedIconState::Normal`],
/// [`AnimatedIconState::PointerOver`], and [`AnimatedIconState::Pressed`] using GPUI's
/// [`PathBuilder`], falls back to a static Fluent [`Icon`] in [`AnimatedIconState::Fallback`],
/// mirrors directional sources in RTL, and settles immediately with zero animation frames when
/// `theme.motion.reduced_motion` or `App::reduce_motion()` is active.
#[derive(IntoElement)]
pub struct AnimatedIcon {
    id: ElementId,
    source: AnimatedIconSource,
    state: AnimatedIconState,
    interactive: bool,
    size: Pixels,
    color: Option<ColorSpec>,
    custom_color: Option<Hsla>,
    mirror_in_rtl: Option<bool>,
    fallback_icon: Option<IconName>,
    duration: MotionDuration,
    label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
}

impl AnimatedIcon {
    /// Creates an [`AnimatedIcon`] with a stable [`ElementId`] and [`AnimatedIconSource`].
    pub fn new(id: impl Into<ElementId>, source: AnimatedIconSource) -> Self {
        Self {
            id: id.into(),
            source,
            state: AnimatedIconState::Normal,
            interactive: false,
            size: px(16.0),
            color: None,
            custom_color: None,
            mirror_in_rtl: None,
            fallback_icon: None,
            duration: MotionDuration::Fast,
            label: None,
            accessibility_id: None,
        }
    }

    /// Sets the controlled [`AnimatedIconState`] (`Normal`, `PointerOver`, `Pressed`, or `Fallback`).
    pub fn state(mut self, state: AnimatedIconState) -> Self {
        self.state = state;
        self
    }

    /// Enables automatic hover/press pointer tracking on the icon itself when not in `Fallback` state.
    pub fn interactive(mut self, interactive: bool) -> Self {
        self.interactive = interactive;
        self
    }

    /// Sets the square logical icon size in effective pixels (defaults to `16 epx`).
    pub fn size(mut self, size: impl Into<Pixels>) -> Self {
        self.size = size.into().max(px(8.0));
        self
    }

    /// Sets a semantic [`ColorRole`] or [`ColorSpec`] foreground tint.
    pub fn color_spec(mut self, color: impl Into<ColorSpec>) -> Self {
        self.color = Some(color.into());
        self.custom_color = None;
        self
    }

    /// Sets an explicit GPUI [`Hsla`] foreground tint.
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.custom_color = Some(color.into());
        self.color = None;
        self
    }

    /// Explicitly overrides horizontal mirroring in RTL windows.
    pub fn mirror_in_rtl(mut self, mirror: bool) -> Self {
        self.mirror_in_rtl = Some(mirror);
        self
    }

    /// Overrides the static Fluent [`IconName`] rendered when [`AnimatedIconState::Fallback`] is set.
    pub fn fallback_icon(mut self, icon: IconName) -> Self {
        self.fallback_icon = Some(icon);
        self
    }

    /// Overrides the transition [`MotionDuration`] (defaults to [`MotionDuration::Fast`], `167 ms`).
    pub fn duration(mut self, duration: MotionDuration) -> Self {
        self.duration = duration;
        self
    }

    /// Promotes this icon from decorative to a semantic `Role::Image` accessibility node.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` exposed via AccessKit `author_id`.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }
}

impl RenderOnce for AnimatedIcon {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let color = self
            .custom_color
            .or_else(|| self.color.map(|spec| resolve_color_spec(spec, &theme)))
            .unwrap_or_else(|| resolve_color_role(ColorRole::TextFillPrimary, &theme));
        let mirrored = theme.layout.direction == Direction::Rtl
            && self
                .mirror_in_rtl
                .unwrap_or_else(|| self.source.default_mirror_in_rtl());

        let pointer_state =
            window.use_keyed_state((self.id.clone(), "winui-anim-icon-ptr"), cx, |_, _| {
                InteractivePointer::default()
            });

        let effective_state = if self.state == AnimatedIconState::Fallback {
            AnimatedIconState::Fallback
        } else if self.interactive && self.state == AnimatedIconState::Normal {
            let ptr = *pointer_state.read(cx);
            if ptr.pressed {
                AnimatedIconState::Pressed
            } else if ptr.hovered {
                AnimatedIconState::PointerOver
            } else {
                AnimatedIconState::Normal
            }
        } else {
            self.state
        };

        let (hover_target, press_target) = effective_state.targets();
        let spec = theme
            .motion
            .resolve(self.duration, EasingCurve::FastOutSlowIn);
        let hover_sample =
            animate_with_status((self.id.clone(), "hover"), hover_target, spec, window, cx);
        let press_sample =
            animate_with_status((self.id.clone(), "press"), press_target, spec, window, cx);

        let graphic = if effective_state == AnimatedIconState::Fallback {
            let icon_name = self
                .fallback_icon
                .unwrap_or_else(|| self.source.fallback_icon());
            Icon::new(icon_name)
                .size(self.size)
                .color(color)
                .mirror_in_rtl(mirrored)
                .into_any_element()
        } else {
            let source = self.source;
            let hover = hover_sample.value;
            let press = press_sample.value;
            canvas(
                |bounds, _, _| bounds,
                move |bounds, _, window, _| {
                    source.paint(
                        bounds,
                        hover,
                        press,
                        effective_state,
                        color,
                        mirrored,
                        window,
                    );
                },
            )
            .size(self.size)
            .flex_shrink_0()
            .into_any_element()
        };

        let mut host = div()
            .id(self.id)
            .test_support()
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .size(self.size)
            .child(graphic);

        if self.interactive {
            let hover_ptr = pointer_state.clone();
            let down_ptr = pointer_state.clone();
            let up_ptr = pointer_state.clone();
            let up_out_ptr = pointer_state;
            host = host
                .on_hover(move |hovered, window, cx| {
                    hover_ptr.update(cx, |p, _| {
                        p.hovered = *hovered;
                        if !*hovered {
                            p.pressed = false;
                        }
                    });
                    window.refresh();
                })
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    down_ptr.update(cx, |p, _| p.pressed = true);
                    window.refresh();
                })
                .on_mouse_up(MouseButton::Left, move |_, window, cx| {
                    up_ptr.update(cx, |p, _| p.pressed = false);
                    window.refresh();
                })
                .on_mouse_up_out(MouseButton::Left, move |_, window, cx| {
                    up_out_ptr.update(cx, |p, _| p.pressed = false);
                    window.refresh();
                });
        }

        if let Some(label) = self.label {
            host = host.role(Role::Image).aria_label(label);
        }
        if let Some(a11y_id) = self.accessibility_id {
            host = host.accessibility_id(a11y_id);
        }
        host
    }
}

fn pt(bounds: Bounds<Pixels>, nx: f32, ny: f32, mirrored: bool) -> gpui::Point<Pixels> {
    let x = if mirrored { 1.0 - nx } else { nx };
    point(
        bounds.origin.x + bounds.size.width * x,
        bounds.origin.y + bounds.size.height * ny,
    )
}

fn stroke_width(bounds: Bounds<Pixels>, factor: f32) -> Pixels {
    (bounds.size.width.min(bounds.size.height) * factor).max(px(1.25))
}

fn paint_chevron_down(
    bounds: Bounds<Pixels>,
    hover: f32,
    press: f32,
    color: Hsla,
    window: &mut Window,
) {
    let shift_y = 0.06 * hover + 0.07 * press;
    let spread = 0.28 - 0.03 * press;
    let top_y = (0.34 + shift_y).clamp(0.15, 0.72);
    let apex_y = (0.62 + shift_y - 0.04 * press).clamp(0.35, 0.88);
    let mut builder = PathBuilder::stroke(stroke_width(bounds, 0.095));
    builder.move_to(pt(bounds, 0.5 - spread, top_y, false));
    builder.line_to(pt(bounds, 0.5, apex_y, false));
    builder.line_to(pt(bounds, 0.5 + spread, top_y, false));
    if let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }
}

fn paint_global_nav(
    bounds: Bounds<Pixels>,
    hover: f32,
    press: f32,
    color: Hsla,
    mirrored: bool,
    window: &mut Window,
) {
    let inset = 0.14 + 0.04 * press;
    let middle_shrink = 0.08 * hover + 0.06 * press;
    let bars = [
        (0.26 + 0.03 * press, inset, 1.0 - inset),
        (
            0.50,
            inset + middle_shrink * 0.5,
            1.0 - inset - middle_shrink,
        ),
        (0.74 - 0.03 * press, inset, 1.0 - inset),
    ];
    let sw = stroke_width(bounds, 0.09);
    for (y, x0, x1) in bars {
        let mut builder = PathBuilder::stroke(sw);
        builder.move_to(pt(bounds, x0, y, mirrored));
        builder.line_to(pt(bounds, x1, y, mirrored));
        if let Ok(path) = builder.build() {
            window.paint_path(path, color);
        }
    }
}

fn paint_back_arrow(
    bounds: Bounds<Pixels>,
    hover: f32,
    press: f32,
    color: Hsla,
    mirrored: bool,
    window: &mut Window,
) {
    let nudge = 0.05 * hover + 0.05 * press;
    let tip_x = (0.20 - nudge).max(0.08);
    let tail_x = (0.84 - 0.08 * press).max(tip_x + 0.25);
    let head_dx = 0.24;
    let head_dy = 0.24 - 0.02 * press;
    let sw = stroke_width(bounds, 0.095);

    let mut shaft = PathBuilder::stroke(sw);
    shaft.move_to(pt(bounds, tail_x, 0.50, mirrored));
    shaft.line_to(pt(bounds, tip_x, 0.50, mirrored));
    if let Ok(path) = shaft.build() {
        window.paint_path(path, color);
    }

    let mut head = PathBuilder::stroke(sw);
    head.move_to(pt(bounds, tip_x + head_dx, 0.50 - head_dy, mirrored));
    head.line_to(pt(bounds, tip_x, 0.50, mirrored));
    head.line_to(pt(bounds, tip_x + head_dx, 0.50 + head_dy, mirrored));
    if let Ok(path) = head.build() {
        window.paint_path(path, color);
    }
}

fn paint_search(
    bounds: Bounds<Pixels>,
    hover: f32,
    press: f32,
    color: Hsla,
    mirrored: bool,
    window: &mut Window,
) {
    let cx = 0.43;
    let cy = 0.43;
    let r = (0.24 + 0.03 * hover - 0.04 * press).clamp(0.16, 0.30);
    let sw = stroke_width(bounds, 0.09);

    let segments = 20;
    let mut ring = PathBuilder::stroke(sw);
    for i in 0..=segments {
        let angle = (i as f32 / segments as f32) * TAU;
        let px_n = cx + r * angle.cos();
        let py_n = cy + r * angle.sin();
        let p = pt(bounds, px_n, py_n, mirrored);
        if i == 0 {
            ring.move_to(p);
        } else {
            ring.line_to(p);
        }
    }
    if let Ok(path) = ring.build() {
        window.paint_path(path, color);
    }

    let handle_angle = std::f32::consts::FRAC_PI_4 + 0.08 * hover - 0.04 * press;
    let start_x = cx + r * handle_angle.cos();
    let start_y = cy + r * handle_angle.sin();
    let end_x = (cx + (r + 0.24 - 0.03 * press) * handle_angle.cos()).min(0.92);
    let end_y = (cy + (r + 0.24 - 0.03 * press) * handle_angle.sin()).min(0.92);
    let mut handle = PathBuilder::stroke(sw);
    handle.move_to(pt(bounds, start_x, start_y, mirrored));
    handle.line_to(pt(bounds, end_x, end_y, mirrored));
    if let Ok(path) = handle.build() {
        window.paint_path(path, color);
    }
}

fn paint_settings_gear(
    bounds: Bounds<Pixels>,
    hover: f32,
    press: f32,
    color: Hsla,
    window: &mut Window,
) {
    let rotation = (hover * 22.5 + press * 22.5).to_radians();
    let sw = stroke_width(bounds, 0.085);
    let teeth = 8;
    let r_outer = 0.38 - 0.02 * press;
    let r_inner = 0.27 - 0.015 * press;

    let mut gear = PathBuilder::stroke(sw);
    let steps = teeth * 2;
    for i in 0..=steps {
        let idx = i % steps;
        let angle = rotation + (idx as f32 / steps as f32) * TAU;
        let r = if idx % 2 == 0 { r_outer } else { r_inner };
        let p = pt(bounds, 0.5 + r * angle.cos(), 0.5 + r * angle.sin(), false);
        if i == 0 {
            gear.move_to(p);
        } else {
            gear.line_to(p);
        }
    }
    if let Ok(path) = gear.build() {
        window.paint_path(path, color);
    }

    let hub_r = 0.13;
    let hub_segments = 14;
    let mut hub = PathBuilder::stroke(sw);
    for i in 0..=hub_segments {
        let angle = (i as f32 / hub_segments as f32) * TAU;
        let p = pt(
            bounds,
            0.5 + hub_r * angle.cos(),
            0.5 + hub_r * angle.sin(),
            false,
        );
        if i == 0 {
            hub.move_to(p);
        } else {
            hub.line_to(p);
        }
    }
    if let Ok(path) = hub.build() {
        window.paint_path(path, color);
    }
}

fn paint_checkmark(
    bounds: Bounds<Pixels>,
    hover: f32,
    press: f32,
    color: Hsla,
    window: &mut Window,
) {
    let scale = 1.0 + 0.06 * hover - 0.08 * press;
    let map = |nx: f32, ny: f32| {
        let sx = 0.5 + (nx - 0.5) * scale;
        let sy = 0.5 + (ny - 0.5) * scale;
        pt(bounds, sx, sy, false)
    };
    let mut builder = PathBuilder::stroke(stroke_width(bounds, 0.105));
    builder.move_to(map(0.18, 0.54));
    builder.line_to(map(0.41, 0.76));
    builder.line_to(map(0.84, 0.26));
    if let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }
}
