use gpui::{App, IntoElement, Pixels, RenderOnce, Styled, Window, div, px};
use gpui_base::LogicalStyledExt as _;
use gpui_winui_foundation::{ColorRole, ColorSpec, current_winui_theme, resolve_color_spec};

/// Orientation of a WinUI 3 [`Divider`] hairline separator.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DividerOrientation {
    /// Horizontal full-width 1 epx separator (default).
    #[default]
    Horizontal,
    /// Vertical full-height 1 epx separator.
    Vertical,
}

/// WinUI 3 1 epx hairline separator styled with `DividerStrokeDefault` and logical edge insets.
#[derive(IntoElement)]
pub struct Divider {
    orientation: DividerOrientation,
    inset_start: Pixels,
    inset_end: Pixels,
    thickness: Pixels,
    color: ColorSpec,
}

impl Divider {
    /// Creates a horizontal 1 epx [`Divider`].
    pub fn horizontal() -> Self {
        Self {
            orientation: DividerOrientation::Horizontal,
            inset_start: px(0.0),
            inset_end: px(0.0),
            thickness: px(1.0),
            color: ColorSpec::Role(ColorRole::DividerStrokeDefault),
        }
    }

    /// Creates a vertical 1 epx [`Divider`].
    pub fn vertical() -> Self {
        Self {
            orientation: DividerOrientation::Vertical,
            ..Self::horizontal()
        }
    }

    /// Sets equal logical insets on both start and end edges.
    pub fn inset(mut self, inset: impl Into<Pixels>) -> Self {
        let inset = inset.into();
        self.inset_start = inset;
        self.inset_end = inset;
        self
    }

    /// Sets the logical start inset (left in LTR horizontal, right in RTL horizontal, top in vertical).
    pub fn inset_start(mut self, inset: impl Into<Pixels>) -> Self {
        self.inset_start = inset.into();
        self
    }

    /// Sets the logical end inset (right in LTR horizontal, left in RTL horizontal, bottom in vertical).
    pub fn inset_end(mut self, inset: impl Into<Pixels>) -> Self {
        self.inset_end = inset.into();
        self
    }

    /// Overrides the stroke thickness (defaults to `1 epx`).
    pub fn thickness(mut self, thickness: impl Into<Pixels>) -> Self {
        self.thickness = thickness.into();
        self
    }

    /// Overrides the divider stroke [`ColorRole`] or [`ColorSpec`].
    pub fn color(mut self, color: impl Into<ColorSpec>) -> Self {
        self.color = color.into();
        self
    }
}

impl Default for Divider {
    fn default() -> Self {
        Self::horizontal()
    }
}

impl RenderOnce for Divider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let stroke = resolve_color_spec(self.color, &theme);

        match self.orientation {
            DividerOrientation::Horizontal => div()
                .w_full()
                .h(self.thickness)
                .flex_shrink_0()
                .ms(self.inset_start, cx)
                .me(self.inset_end, cx)
                .bg(stroke),
            DividerOrientation::Vertical => div()
                .w(self.thickness)
                .h_full()
                .self_stretch()
                .flex_shrink_0()
                .mt(self.inset_start)
                .mb(self.inset_end)
                .bg(stroke),
        }
    }
}
