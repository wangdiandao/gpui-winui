//! `BreadcrumbBar` and `BreadcrumbBarItem`.
//!
//! Port of `DefaultBreadcrumbBarItemStyle` and the `BreadcrumbBar` style in
//! `controls/dev/Breadcrumb/BreadcrumbBar.xaml` with `BreadcrumbBar_themeresources.xaml`
//! (microsoft-ui-xaml `winui3/release/2.5.4-experimental`). Each item is a
//! `PART_ItemButton` followed by `PART_ChevronTextBlock`; the last item shows
//! `PART_LastItemContentPresenter` instead (`InlineItemTypeStates.LastItem`). The
//! button's `CommonStates` change the content foreground.
//!
//! Layout and behavior follow `BreadcrumbLayout.cpp`, `BreadcrumbBar.cpp`, and
//! `BreadcrumbBarItem.cpp`: when the items do not fit, an ellipsis item is shown first
//! and the items that fit are arranged from the last one backwards; the ellipsis opens
//! a flyout listing the hidden items, nearest first. Clicking an item, or pressing
//! Enter or Space on it, raises `ItemClicked` with the item's index; Left and Right
//! move focus between the visible items.

use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, ElementId, Entity, FocusHandle, Hsla, InteractiveElement, IntoElement,
    KeyDownEvent, ParentElement, Pixels, RenderOnce, Role, SharedString,
    StatefulInteractiveElement, Styled, TextRun, Window, canvas, div, prelude::FluentBuilder as _,
    px,
};
use gpui_base::{Popover, PopoverState};
use gpui_winui_core::{
    focus::paint_focus_visual,
    paint::{BackgroundSizing, Chrome, hsla, paint_background},
    text::TextSpec,
    theme,
    visual_state::CommonState,
};
use gpui_winui_theme::{CornerRadius, ResourceKey, ResourceValue, Theme, Thickness, keys};

use crate::common::{
    pointer::{keyboard_focused, pointer_state, retained_focus, track_pointer},
    style::StyleExt,
};

/// `PART_ItemButton` and `PART_LastItemContentPresenter`: `Padding="1,3"`.
const ITEM_PADDING: Thickness = Thickness {
    left: 1.0,
    top: 3.0,
    right: 1.0,
    bottom: 3.0,
};
/// `PART_ItemContentPresenter`: `LineHeight="20"`.
const ITEM_LINE_HEIGHT: f32 = 20.0;
/// `PART_ItemButton`: `FocusVisualMargin="-3"`.
const ITEM_FOCUS_VISUAL_MARGIN: f32 = -3.0;
/// `PART_EllipsisTextBlock`: `Padding="3"`, `Text="&#xE712;"`.
const ELLIPSIS_PADDING: f32 = 3.0;
const ELLIPSIS_GLYPH: char = '\u{E712}';
/// `EllipsisDropDown` state: `PART_LayoutRoot.Padding="11,7,11,9"`, `Margin="5,3"`.
const DROP_DOWN_PADDING: Thickness = Thickness {
    left: 11.0,
    top: 7.0,
    right: 11.0,
    bottom: 9.0,
};
const DROP_DOWN_MARGIN: Thickness = Thickness {
    left: 5.0,
    top: 3.0,
    right: 5.0,
    bottom: 3.0,
};
/// The ellipsis `FlyoutPresenterStyle`: `Padding="0,2"`, `MinHeight="40"`.
const FLYOUT_PADDING: Thickness = Thickness {
    left: 0.0,
    top: 2.0,
    right: 0.0,
    bottom: 2.0,
};
const FLYOUT_MIN_HEIGHT: f32 = 40.0;

type ClickHandler = Rc<dyn Fn(usize, &mut Window, &mut App) + 'static>;

/// A WinUI `BreadcrumbBar`, showing the path to the current location.
#[derive(IntoElement)]
pub struct BreadcrumbBar {
    id: ElementId,
    items: Vec<SharedString>,
    on_item_clicked: Option<ClickHandler>,
}

impl BreadcrumbBar {
    /// Creates an empty bar.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            on_item_clicked: None,
        }
    }

    /// Sets the items (`ItemsSource`), from the root to the current location.
    pub fn items<T: Into<SharedString>>(mut self, items: impl IntoIterator<Item = T>) -> Self {
        self.items = items.into_iter().map(Into::into).collect();
        self
    }

    /// Handles `ItemClicked`; receives the index of the clicked item.
    pub fn on_item_clicked(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_item_clicked = Some(Rc::new(handler));
        self
    }
}

/// Values every part reads from the theme.
#[derive(Clone)]
struct Resources {
    theme: Theme,
    text: TextSpec,
    symbol: TextSpec,
    chevron: TextSpec,
    chevron_glyph: SharedString,
    chevron_padding: Thickness,
    radius: CornerRadius,
}

impl Resources {
    fn new(theme: &Theme) -> Self {
        let style = theme.control_style("BreadcrumbBarItem", None);
        let family = match theme.resolve(keys::CONTENT_CONTROL_THEME_FONT_FAMILY) {
            ResourceValue::FontFamily(family) => family,
            _ => "XamlAutoFontFamily",
        };
        let size = theme.double(keys::BREADCRUMB_BAR_ITEM_THEME_FONT_SIZE) as f32;
        let weight = f32::from(theme.font_weight(keys::BREADCRUMB_BAR_ITEM_FONT_WEIGHT).0);
        let chevron_glyph = match theme.resolve(keys::BREADCRUMB_BAR_CHEVRON_LEFT_TO_RIGHT) {
            ResourceValue::String(glyph) => SharedString::from(*glyph),
            _ => SharedString::default(),
        };
        Self {
            theme: theme.clone(),
            text: TextSpec::new(family, size, weight),
            symbol: TextSpec::symbol(theme, size),
            chevron: TextSpec::symbol(
                theme,
                theme.double(keys::BREADCRUMB_BAR_CHEVRON_FONT_SIZE) as f32,
            ),
            chevron_glyph,
            chevron_padding: theme.thickness(keys::BREADCRUMB_BAR_CHEVRON_PADDING),
            radius: style.corner_radius("CornerRadius").unwrap_or_default(),
        }
    }

    fn color(&self, key: ResourceKey) -> Hsla {
        hsla(self.theme.color(key))
    }
}

fn text_width(text: &SharedString, spec: &TextSpec, window: &Window) -> f32 {
    let run = TextRun {
        len: text.len(),
        font: spec.font(),
        color: Hsla::default(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    f32::from(
        window
            .text_system()
            .shape_line(text.clone(), spec.size, &[run], None)
            .width,
    )
}

/// Which items are arranged: `BreadcrumbLayout::ArrangeOverride`. Returns `None`
/// when everything fits, otherwise the index of the first item shown after the
/// ellipsis. `widths` are the desired widths of the items (the last one without a
/// chevron) and `ellipsis` the ellipsis item's.
fn first_visible(widths: &[f32], ellipsis: f32, available: f32) -> Option<usize> {
    let total: f32 = widths.iter().sum();
    let last = widths.len().checked_sub(1)?;
    if total <= available {
        return None;
    }
    let mut accumulated = widths[last] + ellipsis;
    for i in (0..last).rev() {
        let next = accumulated + widths[i];
        if next > available {
            return Some(i + 1);
        }
        accumulated = next;
    }
    Some(0)
}

/// The foreground of `PART_ItemButton`'s content in `CommonStates`.
fn button_foreground(state: CommonState) -> ResourceKey {
    match state {
        CommonState::Normal => keys::BREADCRUMB_BAR_FOREGROUND_BRUSH,
        CommonState::PointerOver => keys::BREADCRUMB_BAR_HOVER_FOREGROUND_BRUSH,
        CommonState::Pressed => keys::BREADCRUMB_BAR_PRESSED_FOREGROUND_BRUSH,
        CommonState::Disabled => keys::BREADCRUMB_BAR_DISABLED_FOREGROUND_BRUSH,
    }
}

fn focus_layer(focused: bool, radius: CornerRadius, theme: &Theme) -> impl IntoElement + use<> {
    let theme = theme.clone();
    canvas(
        |bounds, _, _| bounds,
        move |bounds: Bounds<Pixels>, _, window, _| {
            if focused {
                paint_focus_visual(
                    bounds,
                    radius,
                    Thickness::uniform(ITEM_FOCUS_VISUAL_MARGIN),
                    &theme,
                    window,
                );
            }
        },
    )
    .absolute()
    .inset_0()
    .size_full()
}

fn chevron(res: &Resources) -> impl IntoElement + use<> {
    // PART_ChevronTextBlock.
    div()
        .flex_none()
        .pl(px(res.chevron_padding.left))
        .pr(px(res.chevron_padding.right))
        .font(res.chevron.font())
        .text_size(res.chevron.size)
        .line_height(res.chevron.size)
        .text_color(res.color(keys::BREADCRUMB_BAR_NORMAL_FOREGROUND_BRUSH))
        .child(res.chevron_glyph.clone())
}

/// `PART_ItemButton` with its content and the chevron.
fn inline_item(
    (id, label): (ElementId, SharedString),
    content: AnyElement,
    focus: &FocusHandle,
    res: &Resources,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let pointer = pointer_state((id.clone(), "pointer"), window, cx);
    let state = pointer.read(cx).common_state(false);
    let focused = keyboard_focused(focus, window);
    let button = gpui_base::Button::new(id.clone())
        .accessibility_label(label)
        .track_focus(focus)
        .on_click(on_click);
    let button = track_pointer(button, &pointer)
        .relative()
        .flex_none()
        .pl(px(ITEM_PADDING.left))
        .pt(px(ITEM_PADDING.top))
        .pr(px(ITEM_PADDING.right))
        .pb(px(ITEM_PADDING.bottom))
        .line_height(px(ITEM_LINE_HEIGHT))
        .text_color(res.color(button_foreground(state)))
        .child(focus_layer(focused, res.radius, &res.theme))
        .child(content);
    div()
        .flex()
        .flex_row()
        .items_center()
        .flex_none()
        .child(button)
        .child(chevron(res))
        .into_any_element()
}

/// A `BreadcrumbBarItem` in the `EllipsisDropDown` state, inside the flyout.
fn drop_down_item(
    id: ElementId,
    label: SharedString,
    res: &Resources,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let pointer = pointer_state((id.clone(), "pointer"), window, cx);
    let state = pointer.read(cx).common_state(false);
    let focus = retained_focus((id.clone(), "focus"), window, cx);
    let focused = keyboard_focused(&focus, window);
    let (background, foreground) = match state {
        CommonState::Normal => (
            keys::BREADCRUMB_BAR_ELLIPSIS_DROP_DOWN_ITEM_BACKGROUND,
            keys::BREADCRUMB_BAR_FOREGROUND_BRUSH,
        ),
        CommonState::PointerOver => (
            keys::BREADCRUMB_BAR_ELLIPSIS_DROP_DOWN_ITEM_BACKGROUND_POINTER_OVER,
            keys::BREADCRUMB_BAR_ELLIPSIS_DROP_DOWN_ITEM_FOREGROUND_POINTER_OVER,
        ),
        CommonState::Pressed => (
            keys::BREADCRUMB_BAR_ELLIPSIS_DROP_DOWN_ITEM_BACKGROUND_PRESSED,
            keys::BREADCRUMB_BAR_ELLIPSIS_DROP_DOWN_ITEM_FOREGROUND_PRESSED,
        ),
        CommonState::Disabled => (
            keys::BREADCRUMB_BAR_ELLIPSIS_DROP_DOWN_ITEM_BACKGROUND_DISABLED,
            keys::BREADCRUMB_BAR_ELLIPSIS_DROP_DOWN_ITEM_FOREGROUND_DISABLED,
        ),
    };
    let background = res.theme.brush(background);
    let radius = res.radius;
    let theme = res.theme.clone();
    let button = gpui_base::Button::new(id)
        .accessibility_label(label.clone())
        .track_focus(&focus)
        .on_click(on_click);
    track_pointer(button, &pointer)
        .relative()
        .justify_start()
        .ml(px(DROP_DOWN_MARGIN.left))
        .mt(px(DROP_DOWN_MARGIN.top))
        .mr(px(DROP_DOWN_MARGIN.right))
        .mb(px(DROP_DOWN_MARGIN.bottom))
        .pl(px(DROP_DOWN_PADDING.left))
        .pt(px(DROP_DOWN_PADDING.top))
        .pr(px(DROP_DOWN_PADDING.right))
        .pb(px(DROP_DOWN_PADDING.bottom))
        .line_height(res.text.line_height(window))
        .text_color(res.color(foreground))
        .child(
            canvas(
                |bounds, _, _| bounds,
                move |bounds: Bounds<Pixels>, _, window, _| {
                    paint_background(
                        bounds,
                        &background,
                        BackgroundSizing::InnerBorderEdge,
                        Thickness::default(),
                        radius,
                        window,
                    );
                    if focused {
                        // `PART_LayoutRoot.FocusVisualMargin="-3"` in `EllipsisDropDown`.
                        paint_focus_visual(
                            bounds,
                            radius,
                            Thickness::uniform(ITEM_FOCUS_VISUAL_MARGIN),
                            &theme,
                            window,
                        );
                    }
                },
            )
            .absolute()
            .inset_0()
            .size_full(),
        )
        .child(label)
        .into_any_element()
}

fn flyout_content(
    id: ElementId,
    hidden: Vec<(usize, SharedString)>,
    res: Resources,
    on_item_clicked: Option<ClickHandler>,
    popover: Entity<PopoverState>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let theme = &res.theme;
    let chrome = Chrome {
        background: theme.brush(keys::BREADCRUMB_BAR_ELLIPSIS_FLYOUT_PRESENTER_BACKGROUND),
        background_sizing: BackgroundSizing::InnerBorderEdge,
        border_brush: theme.brush(keys::BREADCRUMB_BAR_ELLIPSIS_FLYOUT_PRESENTER_BORDER_BRUSH),
        border_thickness: theme
            .thickness(keys::BREADCRUMB_BAR_ELLIPSIS_FLYOUT_PRESENTER_BORDER_THEME_THICKNESS),
        corner_radius: theme.corner_radius(keys::OVERLAY_CORNER_RADIUS),
    };
    let border = chrome.border_thickness;
    let max_width = theme.double(keys::FLYOUT_THEME_MAX_WIDTH) as f32;
    let mut list = div()
        .relative()
        .flex()
        .flex_col()
        .min_h(px(FLYOUT_MIN_HEIGHT))
        .max_w(px(max_width))
        .pl(px(border.left + FLYOUT_PADDING.left))
        .pt(px(border.top + FLYOUT_PADDING.top))
        .pr(px(border.right + FLYOUT_PADDING.right))
        .pb(px(border.bottom + FLYOUT_PADDING.bottom))
        .font(res.text.font())
        .text_size(res.text.size)
        .child(
            canvas(
                |bounds, _, _| bounds,
                move |bounds: Bounds<Pixels>, _, window, _| chrome.paint(bounds, window),
            )
            .absolute()
            .inset_0()
            .size_full(),
        );
    // `CloneEllipsisItemSource`: the hidden items in reverse order.
    for (index, label) in hidden.into_iter().rev() {
        let on_item_clicked = on_item_clicked.clone();
        let popover = popover.clone();
        list = list.child(drop_down_item(
            (id.clone(), format!("drop-down-{index}")).into(),
            label,
            &res,
            move |_, window, cx| {
                popover.update(cx, |state, cx| state.dismiss(window, cx));
                if let Some(handler) = &on_item_clicked {
                    handler(index, window, cx);
                }
            },
            window,
            cx,
        ));
    }
    list.into_any_element()
}

impl RenderOnce for BreadcrumbBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let res = Resources::new(theme(cx));
        let count = self.items.len();

        // BreadcrumbLayout::MeasureOverride: desired widths of every item.
        let chevron_width = res.chevron_padding.left
            + res.chevron_padding.right
            + text_width(&res.chevron_glyph, &res.chevron, window);
        let widths: Vec<f32> = self
            .items
            .iter()
            .enumerate()
            .map(|(i, item)| {
                let chevron = if i + 1 == count { 0.0 } else { chevron_width };
                ITEM_PADDING.left
                    + ITEM_PADDING.right
                    + text_width(item, &res.text, window)
                    + chevron
            })
            .collect();
        let ellipsis_width = ITEM_PADDING.left
            + ITEM_PADDING.right
            + 2.0 * ELLIPSIS_PADDING
            + text_width(
                &SharedString::from(ELLIPSIS_GLYPH.to_string()),
                &res.symbol,
                window,
            )
            + chevron_width;
        let available =
            window.use_keyed_state((self.id.clone(), "available"), cx, |_, _| None::<f32>);
        let first = available
            .read(cx)
            .and_then(|available| first_visible(&widths, ellipsis_width, available));
        let first_shown = first.unwrap_or(0);

        let visible: Vec<usize> = (first_shown..count).collect();
        // Focus handles, ellipsis first: Left/Right move between them.
        let ellipsis_focus = retained_focus((self.id.clone(), "ellipsis"), window, cx);
        let item_focus: Vec<FocusHandle> = (0..count)
            .map(|i| retained_focus((self.id.clone(), format!("item-{i}-focus")), window, cx))
            .collect();
        let mut order: Vec<FocusHandle> = Vec::new();
        if first.is_some() {
            order.push(ellipsis_focus.clone());
        }
        order.extend(visible.iter().map(|&i| item_focus[i].clone()));

        let measured = available.clone();
        let mut bar = div()
            .id(self.id.clone())
            .role(Role::Navigation)
            .relative()
            .w_full()
            .flex()
            .flex_row()
            .items_center()
            .font(res.text.font())
            .text_size(res.text.size)
            .line_height(px(ITEM_LINE_HEIGHT))
            .child(
                canvas(
                    move |bounds: Bounds<Pixels>, _, cx| {
                        let width = f32::from(bounds.size.width);
                        measured.update(cx, |available, cx| {
                            if *available != Some(width) {
                                *available = Some(width);
                                cx.notify();
                            }
                        });
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0()
                .size_full(),
            )
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                let step: isize = match event.keystroke.key.as_str() {
                    "left" => -1,
                    "right" => 1,
                    _ => return,
                };
                let Some(current) = order.iter().position(|h| h.is_focused(window)) else {
                    return;
                };
                let next = current as isize + step;
                if next < 0 || next as usize >= order.len() {
                    return;
                }
                cx.stop_propagation();
                order[next as usize].focus(window, cx);
                window.refresh();
            });

        if first.is_some() {
            let hidden: Vec<(usize, SharedString)> = self.items[..first_shown]
                .iter()
                .cloned()
                .enumerate()
                .collect();
            let ellipsis = inline_item(
                // `AutomationNameEllipsisBreadcrumbBarItem`.
                ((self.id.clone(), "ellipsis-button").into(), "More".into()),
                div()
                    .p(px(ELLIPSIS_PADDING))
                    .font(res.symbol.font())
                    .text_size(res.symbol.size)
                    .line_height(res.symbol.size)
                    .child(ELLIPSIS_GLYPH.to_string())
                    .into_any_element(),
                &ellipsis_focus,
                &res,
                |_, _, _| {},
                window,
                cx,
            );
            let id = self.id.clone();
            let flyout_res = res.clone();
            let on_item_clicked = self.on_item_clicked.clone();
            bar = bar.child(
                Popover::new((self.id.clone(), "ellipsis"))
                    .anchor(gpui::Anchor::TopLeft)
                    .trigger_with(move |_, _, _| ellipsis)
                    .content(move |_, window, cx| {
                        let popover = cx.entity();
                        flyout_content(id, hidden, flyout_res, on_item_clicked, popover, window, cx)
                    }),
            );
        }

        for &index in &visible {
            let label = self.items[index].clone();
            let id = ElementId::from((self.id.clone(), format!("item-{index}")));
            let on_item_clicked = self.on_item_clicked.clone();
            let is_last = index + 1 == count;
            let click = move |event: &gpui::ClickEvent, window: &mut Window, cx: &mut App| {
                // The last item has no button: only Enter and Space invoke it.
                if is_last && !event.is_keyboard() {
                    return;
                }
                if let Some(handler) = &on_item_clicked {
                    handler(index, window, cx);
                }
            };
            if is_last {
                // PART_LastItemContentPresenter.
                let focus = &item_focus[index];
                let focused = keyboard_focused(focus, window);
                bar = bar.child(
                    gpui_base::Button::new(id)
                        .accessibility_label(label.clone())
                        .track_focus(focus)
                        .on_click(click)
                        .relative()
                        .flex_none()
                        .pl(px(ITEM_PADDING.left))
                        .pt(px(ITEM_PADDING.top))
                        .pr(px(ITEM_PADDING.right))
                        .pb(px(ITEM_PADDING.bottom))
                        .line_height(px(ITEM_LINE_HEIGHT))
                        .text_color(res.color(keys::BREADCRUMB_BAR_CURRENT_NORMAL_FOREGROUND_BRUSH))
                        .child(focus_layer(focused, res.radius, &res.theme))
                        .child(label),
                );
            } else {
                bar = bar.child(inline_item(
                    (id, label.clone()),
                    div().child(label).into_any_element(),
                    &item_focus[index],
                    &res,
                    click,
                    window,
                    cx,
                ));
            }
        }
        bar.when(count == 0, |bar| bar.min_h(px(0.0)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_keeps_the_last_items_that_fit() {
        let widths = [50.0, 50.0, 50.0, 40.0];
        assert_eq!(first_visible(&widths, 20.0, 500.0), None);
        // 40 + 20 + 50 = 110 fits in 120, one more does not.
        assert_eq!(first_visible(&widths, 20.0, 120.0), Some(2));
        // Only the ellipsis and the last item.
        assert_eq!(first_visible(&widths, 20.0, 10.0), Some(3));
    }
}
