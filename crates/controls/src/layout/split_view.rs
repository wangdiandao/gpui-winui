//! `SplitView`.
//!
//! Port of `DefaultSplitViewStyle` in `controls/dev/SplitView/SplitView_themeresources.xaml`
//! (microsoft-ui-xaml `winui3/release/2.5.4-experimental`). The template places a
//! `PaneRoot` and a `ContentRoot` in a two-column grid; `DisplayModeStates` decide
//! the width the pane takes from the content (`Inline`, `CompactInline`) or whether
//! it overlays the content (`Overlay`, `CompactOverlay`), and their transitions
//! slide the pane in and out. An open overlay pane closes on a click outside it
//! (light dismiss) and on Escape.

use std::{
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{
    AnyElement, App, ElementId, InteractiveElement, IntoElement, KeyDownEvent, MouseButton,
    ParentElement, Refineable as _, RenderOnce, StyleRefinement, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};
use gpui_winui_core::{paint::Chrome, theme, visual_state::duration};
use gpui_winui_theme::{Brush, keys};

use crate::common::{pane_focus::pane_focus, presenter::chrome_layer, style::StyleExt};

/// `SplitViewDisplayMode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SplitViewDisplayMode {
    /// The open pane overlays the content; a closed pane is hidden.
    #[default]
    Overlay,
    /// The open pane takes space from the content; a closed pane is hidden.
    Inline,
    /// The open pane overlays the content; a closed pane stays at its compact width.
    CompactOverlay,
    /// The open pane takes space from the content; a closed pane stays at its compact width.
    CompactInline,
}

impl SplitViewDisplayMode {
    fn compact(self) -> bool {
        matches!(self, Self::CompactOverlay | Self::CompactInline)
    }

    fn overlay(self) -> bool {
        matches!(self, Self::Overlay | Self::CompactOverlay)
    }
}

/// `SplitViewPanePlacement`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SplitViewPanePlacement {
    /// The pane is on the left.
    #[default]
    Left,
    /// The pane is on the right.
    Right,
}

/// `KeySpline="0.0,0.35 0.15,1.0"` of the inline transitions.
const INLINE_SPLINE: (f32, f32, f32, f32) = (0.0, 0.35, 0.15, 1.0);
/// `KeySpline="0.1,0.9 0.2,1.0"` of the overlay transitions.
const OVERLAY_SPLINE: (f32, f32, f32, f32) = (0.1, 0.9, 0.2, 1.0);
/// Overlay transitions to an open state: `KeyTime="0:0:0.35"`.
const OVERLAY_OPEN: Duration = Duration::from_millis(350);
/// Overlay transitions to a closed state: `KeyTime="0:0:0.12"`.
const OVERLAY_CLOSE: Duration = Duration::from_millis(120);

type OpenHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// A WinUI `SplitView`: a pane and a content area.
///
/// # Examples
///
/// ```
/// use gpui_winui_controls::layout::{SplitView, SplitViewDisplayMode};
///
/// fn view(open: bool) -> SplitView {
///     SplitView::new("split")
///         .display_mode(SplitViewDisplayMode::Overlay)
///         .pane_open(open)
///         // Store the requested state here.
///         .on_pane_open_change(|_open, _window, _cx| {})
///         .pane("Pane")
///         .content("Content")
/// }
/// ```
#[derive(IntoElement)]
pub struct SplitView {
    id: ElementId,
    style: StyleRefinement,
    pane: Option<AnyElement>,
    content: Option<AnyElement>,
    open: bool,
    mode: SplitViewDisplayMode,
    placement: SplitViewPanePlacement,
    open_pane_length: Option<f32>,
    compact_pane_length: Option<f32>,
    pane_background: Option<Brush>,
    on_pane_open_change: Option<OpenHandler>,
}

impl SplitView {
    /// A closed `Overlay` split view.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            pane: None,
            content: None,
            open: false,
            mode: SplitViewDisplayMode::Overlay,
            placement: SplitViewPanePlacement::Left,
            open_pane_length: None,
            compact_pane_length: None,
            pane_background: None,
            on_pane_open_change: None,
        }
    }

    /// `Pane`.
    pub fn pane(mut self, pane: impl IntoElement) -> Self {
        self.pane = Some(pane.into_any_element());
        self
    }

    /// `Content`.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// `IsPaneOpen`.
    pub fn pane_open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// `DisplayMode`.
    pub fn display_mode(mut self, mode: SplitViewDisplayMode) -> Self {
        self.mode = mode;
        self
    }

    /// `PanePlacement`.
    pub fn pane_placement(mut self, placement: SplitViewPanePlacement) -> Self {
        self.placement = placement;
        self
    }

    /// `OpenPaneLength`.
    pub fn open_pane_length(mut self, length: f32) -> Self {
        self.open_pane_length = Some(length);
        self
    }

    /// `CompactPaneLength`.
    pub fn compact_pane_length(mut self, length: f32) -> Self {
        self.compact_pane_length = Some(length);
        self
    }

    /// `PaneBackground`.
    pub fn pane_background(mut self, brush: Brush) -> Self {
        self.pane_background = Some(brush);
        self
    }

    /// Reports a requested `IsPaneOpen`, such as `false` on light dismiss.
    pub fn on_pane_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_pane_open_change = Some(Rc::new(handler));
        self
    }
}

impl Styled for SplitView {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// The pane geometry of a display state, in pixels from the pane edge.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Layout {
    /// Visible pane width.
    pane: f32,
    /// Offset of the content area.
    content: f32,
}

fn target(mode: SplitViewDisplayMode, open: bool, open_length: f32, compact: f32) -> Layout {
    let closed = if mode.compact() { compact } else { 0.0 };
    Layout {
        pane: if open { open_length } else { closed },
        content: if open && !mode.overlay() {
            open_length
        } else {
            closed
        },
    }
}

struct PaneAnimation {
    from: Layout,
    to: Layout,
    start: Option<Instant>,
    duration: Duration,
    spline: (f32, f32, f32, f32),
    /// The pane content slides with the edge (transitions from a hidden pane).
    slide: bool,
}

fn ease(spline: (f32, f32, f32, f32), t: f32) -> f32 {
    gpui_base::motion::Easing::CubicBezier {
        x1: spline.0,
        y1: spline.1,
        x2: spline.2,
        y2: spline.3,
    }
    .sample(t)
}

impl RenderOnce for SplitView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx).clone();
        let style = theme.control_style("SplitView", None);
        let open_length = self
            .open_pane_length
            .or_else(|| style.number("OpenPaneLength").map(|v| v as f32))
            .unwrap_or_else(|| theme.double(keys::SPLIT_VIEW_OPEN_PANE_THEME_LENGTH) as f32);
        let compact = self
            .compact_pane_length
            .or_else(|| style.number("CompactPaneLength").map(|v| v as f32))
            .unwrap_or_else(|| theme.double(keys::SPLIT_VIEW_COMPACT_PANE_THEME_LENGTH) as f32);
        let goal = target(self.mode, self.open, open_length, compact);

        let open_duration = duration(&theme, keys::SPLIT_VIEW_PANE_ANIMATION_OPEN_DURATION);
        let close_duration = duration(&theme, keys::SPLIT_VIEW_PANE_ANIMATION_CLOSE_DURATION);
        let now = Instant::now();
        let reduce_motion = cx.reduce_motion();
        let animation =
            window.use_keyed_state((self.id.clone(), "pane"), cx, |_, _| PaneAnimation {
                from: goal,
                to: goal,
                start: None,
                duration: Duration::ZERO,
                spline: INLINE_SPLINE,
                slide: false,
            });
        let mode = self.mode;
        let open = self.open;
        let (current, slide, animating) = animation.update(cx, |state, _| {
            let sample = |state: &PaneAnimation| -> (Layout, bool) {
                let Some(start) = state.start else {
                    return (state.to, false);
                };
                let elapsed = now.saturating_duration_since(start);
                if elapsed >= state.duration || state.duration.is_zero() {
                    return (state.to, false);
                }
                let t = ease(
                    state.spline,
                    elapsed.as_secs_f32() / state.duration.as_secs_f32(),
                );
                let lerp = |a: f32, b: f32| a + (b - a) * t;
                (
                    Layout {
                        pane: lerp(state.from.pane, state.to.pane),
                        content: lerp(state.from.content, state.to.content),
                    },
                    true,
                )
            };
            if state.to != goal {
                let (shown, _) = sample(state);
                state.from = shown;
                state.slide = shown.pane <= 0.0 || goal.pane <= 0.0;
                state.to = goal;
                state.start = (!reduce_motion).then_some(now);
                (state.duration, state.spline) = match (mode.overlay(), open) {
                    (true, true) => (OVERLAY_OPEN, OVERLAY_SPLINE),
                    (true, false) => (OVERLAY_CLOSE, OVERLAY_SPLINE),
                    (false, true) => (open_duration, INLINE_SPLINE),
                    (false, false) => (close_duration, INLINE_SPLINE),
                };
            }
            let (layout, animating) = sample(state);
            (layout, state.slide, animating)
        });
        if animating {
            window.request_animation_frame();
        }

        let right = self.placement == SplitViewPanePlacement::Right;
        let border = theme.thickness(if right {
            keys::SPLIT_VIEW_RIGHT_BORDER_THEME_THICKNESS
        } else {
            keys::SPLIT_VIEW_LEFT_BORDER_THEME_THICKNESS
        });
        let pane_chrome = Chrome {
            background: self
                .pane_background
                .or_else(|| style.brush("PaneBackground"))
                .unwrap_or_else(|| {
                    theme.brush(keys::SYSTEM_CONTROL_PAGE_BACKGROUND_CHROME_LOW_BRUSH)
                }),
            background_sizing: Default::default(),
            border_brush: style
                .brush("BorderBrush")
                .unwrap_or_else(|| theme.brush(keys::SYSTEM_CONTROL_FOREGROUND_TRANSPARENT_BRUSH)),
            border_thickness: border,
            corner_radius: style.corner_radius("CornerRadius").unwrap_or_default(),
        };

        let content = div()
            .absolute()
            .top_0()
            .bottom_0()
            .flex()
            .flex_col()
            .children(self.content);
        let content = if right {
            content.left_0().right(px(current.content))
        } else {
            content.right_0().left(px(current.content))
        };

        let light_dismiss = self.open && self.mode.overlay();
        let pane_focus = pane_focus(
            (self.id.clone(), "pane-focus"),
            light_dismiss,
            None,
            window,
            cx,
        );
        // `PaneRoot`: `OpenPaneLength` wide, clipped to the visible part.
        let shift = if slide {
            current.pane - open_length
        } else {
            0.0
        };
        let pane_inner = div()
            .absolute()
            .top_0()
            .bottom_0()
            .w(px(open_length))
            .flex()
            .flex_col()
            .child(chrome_layer(pane_chrome))
            .children(self.pane);
        let pane_inner = if right {
            pane_inner.right(px(shift))
        } else {
            pane_inner.left(px(shift))
        };
        let pane = div()
            .track_focus(&pane_focus)
            .absolute()
            .top_0()
            .bottom_0()
            .w(px(current.pane.max(0.0)))
            .overflow_hidden()
            // The closed pane is collapsed: nothing in it takes focus.
            .when(current.pane <= 0.0, |pane| pane.invisible())
            .child(pane_inner);
        let pane = if right { pane.right_0() } else { pane.left_0() };

        // `LightDismissLayer`: an open overlay pane closes on a click outside it.
        let dismiss = light_dismiss.then(|| {
            let handler = self.on_pane_open_change.clone();
            let layer = div()
                .id((self.id.clone(), "light-dismiss"))
                .absolute()
                .top_0()
                .bottom_0()
                .occlude()
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    cx.stop_propagation();
                    if let Some(handler) = &handler {
                        handler(false, window, cx);
                    }
                });
            if right {
                layer.left_0().right(px(open_length))
            } else {
                layer.right_0().left(px(open_length))
            }
        });

        let escape = self.on_pane_open_change.clone();
        let mut root = div().id(self.id).relative().overflow_hidden().on_key_down(
            move |event: &KeyDownEvent, window, cx| {
                if light_dismiss
                    && event.keystroke.key == "escape"
                    && let Some(handler) = &escape
                {
                    handler(false, window, cx);
                    cx.stop_propagation();
                }
            },
        );
        root.style().refine(&self.style);
        root.child(content).children(dismiss).child(pane)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_modes_split_space() {
        let inline = target(SplitViewDisplayMode::Inline, true, 256.0, 48.0);
        assert_eq!(
            inline,
            Layout {
                pane: 256.0,
                content: 256.0
            }
        );
        let overlay = target(SplitViewDisplayMode::CompactOverlay, true, 256.0, 48.0);
        assert_eq!(
            overlay,
            Layout {
                pane: 256.0,
                content: 48.0
            }
        );
        let closed = target(SplitViewDisplayMode::CompactInline, false, 256.0, 48.0);
        assert_eq!(
            closed,
            Layout {
                pane: 48.0,
                content: 48.0
            }
        );
        let hidden = target(SplitViewDisplayMode::Overlay, false, 256.0, 48.0);
        assert_eq!(
            hidden,
            Layout {
                pane: 0.0,
                content: 0.0
            }
        );
    }
}
