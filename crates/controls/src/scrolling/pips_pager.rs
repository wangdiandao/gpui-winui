//! `PipsPager`.
//!
//! Port of the `PipsPager` style in `controls/dev/PipsPager/PipsPager.xaml` and
//! `PipsPager_themeresources.xaml` (microsoft-ui-xaml `winui3/release/2.5.4-experimental`)
//! and `PipsPager.cpp`. The template is a `StackPanel` with a previous-page button, a
//! clipped strip of pip buttons sized to `MaxVisiblePips`, and a next-page button. The
//! strip keeps the selected pip centered (`ScrollToCenterOfViewport`).
//!
//! Navigation buttons use `PipsPagerNavigationButtonBaseStyle`; in horizontal
//! orientation the template rotates them by -90°, which turns the up/down carets of
//! `PipsPager{Previous,Next}PageButtonGlyph` into left/right carets. Pips use
//! `PipsPagerNormalPipButtonStyle` and `PipsPagerSelectedPipButtonStyle`; a hovered pip
//! grows its glyph to `PipsPagerSelectedGlyphFontSize`.

use std::rc::Rc;

use gpui::{
    App, Axis, ElementId, FocusHandle, InteractiveElement, IntoElement, KeyDownEvent,
    ParentElement, RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_winui_core::{icons::glyphs, theme};
use gpui_winui_theme::{ResourceKey, ResourceValue, StyleKey, Theme, keys, styles};

use super::glyph_button::{GlyphButton, GlyphButtonStyle};
use crate::common::style::{StateKeys, StyleExt};

/// `PipsPagerButtonVisibility`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PipsPagerButtonVisibility {
    /// Always shown (hidden at the first or last page unless wrapping).
    Visible,
    /// Shown while the pointer is over the pager or it has keyboard focus.
    VisibleOnPointerOver,
    /// Not shown.
    #[default]
    Collapsed,
}

/// `PipsPagerWrapMode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PipsPagerWrapMode {
    /// The previous and next buttons stop at the ends.
    #[default]
    None,
    /// The previous and next buttons wrap around.
    Wrap,
}

type SelectHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// A WinUI `PipsPager`: moves through pages shown as a row of dots.
///
/// ```
/// # use gpui::{App, IntoElement, Window};
/// use gpui_winui_controls::scrolling::PipsPager;
///
/// # fn view(page: usize, set: impl Fn(usize, &mut Window, &mut App) + 'static) -> impl IntoElement {
/// PipsPager::new("photos")
///     .number_of_pages(Some(5))
///     .selected_page_index(page)
///     .on_selected_index_changed(set)
/// # }
/// ```
#[derive(IntoElement)]
pub struct PipsPager {
    id: ElementId,
    number_of_pages: Option<usize>,
    selected: usize,
    max_visible_pips: usize,
    orientation: Axis,
    previous_visibility: PipsPagerButtonVisibility,
    next_visibility: PipsPagerButtonVisibility,
    wrap: PipsPagerWrapMode,
    accessibility_label: Option<SharedString>,
    on_change: Option<SelectHandler>,
}

impl PipsPager {
    /// A pager with the `PipsPager` defaults: unbounded pages, five visible pips,
    /// horizontal, navigation buttons collapsed.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            number_of_pages: None,
            selected: 0,
            max_visible_pips: 5,
            orientation: Axis::Horizontal,
            previous_visibility: PipsPagerButtonVisibility::Collapsed,
            next_visibility: PipsPagerButtonVisibility::Collapsed,
            wrap: PipsPagerWrapMode::None,
            accessibility_label: None,
            on_change: None,
        }
    }

    /// Sets `NumberOfPages`; `None` is the unbounded `-1`.
    pub fn number_of_pages(mut self, pages: Option<usize>) -> Self {
        self.number_of_pages = pages;
        self
    }

    /// Sets `SelectedPageIndex`.
    pub fn selected_page_index(mut self, index: usize) -> Self {
        self.selected = index;
        self
    }

    /// Sets `MaxVisiblePips`.
    pub fn max_visible_pips(mut self, pips: usize) -> Self {
        self.max_visible_pips = pips;
        self
    }

    /// Sets `Orientation`.
    pub fn orientation(mut self, orientation: Axis) -> Self {
        self.orientation = orientation;
        self
    }

    /// Sets `PreviousButtonVisibility`.
    pub fn previous_button_visibility(mut self, visibility: PipsPagerButtonVisibility) -> Self {
        self.previous_visibility = visibility;
        self
    }

    /// Sets `NextButtonVisibility`.
    pub fn next_button_visibility(mut self, visibility: PipsPagerButtonVisibility) -> Self {
        self.next_visibility = visibility;
        self
    }

    /// Sets `WrapMode`.
    pub fn wrap_mode(mut self, wrap: PipsPagerWrapMode) -> Self {
        self.wrap = wrap;
        self
    }

    /// Sets the accessible name (`AutomationProperties.Name`).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Handles `SelectedIndexChanged` with the requested `SelectedPageIndex`.
    pub fn on_selected_index_changed(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

fn number(theme: &Theme, key: ResourceKey) -> f32 {
    match theme.resolve(key) {
        ResourceValue::Double(value) => *value as f32,
        ResourceValue::String(text) => text.trim().parse().unwrap_or_default(),
        _ => 0.0,
    }
}

fn glyph(theme: &Theme, key: ResourceKey) -> char {
    match theme.resolve(key) {
        ResourceValue::String(text) => text.chars().next().unwrap_or(' '),
        _ => ' ',
    }
}

fn navigation_style(theme: &Theme) -> GlyphButtonStyle {
    let style = theme.style(styles::PIPS_PAGER_NAVIGATION_BUTTON_BASE_STYLE);
    let get = |property: &str| style.and_then(|s| s.number(property)).unwrap_or_default() as f32;
    let font = get("FontSize");
    GlyphButtonStyle {
        background: StateKeys {
            normal: keys::PIPS_PAGER_NAVIGATION_BUTTON_BACKGROUND,
            pointer_over: keys::PIPS_PAGER_NAVIGATION_BUTTON_BACKGROUND_POINTER_OVER,
            pressed: keys::PIPS_PAGER_NAVIGATION_BUTTON_BACKGROUND_PRESSED,
            disabled: keys::PIPS_PAGER_NAVIGATION_BUTTON_BACKGROUND_DISABLED,
        },
        border: StateKeys {
            normal: keys::PIPS_PAGER_NAVIGATION_BUTTON_BORDER_BRUSH,
            pointer_over: keys::PIPS_PAGER_NAVIGATION_BUTTON_BORDER_BRUSH_POINTER_OVER,
            pressed: keys::PIPS_PAGER_NAVIGATION_BUTTON_BORDER_BRUSH_PRESSED,
            disabled: keys::PIPS_PAGER_NAVIGATION_BUTTON_BORDER_BRUSH_DISABLED,
        },
        foreground: StateKeys {
            normal: keys::PIPS_PAGER_NAVIGATION_BUTTON_FOREGROUND,
            pointer_over: keys::PIPS_PAGER_NAVIGATION_BUTTON_FOREGROUND_POINTER_OVER,
            pressed: keys::PIPS_PAGER_NAVIGATION_BUTTON_FOREGROUND_PRESSED,
            disabled: keys::PIPS_PAGER_NAVIGATION_BUTTON_FOREGROUND_DISABLED,
        },
        border_thickness: style
            .and_then(|s| s.thickness("BorderThickness"))
            .unwrap_or_default(),
        corner_radius: style
            .and_then(|s| s.corner_radius("CornerRadius"))
            .unwrap_or_default(),
        width: get("Width"),
        height: get("Height"),
        font_size: [font; 3],
        pressed_scale: theme.double(keys::PIPS_PAGER_NAVIGATION_BUTTON_SCALE_PRESSED) as f32,
        focus_margin: style
            .and_then(|s| s.thickness("FocusVisualMargin"))
            .unwrap_or_default(),
    }
}

fn pip_style(theme: &Theme, key: StyleKey, selected: bool, orientation: Axis) -> GlyphButtonStyle {
    let style = theme.style(key);
    let (width, height) = match orientation {
        Axis::Horizontal => (
            keys::PIPS_PAGER_HORIZONTAL_ORIENTATION_BUTTON_WIDTH,
            keys::PIPS_PAGER_HORIZONTAL_ORIENTATION_BUTTON_HEIGHT,
        ),
        Axis::Vertical => (
            keys::PIPS_PAGER_VERTICAL_ORIENTATION_BUTTON_WIDTH,
            keys::PIPS_PAGER_VERTICAL_ORIENTATION_BUTTON_HEIGHT,
        ),
    };
    let normal = if selected {
        number(theme, keys::PIPS_PAGER_SELECTED_GLYPH_FONT_SIZE)
    } else {
        number(theme, keys::PIPS_PAGER_NORMAL_GLYPH_FONT_SIZE)
    };
    let (background, border, foreground) = if selected {
        (
            keys::PIPS_PAGER_SELECTION_INDICATOR_BACKGROUND_SELECTED,
            keys::PIPS_PAGER_SELECTION_INDICATOR_BORDER_BRUSH_SELECTED,
            keys::PIPS_PAGER_SELECTION_INDICATOR_FOREGROUND_SELECTED,
        )
    } else {
        (
            keys::PIPS_PAGER_SELECTION_INDICATOR_BACKGROUND,
            keys::PIPS_PAGER_SELECTION_INDICATOR_BORDER_BRUSH,
            keys::PIPS_PAGER_SELECTION_INDICATOR_FOREGROUND,
        )
    };
    GlyphButtonStyle {
        background: StateKeys {
            normal: background,
            pointer_over: keys::PIPS_PAGER_SELECTION_INDICATOR_BACKGROUND_POINTER_OVER,
            pressed: keys::PIPS_PAGER_SELECTION_INDICATOR_BACKGROUND_PRESSED,
            disabled: keys::PIPS_PAGER_SELECTION_INDICATOR_BACKGROUND_DISABLED,
        },
        border: StateKeys {
            normal: border,
            pointer_over: keys::PIPS_PAGER_SELECTION_INDICATOR_BORDER_BRUSH_POINTER_OVER,
            pressed: keys::PIPS_PAGER_SELECTION_INDICATOR_BORDER_BRUSH_PRESSED,
            disabled: keys::PIPS_PAGER_SELECTION_INDICATOR_BORDER_BRUSH_DISABLED,
        },
        foreground: StateKeys {
            normal: foreground,
            pointer_over: keys::PIPS_PAGER_SELECTION_INDICATOR_FOREGROUND_POINTER_OVER,
            pressed: keys::PIPS_PAGER_SELECTION_INDICATOR_FOREGROUND_PRESSED,
            disabled: keys::PIPS_PAGER_SELECTION_INDICATOR_FOREGROUND_DISABLED,
        },
        border_thickness: style
            .and_then(|s| s.thickness("BorderThickness"))
            .unwrap_or_default(),
        corner_radius: style
            .and_then(|s| s.corner_radius("CornerRadius"))
            .unwrap_or_default(),
        width: theme.double(width) as f32,
        height: theme.double(height) as f32,
        // PointerOver sets PipsPagerSelectedGlyphFontSize, Pressed PipsPagerNormalGlyphFontSize.
        font_size: [
            normal,
            number(theme, keys::PIPS_PAGER_SELECTED_GLYPH_FONT_SIZE),
            number(theme, keys::PIPS_PAGER_NORMAL_GLYPH_FONT_SIZE),
        ],
        pressed_scale: 1.0,
        focus_margin: style
            .and_then(|s| s.thickness("FocusVisualMargin"))
            .unwrap_or_default(),
    }
}

/// `CalculateScrollViewerSize`.
pub(crate) fn strip_length(
    pip: f32,
    selected: f32,
    pages: Option<usize>,
    max_visible: usize,
) -> f32 {
    let shown = match pages {
        Some(0) => 0,
        Some(pages) => pages.min(max_visible),
        None => max_visible,
    };
    if shown == 0 {
        0.0
    } else {
        pip * (shown as f32 - 1.0) + selected
    }
}

#[derive(Default)]
struct PipsState {
    pointer_over: bool,
}

impl RenderOnce for PipsPager {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx).clone();
        let state =
            window.use_keyed_state((self.id.clone(), "pips"), cx, |_, _| PipsState::default());
        let pages = self.number_of_pages;
        let selected = match pages {
            Some(0) => 0,
            Some(pages) => self.selected.min(pages - 1),
            None => self.selected,
        };
        // UpdatePipsItems: unbounded pagers show at least MaxVisiblePips pips and one past
        // the selection.
        let count = match pages {
            Some(pages) => pages,
            None => (selected + 2).max(self.max_visible_pips),
        };
        let count = if self.max_visible_pips == 0 { 0 } else { count };
        let wrap = self.wrap == PipsPagerWrapMode::Wrap;
        // OnGotFocus/OnLostFocus: keyboard focus inside shows VisibleOnPointerOver buttons.
        let pointer_over = state.read(cx).pointer_over;
        let page_count = pages.map_or(-1, |p| p as i64);
        let focus_handles: Vec<FocusHandle> = (0..count)
            .map(|index| {
                window
                    .use_keyed_state(
                        (self.id.clone(), format!("pip-focus-{index}")),
                        cx,
                        |_, cx| cx.focus_handle(),
                    )
                    .read(cx)
                    .clone()
            })
            .collect();
        let focused =
            window.last_input_was_keyboard() && focus_handles.iter().any(|h| h.is_focused(window));

        // UpdateIndividualNavigationButtonVisualState.
        let button_state = |hidden_on_edge: bool, visibility: PipsPagerButtonVisibility| {
            let generally_visible = (!hidden_on_edge || (wrap && page_count > 1))
                && page_count != 0
                && self.max_visible_pips > 0;
            match visibility {
                PipsPagerButtonVisibility::Collapsed => None,
                _ if (visibility == PipsPagerButtonVisibility::Visible
                    || pointer_over
                    || focused)
                    && generally_visible =>
                {
                    Some((false, false))
                }
                _ => Some((true, !generally_visible)),
            }
        };
        let previous = button_state(selected == 0, self.previous_visibility);
        let next = button_state(
            pages.is_some_and(|p| selected + 1 == p),
            self.next_visibility,
        );

        let on_change = self.on_change.clone();
        let request = move |index: usize| {
            let on_change = on_change.clone();
            move |_: &gpui::ClickEvent, window: &mut Window, cx: &mut App| {
                // Setting `SelectedPageIndex` to its value raises nothing.
                if index != selected
                    && let Some(on_change) = &on_change
                {
                    on_change(index, window, cx);
                }
            }
        };
        let navigation = navigation_style(&theme);
        let (previous_glyph, next_glyph) = match self.orientation {
            Axis::Horizontal => (
                glyphs::CARET_LEFT_SOLID8.char(),
                glyphs::CARET_RIGHT_SOLID8.char(),
            ),
            Axis::Vertical => (
                glyph(&theme, keys::PIPS_PAGER_PREVIOUS_PAGE_BUTTON_GLYPH),
                glyph(&theme, keys::PIPS_PAGER_NEXT_PAGE_BUTTON_GLYPH),
            ),
        };
        let multi_page = !(page_count == 0 || page_count == 1);
        let previous_index = if wrap && selected == 0 {
            pages.map_or(0, |p| p.saturating_sub(1))
        } else {
            selected.saturating_sub(1)
        };
        let next_index = match pages {
            Some(p) if wrap && selected + 1 == p => 0,
            Some(p) => (selected + 1).min(p.saturating_sub(1)),
            None => selected + 1,
        };

        let pip_normal = pip_style(
            &theme,
            styles::PIPS_PAGER_NORMAL_PIP_BUTTON_STYLE,
            false,
            self.orientation,
        );
        let pip_selected = pip_style(
            &theme,
            styles::PIPS_PAGER_SELECTED_PIP_BUTTON_STYLE,
            true,
            self.orientation,
        );
        let (pip_along, pip_across) = match self.orientation {
            Axis::Horizontal => (pip_normal.width, pip_normal.height),
            Axis::Vertical => (pip_normal.height, pip_normal.width),
        };
        let strip = strip_length(pip_along, pip_along, pages, self.max_visible_pips);
        // ScrollToCenterOfViewport.
        let total = pip_along * count as f32;
        let offset = (selected as f32 * pip_along + pip_along / 2.0 - strip / 2.0)
            .clamp(0.0, (total - strip).max(0.0));

        let mut pips = div().absolute().flex();
        pips = match self.orientation {
            Axis::Horizontal => pips.flex_row().top_0().left(px(-offset)),
            Axis::Vertical => pips.flex_col().left_0().top(px(-offset)),
        };
        for (index, focus) in focus_handles.iter().enumerate() {
            let is_selected = index == selected;
            let style = if is_selected {
                pip_selected.clone()
            } else {
                pip_normal.clone()
            };
            let pip = GlyphButton::new(
                (self.id.clone(), format!("pip-{index}")),
                glyph(
                    &theme,
                    if is_selected {
                        keys::PIPS_PAGER_SELECTED_GLYPH
                    } else {
                        keys::PIPS_PAGER_NORMAL_GLYPH
                    },
                ),
                style,
            )
            .label(format!("Page {}", index + 1))
            .selected(is_selected)
            .focus(focus)
            // Tab enters the strip at the selected pip (OnPipsAreaGettingFocus).
            .tab_stop(is_selected)
            .on_click(request(index));
            pips = pips.child(pip);
        }
        let mut viewport = div().relative().overflow_hidden().flex_none();
        viewport = match self.orientation {
            Axis::Horizontal => viewport.w(px(strip)).h(px(pip_across)),
            Axis::Vertical => viewport.h(px(strip)).w(px(pip_across)),
        };
        let viewport = viewport.child(pips);

        let nav_button = |name: &'static str,
                          label: &'static str,
                          glyph: char,
                          visual: Option<(bool, bool)>,
                          target: usize| {
            visual.map(|(hidden, disabled)| {
                let mut button =
                    GlyphButton::new((self.id.clone(), name), glyph, navigation.clone())
                        .label(label)
                        .hidden(hidden)
                        .disabled(disabled);
                if multi_page {
                    button = button.on_click(request(target));
                }
                button
            })
        };

        let hover_state = state.clone();
        let key_handles = focus_handles.clone();
        let mut root = div()
            .id(self.id.clone())
            .flex()
            .items_center()
            .flex_none()
            .role(gpui::Role::Menu)
            .aria_label(self.accessibility_label.unwrap_or_else(|| "Pager".into()))
            .on_hover(move |hovered, _, cx| {
                hover_state.update(cx, |state, cx| {
                    state.pointer_over = *hovered;
                    cx.notify();
                })
            })
            // OnKeyDown: arrows move focus between pips.
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                let previous = matches!(event.keystroke.key.as_str(), "left" | "up");
                let next = matches!(event.keystroke.key.as_str(), "right" | "down");
                if !previous && !next {
                    return;
                }
                if let Some(current) = key_handles.iter().position(|h| h.is_focused(window)) {
                    let target = if previous {
                        current.checked_sub(1)
                    } else {
                        (current + 1 < key_handles.len()).then_some(current + 1)
                    };
                    if let Some(target) = target {
                        key_handles[target].focus(window, cx);
                    }
                    cx.stop_propagation();
                }
            });
        root = match self.orientation {
            Axis::Horizontal => root.flex_row(),
            Axis::Vertical => root.flex_col(),
        };
        root.children(nav_button(
            "PreviousPageButton",
            "Previous Page",
            previous_glyph,
            previous,
            previous_index,
        ))
        .child(viewport)
        .children(nav_button(
            "NextPageButton",
            "Next Page",
            next_glyph,
            next,
            next_index,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strip_shows_at_most_max_visible_pips() {
        assert_eq!(strip_length(12.0, 12.0, Some(10), 5), 60.0);
        assert_eq!(strip_length(12.0, 12.0, Some(3), 5), 36.0);
        assert_eq!(strip_length(12.0, 12.0, None, 5), 60.0);
        assert_eq!(strip_length(12.0, 12.0, Some(0), 5), 0.0);
    }
}
