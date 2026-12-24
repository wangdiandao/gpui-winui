//! `PagerControl`.
//!
//! Port of the `PagerControl` style in `controls/dev/PagerControl/PagerControl.xaml` and
//! `PagerControl_themeresources.xaml` (microsoft-ui-xaml `winui3/release/2.5.4-experimental`)
//! and `PagerControl.cpp`. The template is a three-column grid: first/previous buttons,
//! the page selector, and next/last buttons. The selector is either the `BoxPanels`
//! (prefix text, a `NumberBox` or `ComboBox`, suffix text, and the page count) or the number panel
//! (`ButtonPanel` mode: page buttons with ellipses and an accent underline under the
//! selected page).
//!
//! Navigation buttons use `PagerControlPageNavigationButtonStyle` on top of the default
//! `Button` style; number panel buttons use `PagerControlNumberPanelButtonStyle`.

use std::rc::Rc;

use gpui::{
    App, ClickEvent, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    SharedString, StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder as _, px,
};
use gpui_winui_core::{
    icons::glyphs,
    paint::{Chrome, hsla},
    text::{TextSpec, TypeRamp},
    theme,
};
use gpui_winui_theme::{Brush, Theme, keys, styles};

use super::glyph_button::{GlyphButton, GlyphButtonStyle};
use crate::{
    basic_input::ComboBox,
    common::{
        pointer::{keyboard_focused, pointer_state, track_pointer},
        presenter::Presenter,
        style::{StateKeys, StyleExt},
    },
    text::NumberBox,
};

/// `Margin="5,0,5,0"` of the prefix and page-count `TextBlock`s, `5,0,0,0` of the suffix,
/// and `StackLayout Spacing="5"` of the number panel.
const TEXT_GAP: f32 = 5.0;
/// `NumberPanelCurrentPageIndicator`: `Height="2"`, `RadiusX/Y="1"`.
const INDICATOR_HEIGHT: f32 = 2.0;
/// `SymbolIcon` draws its glyph at a fixed 20 px.
const SYMBOL_ICON_FONT_SIZE: f32 = 20.0;
/// `PagerControlNumberPanelButtonStyle`'s `MinHeight="20"`.
const NUMBER_PANEL_BUTTON_MIN_HEIGHT: f32 = 20.0;

/// `PagerControlDisplayMode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PagerControlDisplayMode {
    /// Picks the page selector from the page count.
    #[default]
    Auto,
    /// A `NumberBox` to type the page.
    NumberBox,
    /// A `ComboBox` listing the pages.
    ComboBox,
    /// Numbered page buttons.
    ButtonPanel,
}

/// `PagerControlButtonVisibility`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PagerControlButtonVisibility {
    /// Always shown (disabled at the edge).
    #[default]
    Visible,
    /// Hidden when the selection is at the corresponding edge.
    HiddenOnEdge,
    /// Not shown.
    Hidden,
}

type SelectHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;
type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A WinUI `PagerControl`: moves through the pages of a list.
///
/// ```
/// # use gpui::{App, IntoElement, Window};
/// use gpui_winui_controls::scrolling::PagerControl;
///
/// # fn view(page: usize, set: impl Fn(usize, &mut Window, &mut App) + 'static) -> impl IntoElement {
/// PagerControl::new("results")
///     .number_of_pages(Some(12))
///     .selected_page_index(page)
///     .on_selected_index_changed(set)
/// # }
/// ```
#[derive(IntoElement)]
pub struct PagerControl {
    id: ElementId,
    display_mode: PagerControlDisplayMode,
    number_of_pages: Option<usize>,
    selected: usize,
    first: PagerControlButtonVisibility,
    previous: PagerControlButtonVisibility,
    next: PagerControlButtonVisibility,
    last: PagerControlButtonVisibility,
    always_show_first_last: bool,
    prefix: SharedString,
    suffix: SharedString,
    accessibility_label: Option<SharedString>,
    on_change: Option<SelectHandler>,
}

impl PagerControl {
    /// A pager with the `PagerControl` defaults.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            display_mode: PagerControlDisplayMode::Auto,
            number_of_pages: Some(0),
            selected: 0,
            first: PagerControlButtonVisibility::Visible,
            previous: PagerControlButtonVisibility::Visible,
            next: PagerControlButtonVisibility::Visible,
            last: PagerControlButtonVisibility::Visible,
            always_show_first_last: true,
            prefix: SharedString::default(),
            suffix: SharedString::default(),
            accessibility_label: None,
            on_change: None,
        }
    }

    /// Sets `DisplayMode`.
    pub fn display_mode(mut self, mode: PagerControlDisplayMode) -> Self {
        self.display_mode = mode;
        self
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

    /// Sets `FirstButtonVisibility`.
    pub fn first_button_visibility(mut self, visibility: PagerControlButtonVisibility) -> Self {
        self.first = visibility;
        self
    }

    /// Sets `PreviousButtonVisibility`.
    pub fn previous_button_visibility(mut self, visibility: PagerControlButtonVisibility) -> Self {
        self.previous = visibility;
        self
    }

    /// Sets `NextButtonVisibility`.
    pub fn next_button_visibility(mut self, visibility: PagerControlButtonVisibility) -> Self {
        self.next = visibility;
        self
    }

    /// Sets `LastButtonVisibility`.
    pub fn last_button_visibility(mut self, visibility: PagerControlButtonVisibility) -> Self {
        self.last = visibility;
        self
    }

    /// Sets `ButtonPanelAlwaysShowFirstLastPageIndex`.
    pub fn button_panel_always_show_first_last_page_index(mut self, show: bool) -> Self {
        self.always_show_first_last = show;
        self
    }

    /// Sets `PrefixText`.
    pub fn prefix_text(mut self, text: impl Into<SharedString>) -> Self {
        self.prefix = text.into();
        self
    }

    /// Sets `SuffixText`.
    pub fn suffix_text(mut self, text: impl Into<SharedString>) -> Self {
        self.suffix = text.into();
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

/// An entry of `TemplateSettings.NumberPanelItems`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PanelItem {
    /// A page button showing this one-based page number.
    Page(usize),
    /// A `SymbolIcon` with `Symbol.More`.
    Ellipsis,
}

/// `UpdateNumberPanel`: the number panel items and the index of the underlined one.
pub(crate) fn number_panel(
    pages: Option<usize>,
    selected: usize,
    always_show_first_last: bool,
) -> (Vec<PanelItem>, usize) {
    use PanelItem::{Ellipsis, Page};
    match pages {
        None => {
            if selected < 3 {
                ((1..=5).map(Page).collect(), selected)
            } else {
                (
                    vec![
                        Page(1),
                        Ellipsis,
                        Page(selected),
                        Page(selected + 1),
                        Page(selected + 2),
                    ],
                    3,
                )
            }
        }
        Some(n) if n < 8 => ((1..=n.min(7)).map(Page).collect(), selected),
        Some(n) if selected < 4 => {
            let mut items: Vec<_> = (1..=5).map(Page).collect();
            if always_show_first_last {
                items.extend([Ellipsis, Page(n)]);
            }
            (items, selected)
        }
        Some(n) if selected >= n - 4 => {
            let mut items = Vec::new();
            if always_show_first_last {
                items.extend([Page(1), Ellipsis]);
            }
            items.extend((n - 4..=n).map(Page));
            let index = if always_show_first_last {
                selected + 7 - n
            } else {
                selected + 5 - n
            };
            (items, index)
        }
        Some(n) => {
            let mut items = Vec::new();
            if always_show_first_last {
                items.extend([Page(1), Ellipsis]);
            }
            items.extend([Page(selected), Page(selected + 1), Page(selected + 2)]);
            if always_show_first_last {
                items.extend([Ellipsis, Page(n)]);
            }
            (items, if always_show_first_last { 3 } else { 1 })
        }
    }
}

fn navigation_style(theme: &Theme) -> GlyphButtonStyle {
    let style = theme.control_style(
        "Button",
        Some(styles::PAGER_CONTROL_PAGE_NAVIGATION_BUTTON_STYLE),
    );
    let font = style.number("FontSize").unwrap_or_default() as f32;
    GlyphButtonStyle {
        // Background="Transparent" in Normal; the template has no border.
        background: StateKeys {
            normal: keys::SUBTLE_FILL_COLOR_TRANSPARENT_BRUSH,
            pointer_over: keys::PAGER_CONTROL_PAGE_NAVIGATION_BUTTON_BACKGROUND_POINTER_OVER,
            pressed: keys::PAGER_CONTROL_PAGE_NAVIGATION_BUTTON_BACKGROUND_PRESSED,
            disabled: keys::PAGER_CONTROL_PAGE_NAVIGATION_BUTTON_BACKGROUND_DISABLED,
        },
        border: StateKeys {
            normal: keys::SUBTLE_FILL_COLOR_TRANSPARENT_BRUSH,
            pointer_over: keys::SUBTLE_FILL_COLOR_TRANSPARENT_BRUSH,
            pressed: keys::SUBTLE_FILL_COLOR_TRANSPARENT_BRUSH,
            disabled: keys::SUBTLE_FILL_COLOR_TRANSPARENT_BRUSH,
        },
        foreground: StateKeys {
            normal: keys::BUTTON_FOREGROUND,
            pointer_over: keys::PAGER_CONTROL_PAGE_NAVIGATION_BUTTON_FOREGROUND_POINTER_OVER,
            pressed: keys::PAGER_CONTROL_PAGE_NAVIGATION_BUTTON_FOREGROUND_PRESSED,
            disabled: keys::PAGER_CONTROL_PAGE_NAVIGATION_BUTTON_FOREGROUND_DISABLED,
        },
        border_thickness: Default::default(),
        corner_radius: style.corner_radius("CornerRadius").unwrap_or_default(),
        width: style.number("Width").unwrap_or_default() as f32,
        height: style.number("Height").unwrap_or_default() as f32,
        font_size: [font; 3],
        pressed_scale: 1.0,
        focus_margin: style.thickness("FocusVisualMargin").unwrap_or_default(),
    }
}

/// A number panel button (`PagerControlNumberPanelButtonStyle`).
#[derive(IntoElement)]
struct PanelButton {
    id: ElementId,
    page: usize,
    current: bool,
    on_click: ClickHandler,
}

impl RenderOnce for PanelButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx).clone();
        let style = theme.control_style(
            "Button",
            Some(styles::PAGER_CONTROL_NUMBER_PANEL_BUTTON_STYLE),
        );
        let pointer = pointer_state((self.id.clone(), "pointer"), window, cx);
        let focus = window
            .use_keyed_state((self.id.clone(), "focus"), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let state = pointer.read(cx).common_state(false);
        let background = StateKeys {
            normal: keys::SUBTLE_FILL_COLOR_TRANSPARENT_BRUSH,
            pointer_over: keys::PAGER_CONTROL_PAGE_NAVIGATION_BUTTON_BACKGROUND_POINTER_OVER,
            pressed: keys::PAGER_CONTROL_PAGE_NAVIGATION_BUTTON_BACKGROUND_PRESSED,
            disabled: keys::PAGER_CONTROL_PAGE_NAVIGATION_BUTTON_BACKGROUND_DISABLED,
        };
        let foreground = StateKeys {
            normal: keys::BUTTON_FOREGROUND,
            pointer_over: keys::PAGER_CONTROL_PAGE_NAVIGATION_BUTTON_FOREGROUND_POINTER_OVER,
            pressed: keys::PAGER_CONTROL_PAGE_NAVIGATION_BUTTON_FOREGROUND_PRESSED,
            disabled: keys::PAGER_CONTROL_PAGE_NAVIGATION_BUTTON_FOREGROUND_DISABLED,
        };
        let presenter = Presenter {
            chrome: Chrome {
                background: background.brush(&theme, state),
                background_sizing: style.background_sizing(),
                // The default Button style's BorderBrush/BorderThickness still apply.
                border_brush: style
                    .brush("BorderBrush")
                    .unwrap_or(Brush::Solid(Default::default())),
                border_thickness: style.thickness("BorderThickness").unwrap_or_default(),
                corner_radius: style.corner_radius("CornerRadius").unwrap_or_default(),
            },
            padding: style.thickness("Padding").unwrap_or_default(),
            foreground: foreground.color(&theme, state),
            text: TextSpec::control(&theme),
            focus_visual: keyboard_focused(&focus, window).then(|| {
                style
                    .thickness("FocusVisualMargin")
                    .unwrap_or(gpui_winui_theme::Thickness::uniform(-3.0))
            }),
        };
        let on_click = self.on_click.clone();
        let button = gpui_base::Button::new(self.id.clone())
            .track_focus(&focus)
            .accessibility_label(format!("Page {}", self.page))
            .when(self.current, |button| button.aria_selected(true))
            .on_click(move |event, window, cx| on_click(event, window, cx));
        let button = track_pointer(button, &pointer);
        presenter
            .apply(button, &theme, window)
            .flex_none()
            .min_w(px(
                theme.double(keys::PAGER_CONTROL_NUMBER_PANEL_BUTTON_WIDTH) as f32,
            ))
            .min_h(px(NUMBER_PANEL_BUTTON_MIN_HEIGHT))
            .child(self.page.to_string())
    }
}

/// `c_AutoDisplayModeNumberOfPagesThreshold` (`PagerControl.cpp`).
const AUTO_DISPLAY_MODE_NUMBER_OF_PAGES_THRESHOLD: usize = 10;
/// `c_infiniteModeComboBoxItemsIncrement` (`PagerControl.cpp`).
const INFINITE_MODE_COMBO_BOX_ITEMS_INCREMENT: usize = 100;

/// `UpdateDisplayModeAutoState`: the `ComboBox` below the threshold, the `NumberBox`
/// otherwise and when the page count is unknown.
fn auto_display_mode(pages: Option<usize>) -> PagerControlDisplayMode {
    match pages {
        Some(n) if n < AUTO_DISPLAY_MODE_NUMBER_OF_PAGES_THRESHOLD => {
            PagerControlDisplayMode::ComboBox
        }
        _ => PagerControlDisplayMode::NumberBox,
    }
}

/// `UpdateTemplateSettingElementLists`: the `ComboBox` entries `1..=NumberOfPages`; an
/// unbounded pager lists pages in increments of 100 that always include the selection.
fn combo_box_pages(pages: Option<usize>, selected: usize) -> Vec<SharedString> {
    let count = pages.unwrap_or_else(|| {
        (selected / INFINITE_MODE_COMBO_BOX_ITEMS_INCREMENT + 1)
            * INFINITE_MODE_COMBO_BOX_ITEMS_INCREMENT
    });
    (1..=count).map(|page| page.to_string().into()).collect()
}

impl RenderOnce for PagerControl {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx).clone();
        let pages = self.number_of_pages;
        let selected = match pages {
            None => self.selected,
            Some(n) => self.selected.min(n.saturating_sub(1)),
        };
        let mode = match self.display_mode {
            // UpdateDisplayModeAutoState: the ComboBox below
            // `c_AutoDisplayModeNumberOfPagesThreshold` (10) pages, otherwise the NumberBox.
            PagerControlDisplayMode::Auto => auto_display_mode(pages),
            mode => mode,
        };
        // `SelectedPageIndex` stays inside the pages, and setting it to the page that is
        // already selected raises nothing.
        let on_change = self.on_change.clone();
        let change: SelectHandler = Rc::new(move |index, window, cx| {
            let index = pages.map_or(index, |n| index.min(n.saturating_sub(1)));
            if index != selected
                && let Some(on_change) = &on_change
            {
                on_change(index, window, cx);
            }
        });
        let clicked = change.clone();
        let request = move |index: usize| {
            let change = clicked.clone();
            move |_: &ClickEvent, window: &mut Window, cx: &mut App| change(index, window, cx)
        };
        let page_count = pages.map_or(-1, |n| n as i64);
        let selected_i = selected as i64;
        // UpdateOnEdgeButtonVisualStates.
        let at_start = selected == 0;
        let at_end = selected_i >= page_count - 1;
        let first_disabled = at_start;
        let previous_disabled = at_start;
        let next_disabled = !at_start && at_end && pages.is_some();
        let last_disabled = !at_start && at_end;
        let visibility = |visibility: PagerControlButtonVisibility, on_edge: bool| match visibility
        {
            PagerControlButtonVisibility::Visible => Some(false),
            PagerControlButtonVisibility::Hidden => None,
            PagerControlButtonVisibility::HiddenOnEdge => Some(on_edge),
        };
        let navigation = navigation_style(&theme);
        let button = |name: &'static str,
                      label: &'static str,
                      glyph: char,
                      visible: Option<bool>,
                      disabled: bool,
                      target: usize| {
            visible.map(|hidden| {
                GlyphButton::new((self.id.clone(), name), glyph, navigation.clone())
                    .label(label)
                    .hidden(hidden)
                    .disabled(disabled || hidden)
                    .on_click(request(target))
            })
        };
        let last_index = pages.map_or(0, |n| n.saturating_sub(1));
        // Columns `*`, `Auto`, `*`: the side columns share any extra width.
        let left = div()
            .flex_grow(1.0)
            .flex_shrink_0()
            .justify_end()
            .flex()
            .flex_row()
            .children(button(
                "FirstPageButton",
                "First page",
                glyphs::PREVIOUS.char(),
                visibility(self.first, at_start),
                first_disabled,
                0,
            ))
            .children(button(
                "PreviousPageButton",
                "Previous page",
                glyphs::CHEVRON_LEFT.char(),
                visibility(self.previous, at_start),
                previous_disabled,
                selected.saturating_sub(1),
            ));
        // InfiniteItems collapses the last-page button.
        let right = div()
            .flex_grow(1.0)
            .flex_shrink_0()
            .justify_start()
            .flex()
            .flex_row()
            .children(button(
                "NextPageButton",
                "Next page",
                glyphs::CHEVRON_RIGHT.char(),
                visibility(self.next, selected_i == page_count - 1),
                next_disabled,
                selected + 1,
            ))
            .children(
                button(
                    "LastPageButton",
                    "Last page",
                    glyphs::NEXT.char(),
                    visibility(self.last, selected_i == page_count - 1),
                    last_disabled,
                    last_index,
                )
                .filter(|_| pages.is_some()),
            );

        let body = TextSpec::ramp(&theme, TypeRamp::Body);
        let line_height = body.line_height(window);
        let text = |content: SharedString| {
            div()
                .font(body.font())
                .text_size(body.size)
                .line_height(line_height)
                .child(content)
        };
        let middle = match mode {
            PagerControlDisplayMode::ButtonPanel => {
                let (items, underline) = number_panel(pages, selected, self.always_show_first_last);
                let ellipsis = TextSpec::symbol(&theme, SYMBOL_ICON_FONT_SIZE);
                let mut panel = div()
                    .relative()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(TEXT_GAP));
                for (index, item) in items.into_iter().enumerate() {
                    let cell = match item {
                        PanelItem::Page(page) => {
                            let on_click: ClickHandler = Rc::new(request(page - 1));
                            let mut cell = div().relative().child(PanelButton {
                                id: (self.id.clone(), format!("page-{page}")).into(),
                                page,
                                current: index == underline,
                                on_click,
                            });
                            if index == underline {
                                // NumberPanelCurrentPageIndicator, under the selected button.
                                cell = cell.child(
                                    div()
                                        .absolute()
                                        .left_0()
                                        .right_0()
                                        .bottom_0()
                                        .h(px(INDICATOR_HEIGHT))
                                        .rounded(px(INDICATOR_HEIGHT / 2.0))
                                        .bg(hsla(theme.color(
                                            keys::PAGER_CONTROL_SELECTION_INDICATOR_FOREGROUND,
                                        ))),
                                );
                            }
                            cell.into_any_element()
                        }
                        PanelItem::Ellipsis => div()
                            .font(ellipsis.font())
                            .text_size(ellipsis.size)
                            .line_height(ellipsis.size)
                            .text_color(hsla(theme.color(keys::TEXT_FILL_COLOR_PRIMARY_BRUSH)))
                            .child(glyphs::MORE.char().to_string())
                            .into_any_element(),
                    };
                    panel = panel.child(cell);
                }
                panel.into_any_element()
            }
            _ => {
                let label = self
                    .accessibility_label
                    .clone()
                    .unwrap_or_else(|| "Page".into());
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .child(text(self.prefix.clone()).mx(px(TEXT_GAP)))
                    .child(if mode == PagerControlDisplayMode::ComboBox {
                        // ComboBoxDisplay: ItemsSource is TemplateSettings.Pages
                        // (FillComboBoxCollectionToSize), and ComboBoxSelectionChanged sets
                        // SelectedPageIndex to the selected index.
                        ComboBox::new((self.id.clone(), "ComboBoxDisplay"))
                            .accessibility_label(label)
                            .items(combo_box_pages(pages, selected))
                            .selected_index(Some(selected))
                            .on_selection_changed(move |index, window, cx| {
                                if let Some(index) = index {
                                    change(index, window, cx);
                                }
                            })
                            .into_any_element()
                    } else {
                        NumberBox::new((self.id.clone(), "NumberBoxDisplay"))
                            .accessibility_label(label)
                            .value((selected + 1) as f64)
                            .minimum(1.0)
                            .maximum(pages.map_or(f64::INFINITY, |n| n as f64))
                            .small_change(1.0)
                            .large_change(5.0)
                            .on_value_changed(move |value, window, cx| {
                                // NumberBoxValueChanged: SelectedPageIndex = Value - 1.
                                if value.is_finite() && value >= 1.0 {
                                    change(value as usize - 1, window, cx);
                                }
                            })
                            .into_any_element()
                    })
                    .children(pages.map(|n| {
                        div()
                            .flex()
                            .flex_row()
                            .child(text(self.suffix.clone()).ml(px(TEXT_GAP)))
                            .child(text(n.to_string().into()).mx(px(TEXT_GAP)))
                    }))
                    .into_any_element()
            }
        };

        let mut root = div()
            .id(self.id.clone())
            .flex()
            .flex_row()
            .items_center()
            .text_color(hsla(theme.color(keys::TEXT_FILL_COLOR_PRIMARY_BRUSH)))
            .role(gpui::Role::Navigation);
        if let Some(label) = self.accessibility_label {
            root = root.aria_label(label);
        }
        root.child(left).child(middle).child(right)
    }
}

#[cfg(test)]
mod tests {
    use super::{PanelItem::*, *};

    #[test]
    fn auto_mode_uses_the_combo_box_below_ten_pages() {
        assert_eq!(
            auto_display_mode(Some(9)),
            PagerControlDisplayMode::ComboBox
        );
        assert_eq!(
            auto_display_mode(Some(10)),
            PagerControlDisplayMode::NumberBox
        );
        assert_eq!(auto_display_mode(None), PagerControlDisplayMode::NumberBox);
        assert_eq!(combo_box_pages(Some(3), 0), ["1", "2", "3"]);
        assert_eq!(combo_box_pages(None, 150).len(), 200);
    }

    #[test]
    fn number_panel_follows_the_selection() {
        assert_eq!(
            number_panel(Some(5), 2, true),
            (vec![Page(1), Page(2), Page(3), Page(4), Page(5)], 2)
        );
        assert_eq!(
            number_panel(Some(20), 1, true),
            (
                vec![
                    Page(1),
                    Page(2),
                    Page(3),
                    Page(4),
                    Page(5),
                    Ellipsis,
                    Page(20)
                ],
                1
            )
        );
        assert_eq!(
            number_panel(Some(20), 4, true),
            (
                vec![
                    Page(1),
                    Ellipsis,
                    Page(4),
                    Page(5),
                    Page(6),
                    Ellipsis,
                    Page(20)
                ],
                3
            )
        );
        assert_eq!(
            number_panel(Some(20), 18, true),
            (
                vec![
                    Page(1),
                    Ellipsis,
                    Page(16),
                    Page(17),
                    Page(18),
                    Page(19),
                    Page(20)
                ],
                5
            )
        );
        assert_eq!(
            number_panel(None, 99, true),
            (vec![Page(1), Ellipsis, Page(99), Page(100), Page(101)], 3)
        );
    }
}
