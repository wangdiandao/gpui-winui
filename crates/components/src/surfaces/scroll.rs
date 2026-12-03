use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce, Role,
    ScrollHandle, SharedString, StatefulInteractiveElement, StyleRefinement, Styled, Window, div,
    px, transparent_black,
};
use gpui_base::{Scrollbar as BaseScrollbar, StyledExt as _};
use gpui_winui_foundation::{ColorRole, Direction, current_winui_theme, resolve_color_role};

pub use gpui_base::{ScrollbarAxis, ScrollbarHandle, ScrollbarMode, ScrollbarPlacement};

/// WinUI 3 auto-hiding panning indicator (`2 epx` thin bar) that smoothly expands on pointer hover
/// into a `12 epx` interactive track with a rounded `6 epx` thumb.
#[derive(IntoElement)]
pub struct ScrollBar {
    id: Option<ElementId>,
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
        Self {
            id: None,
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
}

impl RenderOnce for ScrollBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let thumb_rest = resolve_color_role(ColorRole::ControlStrongFillDefault, &theme);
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

        let mut bar = (self.build_base)()
            .axis(self.axis)
            .placement(placement)
            .styles(move |s| {
                s.track(|t| t.bg(transparent_black()).width(px(12.0)))
                    .track_hover(|t| {
                        t.bg(track_hover_bg)
                            .border_color(track_border)
                            .width(px(12.0))
                    })
                    .track_active(|t| {
                        t.bg(track_hover_bg)
                            .border_color(track_border)
                            .width(px(12.0))
                    })
                    .thumb(|t| {
                        t.bg(thumb_rest)
                            .width(px(2.0))
                            .inset(px(3.0))
                            .radius(px(1.0))
                            .min_length(px(32.0))
                    })
                    .thumb_hover(|t| {
                        t.bg(thumb_hover)
                            .width(px(6.0))
                            .inset(px(3.0))
                            .radius(px(3.0))
                            .min_length(px(32.0))
                    })
                    .thumb_active(|t| {
                        t.bg(thumb_active)
                            .width(px(6.0))
                            .inset(px(3.0))
                            .radius(px(3.0))
                            .min_length(px(32.0))
                    })
            });

        if let Some(id) = self.id {
            bar = bar.id(id);
        }
        if let Some(mode) = self.mode {
            bar = bar.mode(mode);
        }
        bar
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
