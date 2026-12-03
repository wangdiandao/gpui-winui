use std::rc::Rc;

use gpui::{
    AnyElement, App, AvailableSpace, Bounds, Element, ElementId, GlobalElementId,
    InspectorElementId, IntoElement, LayoutId, Pixels, Refineable as _, RenderOnce, Role,
    SharedString, Style, StyleRefinement, Styled, Window, accesskit, point, px, size,
};
use gpui_winui_foundation::{Direction, current_winui_theme};

use crate::layout::{
    common::{TrackSpec, resolve_tracks_1d},
    grid::GridLength,
};

/// Default minimum width (`641 epx`) for entering [`TwoPaneViewMode::Wide`] (matches WinUI 3).
pub const DEFAULT_MIN_WIDE_MODE_WIDTH: Pixels = px(641.0);
/// Default minimum height (`641 epx`) for entering [`TwoPaneViewMode::Tall`] (matches WinUI 3).
pub const DEFAULT_MIN_TALL_MODE_HEIGHT: Pixels = px(641.0);

/// Active layout mode resolved by [`TwoPaneView`] from its bounds and configuration.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TwoPaneViewMode {
    /// Only the prioritized pane (`Pane1` or `Pane2`) is visible.
    #[default]
    SinglePane,
    /// Both panes are shown side-by-side horizontally.
    Wide,
    /// Both panes are shown stacked vertically.
    Tall,
}

/// Pane arrangement when [`TwoPaneView`] enters [`TwoPaneViewMode::Wide`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TwoPaneViewWideModeConfiguration {
    /// Show only the prioritized pane even when wide.
    SinglePane,
    /// Show `Pane1` on the logical start side and `Pane2` on the logical end side (default).
    #[default]
    LeftRight,
    /// Show `Pane2` on the logical start side and `Pane1` on the logical end side.
    RightLeft,
}

/// Pane arrangement when [`TwoPaneView`] enters [`TwoPaneViewMode::Tall`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TwoPaneViewTallModeConfiguration {
    /// Show only the prioritized pane even when tall.
    SinglePane,
    /// Show `Pane1` above `Pane2` (default).
    #[default]
    TopBottom,
    /// Show `Pane2` above `Pane1`.
    BottomTop,
}

/// Which pane remains visible when [`TwoPaneView`] resolves to [`TwoPaneViewMode::SinglePane`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TwoPaneViewPriority {
    /// Prioritize `Pane1` in single-pane mode (default).
    #[default]
    Pane1,
    /// Prioritize `Pane2` in single-pane mode.
    Pane2,
}

type ModeChangedHandler = Rc<dyn Fn(TwoPaneViewMode, &mut Window, &mut App)>;

/// WinUI 3 adaptive dual-pane layout (`Pane1` + `Pane2`) switching cleanly between
/// [`TwoPaneViewMode::SinglePane`], [`TwoPaneViewMode::Wide`], and [`TwoPaneViewMode::Tall`]
/// based on its available bounds, breakpoint thresholds (`641 epx` default), and pane lengths.
#[derive(IntoElement)]
pub struct TwoPaneView {
    id: ElementId,
    style: StyleRefinement,
    pane1: Option<AnyElement>,
    pane2: Option<AnyElement>,
    pane1_length: GridLength,
    pane2_length: GridLength,
    min_wide_mode_width: Pixels,
    min_tall_mode_height: Pixels,
    wide_mode_configuration: TwoPaneViewWideModeConfiguration,
    tall_mode_configuration: TwoPaneViewTallModeConfiguration,
    pane_priority: TwoPaneViewPriority,
    spacing: Pixels,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    on_mode_changed: Option<ModeChangedHandler>,
}

impl TwoPaneView {
    /// Creates a [`TwoPaneView`] with WinUI 3 default thresholds (`641 epx`), `Pane1Length = Auto`,
    /// `Pane2Length = 1*`, `LeftRight` wide config, `TopBottom` tall config, and `Pane1` priority.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            pane1: None,
            pane2: None,
            pane1_length: GridLength::Auto,
            pane2_length: GridLength::Star(1.0),
            min_wide_mode_width: DEFAULT_MIN_WIDE_MODE_WIDTH,
            min_tall_mode_height: DEFAULT_MIN_TALL_MODE_HEIGHT,
            wide_mode_configuration: TwoPaneViewWideModeConfiguration::LeftRight,
            tall_mode_configuration: TwoPaneViewTallModeConfiguration::TopBottom,
            pane_priority: TwoPaneViewPriority::Pane1,
            spacing: px(0.0),
            accessibility_label: None,
            accessibility_id: None,
            on_mode_changed: None,
        }
    }

    /// Sets the content of `Pane1`.
    pub fn pane1(mut self, pane: impl IntoElement) -> Self {
        self.pane1 = Some(pane.into_any_element());
        self
    }

    /// Sets the content of `Pane2`.
    pub fn pane2(mut self, pane: impl IntoElement) -> Self {
        self.pane2 = Some(pane.into_any_element());
        self
    }

    /// Sets the [`GridLength`] of `Pane1` along the split axis (defaults to `GridLength::Auto`).
    pub fn pane1_length(mut self, length: GridLength) -> Self {
        self.pane1_length = length;
        self
    }

    /// Sets the [`GridLength`] of `Pane2` along the split axis (defaults to `GridLength::Star(1.0)`).
    pub fn pane2_length(mut self, length: GridLength) -> Self {
        self.pane2_length = length;
        self
    }

    /// Sets the minimum width threshold for [`TwoPaneViewMode::Wide`] (defaults to `641 epx`).
    pub fn min_wide_mode_width(mut self, width: impl Into<Pixels>) -> Self {
        self.min_wide_mode_width = width.into().max(px(0.0));
        self
    }

    /// Sets the minimum height threshold for [`TwoPaneViewMode::Tall`] (defaults to `641 epx`).
    pub fn min_tall_mode_height(mut self, height: impl Into<Pixels>) -> Self {
        self.min_tall_mode_height = height.into().max(px(0.0));
        self
    }

    /// Configures pane placement in wide mode (`SinglePane`, `LeftRight`, `RightLeft`).
    pub fn wide_mode_configuration(mut self, config: TwoPaneViewWideModeConfiguration) -> Self {
        self.wide_mode_configuration = config;
        self
    }

    /// Configures pane placement in tall mode (`SinglePane`, `TopBottom`, `BottomTop`).
    pub fn tall_mode_configuration(mut self, config: TwoPaneViewTallModeConfiguration) -> Self {
        self.tall_mode_configuration = config;
        self
    }

    /// Configures which pane is shown when in [`TwoPaneViewMode::SinglePane`].
    pub fn pane_priority(mut self, priority: TwoPaneViewPriority) -> Self {
        self.pane_priority = priority;
        self
    }

    /// Sets optional gap spacing between panes in `Wide` or `Tall` modes (defaults to `0 epx`).
    pub fn spacing(mut self, spacing: impl Into<Pixels>) -> Self {
        self.spacing = spacing.into().max(px(0.0));
        self
    }

    /// Sets an accessible region label exposed to Windows UIA / AccessKit.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId`.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Callback invoked whenever the resolved [`TwoPaneViewMode`] changes.
    pub fn on_mode_changed(
        mut self,
        handler: impl Fn(TwoPaneViewMode, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_mode_changed = Some(Rc::new(handler));
        self
    }

    /// Pure WinUI 3 mode resolver for a given container size and configuration.
    pub fn resolve_mode(
        width: Pixels,
        height: Pixels,
        min_wide_mode_width: Pixels,
        min_tall_mode_height: Pixels,
        wide_config: TwoPaneViewWideModeConfiguration,
        tall_config: TwoPaneViewTallModeConfiguration,
    ) -> TwoPaneViewMode {
        let can_wide = width >= min_wide_mode_width
            && wide_config != TwoPaneViewWideModeConfiguration::SinglePane;
        let can_tall = height >= min_tall_mode_height
            && tall_config != TwoPaneViewTallModeConfiguration::SinglePane;

        match (can_wide, can_tall) {
            (true, true) => {
                if width >= height {
                    TwoPaneViewMode::Wide
                } else {
                    TwoPaneViewMode::Tall
                }
            }
            (true, false) => TwoPaneViewMode::Wide,
            (false, true) => TwoPaneViewMode::Tall,
            (false, false) => TwoPaneViewMode::SinglePane,
        }
    }
}

impl Styled for TwoPaneView {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for TwoPaneView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let is_rtl = theme.layout.direction == Direction::Rtl;

        TwoPaneViewElement {
            id: self.id,
            style: self.style,
            pane1: self.pane1,
            pane2: self.pane2,
            pane1_length: self.pane1_length,
            pane2_length: self.pane2_length,
            min_wide_mode_width: self.min_wide_mode_width,
            min_tall_mode_height: self.min_tall_mode_height,
            wide_mode_configuration: self.wide_mode_configuration,
            tall_mode_configuration: self.tall_mode_configuration,
            pane_priority: self.pane_priority,
            spacing: f32::from(self.spacing).max(0.0),
            is_rtl,
            accessibility_label: self.accessibility_label,
            accessibility_id: self.accessibility_id,
            on_mode_changed: self.on_mode_changed,
        }
    }
}

#[derive(Clone, Copy, Default)]
struct TwoPaneState {
    last_mode: Option<TwoPaneViewMode>,
}

struct TwoPanePrepaint {
    paint_pane1: bool,
    paint_pane2: bool,
}

struct TwoPaneViewElement {
    id: ElementId,
    style: StyleRefinement,
    pane1: Option<AnyElement>,
    pane2: Option<AnyElement>,
    pane1_length: GridLength,
    pane2_length: GridLength,
    min_wide_mode_width: Pixels,
    min_tall_mode_height: Pixels,
    wide_mode_configuration: TwoPaneViewWideModeConfiguration,
    tall_mode_configuration: TwoPaneViewTallModeConfiguration,
    pane_priority: TwoPaneViewPriority,
    spacing: f32,
    is_rtl: bool,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    on_mode_changed: Option<ModeChangedHandler>,
}

impl Element for TwoPaneViewElement {
    type RequestLayoutState = ();
    type PrepaintState = TwoPanePrepaint;

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn a11y_role(&self) -> Option<Role> {
        if self.accessibility_label.is_some() || self.accessibility_id.is_some() {
            Some(Role::Region)
        } else {
            None
        }
    }

    fn write_a11y_info(&self, node: &mut accesskit::Node) {
        if let Some(label) = &self.accessibility_label {
            node.set_label(label.as_ref());
        }
        if let Some(a11y_id) = &self.accessibility_id {
            node.set_author_id(a11y_id.as_ref());
        }
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let mut style = Style::default();
        style.size.width = gpui::relative(1.0).into();
        style.size.height = gpui::relative(1.0).into();
        style.refine(&self.style);
        (window.request_layout(style, None, cx), ())
    }

    fn prepaint(
        &mut self,
        global_id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let mode = TwoPaneView::resolve_mode(
            bounds.size.width,
            bounds.size.height,
            self.min_wide_mode_width,
            self.min_tall_mode_height,
            self.wide_mode_configuration,
            self.tall_mode_configuration,
        );

        if let Some(global_id) = global_id {
            let changed = window.with_element_state(global_id, |state: Option<TwoPaneState>, _| {
                let mut state = state.unwrap_or_default();
                let changed = state.last_mode != Some(mode);
                state.last_mode = Some(mode);
                (changed, state)
            });
            if changed && let Some(handler) = self.on_mode_changed.clone() {
                handler(mode, window, cx);
            }
        }

        let avail_w = f32::from(bounds.size.width).max(0.0);
        let avail_h = f32::from(bounds.size.height).max(0.0);

        match mode {
            TwoPaneViewMode::SinglePane => match self.pane_priority {
                TwoPaneViewPriority::Pane1 => {
                    if let Some(pane) = &mut self.pane1 {
                        pane.layout_as_root(
                            size(
                                AvailableSpace::Definite(bounds.size.width),
                                AvailableSpace::Definite(bounds.size.height),
                            ),
                            window,
                            cx,
                        );
                        pane.prepaint_at(bounds.origin, window, cx);
                    }
                    TwoPanePrepaint {
                        paint_pane1: self.pane1.is_some(),
                        paint_pane2: false,
                    }
                }
                TwoPaneViewPriority::Pane2 => {
                    if let Some(pane) = &mut self.pane2 {
                        pane.layout_as_root(
                            size(
                                AvailableSpace::Definite(bounds.size.width),
                                AvailableSpace::Definite(bounds.size.height),
                            ),
                            window,
                            cx,
                        );
                        pane.prepaint_at(bounds.origin, window, cx);
                    }
                    TwoPanePrepaint {
                        paint_pane1: false,
                        paint_pane2: self.pane2.is_some(),
                    }
                }
            },
            TwoPaneViewMode::Wide => {
                let p1_content = if matches!(self.pane1_length, GridLength::Auto) {
                    self.pane1
                        .as_mut()
                        .map(|p| {
                            f32::from(
                                p.layout_as_root(
                                    size(
                                        AvailableSpace::MinContent,
                                        AvailableSpace::Definite(bounds.size.height),
                                    ),
                                    window,
                                    cx,
                                )
                                .width,
                            )
                        })
                        .unwrap_or(0.0)
                } else {
                    0.0
                };
                let p2_content = if matches!(self.pane2_length, GridLength::Auto) {
                    self.pane2
                        .as_mut()
                        .map(|p| {
                            f32::from(
                                p.layout_as_root(
                                    size(
                                        AvailableSpace::MinContent,
                                        AvailableSpace::Definite(bounds.size.height),
                                    ),
                                    window,
                                    cx,
                                )
                                .width,
                            )
                        })
                        .unwrap_or(0.0)
                } else {
                    0.0
                };

                let widths = resolve_tracks_1d(
                    &[
                        TrackSpec {
                            length: self.pane1_length,
                            min: 0.0,
                            max: f32::INFINITY,
                        },
                        TrackSpec {
                            length: self.pane2_length,
                            min: 0.0,
                            max: f32::INFINITY,
                        },
                    ],
                    &[p1_content, p2_content],
                    Some(avail_w),
                    self.spacing,
                );
                let w1 = widths[0];
                let w2 = widths[1];

                let pane1_on_left = matches!(
                    (self.wide_mode_configuration, self.is_rtl),
                    (TwoPaneViewWideModeConfiguration::LeftRight, false)
                        | (TwoPaneViewWideModeConfiguration::RightLeft, true)
                );

                let (x1, x2) = if pane1_on_left {
                    (0.0, w1 + self.spacing)
                } else {
                    (w2 + self.spacing, 0.0)
                };

                if let Some(pane) = &mut self.pane1 {
                    pane.layout_as_root(
                        size(
                            AvailableSpace::Definite(px(w1)),
                            AvailableSpace::Definite(bounds.size.height),
                        ),
                        window,
                        cx,
                    );
                    pane.prepaint_at(bounds.origin + point(px(x1), px(0.0)), window, cx);
                }
                if let Some(pane) = &mut self.pane2 {
                    pane.layout_as_root(
                        size(
                            AvailableSpace::Definite(px(w2)),
                            AvailableSpace::Definite(bounds.size.height),
                        ),
                        window,
                        cx,
                    );
                    pane.prepaint_at(bounds.origin + point(px(x2), px(0.0)), window, cx);
                }
                TwoPanePrepaint {
                    paint_pane1: self.pane1.is_some(),
                    paint_pane2: self.pane2.is_some(),
                }
            }
            TwoPaneViewMode::Tall => {
                let p1_content = if matches!(self.pane1_length, GridLength::Auto) {
                    self.pane1
                        .as_mut()
                        .map(|p| {
                            f32::from(
                                p.layout_as_root(
                                    size(
                                        AvailableSpace::Definite(bounds.size.width),
                                        AvailableSpace::MinContent,
                                    ),
                                    window,
                                    cx,
                                )
                                .height,
                            )
                        })
                        .unwrap_or(0.0)
                } else {
                    0.0
                };
                let p2_content = if matches!(self.pane2_length, GridLength::Auto) {
                    self.pane2
                        .as_mut()
                        .map(|p| {
                            f32::from(
                                p.layout_as_root(
                                    size(
                                        AvailableSpace::Definite(bounds.size.width),
                                        AvailableSpace::MinContent,
                                    ),
                                    window,
                                    cx,
                                )
                                .height,
                            )
                        })
                        .unwrap_or(0.0)
                } else {
                    0.0
                };

                let heights = resolve_tracks_1d(
                    &[
                        TrackSpec {
                            length: self.pane1_length,
                            min: 0.0,
                            max: f32::INFINITY,
                        },
                        TrackSpec {
                            length: self.pane2_length,
                            min: 0.0,
                            max: f32::INFINITY,
                        },
                    ],
                    &[p1_content, p2_content],
                    Some(avail_h),
                    self.spacing,
                );
                let h1 = heights[0];
                let h2 = heights[1];

                let (y1, y2) = match self.tall_mode_configuration {
                    TwoPaneViewTallModeConfiguration::BottomTop => (h2 + self.spacing, 0.0),
                    _ => (0.0, h1 + self.spacing),
                };

                if let Some(pane) = &mut self.pane1 {
                    pane.layout_as_root(
                        size(
                            AvailableSpace::Definite(bounds.size.width),
                            AvailableSpace::Definite(px(h1)),
                        ),
                        window,
                        cx,
                    );
                    pane.prepaint_at(bounds.origin + point(px(0.0), px(y1)), window, cx);
                }
                if let Some(pane) = &mut self.pane2 {
                    pane.layout_as_root(
                        size(
                            AvailableSpace::Definite(bounds.size.width),
                            AvailableSpace::Definite(px(h2)),
                        ),
                        window,
                        cx,
                    );
                    pane.prepaint_at(bounds.origin + point(px(0.0), px(y2)), window, cx);
                }
                TwoPanePrepaint {
                    paint_pane1: self.pane1.is_some(),
                    paint_pane2: self.pane2.is_some(),
                }
            }
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        if prepaint.paint_pane1
            && let Some(pane) = &mut self.pane1
        {
            pane.paint(window, cx);
        }
        if prepaint.paint_pane2
            && let Some(pane) = &mut self.pane2
        {
            pane.paint(window, cx);
        }
    }
}
