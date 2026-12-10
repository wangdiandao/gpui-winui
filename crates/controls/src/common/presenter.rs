//! A `ContentPresenter`/`Border` equivalent: chrome painted behind content, with
//! padding, foreground, text style, and the system focus visual.

use gpui::{
    AnyElement, Bounds, IntoElement, ParentElement, Pixels, Styled, Window, canvas, div, px,
};
use gpui_winui_core::{
    focus::paint_focus_visual,
    paint::{Chrome, hsla},
    text::TextSpec,
};
use gpui_winui_theme::{Color, CornerRadius, Theme, Thickness};

/// Everything a presenter needs to draw one frame.
pub struct Presenter {
    /// Background, border, and corner radius.
    pub chrome: Chrome,
    /// Content padding.
    pub padding: Thickness,
    /// Text color for the content.
    pub foreground: Color,
    /// Font for the content.
    pub text: TextSpec,
    /// `Some(FocusVisualMargin)` when the focus visual is shown.
    pub focus_visual: Option<Thickness>,
}

impl Presenter {
    /// Wraps `element` so that it paints the chrome first and lays out its children
    /// inside the padding with the presenter's text style.
    pub fn apply<E: ParentElement + Styled>(self, element: E, theme: &Theme, window: &Window) -> E {
        let Presenter {
            chrome,
            padding,
            foreground,
            text,
            focus_visual,
        } = self;
        let radius: CornerRadius = chrome.corner_radius;
        // XAML lays out content inside the border and then the padding.
        let border = chrome.border_thickness;
        let focus_theme = focus_visual.map(|margin| (margin, theme.clone()));
        let line_height = text.line_height(window);
        element
            .relative()
            .child(
                canvas(
                    |bounds, _, _| bounds,
                    move |bounds: Bounds<Pixels>, _, window, _| {
                        chrome.paint(bounds, window);
                        if let Some((margin, theme)) = &focus_theme {
                            paint_focus_visual(bounds, radius, *margin, theme, window);
                        }
                    },
                )
                .absolute()
                .inset_0()
                .size_full(),
            )
            .pl(px(border.left + padding.left))
            .pt(px(border.top + padding.top))
            .pr(px(border.right + padding.right))
            .pb(px(border.bottom + padding.bottom))
            .font(text.font())
            .text_size(text.size)
            .line_height(line_height)
            .text_color(hsla(foreground))
    }
}

/// A layer that paints `chrome` into its parent's bounds, plus the focus visual
/// when `focus_visual` holds its `FocusVisualMargin`. Add it as the first child of a
/// `relative()` element.
pub fn chrome_layer_with_focus(
    chrome: Chrome,
    focus_visual: Option<Thickness>,
    theme: &Theme,
) -> impl IntoElement + use<> {
    let radius = chrome.corner_radius;
    let focus = focus_visual.map(|margin| (margin, theme.clone()));
    canvas(
        |bounds, _, _| bounds,
        move |bounds: Bounds<Pixels>, _, window, _| {
            chrome.paint(bounds, window);
            if let Some((margin, theme)) = &focus {
                paint_focus_visual(bounds, radius, *margin, theme, window);
            }
        },
    )
    .absolute()
    .inset_0()
    .size_full()
}

/// Content of a content control: an element or a text label.
pub enum Content {
    /// A string, rendered as a `TextBlock`.
    Text(gpui::SharedString),
    /// Any element.
    Element(AnyElement),
}

impl Content {
    /// Converts into an element.
    pub fn into_any(self) -> AnyElement {
        match self {
            Self::Text(text) => div().child(text).into_any_element(),
            Self::Element(element) => element,
        }
    }
}

impl From<&'static str> for Content {
    fn from(text: &'static str) -> Self {
        Self::Text(text.into())
    }
}

impl From<String> for Content {
    fn from(text: String) -> Self {
        Self::Text(text.into())
    }
}

impl From<gpui::SharedString> for Content {
    fn from(text: gpui::SharedString) -> Self {
        Self::Text(text)
    }
}

impl From<AnyElement> for Content {
    fn from(element: AnyElement) -> Self {
        Self::Element(element)
    }
}

/// An absolutely positioned layer that paints `chrome` behind its siblings. Add it
/// as the first child of a `relative()` element.
pub fn chrome_layer(chrome: Chrome) -> impl IntoElement {
    canvas(
        |bounds, _, _| bounds,
        move |bounds: Bounds<Pixels>, _, window, _| chrome.paint(bounds, window),
    )
    .absolute()
    .inset_0()
    .size_full()
}
