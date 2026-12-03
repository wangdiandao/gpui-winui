use gpui::{
    BorderStyle, Bounds, Corners, Div, Edges, Hsla, Pixels, Styled as _, Window, px, quad,
    transparent_black,
};
use gpui_winui_foundation::{
    ColorRole, ColorSpec, CornerRadiusRole, LogicalEdges, WinUiTheme, resolve_color_role,
    resolve_color_spec, resolve_edges,
};

use crate::layout::grid::GridLength;

/// Shared container visual properties for WinUI 3 layout panels (`Background`, `BorderBrush`,
/// `BorderThickness`, `CornerRadius`, and RTL-aware `Padding`).
#[derive(Clone, Debug, Default)]
pub(crate) struct PanelChrome {
    pub background: Option<ColorSpec>,
    pub background_hsla: Option<Hsla>,
    pub border_brush: Option<ColorSpec>,
    pub border_brush_hsla: Option<Hsla>,
    pub border_thickness: Pixels,
    pub corner_radius: Option<Pixels>,
    pub corner_role: Option<CornerRadiusRole>,
    pub padding: Option<LogicalEdges>,
}

/// Theme-resolved container chrome ready for either GPUI `Div` styling or custom `Element` painting.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ResolvedPanelChrome {
    pub background: Option<Hsla>,
    pub border_color: Option<Hsla>,
    pub border_thickness: Pixels,
    pub corner_radius: Pixels,
    pub padding: Edges<Pixels>,
}

impl PanelChrome {
    pub(crate) fn set_background(&mut self, color: impl Into<ColorSpec>) {
        self.background = Some(color.into());
        self.background_hsla = None;
    }

    pub(crate) fn set_background_hsla(&mut self, color: impl Into<Hsla>) {
        self.background_hsla = Some(color.into());
        self.background = None;
    }

    pub(crate) fn set_border_brush(&mut self, color: impl Into<ColorSpec>) {
        self.border_brush = Some(color.into());
        self.border_brush_hsla = None;
    }

    pub(crate) fn set_border_brush_hsla(&mut self, color: impl Into<Hsla>) {
        self.border_brush_hsla = Some(color.into());
        self.border_brush = None;
    }

    pub(crate) fn set_border_thickness(&mut self, thickness: impl Into<Pixels>) {
        self.border_thickness = thickness.into().max(px(0.0));
    }

    pub(crate) fn set_corner_radius(&mut self, role: CornerRadiusRole) {
        self.corner_role = Some(role);
        self.corner_radius = None;
    }

    pub(crate) fn set_corner_radius_px(&mut self, radius: impl Into<Pixels>) {
        self.corner_radius = Some(radius.into().max(px(0.0)));
        self.corner_role = None;
    }

    pub(crate) fn set_padding(&mut self, padding: impl Into<Pixels>) {
        let value = f32::from(padding.into()).max(0.0);
        self.padding = Some(LogicalEdges::all(value));
    }

    pub(crate) fn set_padding_edges(&mut self, edges: LogicalEdges) {
        self.padding = Some(edges);
    }

    pub(crate) fn resolve(&self, theme: &WinUiTheme) -> ResolvedPanelChrome {
        let background = self
            .background_hsla
            .or_else(|| self.background.map(|spec| resolve_color_spec(spec, theme)));

        let border_thickness = self.border_thickness.max(px(0.0));
        let border_color = if border_thickness > px(0.0) {
            Some(
                self.border_brush_hsla
                    .or_else(|| {
                        self.border_brush
                            .map(|spec| resolve_color_spec(spec, theme))
                    })
                    .unwrap_or_else(|| resolve_color_role(ColorRole::CardStrokeDefault, theme)),
            )
        } else {
            None
        };

        let corner_radius = self
            .corner_radius
            .or_else(|| self.corner_role.and_then(|role| role.radius().map(px)))
            .unwrap_or(px(0.0));

        let padding = self
            .padding
            .map(|edges| resolve_edges(edges, theme.layout.direction))
            .unwrap_or_default();

        ResolvedPanelChrome {
            background,
            border_color,
            border_thickness,
            corner_radius,
            padding,
        }
    }
}

impl ResolvedPanelChrome {
    pub(crate) fn inset_left(self) -> Pixels {
        self.padding.left + self.border_thickness
    }

    pub(crate) fn inset_right(self) -> Pixels {
        self.padding.right + self.border_thickness
    }

    pub(crate) fn inset_top(self) -> Pixels {
        self.padding.top + self.border_thickness
    }

    pub(crate) fn inset_bottom(self) -> Pixels {
        self.padding.bottom + self.border_thickness
    }

    pub(crate) fn horizontal_inset(self) -> Pixels {
        self.inset_left() + self.inset_right()
    }

    pub(crate) fn vertical_inset(self) -> Pixels {
        self.inset_top() + self.inset_bottom()
    }

    pub(crate) fn apply_to_div(self, mut el: Div) -> Div {
        if let Some(bg) = self.background {
            el = el.bg(bg);
        }
        if let Some(border) = self.border_color {
            el = el.border(self.border_thickness).border_color(border);
        }
        if self.corner_radius > px(0.0) {
            el = el.rounded(self.corner_radius);
        }
        if self.padding.top > px(0.0) {
            el = el.pt(self.padding.top);
        }
        if self.padding.right > px(0.0) {
            el = el.pr(self.padding.right);
        }
        if self.padding.bottom > px(0.0) {
            el = el.pb(self.padding.bottom);
        }
        if self.padding.left > px(0.0) {
            el = el.pl(self.padding.left);
        }
        el
    }

    pub(crate) fn paint(self, bounds: Bounds<Pixels>, window: &mut Window) {
        if self.background.is_none() && self.border_color.is_none() {
            return;
        }
        let bg = self.background.unwrap_or_else(transparent_black);
        let border_color = self.border_color.unwrap_or_else(transparent_black);
        let border_widths = if self.border_color.is_some() {
            Edges::all(self.border_thickness)
        } else {
            Edges::all(px(0.0))
        };
        window.paint_quad(quad(
            bounds,
            Corners::all(self.corner_radius),
            bg,
            border_widths,
            border_color,
            BorderStyle::Solid,
        ));
    }
}

/// 1D track constraint used by [`crate::layout::Grid`] and [`crate::layout::TwoPaneView`].
#[derive(Clone, Copy, Debug)]
pub(crate) struct TrackSpec {
    pub length: GridLength,
    pub min: f32,
    pub max: f32,
}

impl TrackSpec {
    pub(crate) fn clamp(self, value: f32) -> f32 {
        let min = self.min.max(0.0);
        let max = if self.max.is_finite() {
            self.max.max(min)
        } else {
            f32::INFINITY
        };
        value.max(min).min(max)
    }
}

/// Resolves 1D WinUI 3 `GridLength` tracks (`Px`, `Auto`, `Star`) with `min`/`max` constraints
/// and inter-track `spacing`.
///
/// `content_sizes` supplies intrinsic content sizes per track (used for `Auto` tracks and for
/// `Star` tracks when `available` is `None`).
pub(crate) fn resolve_tracks_1d(
    tracks: &[TrackSpec],
    content_sizes: &[f32],
    available: Option<f32>,
    spacing: f32,
) -> Vec<f32> {
    let count = tracks.len();
    if count == 0 {
        return Vec::new();
    }
    let spacing = spacing.max(0.0);
    let total_spacing = spacing * count.saturating_sub(1) as f32;
    let mut sizes = vec![0.0f32; count];
    let mut star_indices = Vec::new();

    for (i, track) in tracks.iter().enumerate() {
        let content = content_sizes.get(i).copied().unwrap_or(0.0).max(0.0);
        match track.length {
            GridLength::Px(value) => {
                sizes[i] = track.clamp(value.max(0.0));
            }
            GridLength::Auto => {
                sizes[i] = track.clamp(content);
            }
            GridLength::Star(weight) => {
                if weight > 0.0 && weight.is_finite() {
                    star_indices.push(i);
                } else {
                    sizes[i] = track.clamp(0.0);
                }
            }
        }
    }

    if star_indices.is_empty() {
        return sizes;
    }

    let Some(avail) = available else {
        // Unconstrained axis: WinUI sizes Star tracks to their measured content.
        for &i in &star_indices {
            let content = content_sizes.get(i).copied().unwrap_or(0.0).max(0.0);
            sizes[i] = tracks[i].clamp(content);
        }
        return sizes;
    };

    let fixed_total: f32 = sizes.iter().sum();
    let mut remaining = (avail - fixed_total - total_spacing).max(0.0);
    let mut active = star_indices;

    // Iteratively resolve Star tracks so clamping one track against min/max redistributes
    // leftover space cleanly among the remaining flexible tracks.
    while !active.is_empty() {
        let total_weight: f32 = active
            .iter()
            .map(|&i| match tracks[i].length {
                GridLength::Star(w) => w,
                _ => 0.0,
            })
            .sum();
        if total_weight <= 0.0 {
            for &i in &active {
                sizes[i] = tracks[i].clamp(0.0);
            }
            break;
        }

        let mut locked = Vec::new();
        for &i in &active {
            let weight = match tracks[i].length {
                GridLength::Star(w) => w,
                _ => 0.0,
            };
            let ideal = remaining * (weight / total_weight);
            let clamped = tracks[i].clamp(ideal);
            if (clamped - ideal).abs() > 1e-3 {
                sizes[i] = clamped;
                locked.push(i);
            }
        }

        if locked.is_empty() {
            for &i in &active {
                let weight = match tracks[i].length {
                    GridLength::Star(w) => w,
                    _ => 0.0,
                };
                sizes[i] = tracks[i].clamp(remaining * (weight / total_weight));
            }
            break;
        }

        let locked_sum: f32 = locked.iter().map(|&i| sizes[i]).sum();
        remaining = (remaining - locked_sum).max(0.0);
        active.retain(|i| !locked.contains(i));
    }

    sizes
}
