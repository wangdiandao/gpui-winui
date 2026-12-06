use std::{
    panic::Location,
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{
    AnyElement, App, Bounds, ElementId, InteractiveElement, IntoElement, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, Point, RenderOnce, Role,
    ScrollEvent, ScrollHandle, SharedString, StatefulInteractiveElement, StyleRefinement, Styled,
    Window, canvas, div, point, px, size,
};
use gpui_base::{Scrollbar as BaseScrollbar, StyledExt as _};
use gpui_winui_foundation::{
    ColorRole, Direction, EasingCurve, MotionDuration, MotionSpec, animate_with_status,
    current_winui_theme, resolve_color_role,
};

pub use gpui_base::{ScrollbarAxis, ScrollbarHandle, ScrollbarMode, ScrollbarPlacement};

/// Resting WinUI 3 panning indicator width (`2 epx`).
const SCROLLBAR_INDICATOR_WIDTH: f32 = 2.0;
/// Expanded WinUI 3 interactive track width (`12 epx`, `ScrollBarSize`).
const SCROLLBAR_TRACK_EXPANDED_WIDTH: f32 = 12.0;
/// Expanded WinUI 3 interactive thumb width (`6 epx`, `ScrollBarThumbStrokeThickness`).
const SCROLLBAR_THUMB_EXPANDED_WIDTH: f32 = 6.0;
/// WinUI 3 `ScrollBarContractDelay` (`00:00:02`) before auto-hiding back to `0.0` opacity.
const SCROLLBAR_IDLE_HIDE_DELAY: Duration = Duration::from_secs(2);

#[derive(Default)]
struct ScrollBarHoverState {
    hovered: bool,
    dragging: bool,
    initialized: bool,
    last_offset: Point<Pixels>,
    last_scroll_at: Option<Instant>,
    idle_timer_scheduled: bool,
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

/// WinUI 3 auto-hiding panning indicator (`ScrollBar_themeresources.xaml`) that fades to `0.0`
/// opacity at rest in [`ScrollbarMode::Scrolling`], reveals smoothly on scroll or pointer hover,
/// and expands (`167 ms`, instant under `reduced_motion`) into a `12 epx` interactive track with
/// a rounded `6 epx` thumb.
#[derive(IntoElement)]
pub struct ScrollBar {
    id: Option<ElementId>,
    caller: &'static Location<'static>,
    axis: ScrollbarAxis,
    mode: Option<ScrollbarMode>,
    placement: Option<ScrollbarPlacement>,
    build_base: Box<dyn FnOnce() -> BaseScrollbar>,
    read_offset: Rc<dyn Fn() -> Point<Pixels>>,
}

impl ScrollBar {
    /// Creates a dual-axis WinUI 3 [`ScrollBar`] attached to `handle`.
    #[track_caller]
    pub fn new<H: ScrollbarHandle + Clone>(handle: &H) -> Self {
        let handle_for_base = handle.clone();
        let handle_for_offset = handle.clone();
        let caller = Location::caller();
        Self {
            id: None,
            caller,
            axis: ScrollbarAxis::Both,
            mode: None,
            placement: None,
            build_base: Box::new(move || BaseScrollbar::new(&handle_for_base)),
            read_offset: Rc::new(move || handle_for_offset.offset()),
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

    /// Resolves the target scrollbar opacity (`0.0` or `1.0`) for `mode` given current pointer
    /// hover, drag, and active-scroll state.
    ///
    /// In [`ScrollbarMode::Scrolling`] (the WinUI 3 default), an idle scrollbar fades completely
    /// to `0.0` opacity at rest (no permanent hairline).
    #[must_use]
    pub const fn resting_opacity(
        mode: ScrollbarMode,
        hovered: bool,
        dragging: bool,
        scrolling: bool,
    ) -> f32 {
        match mode {
            ScrollbarMode::Always => 1.0,
            ScrollbarMode::Hover => {
                if hovered || dragging {
                    1.0
                } else {
                    0.0
                }
            }
            ScrollbarMode::Scrolling => {
                if hovered || dragging || scrolling {
                    1.0
                } else {
                    0.0
                }
            }
        }
    }
}

impl RenderOnce for ScrollBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let reduced_motion = cx.reduce_motion() || theme.motion.reduced_motion;
        let thumb_rest = resolve_color_role(ColorRole::ControlStrongFillDefault, &theme);
        let thumb_hover = resolve_color_role(ColorRole::TextFillSecondary, &theme);
        let thumb_active = resolve_color_role(ColorRole::TextFillPrimary, &theme);
        let track_hover_bg =
            resolve_color_role(ColorRole::AcrylicInAppFillDefaultFallback, &theme).opacity(0.85);
        let track_border = resolve_color_role(ColorRole::SurfaceStrokeDefault, &theme);

        let placement = self.placement.unwrap_or(match theme.layout.direction {
            Direction::Ltr => ScrollbarPlacement::BottomRight,
            Direction::Rtl => ScrollbarPlacement::BottomLeft,
        });
        let axis = self.axis;
        let requested_mode = self.mode.unwrap_or(ScrollbarMode::Scrolling);
        let bar_id = self
            .id
            .clone()
            .unwrap_or(ElementId::CodeLocation(*self.caller));

        let hover_state =
            window.use_keyed_state((bar_id.clone(), "winui-scrollbar-hover"), cx, |_, _| {
                ScrollBarHoverState::default()
            });

        let now = cx.background_executor().now();
        let current_offset = (self.read_offset)();
        let (is_hovered, is_dragging, is_scrolling, schedule_delay) =
            hover_state.update(cx, |st, _| {
                if !st.initialized {
                    st.initialized = true;
                    st.last_offset = current_offset;
                } else if st.last_offset != current_offset {
                    st.last_offset = current_offset;
                    st.last_scroll_at = Some(now);
                }

                let mut remaining = None;
                let scrolling = if let Some(last) = st.last_scroll_at {
                    let elapsed = now.saturating_duration_since(last);
                    if elapsed < SCROLLBAR_IDLE_HIDE_DELAY {
                        if !st.hovered && !st.dragging && !st.idle_timer_scheduled {
                            st.idle_timer_scheduled = true;
                            remaining = Some(SCROLLBAR_IDLE_HIDE_DELAY - elapsed);
                        }
                        true
                    } else {
                        st.last_scroll_at = None;
                        false
                    }
                } else {
                    false
                };

                (st.hovered, st.dragging, scrolling, remaining)
            });

        if let Some(delay) = schedule_delay {
            let st_timer = hover_state.clone();
            let current_view = window.current_view();
            window
                .spawn(cx, async move |cx| {
                    cx.background_executor().timer(delay).await;
                    let _ = cx.update(|_, cx| {
                        st_timer.update(cx, |st, _| {
                            st.idle_timer_scheduled = false;
                        });
                        cx.notify(current_view);
                    });
                })
                .detach();
        }

        let is_expanded = is_hovered || is_dragging;
        let target_visibility =
            Self::resting_opacity(requested_mode, is_hovered, is_dragging, is_scrolling);

        let visibility_spec = MotionSpec::resolve(
            MotionDuration::Faster,
            EasingCurve::FastOutSlowIn,
            reduced_motion,
        );
        let visibility = animate_with_status(
            (bar_id.clone(), "winui-scrollbar-visibility"),
            target_visibility,
            visibility_spec,
            window,
            cx,
        );
        let visibility_opacity = visibility.value.clamp(0.0, 1.0);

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
        let track_bg = track_hover_bg.opacity(t * visibility_opacity);
        let track_bd = track_border.opacity(t * visibility_opacity);
        let thumb_idle_bg = (if t > 0.5 { thumb_hover } else { thumb_rest })
            .opacity(visibility_opacity * if t > 0.5 { 1.0 } else { 0.65 });
        let thumb_hover_bg = thumb_hover.opacity(visibility_opacity);
        let thumb_active_bg = thumb_active.opacity(visibility_opacity);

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
                        tr.bg(track_hover_bg.opacity(visibility_opacity))
                            .border_color(track_border.opacity(visibility_opacity))
                            .width(px(SCROLLBAR_TRACK_EXPANDED_WIDTH))
                    })
                    .thumb(|th| {
                        th.bg(thumb_idle_bg)
                            .width(thumb_w)
                            .inset(thumb_inset)
                            .radius(thumb_r)
                            .min_length(px(30.0))
                    })
                    .thumb_hover(|th| {
                        th.bg(thumb_hover_bg)
                            .width(thumb_w)
                            .inset(thumb_inset)
                            .radius(thumb_r)
                            .min_length(px(30.0))
                    })
                    .thumb_active(|th| {
                        th.bg(thumb_active_bg)
                            .width(px(SCROLLBAR_THUMB_EXPANDED_WIDTH))
                            .inset(px(3.0))
                            .radius(px(3.0))
                            .min_length(px(30.0))
                    })
            });

        if let Some(id) = self.id {
            bar = bar.id(id);
        }
        let effective_mode = if visibility_opacity > 0.0 || is_expanded || is_scrolling {
            ScrollbarMode::Always
        } else {
            requested_mode
        };
        bar = bar.mode(effective_mode);

        // Non-occluding pointer & scroll observer over the viewport driving WinUI 3's auto-hide
        // visibility fade (83 ms) and hover-expand transition (167 ms: 2 epx -> 12 epx track).
        let observer = canvas(
            |bounds, _, _| bounds,
            move |bounds, _, window, _| {
                let hotzone = px(SCROLLBAR_TRACK_EXPANDED_WIDTH);
                let st_scroll = hover_state.clone();
                window.on_mouse_event(move |event: &ScrollEvent, _, window, cx| {
                    if bounds.contains(&event.position) {
                        let now = cx.background_executor().now();
                        st_scroll.update(cx, |st, _| {
                            st.last_scroll_at = Some(now);
                        });
                        window.refresh();
                    }
                });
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
