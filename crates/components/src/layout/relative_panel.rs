use std::collections::{HashMap, VecDeque};

use gpui::{
    AnyElement, App, AvailableSpace, Bounds, Element, ElementId, GlobalElementId, Hsla,
    InspectorElementId, IntoElement, LayoutId, Length, ParentElement, Pixels, Refineable as _,
    RenderOnce, SharedString, Style, StyleRefinement, Styled, Window, point, px, size,
};
use gpui_winui_foundation::{
    ColorSpec, CornerRadiusRole, Direction, LogicalEdges, current_winui_theme,
};

use crate::layout::common::{PanelChrome, ResolvedPanelChrome};

/// Constraint-positioned child inside a WinUI 3 [`RelativePanel`].
pub struct RelativePanelItem {
    key: Option<SharedString>,
    align_left_with_panel: bool,
    align_right_with_panel: bool,
    align_top_with_panel: bool,
    align_bottom_with_panel: bool,
    align_horizontal_center_with_panel: bool,
    align_vertical_center_with_panel: bool,
    right_of: Option<SharedString>,
    left_of: Option<SharedString>,
    above: Option<SharedString>,
    below: Option<SharedString>,
    align_left_with: Option<SharedString>,
    align_right_with: Option<SharedString>,
    align_top_with: Option<SharedString>,
    align_bottom_with: Option<SharedString>,
    align_horizontal_center_with: Option<SharedString>,
    align_vertical_center_with: Option<SharedString>,
    element: AnyElement,
}

impl RelativePanelItem {
    /// Creates a named [`RelativePanelItem`] that sibling items can reference by `key`.
    pub fn new(key: impl Into<SharedString>, child: impl IntoElement) -> Self {
        Self {
            key: Some(key.into()),
            ..Self::anonymous(child)
        }
    }

    /// Creates an unnamed [`RelativePanelItem`] (cannot be referenced by sibling constraints).
    pub fn anonymous(child: impl IntoElement) -> Self {
        Self {
            key: None,
            align_left_with_panel: false,
            align_right_with_panel: false,
            align_top_with_panel: false,
            align_bottom_with_panel: false,
            align_horizontal_center_with_panel: false,
            align_vertical_center_with_panel: false,
            right_of: None,
            left_of: None,
            above: None,
            below: None,
            align_left_with: None,
            align_right_with: None,
            align_top_with: None,
            align_bottom_with: None,
            align_horizontal_center_with: None,
            align_vertical_center_with: None,
            element: child.into_any_element(),
        }
    }

    /// Aligns the item's leading edge with the panel's leading edge (`AlignLeftWithPanel`).
    pub fn align_left_with_panel(mut self, align: bool) -> Self {
        self.align_left_with_panel = align;
        self
    }

    /// Aligns the item's trailing edge with the panel's trailing edge (`AlignRightWithPanel`).
    pub fn align_right_with_panel(mut self, align: bool) -> Self {
        self.align_right_with_panel = align;
        self
    }

    /// Aligns the item's top edge with the panel's top edge (`AlignTopWithPanel`).
    pub fn align_top_with_panel(mut self, align: bool) -> Self {
        self.align_top_with_panel = align;
        self
    }

    /// Aligns the item's bottom edge with the panel's bottom edge (`AlignBottomWithPanel`).
    pub fn align_bottom_with_panel(mut self, align: bool) -> Self {
        self.align_bottom_with_panel = align;
        self
    }

    /// Centers the item horizontally within the panel (`AlignHorizontalCenterWithPanel`).
    pub fn align_horizontal_center_with_panel(mut self, align: bool) -> Self {
        self.align_horizontal_center_with_panel = align;
        self
    }

    /// Centers the item vertically within the panel (`AlignVerticalCenterWithPanel`).
    pub fn align_vertical_center_with_panel(mut self, align: bool) -> Self {
        self.align_vertical_center_with_panel = align;
        self
    }

    /// Places the item to the logical trailing side of `sibling` (`RightOf`).
    pub fn right_of(mut self, sibling: impl Into<SharedString>) -> Self {
        self.right_of = Some(sibling.into());
        self
    }

    /// Places the item to the logical leading side of `sibling` (`LeftOf`).
    pub fn left_of(mut self, sibling: impl Into<SharedString>) -> Self {
        self.left_of = Some(sibling.into());
        self
    }

    /// Places the item above `sibling` (`Above`).
    pub fn above(mut self, sibling: impl Into<SharedString>) -> Self {
        self.above = Some(sibling.into());
        self
    }

    /// Places the item below `sibling` (`Below`).
    pub fn below(mut self, sibling: impl Into<SharedString>) -> Self {
        self.below = Some(sibling.into());
        self
    }

    /// Aligns the item's leading edge with `sibling`'s leading edge (`AlignLeftWith`).
    pub fn align_left_with(mut self, sibling: impl Into<SharedString>) -> Self {
        self.align_left_with = Some(sibling.into());
        self
    }

    /// Aligns the item's trailing edge with `sibling`'s trailing edge (`AlignRightWith`).
    pub fn align_right_with(mut self, sibling: impl Into<SharedString>) -> Self {
        self.align_right_with = Some(sibling.into());
        self
    }

    /// Aligns the item's top edge with `sibling`'s top edge (`AlignTopWith`).
    pub fn align_top_with(mut self, sibling: impl Into<SharedString>) -> Self {
        self.align_top_with = Some(sibling.into());
        self
    }

    /// Aligns the item's bottom edge with `sibling`'s bottom edge (`AlignBottomWith`).
    pub fn align_bottom_with(mut self, sibling: impl Into<SharedString>) -> Self {
        self.align_bottom_with = Some(sibling.into());
        self
    }

    /// Aligns the item's horizontal center with `sibling`'s horizontal center
    /// (`AlignHorizontalCenterWith`).
    pub fn align_horizontal_center_with(mut self, sibling: impl Into<SharedString>) -> Self {
        self.align_horizontal_center_with = Some(sibling.into());
        self
    }

    /// Aligns the item's vertical center with `sibling`'s vertical center
    /// (`AlignVerticalCenterWith`).
    pub fn align_vertical_center_with(mut self, sibling: impl Into<SharedString>) -> Self {
        self.align_vertical_center_with = Some(sibling.into());
        self
    }

    fn sibling_dependencies(&self) -> impl Iterator<Item = &SharedString> {
        [
            self.right_of.as_ref(),
            self.left_of.as_ref(),
            self.above.as_ref(),
            self.below.as_ref(),
            self.align_left_with.as_ref(),
            self.align_right_with.as_ref(),
            self.align_top_with.as_ref(),
            self.align_bottom_with.as_ref(),
            self.align_horizontal_center_with.as_ref(),
            self.align_vertical_center_with.as_ref(),
        ]
        .into_iter()
        .flatten()
    }
}

/// WinUI 3 [`RelativePanel`] constraint-based layout positioning children relative to panel edges
/// and named siblings via a two-pass topological solver with automatic RTL mirroring.
#[derive(IntoElement)]
pub struct RelativePanel {
    id: Option<ElementId>,
    style: StyleRefinement,
    chrome: PanelChrome,
    items: Vec<RelativePanelItem>,
}

impl RelativePanel {
    /// Creates an empty [`RelativePanel`].
    pub fn new() -> Self {
        Self {
            id: None,
            style: StyleRefinement::default(),
            chrome: PanelChrome::default(),
            items: Vec::new(),
        }
    }

    /// Assigns an optional [`ElementId`].
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Adds a constraint-positioned [`RelativePanelItem`].
    pub fn item(mut self, item: RelativePanelItem) -> Self {
        self.items.push(item);
        self
    }

    /// Adds multiple [`RelativePanelItem`]s.
    pub fn items(mut self, items: impl IntoIterator<Item = RelativePanelItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Sets uniform padding on all four sides.
    pub fn padding(mut self, padding: impl Into<Pixels>) -> Self {
        self.chrome.set_padding(padding);
        self
    }

    /// Sets direction-aware [`LogicalEdges`] padding.
    pub fn padding_edges(mut self, edges: LogicalEdges) -> Self {
        self.chrome.set_padding_edges(edges);
        self
    }

    /// Sets the semantic background [`ColorSpec`] or [`gpui_winui_foundation::ColorRole`].
    pub fn background(mut self, color: impl Into<ColorSpec>) -> Self {
        self.chrome.set_background(color);
        self
    }

    /// Sets an explicit GPUI [`Hsla`] background fill.
    pub fn background_hsla(mut self, color: impl Into<Hsla>) -> Self {
        self.chrome.set_background_hsla(color);
        self
    }

    /// Sets the semantic border brush [`ColorSpec`].
    pub fn border_brush(mut self, color: impl Into<ColorSpec>) -> Self {
        self.chrome.set_border_brush(color);
        self
    }

    /// Sets an explicit GPUI [`Hsla`] border brush color.
    pub fn border_brush_hsla(mut self, color: impl Into<Hsla>) -> Self {
        self.chrome.set_border_brush_hsla(color);
        self
    }

    /// Sets uniform border thickness in logical pixels.
    pub fn border_thickness(mut self, thickness: impl Into<Pixels>) -> Self {
        self.chrome.set_border_thickness(thickness);
        self
    }

    /// Sets the corner radius from a WinUI [`CornerRadiusRole`].
    pub fn corner_radius(mut self, role: CornerRadiusRole) -> Self {
        self.chrome.set_corner_radius(role);
        self
    }

    /// Sets an explicit uniform corner radius in logical pixels.
    pub fn corner_radius_px(mut self, radius: impl Into<Pixels>) -> Self {
        self.chrome.set_corner_radius_px(radius);
        self
    }
}

impl Default for RelativePanel {
    fn default() -> Self {
        Self::new()
    }
}

impl Styled for RelativePanel {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for RelativePanel {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.items
            .extend(elements.into_iter().map(RelativePanelItem::anonymous));
    }
}

impl RenderOnce for RelativePanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let chrome = self.chrome.resolve(&theme);
        let is_rtl = theme.layout.direction == Direction::Rtl;

        RelativePanelElement {
            id: self.id,
            style: self.style,
            chrome,
            is_rtl,
            items: self.items,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct SolvedRect {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl SolvedRect {
    fn right(self) -> f32 {
        self.x + self.w
    }

    fn bottom(self) -> f32 {
        self.y + self.h
    }
}

struct RelativePanelElement {
    id: Option<ElementId>,
    style: StyleRefinement,
    chrome: ResolvedPanelChrome,
    is_rtl: bool,
    items: Vec<RelativePanelItem>,
}

impl RelativePanelElement {
    fn topological_order(&self) -> (Vec<usize>, HashMap<SharedString, usize>) {
        let n = self.items.len();
        let mut key_to_idx = HashMap::with_capacity(n);
        for (i, item) in self.items.iter().enumerate() {
            if let Some(key) = &item.key {
                key_to_idx.entry(key.clone()).or_insert(i);
            }
        }

        let mut indegree = vec![0usize; n];
        let mut dependents = vec![Vec::<usize>::new(); n];

        for (i, item) in self.items.iter().enumerate() {
            let mut seen_deps = Vec::new();
            for dep_key in item.sibling_dependencies() {
                if let Some(&dep_idx) = key_to_idx.get(dep_key)
                    && dep_idx != i
                    && !seen_deps.contains(&dep_idx)
                {
                    seen_deps.push(dep_idx);
                    dependents[dep_idx].push(i);
                    indegree[i] += 1;
                }
            }
        }

        let mut queue: VecDeque<usize> = (0..n).filter(|&i| indegree[i] == 0).collect();
        let mut order = Vec::with_capacity(n);
        let mut visited = vec![false; n];

        while let Some(u) = queue.pop_front() {
            visited[u] = true;
            order.push(u);
            for &v in &dependents[u] {
                indegree[v] -= 1;
                if indegree[v] == 0 {
                    queue.push_back(v);
                }
            }
        }

        // Gracefully append any nodes involved in cyclic constraints without panicking.
        for (i, &was_visited) in visited.iter().enumerate() {
            if !was_visited {
                order.push(i);
            }
        }

        (order, key_to_idx)
    }

    fn solve_layout(&self, measured: &[(f32, f32)], panel_w: f32, panel_h: f32) -> Vec<SolvedRect> {
        let n = self.items.len();
        let (order, key_to_idx) = self.topological_order();
        let mut rects = vec![SolvedRect::default(); n];
        let mut placed = vec![false; n];

        let sibling_rect = |key: &Option<SharedString>,
                            rects: &[SolvedRect],
                            placed: &[bool]|
         -> Option<SolvedRect> {
            let key = key.as_ref()?;
            let &idx = key_to_idx.get(key)?;
            placed[idx].then_some(rects[idx])
        };

        for idx in order {
            let item = &self.items[idx];
            let (mw, mh) = measured[idx];

            // Horizontal constraint resolution (WinUI 3 precedence: panel edge > sibling align > sibling relative).
            let left_bound = if item.align_left_with_panel {
                Some(0.0)
            } else if let Some(s) = sibling_rect(&item.align_left_with, &rects, &placed) {
                Some(s.x)
            } else {
                sibling_rect(&item.right_of, &rects, &placed).map(SolvedRect::right)
            };

            let right_bound = if item.align_right_with_panel {
                Some(panel_w)
            } else if let Some(s) = sibling_rect(&item.align_right_with, &rects, &placed) {
                Some(s.right())
            } else {
                sibling_rect(&item.left_of, &rects, &placed).map(|s| s.x)
            };

            let (x, w) = match (left_bound, right_bound) {
                (Some(l), Some(r)) => (l, (r - l).max(0.0)),
                (Some(l), None) => (l, mw),
                (None, Some(r)) => (r - mw, mw),
                (None, None) => {
                    if item.align_horizontal_center_with_panel {
                        ((panel_w - mw) * 0.5, mw)
                    } else if let Some(s) =
                        sibling_rect(&item.align_horizontal_center_with, &rects, &placed)
                    {
                        (s.x + (s.w - mw) * 0.5, mw)
                    } else {
                        (0.0, mw)
                    }
                }
            };

            // Vertical constraint resolution.
            let top_bound = if item.align_top_with_panel {
                Some(0.0)
            } else if let Some(s) = sibling_rect(&item.align_top_with, &rects, &placed) {
                Some(s.y)
            } else {
                sibling_rect(&item.below, &rects, &placed).map(SolvedRect::bottom)
            };

            let bottom_bound = if item.align_bottom_with_panel {
                Some(panel_h)
            } else if let Some(s) = sibling_rect(&item.align_bottom_with, &rects, &placed) {
                Some(s.bottom())
            } else {
                sibling_rect(&item.above, &rects, &placed).map(|s| s.y)
            };

            let (y, h) = match (top_bound, bottom_bound) {
                (Some(t), Some(b)) => (t, (b - t).max(0.0)),
                (Some(t), None) => (t, mh),
                (None, Some(b)) => (b - mh, mh),
                (None, None) => {
                    if item.align_vertical_center_with_panel {
                        ((panel_h - mh) * 0.5, mh)
                    } else if let Some(s) =
                        sibling_rect(&item.align_vertical_center_with, &rects, &placed)
                    {
                        (s.y + (s.h - mh) * 0.5, mh)
                    } else {
                        (0.0, mh)
                    }
                }
            };

            rects[idx] = SolvedRect { x, y, w, h };
            placed[idx] = true;
        }

        rects
    }

    fn measure_items(&mut self, window: &mut Window, cx: &mut App) -> Vec<(f32, f32)> {
        let mut measured = Vec::with_capacity(self.items.len());
        for item in &mut self.items {
            let sz = item.element.layout_as_root(
                size(AvailableSpace::MinContent, AvailableSpace::MinContent),
                window,
                cx,
            );
            measured.push((f32::from(sz.width).max(0.0), f32::from(sz.height).max(0.0)));
        }
        measured
    }
}

impl Element for RelativePanelElement {
    type RequestLayoutState = Vec<(f32, f32)>;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        self.id.clone()
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let mut style = Style::default();
        style.refine(&self.style);

        let measured = self.measure_items(window, cx);
        let needs_auto_w = matches!(style.size.width, Length::Auto);
        let needs_auto_h = matches!(style.size.height, Length::Auto);

        if needs_auto_w || needs_auto_h {
            let probe_w = match style.size.width {
                Length::Definite(gpui::DefiniteLength::Absolute(gpui::AbsoluteLength::Pixels(
                    w,
                ))) => (f32::from(w) - f32::from(self.chrome.horizontal_inset())).max(0.0),
                _ => 0.0,
            };
            let probe_h = match style.size.height {
                Length::Definite(gpui::DefiniteLength::Absolute(gpui::AbsoluteLength::Pixels(
                    h,
                ))) => (f32::from(h) - f32::from(self.chrome.vertical_inset())).max(0.0),
                _ => 0.0,
            };

            let rects = self.solve_layout(&measured, probe_w, probe_h);
            let max_r = rects
                .iter()
                .map(|r| r.right().max(r.w))
                .fold(0.0f32, f32::max);
            let max_b = rects
                .iter()
                .map(|r| r.bottom().max(r.h))
                .fold(0.0f32, f32::max);

            if needs_auto_w {
                style.size.width = (px(max_r) + self.chrome.horizontal_inset()).into();
            }
            if needs_auto_h {
                style.size.height = (px(max_b) + self.chrome.vertical_inset()).into();
            }
        }

        (window.request_layout(style, None, cx), measured)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        measured: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let inner_w =
            (f32::from(bounds.size.width) - f32::from(self.chrome.horizontal_inset())).max(0.0);
        let inner_h =
            (f32::from(bounds.size.height) - f32::from(self.chrome.vertical_inset())).max(0.0);

        let rects = self.solve_layout(measured, inner_w, inner_h);
        let content_origin =
            bounds.origin + point(self.chrome.inset_left(), self.chrome.inset_top());

        for (item, rect) in self.items.iter_mut().zip(rects) {
            let x = if self.is_rtl {
                inner_w - (rect.x + rect.w)
            } else {
                rect.x
            };
            item.element.layout_as_root(
                size(
                    AvailableSpace::Definite(px(rect.w)),
                    AvailableSpace::Definite(px(rect.h)),
                ),
                window,
                cx,
            );
            item.element
                .prepaint_at(content_origin + point(px(x), px(rect.y)), window, cx);
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        _: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.chrome.paint(bounds, window);
        for item in &mut self.items {
            item.element.paint(window, cx);
        }
    }
}
