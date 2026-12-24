//! `SelectorBar` and `SelectorBarItem`.
//!
//! Port of `DefaultSelectorBarStyle` and `DefaultSelectorBarItemStyle` in
//! `controls/dev/SelectorBar/SelectorBar.xaml` with `SelectorBar_themeresources.xaml`
//! (microsoft-ui-xaml `winui3/release/2.5.4-experimental`). The bar is an `ItemsView`
//! with a horizontal `StackLayout` and single selection; each item is an
//! `ItemContainer` whose template stacks an icon and a text above a selection pill.
//! The `CombinedStates` group selects the foreground; entering a selected state
//! scales the pill (`PillTransform.ScaleX`) from 1 to 4 and fades it in over
//! `ComboBoxItemScaleAnimationDuration` with `KeySpline="0,0,0,1"`.
//!
//! Behavior follows `SelectorBar.cpp` and `ItemsView`: one tab stop (`TabNavigation`
//! `Once`) on the selected item, Left/Right move focus and selection follows focus
//! unless Ctrl is held, and a click selects.

use std::{
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{
    App, Bounds, ElementId, InteractiveElement, IntoElement, KeyDownEvent, ParentElement, Pixels,
    RenderOnce, Role, SharedString, StatefulInteractiveElement, Styled, Window, canvas, div,
    prelude::FluentBuilder as _, px,
};
use gpui_base::motion::Easing;
use gpui_winui_core::{
    focus::paint_focus_visual,
    paint::{hsla, paint_background},
    text::TextSpec,
    theme,
    visual_state::CommonState,
};
use gpui_winui_icons::Glyph;
use gpui_winui_theme::{ResourceKey, ResourceValue, Theme, Thickness, keys};

use crate::common::{
    pointer::{keyboard_focused, pointer_state, retained_focus, track_pointer},
    style::StyleExt,
};

/// `PillTransform.ScaleX` in the selected states (`SplineDoubleKeyFrame Value="4"`).
const PILL_SELECTED_SCALE: f32 = 4.0;
/// `KeySpline="0,0,0,1"` of the selected-state pill animations.
const PILL_SPLINE: (f32, f32, f32, f32) = (0.0, 0.0, 0.0, 1.0);
/// `SymbolIcon`'s default `FontSize`; the template scales the icon by
/// `SelectorBarItemIconScale` with a render transform that does not affect layout.
const SYMBOL_ICON_SIZE: f32 = 20.0;
/// `RadiusX="0.5" RadiusY="1"` of `PART_SelectionVisual` (GPUI corners are circular).
const PILL_RADIUS: f32 = 1.0;

type SelectionHandler = Rc<dyn Fn(usize, &mut Window, &mut App) + 'static>;

/// An item of a [`SelectorBar`] (`SelectorBarItem`).
#[derive(Clone)]
pub struct SelectorBarItem {
    text: Option<SharedString>,
    icon: Option<Glyph>,
    disabled: bool,
    accessibility_label: Option<SharedString>,
}

impl SelectorBarItem {
    /// An item with a text (`Text`).
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: Some(text.into()),
            icon: None,
            disabled: false,
            accessibility_label: None,
        }
    }

    /// An item without text.
    pub fn empty() -> Self {
        Self {
            text: None,
            icon: None,
            disabled: false,
            accessibility_label: None,
        }
    }

    /// Sets the icon (`Icon`, a `SymbolIcon` or `FontIcon` glyph).
    pub fn icon(mut self, glyph: Glyph) -> Self {
        self.icon = Some(glyph);
        self
    }

    /// Sets `IsEnabled` to the opposite of `disabled`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the accessible name (`AutomationProperties.Name`); defaults to the text.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }
}

/// A WinUI `SelectorBar`: a row of items with single selection.
///
/// The selection is controlled: pass [`SelectorBar::selected_index`] and update it from
/// [`SelectorBar::on_selection_changed`].
#[derive(IntoElement)]
pub struct SelectorBar {
    id: ElementId,
    items: Vec<SelectorBarItem>,
    selected: Option<usize>,
    on_selection_changed: Option<SelectionHandler>,
}

impl SelectorBar {
    /// Creates an empty bar.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            selected: None,
            on_selection_changed: None,
        }
    }

    /// Appends an item (`Items`).
    pub fn item(mut self, item: SelectorBarItem) -> Self {
        self.items.push(item);
        self
    }

    /// Appends items.
    pub fn items(mut self, items: impl IntoIterator<Item = SelectorBarItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Sets the index of the selected item (`SelectedItem`).
    pub fn selected_index(mut self, index: Option<usize>) -> Self {
        self.selected = index;
        self
    }

    /// Handles `SelectionChanged`; receives the index of the newly selected item.
    pub fn on_selection_changed(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_selection_changed = Some(Rc::new(handler));
        self
    }
}

/// Reads a XAML `TimeSpan` string resource such as `00:00:00.167`.
fn time_span(theme: &Theme, key: ResourceKey) -> Duration {
    let ResourceValue::String(text) = theme.resolve(key) else {
        return Duration::ZERO;
    };
    let seconds = text
        .split(':')
        .try_fold(0.0_f64, |total, part| {
            Some(total * 60.0 + part.parse::<f64>().ok()?)
        })
        .unwrap_or(0.0);
    Duration::from_secs_f64(seconds)
}

/// Progress (0..=1) of the pill's selected-state animation for item `id`.
fn pill_progress(
    id: ElementId,
    selected: bool,
    duration: Duration,
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    let state = window.use_keyed_state(id, cx, |_, _| None::<Instant>);
    // A bar rendered with a selection shows it without animating.
    let since = state.update(cx, |since, _| {
        match (selected, *since) {
            (true, None) => *since = Some(Instant::now()),
            (false, Some(_)) => *since = None,
            _ => {}
        }
        *since
    });
    let Some(since) = since else {
        return 0.0;
    };
    if cx.reduce_motion() || duration.is_zero() {
        return 1.0;
    }
    let t = since.elapsed().as_secs_f32() / duration.as_secs_f32();
    if t < 1.0 {
        window.request_animation_frame();
    }
    let (x1, y1, x2, y2) = PILL_SPLINE;
    Easing::cubic_bezier(x1, y1, x2, y2)
        .map(|easing| easing.sample(t))
        .unwrap_or(1.0)
}

/// The foreground key for an item in the `CombinedStates` and `DisabledStates` groups.
fn foreground_key(selected: bool, state: CommonState) -> ResourceKey {
    match (state, selected) {
        (CommonState::Disabled, _) => keys::SELECTOR_BAR_ITEM_FOREGROUND_DISABLED,
        (CommonState::Normal, false) => keys::SELECTOR_BAR_ITEM_FOREGROUND,
        (CommonState::Normal, true) => keys::SELECTOR_BAR_ITEM_FOREGROUND_SELECTED,
        (CommonState::PointerOver, _) => keys::SELECTOR_BAR_ITEM_FOREGROUND_POINTER_OVER,
        // `SelectedPressed` uses the pointer-over foreground.
        (CommonState::Pressed, true) => keys::SELECTOR_BAR_ITEM_FOREGROUND_POINTER_OVER,
        (CommonState::Pressed, false) => keys::SELECTOR_BAR_ITEM_FOREGROUND_PRESSED,
    }
}

/// The background key of `PART_ContainerRoot`.
fn background_key(selected: bool, state: CommonState) -> ResourceKey {
    match (state, selected) {
        (CommonState::Disabled, _) => keys::SELECTOR_BAR_ITEM_BACKGROUND_DISABLED,
        (CommonState::PointerOver, false) => keys::SELECTOR_BAR_ITEM_BACKGROUND_POINTER_OVER,
        (CommonState::Pressed, false) => keys::SELECTOR_BAR_ITEM_BACKGROUND_PRESSED,
        // Selected states set `SelectorBarItemBackgroundSelected` in `SelectedNormal`
        // and leave it in place while pointed or pressed.
        (_, true) => keys::SELECTOR_BAR_ITEM_BACKGROUND_SELECTED,
        (CommonState::Normal, false) => keys::SELECTOR_BAR_ITEM_BACKGROUND,
    }
}

impl RenderOnce for SelectorBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx).clone();
        let bar_style = theme.control_style("SelectorBar", None);
        let item_style = theme.control_style("SelectorBarItem", None);
        let bar_padding = bar_style.thickness("Padding").unwrap_or_default();
        let item_padding = item_style.thickness("Padding").unwrap_or_default();
        let radius = item_style.corner_radius("CornerRadius").unwrap_or_default();
        let focus_margin = item_style
            .thickness("FocusVisualMargin")
            .unwrap_or(Thickness::uniform(-2.0));
        let spacing = theme.double(keys::SELECTOR_BAR_ITEM_SPACING) as f32;
        let icon_margin = theme.thickness(keys::SELECTOR_BAR_ITEM_ICON_VISUAL_MARGIN);
        let icon_scale = theme.double(keys::SELECTOR_BAR_ITEM_ICON_SCALE) as f32;
        let text_margin = theme.thickness(keys::SELECTOR_BAR_ITEM_TEXT_VISUAL_MARGIN);
        let pill_width = theme.double(keys::SELECTOR_BAR_ITEM_PILL_WIDTH) as f32;
        let pill_height = theme.double(keys::SELECTOR_BAR_ITEM_PILL_HEIGHT) as f32;
        let pill_margin = theme.thickness(keys::SELECTOR_BAR_ITEM_SELECTION_VISUAL_MARGIN);
        let pill_duration = time_span(&theme, keys::COMBO_BOX_ITEM_SCALE_ANIMATION_DURATION);
        let text = TextSpec::control(&theme);
        let line_height = text.line_height(window);
        let symbol = TextSpec::symbol(&theme, SYMBOL_ICON_SIZE * icon_scale);

        let count = self.items.len();
        let enabled: Vec<bool> = self.items.iter().map(|item| !item.disabled).collect();
        // `TabNavigation="Once"`: the bar is one tab stop, on the selected item or
        // else on the first focusable one.
        let roving = self
            .selected
            .filter(|&i| enabled.get(i).copied().unwrap_or(false))
            .or_else(|| enabled.iter().position(|&e| e));
        let handles: Vec<_> = (0..count)
            .map(|i| retained_focus((self.id.clone(), format!("item-{i}")), window, cx))
            .collect();

        let mut bar = div()
            .id(self.id.clone())
            .role(Role::List)
            .flex()
            .flex_row()
            .flex_none()
            .pl(px(bar_padding.left))
            .pt(px(bar_padding.top))
            .pr(px(bar_padding.right))
            .pb(px(bar_padding.bottom));

        {
            let handles = handles.clone();
            let enabled = enabled.clone();
            let on_change = self.on_selection_changed.clone();
            let selected = self.selected;
            bar = bar.on_key_down(move |event: &KeyDownEvent, window, cx| {
                let step: isize = match event.keystroke.key.as_str() {
                    "left" => -1,
                    "right" => 1,
                    _ => return,
                };
                let Some(current) = handles.iter().position(|h| h.is_focused(window)) else {
                    return;
                };
                let mut next = current as isize + step;
                while next >= 0 && (next as usize) < handles.len() && !enabled[next as usize] {
                    next += step;
                }
                if next < 0 || next as usize >= handles.len() {
                    return;
                }
                cx.stop_propagation();
                let next = next as usize;
                handles[next].focus(window, cx);
                // Selection follows focus unless Ctrl is held.
                if !event.keystroke.modifiers.control
                    && selected != Some(next)
                    && let Some(on_change) = &on_change
                {
                    on_change(next, window, cx);
                }
                window.refresh();
            });
        }

        for (index, item) in self.items.into_iter().enumerate() {
            let item_id = ElementId::from((self.id.clone(), format!("item-{index}")));
            let selected = self.selected == Some(index);
            let pointer = pointer_state((item_id.clone(), "pointer"), window, cx);
            let state = pointer.read(cx).common_state(item.disabled);
            let focus = handles[index].clone();
            let focused = keyboard_focused(&focus, window);
            let foreground = hsla(theme.color(foreground_key(selected, state)));
            let background = theme.brush(background_key(selected, state));
            let pill_fill = if item.disabled {
                theme.color(keys::SELECTOR_BAR_ITEM_DISABLED_PILL_FILL)
            } else {
                theme.color(keys::SELECTOR_BAR_ITEM_PILL_FILL)
            };
            let progress = pill_progress(
                (item_id.clone(), "pill").into(),
                selected,
                pill_duration,
                window,
                cx,
            );
            let pill_scale = 1.0 + (PILL_SELECTED_SCALE - 1.0) * progress;
            let label = item
                .accessibility_label
                .clone()
                .or_else(|| item.text.clone());

            let content = div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(spacing))
                .pl(px(item_padding.left))
                .pt(px(item_padding.top))
                .pr(px(item_padding.right))
                .pb(px(item_padding.bottom))
                .when_some(item.icon, |row, glyph| {
                    row.child(
                        div()
                            .flex_none()
                            .size(px(SYMBOL_ICON_SIZE))
                            .ml(px(icon_margin.left))
                            .mr(px(icon_margin.right))
                            .flex()
                            .items_center()
                            .justify_center()
                            .font(symbol.font())
                            .text_size(symbol.size)
                            .line_height(px(SYMBOL_ICON_SIZE))
                            .child(glyph.char().to_string()),
                    )
                })
                .when_some(item.text.clone(), |row, label| {
                    row.child(
                        div()
                            .ml(px(text_margin.left))
                            .mr(px(text_margin.right))
                            .mt(px(text_margin.top))
                            .mb(px(text_margin.bottom))
                            .font(text.font())
                            .text_size(text.size)
                            .line_height(line_height)
                            .child(label),
                    )
                });
            // `PART_SelectionVisual`: Grid.Row="1", centered (Width fixed, `RenderTransformOrigin` 0.5,0.5).
            let pill = div()
                .h(px(pill_height))
                .ml(px(pill_margin.left))
                .mr(px(pill_margin.right))
                .flex()
                .justify_center()
                .child(
                    div()
                        .h(px(pill_height))
                        .w(px(pill_width * pill_scale))
                        .rounded(px(PILL_RADIUS))
                        .bg(hsla(pill_fill))
                        .opacity(progress),
                );

            let chrome_background = background.clone();
            let theme_for_focus = theme.clone();
            let chrome = canvas(
                |bounds, _, _| bounds,
                move |bounds: Bounds<Pixels>, _, window, _| {
                    paint_background(
                        bounds,
                        &chrome_background,
                        Default::default(),
                        Thickness::default(),
                        radius,
                        window,
                    );
                    if focused {
                        paint_focus_visual(bounds, radius, focus_margin, &theme_for_focus, window);
                    }
                },
            )
            .absolute()
            .inset_0()
            .size_full();

            let mut button = gpui_base::Button::new(item_id.clone())
                .role(Role::ListItem)
                .track_focus(&focus)
                .tab_stop(roving == Some(index))
                .disabled(item.disabled);
            if let Some(label) = label {
                button = button.accessibility_label(label);
            }
            if let Some(on_change) = self.on_selection_changed.clone() {
                button = button.on_click(move |_, window, cx| {
                    if !selected {
                        on_change(index, window, cx);
                    }
                });
            }
            let button = track_pointer(button, &pointer)
                .aria_selected(selected)
                .aria_position_in_set(index + 1)
                .aria_size_of_set(count)
                .relative()
                .flex_col()
                .items_stretch()
                .justify_start()
                .flex_none()
                .line_height(line_height)
                .text_color(foreground)
                .child(chrome)
                .child(content)
                .child(pill);
            bar = bar.child(button);
        }
        bar
    }
}

#[cfg(test)]
mod tests {
    use gpui_winui_theme::ThemeVariant;

    use super::*;

    #[test]
    fn pill_animation_duration_comes_from_combo_box_resource() {
        let theme = Theme::new(ThemeVariant::Light);
        assert_eq!(
            time_span(&theme, keys::COMBO_BOX_ITEM_SCALE_ANIMATION_DURATION),
            Duration::from_millis(167)
        );
    }

    #[test]
    fn selected_pressed_uses_pointer_over_foreground() {
        assert_eq!(
            foreground_key(true, CommonState::Pressed),
            keys::SELECTOR_BAR_ITEM_FOREGROUND_POINTER_OVER
        );
        assert_eq!(
            background_key(false, CommonState::Normal),
            keys::SELECTOR_BAR_ITEM_BACKGROUND
        );
    }
}
