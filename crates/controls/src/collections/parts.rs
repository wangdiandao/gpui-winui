//! Small parts shared by the collection controls.

use std::{cell::RefCell, collections::HashMap, rc::Rc};

use gpui::{
    AnyElement, App, Bounds, Div, ElementId, Entity, Hsla, IntoElement, ParentElement, Pixels,
    SharedString, Styled, Window, canvas, div, px,
};
use gpui_winui_core::{paint::hsla, text::TextSpec};
use gpui_winui_theme::{ResourceKey, ResourceValue, Theme};

/// Builds the element for the item at an index (an `ItemTemplate`).
pub type ItemTemplate = Rc<dyn Fn(usize, &mut Window, &mut App) -> AnyElement>;

/// An index callback (`ItemClick`, `ItemInvoked`, ...).
pub type IndexHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// `HorizontalContentAlignment` of an item container.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ContentAlignment {
    /// `Left`.
    Left,
    /// `Center`.
    Center,
    /// `Right`.
    Right,
    /// `Stretch`.
    #[default]
    Stretch,
}

/// The color of a brush resource.
pub(crate) fn color(theme: &Theme, key: ResourceKey) -> Hsla {
    hsla(theme.color(key))
}

/// A string resource such as a glyph.
pub(crate) fn string(theme: &Theme, key: ResourceKey) -> Option<&'static str> {
    match theme.resolve(key) {
        ResourceValue::String(value) => Some(value),
        _ => None,
    }
}

/// A `FontIcon`: `glyph` in `SymbolThemeFontFamily` at `size`, centered in a box
/// of `size`, as XAML lays out a font icon.
pub(crate) fn font_icon(
    theme: &Theme,
    glyph: impl Into<SharedString>,
    size: f32,
    color: Hsla,
) -> Div {
    let spec = TextSpec::symbol(theme, size);
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(size))
        .font(spec.font())
        .text_size(spec.size)
        .line_height(px(size))
        .text_color(color)
        .child(glyph.into())
}

/// The width an element had in the last frame, for layouts that need it
/// (`UniformGridLayout`, `LinedFlowLayout`, `ItemsWrapGrid`).
pub(crate) fn measured_width(
    id: impl Into<ElementId>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<Option<Pixels>> {
    window.use_keyed_state(id, cx, |_, _| None)
}

/// An absolutely positioned probe that records its parent's width into `state`
/// and re-renders when it changes.
pub(crate) fn width_probe(state: Entity<Option<Pixels>>) -> impl IntoElement {
    canvas(
        move |bounds: Bounds<Pixels>, _, cx| {
            state.update(cx, |width, cx| {
                if *width != Some(bounds.size.width) {
                    *width = Some(bounds.size.width);
                    cx.notify();
                }
            });
        },
        |_, _, _, _| {},
    )
    .absolute()
    .inset_0()
    .size_full()
}

/// Bounds of realized items in the last frame, for XY keyboard navigation and
/// scrolling an item into view.
#[derive(Clone, Default)]
pub(crate) struct ItemBounds(Rc<RefCell<HashMap<usize, Bounds<Pixels>>>>);

impl ItemBounds {
    /// A probe that records the bounds of item `index`.
    pub(crate) fn probe(&self, index: usize) -> impl IntoElement {
        let map = self.0.clone();
        canvas(
            move |bounds: Bounds<Pixels>, _, _| {
                map.borrow_mut().insert(index, bounds);
            },
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0()
        .size_full()
    }

    /// The last known bounds of item `index`.
    pub(crate) fn get(&self, index: usize) -> Option<Bounds<Pixels>> {
        self.0.borrow().get(&index).copied()
    }

    /// The nearest item from `from` in a direction (`dx`, `dy` in -1..=1), as XY
    /// focus navigation picks it: the item whose center is closest along the
    /// direction and overlaps the most across it.
    pub(crate) fn nearest(&self, from: usize, dx: i32, dy: i32) -> Option<usize> {
        let map = self.0.borrow();
        let origin = *map.get(&from)?;
        let center = origin.center();
        map.iter()
            .filter(|(index, _)| **index != from)
            .filter_map(|(index, bounds)| {
                let c = bounds.center();
                let along =
                    f32::from(c.x - center.x) * dx as f32 + f32::from(c.y - center.y) * dy as f32;
                if along <= 1.0 {
                    return None;
                }
                let across = if dx != 0 {
                    (f32::from(c.y - center.y)).abs()
                } else {
                    (f32::from(c.x - center.x)).abs()
                };
                Some((*index, along + across * 2.0))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(index, _)| index)
    }
}

/// Lays out `children` with `ContentAlignment` inside a flex row container.
pub(crate) fn align_content(content: AnyElement, alignment: ContentAlignment) -> Div {
    let wrapper = div().flex().min_w_0();
    match alignment {
        ContentAlignment::Stretch => wrapper.flex_1().child(div().w_full().child(content)),
        ContentAlignment::Left => wrapper.flex_1().justify_start().child(content),
        ContentAlignment::Center => wrapper.flex_1().justify_center().child(content),
        ContentAlignment::Right => wrapper.flex_1().justify_end().child(content),
    }
}
