use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, InteractiveElement, IntoElement, KeyDownEvent, ParentElement,
    Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement, StyleRefinement, Styled,
    Window, div, px,
};
use gpui_base::{StyledExt as _, TestSupportExt as _};
use gpui_winui_foundation::{
    ColorRole, Direction, EasingCurve, ElevationLevel, MaterialSurface, MotionDuration, MotionSpec,
    Scrim, animate_with_status, current_winui_theme, elevation_shadows, resolve_color_role,
};

/// Layout behavior of the secondary pane inside a WinUI 3 [`SplitView`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SplitViewDisplayMode {
    /// Pane pushes content aside when open and hides completely when closed.
    #[default]
    Inline,
    /// Pane slides over content with a dismissible Smoke scrim when open and hides when closed.
    Overlay,
    /// Pane remains visible at `compact_pane_length` when closed and pushes content when open.
    CompactInline,
    /// Pane remains visible at `compact_pane_length` when closed and overlays content when open.
    CompactOverlay,
}

/// Logical placement of the [`SplitView`] pane (`Start` mirrors to right in RTL, `End` to left).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SplitViewPanePlacement {
    /// Inline-start edge (left in LTR, right in RTL; default).
    #[default]
    Start,
    /// Inline-end edge (right in LTR, left in RTL).
    End,
}

type DismissHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// WinUI 3 two-pane container (`Pane` + `Content`) supporting `Inline`, `Overlay`,
/// `CompactInline`, and `CompactOverlay` display modes and logical `Start`/`End` placement.
#[derive(IntoElement)]
pub struct SplitView {
    id: ElementId,
    style: StyleRefinement,
    display_mode: SplitViewDisplayMode,
    pane_placement: SplitViewPanePlacement,
    open: bool,
    open_pane_length: Pixels,
    compact_pane_length: Pixels,
    pane: Option<AnyElement>,
    content: Option<AnyElement>,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    on_dismiss: Option<DismissHandler>,
}

impl SplitView {
    /// Creates a [`SplitView`] with a stable [`ElementId`].
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            display_mode: SplitViewDisplayMode::Inline,
            pane_placement: SplitViewPanePlacement::Start,
            open: true,
            open_pane_length: px(240.0),
            compact_pane_length: px(48.0),
            pane: None,
            content: None,
            accessibility_label: None,
            accessibility_id: None,
            on_dismiss: None,
        }
    }

    /// Sets the [`SplitViewDisplayMode`] (`Inline`, `Overlay`, `CompactInline`, `CompactOverlay`).
    pub fn display_mode(mut self, mode: SplitViewDisplayMode) -> Self {
        self.display_mode = mode;
        self
    }

    /// Sets the logical [`SplitViewPanePlacement`] (`Start` or `End`).
    pub fn pane_placement(mut self, placement: SplitViewPanePlacement) -> Self {
        self.pane_placement = placement;
        self
    }

    /// Sets whether the pane is currently expanded (`true`) or collapsed (`false`).
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Sets the pane width when expanded (defaults to `240 epx`).
    pub fn open_pane_length(mut self, width: impl Into<Pixels>) -> Self {
        self.open_pane_length = width.into();
        self
    }

    /// Sets the pane width when closed in compact modes (defaults to `48 epx`).
    pub fn compact_pane_length(mut self, width: impl Into<Pixels>) -> Self {
        self.compact_pane_length = width.into();
        self
    }

    /// Sets the pane slot element.
    pub fn pane(mut self, pane: impl IntoElement) -> Self {
        self.pane = Some(pane.into_any_element());
        self
    }

    /// Sets the main content slot element.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// Sets the accessible region label exposed to Windows UIA / AccessKit.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` on the split view root.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Callback invoked when the user clicks the Smoke scrim behind an open overlay pane.
    pub fn on_dismiss(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_dismiss = Some(Rc::new(handler));
        self
    }
}

impl Styled for SplitView {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for SplitView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let reduced_motion = cx.reduce_motion() || theme.motion.reduced_motion;
        let pane_bg = resolve_color_role(ColorRole::LayerFillDefault, &theme);
        let divider = resolve_color_role(ColorRole::DividerStrokeDefault, &theme);
        let fg = resolve_color_role(ColorRole::TextFillPrimary, &theme);

        let is_rtl = theme.layout.direction == Direction::Rtl;
        let pane_on_physical_left = match (self.pane_placement, is_rtl) {
            (SplitViewPanePlacement::Start, false) | (SplitViewPanePlacement::End, true) => true,
            (SplitViewPanePlacement::Start, true) | (SplitViewPanePlacement::End, false) => false,
        };

        let is_overlay_mode = matches!(
            self.display_mode,
            SplitViewDisplayMode::Overlay | SplitViewDisplayMode::CompactOverlay
        );
        let is_compact_mode = matches!(
            self.display_mode,
            SplitViewDisplayMode::CompactInline | SplitViewDisplayMode::CompactOverlay
        );

        let pane_spec = MotionSpec::resolve(
            MotionDuration::Normal,
            EasingCurve::FastOutSlowIn,
            reduced_motion,
        );

        let mut root = div()
            .id(self.id.clone())
            .test_support()
            .relative()
            .overflow_hidden()
            .w_full()
            .flex()
            .flex_row()
            .text_color(fg);

        if let Some(label) = self.accessibility_label {
            root = root.role(Role::Region).aria_label(label);
        }
        if let Some(a11y_id) = self.accessibility_id {
            root = root.accessibility_id(a11y_id);
        }

        let content_host = div().flex_1().min_w_0().h_full().children(self.content);

        if !is_overlay_mode {
            // Inline or CompactInline: smoothly animate pane width over 250 ms (instant under reduced motion).
            let target_width = if self.open {
                f32::from(self.open_pane_length)
            } else if is_compact_mode {
                f32::from(self.compact_pane_length)
            } else {
                0.0
            };
            let animated_width = animate_with_status(
                (self.id.clone(), "winui-split-pane-width"),
                target_width,
                pane_spec,
                window,
                cx,
            );

            let pane_host = (animated_width.value > 0.5).then(|| {
                let mut pane = div()
                    .id((self.id.clone(), "pane"))
                    .test_support()
                    .w(px(animated_width.value))
                    .h_full()
                    .flex_shrink_0()
                    .overflow_hidden()
                    .bg(pane_bg)
                    .border_color(divider)
                    .children(self.pane);
                pane = if pane_on_physical_left {
                    pane.border_r_1()
                } else {
                    pane.border_l_1()
                };
                pane
            });

            root = if pane_on_physical_left {
                root.children(pane_host).child(content_host)
            } else {
                root.child(content_host).children(pane_host)
            };
            return root.refine_style(&self.style);
        }

        // Overlay or CompactOverlay: smoothly animate slide/width + Smoke scrim fade over 250 ms.
        let open_progress = animate_with_status(
            (self.id.clone(), "winui-split-overlay-progress"),
            if self.open { 1.0 } else { 0.0 },
            pane_spec,
            window,
            cx,
        );
        let t = open_progress.value.clamp(0.0, 1.0);
        let overlay_active = self.open || open_progress.is_running() || t > 0.001;

        if overlay_active {
            // Reserve compact rail space if CompactOverlay so content doesn't jump underneath.
            let spacer = is_compact_mode.then(|| div().w(self.compact_pane_length).flex_shrink_0());
            root = if pane_on_physical_left {
                root.children(spacer).child(content_host)
            } else {
                root.child(content_host).children(spacer)
            };

            let mut scrim = Scrim::new((self.id.clone(), "scrim")).opacity(t);
            let on_dismiss_escape = self.on_dismiss.clone();
            if self.open
                && let Some(on_dismiss) = self.on_dismiss
            {
                scrim = scrim.on_click(move |window, cx| on_dismiss(window, cx));
            }
            root = root.child(scrim);

            let (floating_width, slide_offset) = if is_compact_mode {
                let compact = f32::from(self.compact_pane_length);
                let open_len = f32::from(self.open_pane_length);
                (px(compact + (open_len - compact) * t), px(0.0))
            } else {
                (self.open_pane_length, self.open_pane_length * (1.0 - t))
            };

            let mut floating_pane = MaterialSurface::in_app_acrylic(
                div()
                    .id((self.id.clone(), "pane"))
                    .test_support()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .w(floating_width)
                    .overflow_hidden(),
                &theme,
                window,
            )
            .rounded(px(0.0))
            .border_0()
            .border_color(divider)
            .shadow(elevation_shadows(ElevationLevel::Flyout, theme.mode()))
            .children(self.pane);

            if self.open {
                floating_pane = floating_pane.occlude();
                if let Some(on_dismiss) = on_dismiss_escape {
                    floating_pane =
                        floating_pane.on_key_down(move |event: &KeyDownEvent, window, cx| {
                            if event.keystroke.key.as_str() == "escape" {
                                cx.stop_propagation();
                                on_dismiss(window, cx);
                            }
                        });
                }
            }

            floating_pane = if pane_on_physical_left {
                floating_pane.left(-slide_offset).border_r_1()
            } else {
                floating_pane.right(-slide_offset).border_l_1()
            };
            root = root.child(floating_pane);
        } else if is_compact_mode {
            let mut rail = div()
                .id((self.id.clone(), "pane"))
                .test_support()
                .w(self.compact_pane_length)
                .h_full()
                .flex_shrink_0()
                .overflow_hidden()
                .bg(pane_bg)
                .border_color(divider)
                .children(self.pane);
            rail = if pane_on_physical_left {
                rail.border_r_1()
            } else {
                rail.border_l_1()
            };
            root = if pane_on_physical_left {
                root.child(rail).child(content_host)
            } else {
                root.child(content_host).child(rail)
            };
        } else {
            root = root.child(content_host);
        }

        root.refine_style(&self.style)
    }
}
