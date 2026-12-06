use std::{panic::Location, rc::Rc};

use gpui::{
    AnyElement, App, Bounds, ElementId, InteractiveElement, IntoElement, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, Point, RenderOnce, Role,
    ScrollHandle, SharedString, StatefulInteractiveElement, StyleRefinement, Styled, Window,
    canvas, div, point, px, size,
};
use gpui_base::{Scrollbar as BaseScrollbar, StyledExt as _};
use gpui_winui_foundation::{
    ColorRole, Direction, EasingCurve, MotionDuration, MotionSpec, animate_with_status,
    current_winui_theme, resolve_color_role,
};

pub use gpui_base::{ScrollbarAxis, ScrollbarHandle, ScrollbarMode, ScrollbarPlacement};

/// Resting WinUI 3 panning indicator width (`2 epx`).
const SCROLLBAR_INDICATOR_WIDTH: f32 = 2.0;
/// Expanded WinUI 3 interactive track width (`12 epx`).
const SCROLLBAR_TRACK_EXPANDED_WIDTH: f32 = 12.0;
/// Expanded WinUI 3 interactive thumb width (`6 epx`).
const SCROLLBAR_THUMB_EXPANDED_WIDTH: f32 = 6.0;

#[derive(Default)]
struct ScrollBarHoverState {
    hovered: bool,
    dragging: bool,
}

fn point_in_scrollbar_strip(
    pos: Point<Pixels>,
    bounds: Bounds<Pixels>,
    axis: ScrollbarAxis,
    placement: ScrollbarPlacement,
    strip: Pixels,
) -> bool {
    if !bounds.contains(&pos) || bounds.size.width <= px(0.0) || bounds.size.height <= px(0.0) {
        return false;
    }
    let hit_v = axis.has_vertical() && {
        let on_left = matches!(
            placement,
            ScrollbarPlacement::BottomLeft | ScrollbarPlacement::TopLeft
        );
        let rect = if on_left {
            Bounds::new(bounds.origin, size(strip, bounds.size.height))
        } else {
            Bounds::new(
                point(bounds.origin.x + bounds.size.width - strip, bounds.origin.y),
                size(strip, bounds.size.height),
            )
        };
        rect.contains(&pos)
    };
    let hit_h = axis.has_horizontal() && {
        let on_top = matches!(
            placement,
            ScrollbarPlacement::TopLeft | ScrollbarPlacement::TopRight
        );
        let rect = if on_top {
            Bounds::new(bounds.origin, size(bounds.size.width, strip))
        } else {
            Bounds::new(
                point(
                    bounds.origin.x,
                    bounds.origin.y + bounds.size.height - strip,
                ),
                size(bounds.size.width, strip),
            )
        };
        rect.contains(&pos)
    };
    hit_v || hit_h
}

/// WinUI 3 auto-hiding panning indicator (`2 epx` thin bar) that smoothly expands on pointer hover
/// (`167 ms`, instant under `reduced_motion`) into a `12 epx` interactive track with a rounded
/// `6 epx` thumb.
#[derive(IntoElement)]
pub struct ScrollBar {
    id: Option<ElementId>,
    caller: &'static Location<'static>,
    axis: ScrollbarAxis,
    mode: Option<ScrollbarMode>,
    placement: Option<ScrollbarPlacement>,
    build_base: Box<dyn FnOnce() -> BaseScrollbar>,
}

impl ScrollBar {
    /// Creates a dual-axis WinUI 3 [`ScrollBar`] attached to `handle`.
    #[track_caller]
    pub fn new<H: ScrollbarHandle + Clone>(handle: &H) -> Self {
        let handle = handle.clone();
        let caller = Location::caller();
        Self {
            id: None,
            caller,
            axis: ScrollbarAxis::Both,
            mode: None,
            placement: None,
            build_base: Box::new(move || BaseScrollbar::new(&handle)),
        }
    }

    /// Creates a vertical WinUI 3 [`ScrollBar`] attached to `handle`.
    #[track_caller]
    pub fn vertical<H: ScrollbarHandle + Clone>(handle: &H) -> Self {
        Self::new(handle).axis(ScrollbarAxis::Vertical)
    }

    /// Creates a horizontal WinUI 3 [`ScrollBar`] attached to `handle`.
    #[track_caller]
    pub fn horizontal<H: ScrollbarHandle + Clone>(handle: &H) -> Self {
        Self::new(handle).axis(ScrollbarAxis::Horizontal)
    }

    /// Sets a stable element ID for this scrollbar.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Selects which axes (`Vertical`, `Horizontal`, `Both`) to render.
    pub fn axis(mut self, axis: ScrollbarAxis) -> Self {
        self.axis = axis;
        self
    }

    /// Overrides the scrollbar visibility mode (`Scrolling`, `Hover`, or `Always`).
    pub fn mode(mut self, mode: ScrollbarMode) -> Self {
        self.mode = Some(mode);
        self
    }

    /// Overrides physical scrollbar edge placement (defaults to `BottomRight` in LTR and `BottomLeft` in RTL).
    pub fn placement(mut self, placement: ScrollbarPlacement) -> Self {
        self.placement = Some(placement);
        self
    }

    /// Computes interpolated `(track_width, thumb_width, thumb_radius)` in logical pixels for
    /// hover-expand `progress` in `0.0..=1.0` (`2 epx` panning indicator -> `12 epx` interactive
    /// track with `6 epx` rounded thumb).
    pub fn expand_metrics(progress: f32) -> (Pixels, Pixels, Pixels) {
        let t = if progress.is_finite() {
            progress.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let track_width = SCROLLBAR_INDICATOR_WIDTH
            + (SCROLLBAR_TRACK_EXPANDED_WIDTH - SCROLLBAR_INDICATOR_WIDTH) * t;
        let thumb_width = SCROLLBAR_INDICATOR_WIDTH
            + (SCROLLBAR_THUMB_EXPANDED_WIDTH - SCROLLBAR_INDICATOR_WIDTH) * t;
        let thumb_radius = thumb_width * 0.5;
        (px(track_width), px(thumb_width), px(thumb_radius))
    }
}

impl RenderOnce for ScrollBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let reduced_motion = cx.reduce_motion() || theme.motion.reduced_motion;
        let thumb_rest = resolve_color_role(ColorRole::ControlStrongFillDefault, &theme)
            .opacity(0.45);
        let thumb_hover = resolve_color_role(ColorRole::TextFillSecondary, &theme);
        let thumb_active = resolve_color_role(ColorRole::TextFillPrimary, &theme);
        let track_hover_bg =
            resolve_color_role(ColorRole::AcrylicBackgroundFillDefaultFallback, &theme)
                .opacity(0.85);
        let track_border = resolve_color_role(ColorRole::SurfaceStrokeDefault, &theme);

        let placement = self.placement.unwrap_or(match theme.layout.direction {
            Direction::Ltr => ScrollbarPlacement::BottomRight,
            Direction::Rtl => ScrollbarPlacement::BottomLeft,
        });
        let axis = self.axis;
        let bar_id = self
            .id
            .clone()
            .unwrap_or(ElementId::CodeLocation(*self.caller));

        let hover_state =
            window.use_keyed_state((bar_id.clone(), "winui-scrollbar-hover"), cx, |_, _| {
                ScrollBarHoverState::default()
            });
        let is_expanded = {
            let st = hover_state.read(cx);
            st.hovered || st.dragging
        };
        let expand_spec = MotionSpec::resolve(
            MotionDuration::Fast,
            EasingCurve::FastOutSlowIn,
            reduced_motion,
        );
        let expand = animate_with_status(
            (bar_id.clone(), "winui-scrollbar-expand"),
            if is_expanded { 1.0 } else { 0.0 },
            expand_spec,
            window,
            cx,
        );
        let t = expand.value.clamp(0.0, 1.0);
        let (track_w, thumb_w, thumb_r) = Self::expand_metrics(t);
        let thumb_inset = px(1.0 + 2.0 * t);
        let track_bg = track_hover_bg.opacity(t);
        let track_bd = track_border.opacity(t);

        let mut bar = (self.build_base)()
            .axis(axis)
            .placement(placement)
            .styles(move |s| {
                s.track(|tr| tr.bg(track_bg).border_color(track_bd).width(track_w))
                    .track_hover(|tr| {
                        tr.bg(track_bg)
                            .border_color(track_bd)
                            .width(track_w.max(px(SCROLLBAR_TRACK_EXPANDED_WIDTH)))
                    })
                    .track_active(|tr| {
                        tr.bg(track_hover_bg)
                            .border_color(track_border)
                            .width(px(SCROLLBAR_TRACK_EXPANDED_WIDTH))
                    })
                    .thumb(|th| {
                        th.bg(if t > 0.5 { thumb_hover } else { thumb_rest })
                            .width(thumb_w)
                            .inset(thumb_inset)
                            .radius(thumb_r)
                            .min_length(px(32.0))
                    })
                    .thumb_hover(|th| {
                        th.bg(thumb_hover)
                            .width(thumb_w)
                            .inset(thumb_inset)
                            .radius(thumb_r)
                            .min_length(px(32.0))
                    })
                    .thumb_active(|th| {
                        th.bg(thumb_active)
                            .width(px(SCROLLBAR_THUMB_EXPANDED_WIDTH))
                            .inset(px(3.0))
                            .radius(px(3.0))
                            .min_length(px(32.0))
                    })
            });

        if let Some(id) = self.id {
            bar = bar.id(id);
        }
        let effective_mode = if is_expanded {
            ScrollbarMode::Always
        } else {
            self.mode.unwrap_or(ScrollbarMode::Scrolling)
        };
        bar = bar.mode(effective_mode);

        // Non-occluding pointer observer over the 12 epx edge strip driving the smooth 167 ms
        // WinUI 3 hover-expand transition (2 epx indicator -> 12 epx interactive track).
        let observer = canvas(
            |bounds, _, _| bounds,
            move |bounds, _, window, _| {
                let hotzone = px(SCROLLBAR_TRACK_EXPANDED_WIDTH);
                let st_move = hover_state.clone();
                window.on_mouse_event(move |event: &MouseMoveEvent, _, window, cx| {
                    let over =
                        point_in_scrollbar_strip(event.position, bounds, axis, placement, hotzone);
                    let changed = st_move.update(cx, |st, _| {
                        if st.hovered != over {
                            st.hovered = over;
                            true
                        } else {
                            false
                        }
                    });
                    if changed {
                        window.refresh();
                    }
                });
                let st_down = hover_state.clone();
                window.on_mouse_event(move |event: &MouseDownEvent, _, window, cx| {
                    if event.button == MouseButton::Left
                        && point_in_scrollbar_strip(
                            event.position,
                            bounds,
                            axis,
                            placement,
                            hotzone,
                        )
                    {
                        let changed = st_down.update(cx, |st, _| {
                            if !st.dragging {
                                st.dragging = true;
                                true
                            } else {
                                false
                            }
                        });
                        if changed {
                            window.refresh();
                        }
                    }
                });
                let st_up = hover_state.clone();
                window.on_mouse_event(move |event: &MouseUpEvent, _, window, cx| {
                    if event.button == MouseButton::Left {
                        let changed = st_up.update(cx, |st, _| {
                            if st.dragging {
                                st.dragging = false;
                                true
                            } else {
                                false
                            }
                        });
                        if changed {
                            window.refresh();
                        }
                    }
                });
            },
        )
        .absolute()
        .inset_0();

        div()
            .absolute()
            .inset_0()
            .child(bar)
            .child(observer)
            .into_any_element()
    }
}

/// WinUI 3 scrollable viewport container pairing a GPUI scroll region with a WinUI 3 [`ScrollBar`].
#[derive(IntoElement)]
pub struct ScrollViewer {
    id: ElementId,
    style: StyleRefinement,
    axis: ScrollbarAxis,
    mode: Option<ScrollbarMode>,
    scroll_handle: Option<ScrollHandle>,
    isolated: bool,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    children: Vec<AnyElement>,
}

impl ScrollViewer {
    /// Creates a vertical [`ScrollViewer`] with a stable [`ElementId`].
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            axis: ScrollbarAxis::Vertical,
            mode: None,
            scroll_handle: None,
            isolated: false,
            accessibility_label: None,
            accessibility_id: None,
            children: Vec::new(),
        }
    }

    /// Selects the scrollable axis (`Vertical`, `Horizontal`, or `Both`).
    pub fn axis(mut self, axis: ScrollbarAxis) -> Self {
        self.axis = axis;
        self
    }

    /// Overrides the [`ScrollbarMode`] (`Scrolling`, `Hover`, or `Always`).
    pub fn mode(mut self, mode: ScrollbarMode) -> Self {
        self.mode = Some(mode);
        self
    }

    /// Binds a caller-owned [`ScrollHandle`] instead of allocating an internal keyed handle.
    pub fn scroll_handle(mut self, handle: &ScrollHandle) -> Self {
        self.scroll_handle = Some(handle.clone());
        self
    }

    /// Prevents wheel events from bubbling through to parent scroll containers (`occlude`).
    pub fn isolated(mut self, isolated: bool) -> Self {
        self.isolated = isolated;
        self
    }

    /// Sets the accessible region label exposed to Windows UIA / AccessKit.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` on the scroll viewport.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }
}

impl Styled for ScrollViewer {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for ScrollViewer {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ScrollViewer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let handle = self.scroll_handle.unwrap_or_else(|| {
            window
                .use_keyed_state((self.id.clone(), "winui-scroll-handle"), cx, |_, _| {
                    Rc::new(ScrollHandle::new())
                })
                .read(cx)
                .as_ref()
                .clone()
        });

        let mut viewport = div()
            .id(self.id.clone())
            .size_full()
            .min_w_0()
            .min_h_0()
            .track_scroll(&handle);

        viewport = match self.axis {
            ScrollbarAxis::Vertical => viewport.overflow_y_scroll(),
            ScrollbarAxis::Horizontal => viewport.overflow_x_scroll(),
            ScrollbarAxis::Both => viewport.overflow_scroll(),
        };

        if self.isolated {
            viewport = viewport.occlude();
        }
        if let Some(label) = self.accessibility_label {
            viewport = viewport.role(Role::Region).aria_label(label);
        }
        if let Some(a11y_id) = self.accessibility_id {
            viewport = viewport.accessibility_id(a11y_id);
        }

        let mut bar = ScrollBar::new(&handle)
            .id((self.id, "scrollbar"))
            .axis(self.axis);
        if let Some(mode) = self.mode {
            bar = bar.mode(mode);
        }

        div()
            .relative()
            .min_w_0()
            .min_h_0()
            .overflow_hidden()
            .refine_style(&self.style)
            .child(viewport.children(self.children))
            .child(bar)
    }
}
