use gpui::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement, ParentElement, RenderOnce,
    ScrollHandle, StyleRefinement, Styled, Window, div, px,
};
use gpui_base::{StyledExt as _, TestSupportExt as _};
use gpui_winui_foundation::current_winui_theme;

/// Computes the signed parallax translation offset (in logical pixels) for a single axis.
///
/// Matches WinUI 3 `ParallaxView` offset interpolation:
/// - Returns `0.0` immediately when `reduced_motion` is `true`, `shift` is zero/non-finite,
///   or the source offset span is degenerate.
/// - Normalizes `scroll_offset` across `[start_offset, end_offset]`, clamps to `0.0..=1.0`
///   when `clamped` is `true`, and returns `-ratio * shift`.
#[must_use]
pub fn compute_parallax_offset(
    scroll_offset: f32,
    start_offset: f32,
    end_offset: f32,
    shift: f32,
    clamped: bool,
    reduced_motion: bool,
) -> f32 {
    if reduced_motion
        || !shift.is_finite()
        || shift == 0.0
        || !scroll_offset.is_finite()
        || !start_offset.is_finite()
        || !end_offset.is_finite()
    {
        return 0.0;
    }
    let span = end_offset - start_offset;
    if !span.is_finite() || span.abs() <= f32::EPSILON {
        return 0.0;
    }
    let raw = (scroll_offset - start_offset) / span;
    let ratio = if clamped { raw.clamp(0.0, 1.0) } else { raw };
    let result = -ratio * shift;
    if result == 0.0 { 0.0 } else { result }
}

/// WinUI 3 [`ParallaxView`] container (`Microsoft.UI.Xaml.Controls.ParallaxView`).
///
/// Links a background/hero child element to a scrollable container's [`ScrollHandle`] and
/// translates the child smoothly across [`Self::vertical_shift`] and [`Self::horizontal_shift`]
/// as the source scrolls. Automatically disables parallax displacement (`0 epx`) whenever
/// `theme.motion.reduced_motion` or `App::reduce_motion()` is active.
#[derive(IntoElement)]
pub struct ParallaxView {
    id: Option<ElementId>,
    source: Option<ScrollHandle>,
    vertical_shift: f32,
    horizontal_shift: f32,
    vertical_source_start_offset: f32,
    vertical_source_end_offset: Option<f32>,
    horizontal_source_start_offset: f32,
    horizontal_source_end_offset: Option<f32>,
    is_horizontal_shift_clamped: bool,
    is_vertical_shift_clamped: bool,
    style: StyleRefinement,
    child: Option<AnyElement>,
}

impl ParallaxView {
    /// Creates a [`ParallaxView`] with zero initial shift and clamping enabled on both axes.
    pub fn new() -> Self {
        Self {
            id: None,
            source: None,
            vertical_shift: 0.0,
            horizontal_shift: 0.0,
            vertical_source_start_offset: 0.0,
            vertical_source_end_offset: None,
            horizontal_source_start_offset: 0.0,
            horizontal_source_end_offset: None,
            is_horizontal_shift_clamped: true,
            is_vertical_shift_clamped: true,
            style: StyleRefinement::default(),
            child: None,
        }
    }

    /// Assigns an optional stable [`ElementId`] to the parallax host container.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Binds the [`ScrollHandle`] whose scroll position drives parallax motion.
    pub fn source(mut self, handle: &ScrollHandle) -> Self {
        self.source = Some(handle.clone());
        self
    }

    /// Sets the total vertical parallax shift range in logical pixels.
    pub fn vertical_shift(mut self, shift: f32) -> Self {
        self.vertical_shift = if shift.is_finite() { shift } else { 0.0 };
        self
    }

    /// Sets the total horizontal parallax shift range in logical pixels.
    pub fn horizontal_shift(mut self, shift: f32) -> Self {
        self.horizontal_shift = if shift.is_finite() { shift } else { 0.0 };
        self
    }

    /// Sets the vertical source scroll position where parallax starts (defaults to `0.0`).
    pub fn vertical_source_start_offset(mut self, offset: f32) -> Self {
        self.vertical_source_start_offset = if offset.is_finite() { offset } else { 0.0 };
        self
    }

    /// Sets the vertical source scroll position where parallax reaches full [`Self::vertical_shift`]
    /// (defaults to the linked `ScrollHandle::max_offset().height`).
    pub fn vertical_source_end_offset(mut self, offset: f32) -> Self {
        self.vertical_source_end_offset = offset.is_finite().then_some(offset);
        self
    }

    /// Sets the horizontal source scroll position where parallax starts (defaults to `0.0`).
    pub fn horizontal_source_start_offset(mut self, offset: f32) -> Self {
        self.horizontal_source_start_offset = if offset.is_finite() { offset } else { 0.0 };
        self
    }

    /// Sets the horizontal source scroll position where parallax reaches full [`Self::horizontal_shift`]
    /// (defaults to the linked `ScrollHandle::max_offset().width`).
    pub fn horizontal_source_end_offset(mut self, offset: f32) -> Self {
        self.horizontal_source_end_offset = offset.is_finite().then_some(offset);
        self
    }

    /// Controls whether horizontal shift is clamped to `[0, horizontal_shift]` (defaults to `true`).
    pub fn is_horizontal_shift_clamped(mut self, clamped: bool) -> Self {
        self.is_horizontal_shift_clamped = clamped;
        self
    }

    /// Controls whether vertical shift is clamped to `[0, vertical_shift]` (defaults to `true`).
    pub fn is_vertical_shift_clamped(mut self, clamped: bool) -> Self {
        self.is_vertical_shift_clamped = clamped;
        self
    }

    /// Resolves the `(dx, dy)` translation offset in logical pixels for the current scroll state
    /// and reduced-motion flag.
    #[must_use]
    pub fn resolved_offset(&self, reduced_motion: bool) -> (f32, f32) {
        if reduced_motion {
            return (0.0, 0.0);
        }
        let Some(handle) = &self.source else {
            return (0.0, 0.0);
        };
        let raw_offset = handle.offset();
        let max_offset = handle.max_offset();

        // GPUI ScrollHandle offsets are negative as the user scrolls down/right.
        let scroll_x = (-f32::from(raw_offset.x)).max(0.0);
        let scroll_y = (-f32::from(raw_offset.y)).max(0.0);
        let end_x = self
            .horizontal_source_end_offset
            .unwrap_or_else(|| f32::from(max_offset.x).max(0.0));
        let end_y = self
            .vertical_source_end_offset
            .unwrap_or_else(|| f32::from(max_offset.y).max(0.0));

        let dx = compute_parallax_offset(
            scroll_x,
            self.horizontal_source_start_offset,
            end_x,
            self.horizontal_shift,
            self.is_horizontal_shift_clamped,
            false,
        );
        let dy = compute_parallax_offset(
            scroll_y,
            self.vertical_source_start_offset,
            end_y,
            self.vertical_shift,
            self.is_vertical_shift_clamped,
            false,
        );
        (dx, dy)
    }
}

impl Default for ParallaxView {
    fn default() -> Self {
        Self::new()
    }
}

impl Styled for ParallaxView {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for ParallaxView {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        if let Some(first) = elements.into_iter().next() {
            self.child = Some(first);
        }
    }
}

impl RenderOnce for ParallaxView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let reduced_motion = cx.reduce_motion() || theme.motion.reduced_motion;
        let (dx, dy) = self.resolved_offset(reduced_motion);

        // Expand inner content layer by shift magnitude when motion is active so parallax
        // translation never exposes blank edges inside the clipped viewport.
        let pad_x = if reduced_motion {
            0.0
        } else {
            self.horizontal_shift.abs()
        };
        let pad_y = if reduced_motion {
            0.0
        } else {
            self.vertical_shift.abs()
        };
        let left_offset = if dx < 0.0 { dx } else { dx - pad_x };
        let top_offset = if dy < 0.0 { dy } else { dy - pad_y };

        let content_id = self
            .id
            .clone()
            .map(|id| (id, "parallax-content"))
            .unwrap_or_else(|| (ElementId::from("winui-parallax"), "parallax-content"));

        let mut layer = div()
            .id(content_id)
            .test_support()
            .absolute()
            .top(px(top_offset))
            .left(px(left_offset))
            .right(px(-(pad_x + left_offset)))
            .bottom(px(-(pad_y + top_offset)));

        if let Some(child) = self.child {
            layer = layer.child(child);
        }

        let host = div()
            .relative()
            .overflow_hidden()
            .refine_style(&self.style)
            .child(layer);

        if let Some(id) = self.id {
            host.id(id).test_support().into_any_element()
        } else {
            host.into_any_element()
        }
    }
}
