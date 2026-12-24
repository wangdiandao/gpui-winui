//! `ListViewItem` and `GridViewItem`.
//!
//! Port of `DefaultListViewItemStyle` (`controls/dev/CommonStyles/ListViewItem_themeresources.xaml`)
//! and `DefaultGridViewItemStyle` (`GridViewItem_themeresources.xaml`) at microsoft-ui-xaml
//! `winui3/release/2.5.4-experimental`. Both templates are a single `ListViewItemPresenter`,
//! whose rounded chrome is drawn by `CListViewBaseItemChrome`
//! (`dxaml/xcp/core/core/elements/ListViewBaseItemChrome.cpp`): a backplate inset by
//! `s_backplateMargin` for list items, a selection indicator pill for list items in
//! `Single`/`Extended` mode, an inline (list) or overlay (grid) multi-select check box,
//! and for grid items an outer border on hover and selection plus an inner selection
//! border. The constants below are copied from that file.

use std::{rc::Rc, time::Duration};

use gpui::{
    AnyElement, App, ClickEvent, ElementId, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement, Styled, Window,
    canvas, div, prelude::FluentBuilder, px,
};
use gpui_base::{
    A11yDisabledExt, TestSupportExt,
    motion::{Easing, Transition, transition},
};
use gpui_winui_core::{focus::paint_focus_visual, paint::corners, text::TextSpec, theme};
use gpui_winui_theme::{CornerRadius, ResourceKey, Theme, Thickness, keys};

use super::{
    parts::{ContentAlignment, align_content, color, font_icon},
    selection::SelectionMode,
};
use crate::common::{
    notify_after_draw,
    pointer::{keyboard_focused, pointer_state, track_pointer},
    style::StyleExt,
};

/// `s_backplateMargin`: the list item backplate inset.
const BACKPLATE_MARGIN: Thickness = Thickness::new(4.0, 2.0, 4.0, 2.0);
/// `s_selectionIndicatorSize`.
const INDICATOR_WIDTH: f32 = 3.0;
const INDICATOR_HEIGHT: f32 = 16.0;
/// `s_selectionIndicatorHeightShrinkage`: the pill shortens by this while pressed.
const INDICATOR_SHRINKAGE: f32 = 6.0;
/// `s_selectionIndicatorMargin` (left, top/bottom).
const INDICATOR_MARGIN_LEFT: f32 = 4.0;
const INDICATOR_MARGIN_VERTICAL: f32 = 20.0;
/// `s_multiSelectSquareSize`.
const CHECK_BOX_SIZE: f32 = 20.0;
/// `s_multiSelectRoundedSquareInlineMargin` (left).
const CHECK_BOX_INLINE_LEFT: f32 = 14.0;
/// `s_multiSelectRoundedSquareThickness`.
const CHECK_BOX_BORDER: f32 = 1.0;
/// `s_multiSelectRoundedContentOffset`: content shift with an inline check box.
const CHECK_BOX_CONTENT_OFFSET: f32 = 28.0;
/// `s_checkMarkGlyphFontSize` and `c_strCheckMarkGlyphStorage`.
const CHECK_GLYPH_SIZE: f32 = 16.0;
const CHECK_GLYPH: &str = "\u{E73E}";
/// `s_innerSelectionBorderThickness`.
const INNER_SELECTION_BORDER: f32 = 1.0;
/// `s_borderThickness`: the grid item outer border on hover.
const POINTER_OVER_BORDER: f32 = 1.0;
/// `s_innerBorderCornerRadius`: minimum inner border radius.
const INNER_BORDER_MIN_RADIUS: f32 = 3.0;
/// `ListViewBaseItemPresenter::VisitAnimationCommand(SelectionIndicatorVisibility)`:
/// opacity over 83 ms, scale over 167 ms with control points (0.167, 0.167, 0, 1).
const INDICATOR_OPACITY_DURATION: Duration = Duration::from_millis(83);
const INDICATOR_SCALE_DURATION: Duration = Duration::from_millis(167);

/// Whether a presenter draws a list item or a grid item.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ItemKind {
    /// `ListViewItem`: inline check box, selection indicator, inset backplate.
    List,
    /// `GridViewItem`: overlay check box, outer and inner selection borders.
    Grid,
}

struct Brushes {
    background: ResourceKey,
    pointer_over: ResourceKey,
    pressed: ResourceKey,
    selected: ResourceKey,
    selected_pointer_over: ResourceKey,
    selected_pressed: ResourceKey,
    selected_disabled: ResourceKey,
    foreground: ResourceKey,
    foreground_pointer_over: ResourceKey,
    foreground_selected: ResourceKey,
    check: ResourceKey,
    check_pressed: ResourceKey,
    check_disabled: ResourceKey,
    check_box: ResourceKey,
    check_box_pointer_over: ResourceKey,
    check_box_pressed: ResourceKey,
    check_box_disabled: ResourceKey,
    check_box_selected: ResourceKey,
    check_box_selected_pointer_over: ResourceKey,
    check_box_selected_pressed: ResourceKey,
    check_box_selected_disabled: ResourceKey,
    check_box_border: ResourceKey,
    check_box_border_pointer_over: ResourceKey,
    check_box_border_pressed: ResourceKey,
    check_box_border_disabled: ResourceKey,
    check_box_corner_radius: ResourceKey,
    corner_radius: ResourceKey,
    disabled_opacity: ResourceKey,
}

impl ItemKind {
    fn target_type(self) -> &'static str {
        match self {
            Self::List => "ListViewItem",
            Self::Grid => "GridViewItem",
        }
    }

    /// The `ListViewItemPresenter` properties the template binds.
    fn brushes(self) -> Brushes {
        match self {
            Self::List => Brushes {
                background: keys::LIST_VIEW_ITEM_BACKGROUND,
                pointer_over: keys::LIST_VIEW_ITEM_BACKGROUND_POINTER_OVER,
                pressed: keys::LIST_VIEW_ITEM_BACKGROUND_PRESSED,
                selected: keys::LIST_VIEW_ITEM_BACKGROUND_SELECTED,
                selected_pointer_over: keys::LIST_VIEW_ITEM_BACKGROUND_SELECTED_POINTER_OVER,
                selected_pressed: keys::LIST_VIEW_ITEM_BACKGROUND_SELECTED_PRESSED,
                selected_disabled: keys::LIST_VIEW_ITEM_BACKGROUND_SELECTED_DISABLED,
                foreground: keys::LIST_VIEW_ITEM_FOREGROUND,
                foreground_pointer_over: keys::LIST_VIEW_ITEM_FOREGROUND_POINTER_OVER,
                foreground_selected: keys::LIST_VIEW_ITEM_FOREGROUND_SELECTED,
                check: keys::LIST_VIEW_ITEM_CHECK_BRUSH,
                check_pressed: keys::LIST_VIEW_ITEM_CHECK_PRESSED_BRUSH,
                check_disabled: keys::LIST_VIEW_ITEM_CHECK_DISABLED_BRUSH,
                check_box: keys::LIST_VIEW_ITEM_CHECK_BOX_BRUSH,
                check_box_pointer_over: keys::LIST_VIEW_ITEM_CHECK_BOX_POINTER_OVER_BRUSH,
                check_box_pressed: keys::LIST_VIEW_ITEM_CHECK_BOX_PRESSED_BRUSH,
                check_box_disabled: keys::LIST_VIEW_ITEM_CHECK_BOX_DISABLED_BRUSH,
                check_box_selected: keys::LIST_VIEW_ITEM_CHECK_BOX_SELECTED_BRUSH,
                check_box_selected_pointer_over:
                    keys::LIST_VIEW_ITEM_CHECK_BOX_SELECTED_POINTER_OVER_BRUSH,
                check_box_selected_pressed: keys::LIST_VIEW_ITEM_CHECK_BOX_SELECTED_PRESSED_BRUSH,
                check_box_selected_disabled: keys::LIST_VIEW_ITEM_CHECK_BOX_SELECTED_DISABLED_BRUSH,
                check_box_border: keys::LIST_VIEW_ITEM_CHECK_BOX_BORDER_BRUSH,
                check_box_border_pointer_over:
                    keys::LIST_VIEW_ITEM_CHECK_BOX_POINTER_OVER_BORDER_BRUSH,
                check_box_border_pressed: keys::LIST_VIEW_ITEM_CHECK_BOX_PRESSED_BORDER_BRUSH,
                check_box_border_disabled: keys::LIST_VIEW_ITEM_CHECK_BOX_DISABLED_BORDER_BRUSH,
                check_box_corner_radius: keys::LIST_VIEW_ITEM_CHECK_BOX_CORNER_RADIUS,
                corner_radius: keys::LIST_VIEW_ITEM_CORNER_RADIUS,
                disabled_opacity: keys::LIST_VIEW_ITEM_DISABLED_THEME_OPACITY,
            },
            Self::Grid => Brushes {
                background: keys::GRID_VIEW_ITEM_BACKGROUND,
                pointer_over: keys::GRID_VIEW_ITEM_BACKGROUND_POINTER_OVER,
                pressed: keys::GRID_VIEW_ITEM_BACKGROUND_PRESSED,
                selected: keys::GRID_VIEW_ITEM_BACKGROUND_SELECTED,
                selected_pointer_over: keys::GRID_VIEW_ITEM_BACKGROUND_SELECTED_POINTER_OVER,
                selected_pressed: keys::GRID_VIEW_ITEM_BACKGROUND_SELECTED_PRESSED,
                selected_disabled: keys::GRID_VIEW_ITEM_BACKGROUND_SELECTED_DISABLED,
                foreground: keys::GRID_VIEW_ITEM_FOREGROUND,
                foreground_pointer_over: keys::GRID_VIEW_ITEM_FOREGROUND_POINTER_OVER,
                foreground_selected: keys::GRID_VIEW_ITEM_FOREGROUND_SELECTED,
                check: keys::GRID_VIEW_ITEM_CHECK_BRUSH,
                check_pressed: keys::GRID_VIEW_ITEM_CHECK_PRESSED_BRUSH,
                check_disabled: keys::GRID_VIEW_ITEM_CHECK_DISABLED_BRUSH,
                check_box: keys::GRID_VIEW_ITEM_CHECK_BOX_BRUSH,
                check_box_pointer_over: keys::GRID_VIEW_ITEM_CHECK_BOX_POINTER_OVER_BRUSH,
                check_box_pressed: keys::GRID_VIEW_ITEM_CHECK_BOX_PRESSED_BRUSH,
                check_box_disabled: keys::GRID_VIEW_ITEM_CHECK_BOX_DISABLED_BRUSH,
                check_box_selected: keys::GRID_VIEW_ITEM_CHECK_BOX_SELECTED_BRUSH,
                check_box_selected_pointer_over:
                    keys::GRID_VIEW_ITEM_CHECK_BOX_SELECTED_POINTER_OVER_BRUSH,
                check_box_selected_pressed: keys::GRID_VIEW_ITEM_CHECK_BOX_SELECTED_PRESSED_BRUSH,
                check_box_selected_disabled: keys::GRID_VIEW_ITEM_CHECK_BOX_SELECTED_DISABLED_BRUSH,
                check_box_border: keys::GRID_VIEW_ITEM_CHECK_BOX_BORDER_BRUSH,
                check_box_border_pointer_over:
                    keys::GRID_VIEW_ITEM_CHECK_BOX_POINTER_OVER_BORDER_BRUSH,
                check_box_border_pressed: keys::GRID_VIEW_ITEM_CHECK_BOX_PRESSED_BORDER_BRUSH,
                check_box_border_disabled: keys::GRID_VIEW_ITEM_CHECK_BOX_DISABLED_BORDER_BRUSH,
                check_box_corner_radius: keys::GRID_VIEW_ITEM_CHECK_BOX_CORNER_RADIUS,
                corner_radius: keys::GRID_VIEW_ITEM_CORNER_RADIUS,
                disabled_opacity: keys::LIST_VIEW_ITEM_DISABLED_THEME_OPACITY,
            },
        }
    }
}

/// The visual state flags of `CommonStates2` and `DisabledStates`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct ChromeState {
    pub selected: bool,
    pub pointer_over: bool,
    pub pressed: bool,
    pub disabled: bool,
}

impl ChromeState {
    /// `SetBackplateBackground`.
    fn backplate(self, b: &Brushes) -> Option<ResourceKey> {
        Some(if self.disabled {
            if !self.selected {
                return None;
            }
            b.selected_disabled
        } else if self.pressed {
            if self.selected {
                b.selected_pressed
            } else {
                b.pressed
            }
        } else if self.pointer_over {
            if self.selected {
                b.selected_pointer_over
            } else {
                b.pointer_over
            }
        } else if self.selected {
            b.selected
        } else {
            b.background
        })
    }

    /// `SetForegroundBrush`.
    fn foreground(self, b: &Brushes) -> ResourceKey {
        if self.selected {
            b.foreground_selected
        } else if self.pointer_over || self.pressed {
            b.foreground_pointer_over
        } else {
            b.foreground
        }
    }

    /// `SetMultiSelectCheckBoxBackground`.
    fn check_box_background(self, b: &Brushes) -> ResourceKey {
        match (
            self.disabled,
            self.selected,
            self.pressed,
            self.pointer_over,
        ) {
            (true, true, ..) => b.check_box_selected_disabled,
            (true, false, ..) => b.check_box_disabled,
            (false, true, true, _) => b.check_box_selected_pressed,
            (false, false, true, _) => b.check_box_pressed,
            (false, true, false, true) => b.check_box_selected_pointer_over,
            (false, false, false, true) => b.check_box_pointer_over,
            (false, true, false, false) => b.check_box_selected,
            (false, false, false, false) => b.check_box,
        }
    }

    /// `SetMultiSelectCheckBoxBorder`: no border once selected.
    fn check_box_border(self, b: &Brushes) -> Option<ResourceKey> {
        (!self.selected).then_some(if self.disabled {
            b.check_box_border_disabled
        } else if self.pressed {
            b.check_box_border_pressed
        } else if self.pointer_over {
            b.check_box_border_pointer_over
        } else {
            b.check_box_border
        })
    }

    /// `SetMultiSelectCheckBoxForeground`.
    fn check(self, b: &Brushes) -> ResourceKey {
        if self.disabled {
            b.check_disabled
        } else if self.pressed && self.selected {
            b.check_pressed
        } else {
            b.check
        }
    }

    /// `SetSelectionIndicatorBackground`.
    fn indicator(self) -> ResourceKey {
        if self.disabled {
            keys::LIST_VIEW_ITEM_SELECTION_INDICATOR_DISABLED_BRUSH
        } else if self.pressed {
            keys::LIST_VIEW_ITEM_SELECTION_INDICATOR_PRESSED_BRUSH
        } else if self.pointer_over {
            keys::LIST_VIEW_ITEM_SELECTION_INDICATOR_POINTER_OVER_BRUSH
        } else {
            keys::LIST_VIEW_ITEM_SELECTION_INDICATOR_BRUSH
        }
    }

    /// `SetOuterBorderBrush`/`SetOuterBorderThickness` for grid items.
    fn outer_border(self) -> Option<(ResourceKey, f32)> {
        if self.selected {
            let key = if self.disabled {
                keys::GRID_VIEW_ITEM_SELECTED_DISABLED_BORDER_BRUSH
            } else if self.pressed {
                keys::GRID_VIEW_ITEM_SELECTED_PRESSED_BORDER_BRUSH
            } else if self.pointer_over {
                keys::GRID_VIEW_ITEM_SELECTED_POINTER_OVER_BORDER_BRUSH
            } else {
                keys::GRID_VIEW_ITEM_SELECTED_BORDER_BRUSH
            };
            Some((key, f32::NAN))
        } else if !self.disabled && self.pointer_over && !self.pressed {
            Some((
                keys::GRID_VIEW_ITEM_POINTER_OVER_BORDER_BRUSH,
                POINTER_OVER_BORDER,
            ))
        } else {
            None
        }
    }
}

/// `GetSelectionIndicatorHeightFromAvailableHeight`, minus the shrinkage while pressed.
pub(crate) fn selection_indicator_height(item_height: f32, pressed: bool) -> f32 {
    let height = if item_height <= INDICATOR_HEIGHT {
        item_height
    } else {
        INDICATOR_HEIGHT.max(item_height - 2.0 * INDICATOR_MARGIN_VERTICAL)
    };
    if pressed && height > INDICATOR_SHRINKAGE {
        height - INDICATOR_SHRINKAGE
    } else {
        height
    }
}

/// The content prefix width: `s_multiSelectRoundedContentOffset` with check boxes, or
/// the selection indicator's width plus margin in `Single`/`Extended` list mode.
pub(crate) fn content_prefix(kind: ItemKind, mode: SelectionMode) -> f32 {
    match (kind, mode) {
        (ItemKind::List, SelectionMode::Multiple) => CHECK_BOX_CONTENT_OFFSET,
        (ItemKind::List, SelectionMode::Single | SelectionMode::Extended) => {
            INDICATOR_MARGIN_LEFT + INDICATOR_WIDTH
        }
        _ => 0.0,
    }
}

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A `ListViewItem` or `GridViewItem`: an item container with the rounded
/// `ListViewItemPresenter` chrome.
///
/// [`ListView`](super::ListView) and [`GridView`](super::GridView) create these for
/// their items; they can also be used directly.
#[derive(IntoElement)]
pub struct ListViewBaseItem {
    id: ElementId,
    kind: ItemKind,
    content: Option<AnyElement>,
    selected: bool,
    mode: SelectionMode,
    disabled: bool,
    focus: Option<FocusHandle>,
    padding: Option<Thickness>,
    alignment: Option<ContentAlignment>,
    margin: Option<Thickness>,
    label: Option<SharedString>,
    position: Option<(usize, usize)>,
    stretch: bool,
    cell: Option<gpui::Size<gpui::Pixels>>,
    on_click: Option<ClickHandler>,
}

/// Creates `ListViewItem`s.
pub struct ListViewItem;

impl ListViewItem {
    /// A `ListViewItem`.
    #[allow(clippy::new_ret_no_self)]
    pub fn new(id: impl Into<ElementId>) -> ListViewBaseItem {
        ListViewBaseItem::new(id, ItemKind::List)
    }
}

/// Creates `GridViewItem`s.
pub struct GridViewItem;

impl GridViewItem {
    /// A `GridViewItem`.
    #[allow(clippy::new_ret_no_self)]
    pub fn new(id: impl Into<ElementId>) -> ListViewBaseItem {
        ListViewBaseItem::new(id, ItemKind::Grid)
    }
}

impl ListViewBaseItem {
    /// An item container of `kind`.
    pub fn new(id: impl Into<ElementId>, kind: ItemKind) -> Self {
        Self {
            id: id.into(),
            kind,
            content: None,
            selected: false,
            mode: SelectionMode::Single,
            disabled: false,
            focus: None,
            padding: None,
            alignment: None,
            margin: None,
            label: None,
            position: None,
            stretch: kind == ItemKind::List,
            cell: None,
            on_click: None,
        }
    }

    /// Sets the content.
    pub fn child(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// Sets `IsSelected`.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// The owning list's selection mode (check boxes or selection indicator).
    pub fn selection_mode(mut self, mode: SelectionMode) -> Self {
        self.mode = mode;
        self
    }

    /// Sets `IsEnabled` to the opposite of `disabled`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Tracks keyboard focus with `focus`; the focus visual shows for keyboard focus.
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }

    /// Overrides `Padding` (the presenter's `ContentMargin`).
    pub fn padding(mut self, padding: Thickness) -> Self {
        self.padding = Some(padding);
        self
    }

    /// Overrides `HorizontalContentAlignment`.
    pub fn content_alignment(mut self, alignment: ContentAlignment) -> Self {
        self.alignment = Some(alignment);
        self
    }

    /// Overrides `Margin` (grid items default to `0,0,4,4`).
    pub fn margin(mut self, margin: Thickness) -> Self {
        self.margin = Some(margin);
        self
    }

    /// Whether the container fills the available width (list items do).
    pub fn stretch(mut self, stretch: bool) -> Self {
        self.stretch = stretch;
        self
    }

    /// The `ItemsWrapGrid` cell, margins included: the container is arranged at this
    /// size whatever its content wants.
    pub(crate) fn cell(mut self, cell: Option<gpui::Size<gpui::Pixels>>) -> Self {
        self.cell = cell;
        self
    }

    /// Sets the accessible name.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The 1-based position in the set and the set size, for assistive technology.
    pub fn position_in_set(mut self, position: usize, size: usize) -> Self {
        self.position = Some((position, size));
        self
    }

    /// Handles clicks (the primary interaction gesture).
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for ListViewBaseItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx).clone();
        let kind = self.kind;
        let b = kind.brushes();
        let style = theme.control_style(kind.target_type(), None);
        let pointer = pointer_state((self.id.clone(), "pointer"), window, cx);
        let flags = *pointer.read(cx);
        let state = ChromeState {
            selected: self.selected,
            pointer_over: flags.hovered && !self.disabled,
            pressed: flags.pressed() && !self.disabled,
            disabled: self.disabled,
        };
        let padding = self
            .padding
            .or_else(|| style.thickness("Padding"))
            .unwrap_or_default();
        let alignment = self.alignment.unwrap_or(match kind {
            ItemKind::List => ContentAlignment::Stretch,
            ItemKind::Grid => ContentAlignment::Center,
        });
        let min_height = style.number("MinHeight").unwrap_or_default() as f32;
        let min_width = style.number("MinWidth").unwrap_or_default() as f32;
        let margin = self
            .margin
            .or_else(|| style.thickness("Margin"))
            .unwrap_or_default();
        let radius = theme.corner_radius(b.corner_radius);
        let prefix = content_prefix(kind, self.mode);
        let text = TextSpec::control(&theme);
        let focus_visual = self
            .focus
            .as_ref()
            .is_some_and(|focus| keyboard_focused(focus, window));
        let disabled_opacity = theme.double(b.disabled_opacity) as f32;

        // Selection indicator: opacity and height animate as the presenter does.
        let indicator_mode = kind == ItemKind::List && self.mode.shows_selection_indicator();
        let indicator_visible = indicator_mode && self.selected;
        let indicator_opacity = transition(
            (self.id.clone(), "indicator-opacity"),
            if indicator_visible { 1.0f32 } else { 0.0 },
            Transition::new(INDICATOR_OPACITY_DURATION).easing(Easing::Linear),
            window,
            cx,
        );
        let item_height = window
            .use_keyed_state((self.id.clone(), "height"), cx, |_, _| min_height)
            .clone();
        let target_height = if indicator_visible {
            selection_indicator_height(*item_height.read(cx), state.pressed)
        } else {
            0.0
        };
        let indicator_height = transition(
            (self.id.clone(), "indicator-height"),
            target_height,
            Transition::new(INDICATOR_SCALE_DURATION).easing(Easing::CubicBezier {
                x1: 0.167,
                y1: 0.167,
                x2: 0.0,
                y2: 1.0,
            }),
            window,
            cx,
        );

        let mut root = div()
            .id(self.id.clone())
            .role(Role::ListItem)
            .aria_selected(self.selected)
            .when_some(self.label, |root, label| root.aria_label(label))
            .when_some(self.position, |root, (position, size)| {
                root.aria_position_in_set(position).aria_size_of_set(size)
            })
            .test_support();
        if let Some(focus) = &self.focus {
            root = root.track_focus(focus);
        }
        let root = track_pointer(root, &pointer);
        let on_click = self.on_click.clone();
        let disabled = self.disabled;
        root.when_some(on_click.filter(|_| !disabled), |root, on_click| {
            root.on_click(move |event, window, cx| on_click(event, window, cx))
        })
        .relative()
        .flex()
        .flex_row()
        .items_center()
        .when(self.stretch, |root| root.w_full())
        .when(!self.stretch, |root| root.flex_none())
        .when_some(self.cell, |root, cell| {
            root.w(cell.width - px(margin.left + margin.right))
                .h(cell.height - px(margin.top + margin.bottom))
                .overflow_hidden()
        })
        .min_h(px(min_height))
        .min_w(px(min_width))
        .mt(px(margin.top))
        .mr(px(margin.right))
        .mb(px(margin.bottom))
        .ml(px(margin.left))
        .pl(px(padding.left + prefix))
        .pr(px(padding.right))
        .pt(px(padding.top))
        .pb(px(padding.bottom))
        .font(text.font())
        .text_size(text.size)
        .line_height(text.line_height(window))
        .text_color(color(&theme, state.foreground(&b)))
        .when(disabled, |root| root.opacity(disabled_opacity))
        // Records the arranged height for the selection indicator.
        .child({
            let item_height = item_height.clone();
            canvas(
                move |bounds, window, cx| {
                    let height = f32::from(bounds.size.height);
                    if *item_height.read(cx) != height {
                        item_height.update(cx, |stored, _| *stored = height);
                        notify_after_draw(&item_height, window, cx);
                    }
                },
                |_, _, _, _| {},
            )
            .absolute()
            .inset_0()
            .size_full()
        })
        .child(backplate(kind, state, &b, radius, &theme))
        .children(
            self.content
                .map(|content| align_content(content, alignment).into_any_element()),
        )
        .when(kind == ItemKind::Grid, |root| {
            root.children(grid_borders(state, radius, &theme))
        })
        .when(indicator_mode, |root| {
            root.child(
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_center()
                    .pl(px(INDICATOR_MARGIN_LEFT))
                    .child(
                        div()
                            .w(px(INDICATOR_WIDTH))
                            .h(px(indicator_height.max(0.0)))
                            .rounded(px(theme
                                .corner_radius(
                                    keys::LIST_VIEW_ITEM_SELECTION_INDICATOR_CORNER_RADIUS,
                                )
                                .top_left))
                            .bg(color(&theme, state.indicator()))
                            .opacity(indicator_opacity.clamp(0.0, 1.0)),
                    ),
            )
        })
        .when(self.mode.shows_check_boxes(), |root| {
            root.child(check_box(kind, state, &b, &theme))
        })
        .when(focus_visual, |root| {
            // FocusVisualMargin: 1 for list items, -3 for grid items.
            let focus_margin = style
                .thickness("FocusVisualMargin")
                .unwrap_or(Thickness::uniform(0.0));
            let theme = theme.clone();
            root.child(
                canvas(
                    |_, _, _| {},
                    move |bounds, _, window, _| {
                        paint_focus_visual(bounds, radius, focus_margin, &theme, window)
                    },
                )
                .absolute()
                .inset_0()
                .size_full(),
            )
        })
        .a11y_disabled(disabled)
    }
}

fn backplate(
    kind: ItemKind,
    state: ChromeState,
    b: &Brushes,
    radius: CornerRadius,
    theme: &Theme,
) -> impl IntoElement {
    let inset = match kind {
        ItemKind::List => BACKPLATE_MARGIN,
        // `SetBackplateMargin`: 1 px when the opaque outer border is shown.
        ItemKind::Grid if state.outer_border_opaque(theme) => Thickness::uniform(1.0),
        ItemKind::Grid => Thickness::default(),
    };
    div()
        .absolute()
        .top(px(inset.top))
        .left(px(inset.left))
        .right(px(inset.right))
        .bottom(px(inset.bottom))
        .rounded_tl(corners(radius).top_left)
        .rounded_tr(corners(radius).top_right)
        .rounded_br(corners(radius).bottom_right)
        .rounded_bl(corners(radius).bottom_left)
        .when_some(state.backplate(b), |plate, key| plate.bg(color(theme, key)))
}

impl ChromeState {
    fn outer_border_opaque(self, theme: &Theme) -> bool {
        self.outer_border()
            .is_some_and(|(key, _)| theme.color(key).a == 0xFF)
    }
}

fn grid_borders(state: ChromeState, radius: CornerRadius, theme: &Theme) -> Vec<AnyElement> {
    let mut borders = Vec::new();
    let Some((key, thickness)) = state.outer_border() else {
        return borders;
    };
    let selected_thickness = theme
        .thickness(keys::GRID_VIEW_ITEM_SELECTED_BORDER_THICKNESS)
        .left;
    let thickness = if thickness.is_nan() {
        selected_thickness
    } else {
        thickness
    };
    borders.push(
        div()
            .absolute()
            .inset_0()
            .border(px(thickness))
            .border_color(color(theme, key))
            .rounded(px(radius.top_left))
            .into_any_element(),
    );
    if state.selected {
        // The inner selection border lines the inside of the outer border.
        let inner_radius = INNER_BORDER_MIN_RADIUS.max(radius.top_left - selected_thickness);
        borders.push(
            div()
                .absolute()
                .inset(px(selected_thickness))
                .border(px(INNER_SELECTION_BORDER))
                .border_color(color(
                    theme,
                    keys::GRID_VIEW_ITEM_SELECTED_INNER_BORDER_BRUSH,
                ))
                .rounded(px(inner_radius))
                .into_any_element(),
        );
    }
    borders
}

fn check_box(kind: ItemKind, state: ChromeState, b: &Brushes, theme: &Theme) -> impl IntoElement {
    let radius = theme.corner_radius(b.check_box_corner_radius);
    let square = div()
        .relative()
        .size(px(CHECK_BOX_SIZE))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(radius.top_left))
        .bg(color(theme, state.check_box_background(b)))
        .when_some(state.check_box_border(b), |square, key| {
            square
                .border(px(CHECK_BOX_BORDER))
                .border_color(color(theme, key))
        })
        .when(state.selected, |square| {
            square.child(font_icon(
                theme,
                CHECK_GLYPH,
                CHECK_GLYPH_SIZE,
                color(theme, state.check(b)),
            ))
        });
    match kind {
        // Inline: left margin 14, vertically centered.
        ItemKind::List => div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .pl(px(CHECK_BOX_INLINE_LEFT))
            .child(square),
        // Overlay: top-right, inset by the inner and selected border thickness plus 1.
        ItemKind::Grid => {
            let selected = theme
                .thickness(keys::GRID_VIEW_ITEM_SELECTED_BORDER_THICKNESS)
                .top;
            let inset = INNER_SELECTION_BORDER + selected + 1.0;
            div()
                .absolute()
                .inset_0()
                .flex()
                .justify_end()
                .items_start()
                .pt(px(inset))
                .pr(px(inset))
                .child(square)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indicator_height_follows_the_presenter() {
        assert_eq!(selection_indicator_height(40.0, false), 16.0);
        assert_eq!(selection_indicator_height(40.0, true), 10.0);
        assert_eq!(selection_indicator_height(76.0, false), 36.0);
        assert_eq!(selection_indicator_height(12.0, false), 12.0);
    }

    #[test]
    fn content_prefix_matches_the_presenter() {
        assert_eq!(
            content_prefix(ItemKind::List, SelectionMode::Multiple),
            28.0
        );
        assert_eq!(content_prefix(ItemKind::List, SelectionMode::Single), 7.0);
        assert_eq!(content_prefix(ItemKind::List, SelectionMode::None), 0.0);
        assert_eq!(content_prefix(ItemKind::Grid, SelectionMode::Multiple), 0.0);
    }
}
