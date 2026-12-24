//! The parts `DatePicker` and `TimePicker` share: the flyout button face, the
//! picker flyout presenter, and its `LoopingSelector` columns.
//!
//! Ports `DatePickerFlyoutButtonStyle`/`TimePickerFlyoutButtonStyle` (the face) and
//! the presenter templates in `controls/dev/CommonStyles/DatePicker_themeresources.xaml`
//! and `TimePicker_themeresources.xaml`, plus `DefaultLoopingSelectorStyle`,
//! `LoopingSelectorItem`, `DateTimePickerFlyoutButtonStyle`, and
//! `DateTimePickerFlyoutLoopingSelectorNavigationButtonStyle` in
//! `controls/dev/CommonStyles/DateTimePickerFlyout_themeresources.xaml`
//! (microsoft-ui-xaml `winui3/release/2.5.4-experimental`). Behavior follows
//! `dxaml/phone/lib/LoopingSelector_Partial.cpp`,
//! `dxaml/phone/lib/DateTimePickerFlyoutHelper.cpp`, and
//! `dxaml/phone/lib/DatePickerFlyout_Partial.cpp`.

use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, ElementId, FocusHandle, InteractiveElement, IntoElement, KeyDownEvent,
    ParentElement, Pixels, Role, ScrollDelta, ScrollEvent, SharedString,
    StatefulInteractiveElement, Styled, Window, canvas, div, point, prelude::FluentBuilder, px,
};
use gpui_winui_core::{
    focus::paint_focus_visual,
    paint::{BackgroundSizing, Chrome, hsla},
    text::TextSpec,
    visual_state::CommonState,
};
use gpui_winui_icons::glyphs;
use gpui_winui_theme::{Brush, Color, CornerRadius, ResourceKey, Theme, Thickness, keys};

use crate::common::{
    overlay::{FlyoutHandle, FlyoutHost, HostPresenter, OverlayMotion, PresenterChrome},
    pointer::{expand_actions, keyboard_focused, pointer_state, retained_focus, track_pointer},
    presenter::chrome_layer_with_focus,
    style::{StateKeys, StyleExt},
};

/// `LoopingSelectorItem` `Root` `Margin="{StaticResource LoopingSelectorItemMargin}"`
/// is read from the theme; its `ContentPresenter` has `Margin="2,0,2,0"`.
const ITEM_CONTENT_MARGIN: f32 = 2.0;
/// `HighlightRect` `Margin="4,2,4,2"`.
const HIGHLIGHT_MARGIN: Thickness = Thickness {
    left: 4.0,
    top: 2.0,
    right: 4.0,
    bottom: 2.0,
};
/// `UpButton`/`DownButton` `FontSize="8"`.
const UP_DOWN_GLYPH_SIZE: f32 = 8.0;
/// `AcceptButton`/`DismissButton` `FontSize="16" Padding="4"`.
const ACCEPT_DISMISS_GLYPH_SIZE: f32 = 16.0;
/// `MonthTextBlock` `Margin="1,0,0,0"` on the DatePicker face.
pub(crate) const MONTH_TEXT_MARGIN: f32 = 1.0;

/// The resources a date or time picker reads (`DatePicker*` or `TimePicker*`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct PickerKeys {
    /// The control's `TargetType` (`DatePicker` or `TimePicker`).
    pub target_type: &'static str,
    pub background: StateKeys,
    pub border: StateKeys,
    pub foreground: StateKeys,
    /// `HasNoDate`/`HasNoTime`: `*ButtonForegroundDefault`.
    pub foreground_default: ResourceKey,
    pub header: ResourceKey,
    pub header_disabled: ResourceKey,
    pub top_header_margin: ResourceKey,
    pub spacer: ResourceKey,
    pub spacer_disabled: ResourceKey,
    pub spacer_width: ResourceKey,
    pub border_thickness: ResourceKey,
    pub min_width: ResourceKey,
    pub max_width: ResourceKey,
    pub presenter_spacer: ResourceKey,
    pub highlight_fill: ResourceKey,
    pub highlight_foreground: ResourceKey,
    pub highlight_height: ResourceKey,
    pub item_height: ResourceKey,
    pub accept_dismiss_height: ResourceKey,
    pub accept_margin: ResourceKey,
    pub dismiss_margin: ResourceKey,
    /// The presenter's `TargetType` and style key.
    pub presenter_type: &'static str,
    pub presenter_style: Option<gpui_winui_theme::StyleKey>,
}

/// One text column of the face (`DayTextBlock`, `HourTextBlock`, ...).
pub(crate) struct FaceColumn {
    pub text: SharedString,
    /// `ColumnDefinition Width="N*"`.
    pub weight: f32,
    /// `TextAlignment="Left"` (the month) instead of `Center`.
    pub align_left: bool,
    pub padding: Thickness,
    pub margin_left: f32,
}

/// One `LoopingSelector` of the presenter.
pub(crate) struct PickerColumn {
    /// The automation id (`MonthLoopingSelector`, ...).
    pub name: &'static str,
    pub items: Vec<SharedString>,
    pub selected: usize,
    /// `ShouldLoop`.
    pub looping: bool,
    /// `HorizontalContentAlignment="Left"` (the month) instead of `Center`.
    pub align_left: bool,
    pub padding: Thickness,
    pub weight: f32,
}

type SelectHandler = Rc<dyn Fn(usize, usize, &mut Window, &mut App)>;
type Action = Rc<dyn Fn(&mut Window, &mut App)>;
type ColumnsBuilder = Rc<dyn Fn(&App) -> Vec<PickerColumn>>;
type ItemHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// A picker: header, face, and the flyout presenter.
pub(crate) struct Picker {
    pub id: ElementId,
    pub keys: PickerKeys,
    pub header: Option<SharedString>,
    pub disabled: bool,
    pub has_value: bool,
    pub face: Vec<FaceColumn>,
    pub accessibility_label: SharedString,
    /// The selected date or time, which the name of the flyout button ends with upstream.
    pub value_text: Option<SharedString>,
    /// Called when the face is clicked, before the flyout opens.
    pub on_open: Action,
    /// Builds the presenter's columns for the current session.
    pub columns: ColumnsBuilder,
    pub on_select: SelectHandler,
    pub on_accept: Action,
}

impl Picker {
    pub fn render(self, window: &mut Window, cx: &mut App) -> AnyElement {
        let theme = gpui_winui_core::theme(cx).clone();
        let keys = self.keys;
        let handle = FlyoutHandle::keyed((self.id.clone(), "flyout"), window, cx);
        let pointer = pointer_state((self.id.clone(), "pointer"), window, cx);
        let focus = retained_focus((self.id.clone(), "focus"), window, cx);
        let column_count = (self.columns)(cx).len();
        let column_focus: Rc<Vec<FocusHandle>> = Rc::new(
            (0..column_count)
                .map(|index| {
                    retained_focus(
                        (
                            self.id.clone(),
                            SharedString::from(format!("column-{index}")),
                        ),
                        window,
                        cx,
                    )
                })
                .collect(),
        );
        let common = pointer.read(cx).common_state(self.disabled);
        let radius = theme.corner_radius(keys::CONTROL_CORNER_RADIUS);
        let border_thickness = theme.thickness(keys.border_thickness);
        let text = TextSpec::control(&theme);
        let line_height = text.line_height(window);

        // `CommonStates` of the flyout button, with `HasNoDate` replacing the
        // `Normal` foreground.
        let foreground = if common == CommonState::Normal && !self.has_value {
            theme.color(keys.foreground_default)
        } else {
            keys.foreground.color(&theme, common)
        };
        let chrome = Chrome {
            background: keys.background.brush(&theme, common),
            background_sizing: BackgroundSizing::InnerBorderEdge,
            border_brush: keys.border.brush(&theme, common),
            border_thickness,
            corner_radius: radius,
        };
        let focus_visual = keyboard_focused(&focus, window).then(|| {
            theme
                .control_style(keys.target_type, None)
                .thickness("FocusVisualMargin")
                .unwrap_or(Thickness::uniform(-3.0))
        });
        let spacer_color = theme.color(if self.disabled {
            keys.spacer_disabled
        } else {
            keys.spacer
        });
        let spacer_width = theme.double(keys.spacer_width) as f32;
        let mut face_children: Vec<AnyElement> = Vec::new();
        let face_count = self.face.len();
        for (index, column) in self.face.into_iter().enumerate() {
            // The grid cell has the star width; the `TextBlock` inside it has the
            // margin and padding.
            let text = div()
                .min_w_0()
                .ml(px(column.margin_left))
                .pl(px(column.padding.left))
                .pt(px(column.padding.top))
                .pr(px(column.padding.right))
                .pb(px(column.padding.bottom))
                .whitespace_nowrap()
                .overflow_hidden()
                .child(column.text);
            let mut cell = div().min_w_0().flex_basis(px(0.0)).flex();
            cell.style().flex_grow = Some(column.weight);
            cell.style().flex_shrink = Some(1.0);
            let cell = if column.align_left {
                cell.justify_start()
            } else {
                cell.justify_center()
            }
            .child(text);
            face_children.push(cell.into_any_element());
            if index + 1 < face_count {
                face_children.push(
                    div()
                        .flex_none()
                        .w(px(spacer_width))
                        .bg(hsla(spacer_color))
                        .into_any_element(),
                );
            }
        }

        let min_width = theme.double(keys.min_width) as f32;
        let max_width = theme.double(keys.max_width) as f32;
        let open = self.on_open.clone();
        let open_handle = handle.clone();
        let label = self.accessibility_label.clone();
        let value_text = self.value_text.clone();
        let disabled = self.disabled;
        let expanded = handle.is_open(cx);
        let face_id = ElementId::from((self.id.clone(), "face"));
        let face_theme = theme.clone();
        let face_text = text.clone();
        let target = move |_: &FlyoutHandle, _: &mut Window, _: &mut App| {
            let action_open = open.clone();
            let action_handle = open_handle.clone();
            let button = gpui_base::Button::new(face_id)
                .track_focus(&focus)
                .disabled(disabled)
                .accessibility_label(label)
                .aria_expanded(expanded)
                .when_some(value_text, |button, value| button.aria_value(value))
                .on_click(move |_, window, cx| {
                    open(window, cx);
                    open_handle.show(window, cx);
                });
            let button = if disabled {
                button
            } else {
                expand_actions(button, move |expanded, window, cx| {
                    if expanded {
                        action_open(window, cx);
                        action_handle.show(window, cx);
                    } else {
                        action_handle.hide(window, cx);
                    }
                })
            };
            track_pointer(button, &pointer)
                .relative()
                .flex()
                .flex_row()
                .items_stretch()
                .min_w(px(min_width))
                .max_w(px(max_width))
                .pl(px(border_thickness.left))
                .pt(px(border_thickness.top))
                .pr(px(border_thickness.right))
                .pb(px(border_thickness.bottom))
                .font(face_text.font())
                .text_size(face_text.size)
                .line_height(line_height)
                .text_color(hsla(foreground))
                .child(chrome_layer_with_focus(chrome, focus_visual, &face_theme))
                .children(face_children)
        };

        // The presenter.
        let mut presenter_chrome =
            PresenterChrome::from_style(&theme, keys.presenter_type, keys.presenter_style);
        let presenter_border = presenter_chrome.chrome.border_thickness;
        let max_height = presenter_chrome.max_height.unwrap_or(f32::INFINITY);
        let accept_height = theme.double(keys.accept_dismiss_height) as f32;
        let host_height =
            max_height - presenter_border.top - presenter_border.bottom - accept_height;
        let target_bounds = handle.target_bounds(cx);
        let viewport = window.viewport_size();
        // `DateTimePickerFlyoutHelper::CalculatePlacementPosition`: the highlight's
        // center goes over the target's center. The width is the target's
        // (`DatePickerFlyout::ShowAtAsyncImpl`).
        let offset = target_bounds.map_or(point(px(0.0), px(0.0)), |bounds| {
            let height = max_height;
            let center = bounds.size.height / 2.0;
            let top = bounds.top() + center - px(presenter_border.top + host_height / 2.0);
            let top = top.min(viewport.height - px(height)).max(px(0.0));
            point(px(0.0), top - bounds.top())
        });
        if let Some(bounds) = target_bounds {
            presenter_chrome.min_width = Some(f32::from(bounds.size.width));
            presenter_chrome.max_width = Some(f32::from(bounds.size.width));
        }

        let content_columns = self.columns.clone();
        let content_select = self.on_select.clone();
        let content_accept = self.on_accept.clone();
        let content_focus = column_focus.clone();
        let content_id = self.id.clone();
        let content_theme = theme.clone();
        let content = move |handle: &FlyoutHandle, window: &mut Window, cx: &mut App| {
            render_presenter(
                &content_id,
                content_columns(cx),
                content_select,
                content_accept,
                handle,
                &content_focus,
                host_height,
                &keys,
                &content_theme,
                window,
                cx,
            )
        };

        let key_columns = self.columns.clone();
        let key_select = self.on_select.clone();
        let key_accept = self.on_accept.clone();
        let key_focus = column_focus.clone();
        let key_handle = handle.clone();
        let item_height = theme.double(keys.item_height) as f32;
        let on_key = move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
            let focused = key_focus.iter().position(|focus| focus.is_focused(window));
            presenter_key_down(
                event,
                focused,
                &key_focus,
                &key_columns(cx),
                &key_select,
                &|window, cx| {
                    key_accept(window, cx);
                    key_handle.hide(window, cx);
                },
                host_height,
                item_height,
                window,
                cx,
            )
        };
        let open_focus = column_focus.clone();
        let host = FlyoutHost::new((self.id.clone(), "flyout"))
            .handle(handle)
            .presenter(HostPresenter::Surface(Box::new(presenter_chrome)))
            .motion(OverlayMotion::None)
            .offset(offset)
            .on_open_change(move |open, window, cx| {
                // The flyout focuses its first `LoopingSelector`.
                if open && let Some(first) = open_focus.first() {
                    first.focus(window, cx);
                }
            })
            .on_key_down(on_key)
            .target(target)
            .content(content);

        let header = self.header.map(|header| {
            let margin = theme.thickness(keys.top_header_margin);
            div()
                .mt(px(margin.top))
                .mb(px(margin.bottom))
                .text_color(hsla(theme.color(if self.disabled {
                    keys.header_disabled
                } else {
                    keys.header
                })))
                .child(header)
        });
        div()
            .id(self.id)
            .flex()
            .flex_col()
            .items_start()
            .font(text.font())
            .text_size(text.size)
            .line_height(line_height)
            .children(header)
            .child(host)
            .into_any_element()
    }
}

/// `LoopingSelector::OnKeyDownImpl`, `DateTimePickerFlyoutHelper::OnKeyDownImpl`,
/// and `DatePickerFlyout::OnKeyDown`.
#[allow(clippy::too_many_arguments)]
fn presenter_key_down(
    event: &KeyDownEvent,
    focused: Option<usize>,
    focus: &[FocusHandle],
    columns: &[PickerColumn],
    select: &SelectHandler,
    accept: &dyn Fn(&mut Window, &mut App),
    host_height: f32,
    item_height: f32,
    window: &mut Window,
    cx: &mut App,
) -> bool {
    let keystroke = &event.keystroke;
    let key = keystroke.key.as_str();
    let modifiers = keystroke.modifiers;
    // Alt+Up/Down, Enter, and Space confirm. Enter and Space on the Accept or Dismiss
    // button press that button instead.
    if (modifiers.alt && matches!(key, "up" | "down"))
        || (!modifiers.modified() && matches!(key, "enter" | "space") && focused.is_some())
    {
        accept(window, cx);
        return true;
    }
    if modifiers.modified() {
        return false;
    }
    let Some(index) = focused else {
        return false;
    };
    match key {
        "left" | "right" => {
            let target = if key == "left" {
                index.checked_sub(1)
            } else {
                Some(index + 1).filter(|next| *next < focus.len())
            };
            if let Some(target) = target {
                focus[target].focus(window, cx);
            }
            true
        }
        "up" | "down" | "pageup" | "pagedown" | "home" | "end" => {
            let column = &columns[index];
            let half = (host_height / 2.0 / item_height).round() as i64;
            let target = match key {
                "up" => step(column, -1),
                "down" => step(column, 1),
                "pageup" => step(column, -half),
                "pagedown" => step(column, half),
                "home" => Some(0),
                _ => column.items.len().checked_sub(1),
            };
            if let Some(target) = target
                && target != column.selected
            {
                select(index, target, window, cx);
            }
            true
        }
        _ => false,
    }
}

/// The index `delta` items from the selection, looping or stopping at the ends.
fn step(column: &PickerColumn, delta: i64) -> Option<usize> {
    let count = column.items.len() as i64;
    if count == 0 {
        return None;
    }
    let target = column.selected as i64 + delta;
    if column.looping {
        Some(target.rem_euclid(count) as usize)
    } else {
        Some(target.clamp(0, count - 1) as usize)
    }
}

#[allow(clippy::too_many_arguments)]
fn render_presenter(
    id: &ElementId,
    columns: Vec<PickerColumn>,
    select: SelectHandler,
    accept: Action,
    handle: &FlyoutHandle,
    focus: &Rc<Vec<FocusHandle>>,
    host_height: f32,
    keys: &PickerKeys,
    theme: &Theme,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let spacer = theme.color(keys.presenter_spacer);
    let spacer_width = theme.double(keys.spacer_width) as f32;
    let radius = theme.corner_radius(keys::CONTROL_CORNER_RADIUS);
    let highlight_height = theme.double(keys.highlight_height) as f32;
    let highlight = Chrome {
        background: theme.brush(keys.highlight_fill),
        background_sizing: BackgroundSizing::InnerBorderEdge,
        border_brush: Brush::Solid(Color::TRANSPARENT),
        border_thickness: Thickness::default(),
        corner_radius: radius,
    };
    let item_height = theme.double(keys.item_height) as f32;
    let count = columns.len();
    // `HighlightRect` (`Canvas.ZIndex="9999"`) sits under the overlays and spacers.
    let children: Vec<AnyElement> = vec![
        div()
            .absolute()
            .left(px(HIGHLIGHT_MARGIN.left))
            .right(px(HIGHLIGHT_MARGIN.right))
            .top(px((host_height - highlight_height) / 2.0))
            .h(px(highlight_height))
            .child(crate::common::presenter::chrome_layer(highlight))
            .into_any_element(),
    ];
    let mut row: Vec<AnyElement> = Vec::new();
    for (index, column) in columns.into_iter().enumerate() {
        let select = select.clone();
        row.push(render_column(
            id,
            column,
            Rc::new(move |item, window: &mut Window, cx: &mut App| select(index, item, window, cx)),
            &focus[index],
            host_height,
            item_height,
            keys,
            theme,
            window,
            cx,
        ));
        if index + 1 < count {
            row.push(
                div()
                    .flex_none()
                    .w(px(spacer_width))
                    .h_full()
                    .bg(hsla(spacer))
                    .into_any_element(),
            );
        }
    }
    let host = div()
        .relative()
        .h(px(host_height))
        .flex()
        .flex_col()
        .children(children)
        .child(div().absolute().inset_0().flex().flex_row().children(row));

    // `AcceptDismissHostGrid`.
    let accept_height = theme.double(keys.accept_dismiss_height) as f32;
    let accept_handle = handle.clone();
    let dismiss_handle = handle.clone();
    let accept_button = flyout_button(
        (id.clone(), "accept"),
        glyphs::ACCEPT.char(),
        theme.thickness(keys.accept_margin),
        "Accept",
        move |window, cx| {
            accept(window, cx);
            accept_handle.hide(window, cx);
        },
        theme,
        window,
        cx,
    );
    let dismiss_button = flyout_button(
        (id.clone(), "dismiss"),
        glyphs::CANCEL.char(),
        theme.thickness(keys.dismiss_margin),
        "Dismiss",
        move |window, cx| dismiss_handle.hide(window, cx),
        theme,
        window,
        cx,
    );
    let buttons = div()
        .relative()
        .h(px(accept_height))
        .flex()
        .flex_row()
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .right_0()
                .h(px(spacer_width))
                .bg(hsla(spacer)),
        )
        .child(accept_button)
        .child(dismiss_button);
    div()
        .flex()
        .flex_col()
        .child(host)
        .child(buttons)
        .into_any_element()
}

/// One `LoopingSelector`.
#[allow(clippy::too_many_arguments)]
fn render_column(
    id: &ElementId,
    column: PickerColumn,
    select: ItemHandler,
    focus: &FocusHandle,
    host_height: f32,
    item_height: f32,
    keys: &PickerKeys,
    theme: &Theme,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let column_id = ElementId::from((id.clone(), SharedString::from(column.name)));
    let pointer = pointer_state((column_id.clone(), "pointer"), window, cx);
    let hovered = pointer.read(cx).hovered;
    let item_margin = theme.thickness(keys::LOOPING_SELECTOR_ITEM_MARGIN);
    let radius = theme.corner_radius(keys::CONTROL_CORNER_RADIUS);
    let highlight_foreground = theme.color(keys.highlight_foreground);
    let count = column.items.len() as i64;
    let center_top = (host_height - item_height) / 2.0;
    let reach = (center_top / item_height).ceil() as i64 + 1;
    let text = TextSpec::control(theme);
    let line_height = text.line_height(window);
    let mut items: Vec<AnyElement> = Vec::new();
    for offset in -reach..=reach {
        let target = column.selected as i64 + offset;
        let item = if column.looping && count > 0 {
            target.rem_euclid(count)
        } else if (0..count).contains(&target) {
            target
        } else {
            continue;
        };
        let label = column.items[item as usize].clone();
        let selected = offset == 0;
        let item_pointer = pointer_state(
            (
                column_id.clone(),
                SharedString::from(format!("item-{offset}")),
            ),
            window,
            cx,
        );
        let state = item_pointer.read(cx).common_state(false);
        let (background, foreground) = if selected {
            // The `MonochromaticOverlayPresenter` repaints the selected item in
            // `*FlyoutPresenterHighlightForegroundColor` over the highlight.
            (None, highlight_foreground)
        } else {
            match state {
                CommonState::Pressed => (
                    Some(keys::LOOPING_SELECTOR_ITEM_BACKGROUND_PRESSED),
                    theme.color(keys::LOOPING_SELECTOR_ITEM_FOREGROUND_PRESSED),
                ),
                CommonState::PointerOver => (
                    Some(keys::LOOPING_SELECTOR_ITEM_BACKGROUND_POINTER_OVER),
                    theme.color(keys::LOOPING_SELECTOR_ITEM_FOREGROUND_POINTER_OVER),
                ),
                _ => (None, theme.color(keys::LOOPING_SELECTOR_ITEM_FOREGROUND)),
            }
        };
        let chrome = background.map(|key| Chrome {
            background: theme.brush(key),
            background_sizing: BackgroundSizing::InnerBorderEdge,
            border_brush: Brush::Solid(Color::TRANSPARENT),
            border_thickness: Thickness::default(),
            corner_radius: radius,
        });
        let select = select.clone();
        let item_index = item as usize;
        let padding = column.padding;
        let button = gpui_base::Button::new((
            column_id.clone(),
            SharedString::from(format!("item-{offset}")),
        ))
        .focusable(false)
        .role(Role::ListBoxOption)
        .accessibility_label(label.clone())
        .aria_selected(selected)
        .on_click(move |_, window, cx| select(item_index, window, cx));
        let button = track_pointer(button, &item_pointer)
            .absolute()
            .left(px(item_margin.left))
            .right(px(item_margin.right))
            .top(px(center_top
                + offset as f32 * item_height
                + item_margin.top))
            .h(px(item_height - item_margin.top - item_margin.bottom))
            .flex()
            .items_center()
            .when(column.align_left, |button| button.justify_start())
            .when(!column.align_left, |button| button.justify_center())
            .pl(px(ITEM_CONTENT_MARGIN + padding.left))
            .pr(px(ITEM_CONTENT_MARGIN + padding.right))
            .pt(px(padding.top))
            .pb(px(padding.bottom))
            .text_color(hsla(foreground))
            .children(chrome.map(crate::common::presenter::chrome_layer))
            .child(div().whitespace_nowrap().child(label));
        items.push(button.into_any_element());
    }

    // `UpButton`/`DownButton`, shown in `PointerOver`.
    let up_down = hovered.then(|| {
        let height = theme.double(keys::LOOPING_SELECTOR_UP_DOWN_BUTTON_HEIGHT) as f32;
        let mut buttons = Vec::new();
        for (name, glyph, delta, top) in [
            ("up", glyphs::CARET_UP_SOLID8.char(), -1i64, true),
            ("down", glyphs::CARET_DOWN_SOLID8.char(), 1, false),
        ] {
            let button_pointer = pointer_state((column_id.clone(), name), window, cx);
            let state = button_pointer.read(cx).common_state(false);
            let (background, foreground) = match state {
                CommonState::Pressed => (
                    keys::LOOPING_SELECTOR_UP_DOWN_BUTTON_BACKGROUND_PRESSED,
                    keys::LOOPING_SELECTOR_UP_DOWN_BUTTON_FOREGROUND_PRESSED,
                ),
                CommonState::PointerOver => (
                    keys::LOOPING_SELECTOR_UP_DOWN_BUTTON_BACKGROUND_POINTER_OVER,
                    keys::LOOPING_SELECTOR_UP_DOWN_BUTTON_FOREGROUND_POINTER_OVER,
                ),
                _ => (
                    keys::LOOPING_SELECTOR_UP_DOWN_BUTTON_BACKGROUND,
                    keys::LOOPING_SELECTOR_UP_DOWN_BUTTON_FOREGROUND,
                ),
            };
            // The button's `Background` stays `LoopingSelectorUpDownButtonBackground`;
            // the states set the inner `RootBorder`.
            let base = theme.brush(keys::LOOPING_SELECTOR_UP_DOWN_BUTTON_BACKGROUND);
            let layer = theme.brush(background);
            let selected = column.selected;
            let looping = column.looping;
            let len = column.items.len();
            let select = select.clone();
            let glyph_text = TextSpec::symbol(theme, UP_DOWN_GLYPH_SIZE);
            let button = gpui_base::Button::new((column_id.clone(), name))
                .focusable(false)
                .accessibility_label(if top { "Previous" } else { "Next" })
                .on_click(move |_, window, cx| {
                    let column = PickerColumn {
                        name: "",
                        items: vec![SharedString::default(); len],
                        selected,
                        looping,
                        align_left: false,
                        padding: Thickness::default(),
                        weight: 0.0,
                    };
                    if let Some(target) = step(&column, delta) {
                        select(target, window, cx);
                    }
                });
            let button = track_pointer(button, &button_pointer)
                .absolute()
                .left_0()
                .right_0()
                .h(px(height))
                .when(top, |button| button.top_0())
                .when(!top, |button| button.bottom_0())
                .flex()
                .items_center()
                .justify_center()
                .font(glyph_text.font())
                .text_size(glyph_text.size)
                .line_height(glyph_text.line_height(window))
                .text_color(hsla(theme.color(foreground)))
                .child(
                    canvas(
                        |bounds, _, _| bounds,
                        move |bounds: Bounds<Pixels>, _, window, _| {
                            for brush in [&base, &layer] {
                                gpui_winui_core::paint::paint_background(
                                    bounds,
                                    brush,
                                    BackgroundSizing::InnerBorderEdge,
                                    Thickness::default(),
                                    CornerRadius::default(),
                                    window,
                                );
                            }
                        },
                    )
                    .absolute()
                    .inset_0()
                    .size_full(),
                )
                .child(div().child(glyph.to_string()));
            buttons.push(button.into_any_element());
        }
        buttons
    });

    let focus_theme = keyboard_focused(focus, window).then(|| theme.clone());
    let wheel_select = select.clone();
    let wheel_column = PickerColumn {
        name: column.name,
        items: column.items.clone(),
        selected: column.selected,
        looping: column.looping,
        align_left: column.align_left,
        padding: column.padding,
        weight: column.weight,
    };
    let mut element = div()
        .id(column_id.clone())
        .role(Role::ListBox)
        .aria_label(SharedString::from(
            column.name.trim_end_matches("LoopingSelector"),
        ))
        .track_focus(focus)
        .relative()
        .overflow_hidden()
        .min_w_0()
        .h_full()
        .flex_basis(px(0.0))
        .font(text.font())
        .text_size(text.size)
        .line_height(line_height)
        .on_scroll(move |event: &ScrollEvent, window, cx| {
            let delta = match event.delta {
                ScrollDelta::Lines(lines) => lines.y,
                ScrollDelta::Pixels(pixels) => f32::from(pixels.y) / item_height,
            };
            if delta.abs() >= 0.5 {
                let steps = -delta.signum() as i64;
                if let Some(target) = step(&wheel_column, steps) {
                    wheel_select(target, window, cx);
                }
                cx.stop_propagation();
            }
        })
        .children(items)
        .children(up_down.into_iter().flatten())
        .child(
            canvas(
                |bounds, _, _| bounds,
                move |bounds: Bounds<Pixels>, _, window, _| {
                    if let Some(theme) = &focus_theme {
                        paint_focus_visual(bounds, radius, Thickness::default(), theme, window);
                    }
                },
            )
            .absolute()
            .inset_0()
            .size_full(),
        );
    element.style().flex_grow = Some(column.weight);
    element.style().flex_shrink = Some(1.0);
    track_pointer(element, &pointer).into_any_element()
}

/// An `AcceptButton` or `DismissButton` (`DateTimePickerFlyoutButtonStyle`).
#[allow(clippy::too_many_arguments)]
fn flyout_button(
    id: impl Into<ElementId>,
    glyph: char,
    margin: Thickness,
    label: &'static str,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
    theme: &Theme,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let id: ElementId = id.into();
    let pointer = pointer_state((id.clone(), "pointer"), window, cx);
    let state = pointer.read(cx).common_state(false);
    let (background, border, foreground) = match state {
        CommonState::Pressed => (
            keys::DATE_TIME_PICKER_FLYOUT_BUTTON_BACKGROUND_PRESSED,
            keys::DATE_TIME_PICKER_FLYOUT_BUTTON_BORDER_BRUSH_PRESSED,
            keys::DATE_TIME_PICKER_FLYOUT_BUTTON_FOREGROUND_PRESSED,
        ),
        CommonState::PointerOver => (
            keys::DATE_TIME_PICKER_FLYOUT_BUTTON_BACKGROUND_POINTER_OVER,
            keys::DATE_TIME_PICKER_FLYOUT_BUTTON_BORDER_BRUSH_POINTER_OVER,
            keys::DATE_TIME_PICKER_FLYOUT_BUTTON_FOREGROUND_POINTER_OVER,
        ),
        // `Normal` keeps the inherited presenter foreground.
        _ => (
            keys::DATE_TIME_PICKER_FLYOUT_BUTTON_BACKGROUND,
            keys::DATE_TIME_PICKER_FLYOUT_BUTTON_BORDER_BRUSH,
            keys::TEXT_FILL_COLOR_PRIMARY_BRUSH,
        ),
    };
    let focus = retained_focus((id.clone(), "focus"), window, cx);
    let radius = theme.corner_radius(keys::CONTROL_CORNER_RADIUS);
    let chrome = Chrome {
        background: theme.brush(background),
        background_sizing: BackgroundSizing::InnerBorderEdge,
        border_brush: theme.brush(border),
        border_thickness: theme.thickness(keys::DATE_TIME_FLYOUT_BUTTON_BORDER_THICKNESS),
        corner_radius: radius,
    };
    let focus_visual = keyboard_focused(&focus, window).then_some(Thickness::default());
    let glyph_text = TextSpec::symbol(theme, ACCEPT_DISMISS_GLYPH_SIZE);
    let button = gpui_base::Button::new(id)
        .track_focus(&focus)
        .accessibility_label(label)
        .on_click(move |_, window, cx| on_click(window, cx));
    track_pointer(button, &pointer)
        .relative()
        .flex_1()
        .ml(px(margin.left))
        .mt(px(margin.top))
        .mr(px(margin.right))
        .mb(px(margin.bottom))
        .font(glyph_text.font())
        .text_size(glyph_text.size)
        .line_height(glyph_text.line_height(window))
        .text_color(hsla(theme.color(foreground)))
        .child(chrome_layer_with_focus(chrome, focus_visual, theme))
        .child(div().child(glyph.to_string()))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn column(count: usize, selected: usize, looping: bool) -> PickerColumn {
        PickerColumn {
            name: "test",
            items: vec![SharedString::default(); count],
            selected,
            looping,
            align_left: false,
            padding: Thickness::default(),
            weight: 1.0,
        }
    }

    #[test]
    fn steps_loop_or_stop() {
        assert_eq!(step(&column(12, 0, true), -1), Some(11));
        assert_eq!(step(&column(12, 11, true), 1), Some(0));
        assert_eq!(step(&column(3, 2, false), 1), Some(2));
        assert_eq!(step(&column(3, 0, false), -4), Some(0));
    }
}
