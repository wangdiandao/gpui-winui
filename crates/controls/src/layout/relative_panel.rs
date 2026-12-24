//! `RelativePanel`.
//!
//! The XAML `RelativePanel`: each child is placed by constraints relative to the
//! panel or to sibling children (`RightOf`, `Below`, `AlignHorizontalCenterWith`,
//! `AlignRightWithPanel`, ...). Children keep their desired size plus `Margin`;
//! unconstrained children sit at the top-left. The panel measures its children
//! itself, as XAML's `RelativePanel` layout does.

use gpui::{
    AnyElement, App, AvailableSpace, Bounds, Element, ElementId, GlobalElementId,
    InspectorElementId, IntoElement, LayoutId, ParentElement, Pixels, Refineable as _, Size, Style,
    StyleRefinement, Styled, Window, point, px, size,
};
use gpui_winui_theme::Thickness;

/// A constraint of a [`RelativePanel`] child.
#[derive(Clone, Debug, PartialEq)]
pub enum Relation {
    /// `RelativePanel.LeftOf`.
    LeftOf(String),
    /// `RelativePanel.RightOf`.
    RightOf(String),
    /// `RelativePanel.Above`.
    Above(String),
    /// `RelativePanel.Below`.
    Below(String),
    /// `RelativePanel.AlignLeftWith`.
    AlignLeftWith(String),
    /// `RelativePanel.AlignRightWith`.
    AlignRightWith(String),
    /// `RelativePanel.AlignTopWith`.
    AlignTopWith(String),
    /// `RelativePanel.AlignBottomWith`.
    AlignBottomWith(String),
    /// `RelativePanel.AlignHorizontalCenterWith`.
    AlignHorizontalCenterWith(String),
    /// `RelativePanel.AlignVerticalCenterWith`.
    AlignVerticalCenterWith(String),
    /// `RelativePanel.AlignLeftWithPanel`.
    AlignLeftWithPanel,
    /// `RelativePanel.AlignRightWithPanel`.
    AlignRightWithPanel,
    /// `RelativePanel.AlignTopWithPanel`.
    AlignTopWithPanel,
    /// `RelativePanel.AlignBottomWithPanel`.
    AlignBottomWithPanel,
    /// `RelativePanel.AlignHorizontalCenterWithPanel`.
    AlignHorizontalCenterWithPanel,
    /// `RelativePanel.AlignVerticalCenterWithPanel`.
    AlignVerticalCenterWithPanel,
}

/// A named child of a [`RelativePanel`] with its constraints.
pub struct RelativeItem {
    name: String,
    margin: Thickness,
    relations: Vec<Relation>,
    element: AnyElement,
}

impl RelativeItem {
    /// A child named `name` (its `x:Name`).
    pub fn new(name: impl Into<String>, element: impl IntoElement) -> Self {
        Self {
            name: name.into(),
            margin: Thickness::default(),
            relations: Vec::new(),
            element: element.into_any_element(),
        }
    }

    /// `Margin`.
    pub fn margin(mut self, margin: Thickness) -> Self {
        self.margin = margin;
        self
    }

    /// Adds a constraint.
    pub fn relation(mut self, relation: Relation) -> Self {
        self.relations.push(relation);
        self
    }
}

/// A XAML `RelativePanel`: children placed relative to each other and to the panel.
pub struct RelativePanel {
    id: ElementId,
    style: StyleRefinement,
    items: Vec<RelativeItem>,
}

impl RelativePanel {
    /// An empty panel.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            items: Vec::new(),
        }
    }

    /// Adds a child.
    pub fn item(mut self, item: RelativeItem) -> Self {
        self.items.push(item);
        self
    }
}

impl Styled for RelativePanel {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for RelativePanel {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        for element in elements {
            let name = format!("#{}", self.items.len());
            self.items.push(RelativeItem::new(name, element));
        }
    }
}

impl IntoElement for RelativePanel {
    type Element = RelativePanelElement;

    fn into_element(self) -> Self::Element {
        RelativePanelElement {
            id: self.id,
            style: self.style,
            items: self.items,
        }
    }
}

/// The element a [`RelativePanel`] lays out as.
pub struct RelativePanelElement {
    id: ElementId,
    style: StyleRefinement,
    items: Vec<RelativeItem>,
}

/// A resolved rectangle (margin box): left, top, width, height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Rect {
    pub left: f32,
    pub top: f32,
    pub width: f32,
    pub height: f32,
}

/// Resolves the margin boxes of children with `desired` margin-box sizes in a panel
/// of `panel` size. Children are resolved in dependency order; a constraint on a
/// missing or cyclic sibling is ignored.
pub(crate) fn arrange(
    names: &[&str],
    relations: &[&[Relation]],
    desired: &[[f32; 2]],
    panel: [f32; 2],
) -> Vec<Rect> {
    let count = names.len();
    let mut rects: Vec<Option<Rect>> = vec![None; count];
    let index = |name: &str| names.iter().position(|n| *n == name);
    for _ in 0..count {
        for i in 0..count {
            if rects[i].is_some() {
                continue;
            }
            let dependencies_ready = relations[i].iter().all(|relation| {
                let target = match relation {
                    Relation::LeftOf(t)
                    | Relation::RightOf(t)
                    | Relation::Above(t)
                    | Relation::Below(t)
                    | Relation::AlignLeftWith(t)
                    | Relation::AlignRightWith(t)
                    | Relation::AlignTopWith(t)
                    | Relation::AlignBottomWith(t)
                    | Relation::AlignHorizontalCenterWith(t)
                    | Relation::AlignVerticalCenterWith(t) => t,
                    _ => return true,
                };
                index(target).is_none_or(|j| j == i || rects[j].is_some())
            });
            if !dependencies_ready {
                continue;
            }
            let [width, height] = desired[i];
            let (mut left, mut right) = (None::<f32>, None::<f32>);
            let (mut top, mut bottom) = (None::<f32>, None::<f32>);
            let (mut center_x, mut center_y) = (None::<f32>, None::<f32>);
            for relation in relations[i] {
                let other = |t: &String| index(t).filter(|&j| j != i).and_then(|j| rects[j]);
                match relation {
                    Relation::LeftOf(t) => right = other(t).map(|r| r.left).or(right),
                    Relation::RightOf(t) => left = other(t).map(|r| r.left + r.width).or(left),
                    Relation::Above(t) => bottom = other(t).map(|r| r.top).or(bottom),
                    Relation::Below(t) => top = other(t).map(|r| r.top + r.height).or(top),
                    Relation::AlignLeftWith(t) => left = other(t).map(|r| r.left).or(left),
                    Relation::AlignRightWith(t) => {
                        right = other(t).map(|r| r.left + r.width).or(right)
                    }
                    Relation::AlignTopWith(t) => top = other(t).map(|r| r.top).or(top),
                    Relation::AlignBottomWith(t) => {
                        bottom = other(t).map(|r| r.top + r.height).or(bottom)
                    }
                    Relation::AlignHorizontalCenterWith(t) => {
                        center_x = other(t).map(|r| r.left + r.width / 2.0).or(center_x)
                    }
                    Relation::AlignVerticalCenterWith(t) => {
                        center_y = other(t).map(|r| r.top + r.height / 2.0).or(center_y)
                    }
                    Relation::AlignLeftWithPanel => left = Some(0.0),
                    Relation::AlignRightWithPanel => right = Some(panel[0]),
                    Relation::AlignTopWithPanel => top = Some(0.0),
                    Relation::AlignBottomWithPanel => bottom = Some(panel[1]),
                    Relation::AlignHorizontalCenterWithPanel => center_x = Some(panel[0] / 2.0),
                    Relation::AlignVerticalCenterWithPanel => center_y = Some(panel[1] / 2.0),
                }
            }
            let x = match (left, right, center_x) {
                (_, _, Some(c)) => c - width / 2.0,
                (Some(l), Some(r), _) => l + ((r - l) - width) / 2.0,
                (Some(l), None, _) => l,
                (None, Some(r), _) => r - width,
                (None, None, None) => 0.0,
            };
            let y = match (top, bottom, center_y) {
                (_, _, Some(c)) => c - height / 2.0,
                (Some(t), Some(b), _) => t + ((b - t) - height) / 2.0,
                (Some(t), None, _) => t,
                (None, Some(b), _) => b - height,
                (None, None, None) => 0.0,
            };
            rects[i] = Some(Rect {
                left: x,
                top: y,
                width,
                height,
            });
        }
    }
    rects
        .into_iter()
        .zip(desired)
        .map(|(rect, d)| {
            rect.unwrap_or(Rect {
                left: 0.0,
                top: 0.0,
                width: d[0],
                height: d[1],
            })
        })
        .collect()
}

#[derive(Default, Clone, Copy)]
struct PanelState {
    desired: Option<Size<Pixels>>,
}

impl Element for RelativePanelElement {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        global_id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let desired = window.with_element_state(
            global_id.expect("RelativePanel has an id"),
            |state: Option<PanelState>, _| {
                let state = state.unwrap_or_default();
                (state.desired, state)
            },
        );
        let mut style = Style::default();
        style.refine(&self.style);
        if let Some(desired) = desired {
            if style.size.width == gpui::Length::Auto {
                style.min_size.width = desired.width.into();
            }
            if style.size.height == gpui::Length::Auto {
                style.min_size.height = desired.height.into();
            }
        }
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
        let available = size(AvailableSpace::MaxContent, AvailableSpace::MaxContent);
        let mut desired = Vec::with_capacity(self.items.len());
        for item in &mut self.items {
            let measured = item.element.layout_as_root(available, window, cx);
            let m = item.margin;
            desired.push([
                f32::from(measured.width) + m.left + m.right,
                f32::from(measured.height) + m.top + m.bottom,
            ]);
        }
        let names: Vec<&str> = self.items.iter().map(|i| i.name.as_str()).collect();
        let relations: Vec<&[Relation]> =
            self.items.iter().map(|i| i.relations.as_slice()).collect();
        let panel = [f32::from(bounds.size.width), f32::from(bounds.size.height)];
        let rects = arrange(&names, &relations, &desired, panel);
        let extent = rects.iter().fold([0.0f32; 2], |acc, r| {
            [acc[0].max(r.left + r.width), acc[1].max(r.top + r.height)]
        });
        let extent = size(px(extent[0]), px(extent[1]));
        let changed = window.with_element_state(
            global_id.expect("RelativePanel has an id"),
            |state: Option<PanelState>, _| {
                let mut state = state.unwrap_or_default();
                let changed = state.desired != Some(extent)
                    && (extent.width > bounds.size.width || extent.height > bounds.size.height);
                state.desired = Some(extent);
                (changed, state)
            },
        );
        if changed {
            window.request_animation_frame();
        }
        for (item, rect) in self.items.iter_mut().zip(rects) {
            let origin = point(
                bounds.origin.x + px(rect.left + item.margin.left),
                bounds.origin.y + px(rect.top + item.margin.top),
            );
            item.element.prepaint_at(origin, window, cx);
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        _: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        for item in &mut self.items {
            item.element.paint(window, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gallery_constraints_resolve() {
        let names = ["Rectangle1", "Rectangle2", "Rectangle3", "Rectangle4"];
        let r2 = [Relation::RightOf("Rectangle1".into())];
        let r3 = [Relation::AlignRightWithPanel];
        let r4 = [
            Relation::AlignHorizontalCenterWith("Rectangle3".into()),
            Relation::Below("Rectangle3".into()),
        ];
        let relations: [&[Relation]; 4] = [&[], &r2, &r3, &r4];
        // Margin boxes: Rectangle2 has Margin="8,0,0,0", Rectangle4 Margin="0,8,0,0".
        let desired = [[50.0, 50.0], [58.0, 50.0], [50.0, 50.0], [50.0, 58.0]];
        let rects = arrange(&names, &relations, &desired, [300.0, 108.0]);
        assert_eq!((rects[1].left, rects[1].top), (50.0, 0.0));
        assert_eq!(rects[2].left, 250.0);
        assert_eq!((rects[3].left, rects[3].top), (250.0, 50.0));
    }
}
