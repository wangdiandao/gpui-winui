//! `HorizontalAlignment` and `VerticalAlignment` of a child inside the space a panel
//! arranges it in.

use gpui::{AnyElement, IntoElement, ParentElement, Styled, div};

/// `HorizontalAlignment`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum HorizontalAlignment {
    /// `Left`.
    Left,
    /// `Center`.
    #[default]
    Center,
    /// `Right`.
    Right,
    /// `Stretch`.
    Stretch,
}

impl HorizontalAlignment {
    /// Aligns the children of a column flex container.
    pub(crate) fn apply<E: Styled>(self, element: E) -> E {
        match self {
            Self::Left => element.items_start(),
            Self::Center => element.items_center(),
            Self::Right => element.items_end(),
            Self::Stretch => element.items_stretch(),
        }
    }
}

/// `VerticalAlignment`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum VerticalAlignment {
    /// `Top`.
    Top,
    /// `Center`.
    #[default]
    Center,
    /// `Bottom`.
    Bottom,
    /// `Stretch`.
    Stretch,
}

/// Wraps `element` in a cell that fills the space it is arranged in and aligns the
/// element as XAML's `ArrangeOverride` does for the given alignments.
pub(crate) fn align(
    horizontal: HorizontalAlignment,
    vertical: VerticalAlignment,
    element: AnyElement,
) -> AnyElement {
    if horizontal == HorizontalAlignment::Stretch && vertical == VerticalAlignment::Stretch {
        // A one-cell CSS grid stretches an auto-sized item in both directions.
        return div()
            .size_full()
            .grid()
            .grid_cols(1)
            .grid_rows(1)
            .child(element)
            .into_any_element();
    }
    let cell = div().size_full().flex().flex_col();
    let cell = horizontal.apply(cell);
    let cell = match vertical {
        VerticalAlignment::Top | VerticalAlignment::Stretch => cell.justify_start(),
        VerticalAlignment::Center => cell.justify_center(),
        VerticalAlignment::Bottom => cell.justify_end(),
    };
    if vertical == VerticalAlignment::Stretch {
        cell.child(div().flex_1().flex().flex_col().child(element))
            .into_any_element()
    } else {
        cell.child(element).into_any_element()
    }
}
