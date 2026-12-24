//! `ItemContainer`.
//!
//! Port of `controls/dev/ItemContainer/ItemContainer.xaml` and
//! `ItemContainer_themeresources.xaml` (microsoft-ui-xaml
//! `winui3/release/2.5.4-experimental`). The template is a `Grid` with the content,
//! then `PART_SelectionVisual` (a 3 px accent border while selected),
//! `PART_CommonVisual` (a rectangle over the content whose fill and stroke follow the
//! `CombinedStates` group, inset by `ItemContainerSelectedInnerMargin` while selected),
//! and `PART_SelectionCheckbox` (a `CheckBox` with `ItemContainerSelectionCheckboxStyle`,
//! top right, shown in `Multiple` mode).

use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, Div, ElementId, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement, StyleRefinement,
    Styled, Window, canvas, div, prelude::FluentBuilder, px,
};
use gpui_base::{A11yDisabledExt, TestSupportExt};
use gpui_winui_core::{focus::paint_focus_visual, text::TextSpec, theme};
use gpui_winui_theme::{ResourceKey, Theme, Thickness, keys};

use super::parts::color;
use crate::common::{
    animated_visual::icon,
    animated_visuals::ACCEPT,
    pointer::{keyboard_focused, pointer_state, track_pointer},
    style::StyleExt,
};

/// `PART_SelectionVisual` `BorderThickness`.
const SELECTION_VISUAL_THICKNESS: f32 = 3.0;

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// An `ItemContainer`: the selectable container of an `ItemsView` item.
#[derive(IntoElement)]
pub struct ItemContainer {
    id: ElementId,
    content: Option<AnyElement>,
    selected: bool,
    multi_select: bool,
    disabled: bool,
    focus: Option<FocusHandle>,
    label: Option<SharedString>,
    fill: bool,
    on_click: Option<ClickHandler>,
    style: StyleRefinement,
}

impl Styled for ItemContainer {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ItemContainer {
    /// An item container.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            content: None,
            selected: false,
            multi_select: false,
            disabled: false,
            focus: None,
            label: None,
            fill: false,
            on_click: None,
            style: StyleRefinement::default(),
        }
    }

    /// Sets the child.
    pub fn child(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// Sets `IsSelected`.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Shows the selection check box (`MultiSelectMode` `Multiple`).
    pub fn multi_select(mut self, multi_select: bool) -> Self {
        self.multi_select = multi_select;
        self
    }

    /// Sets `IsEnabled` to the opposite of `disabled`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Tracks keyboard focus with `focus`.
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }

    /// Sets the accessible name.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Fills the parent (a layout slot) instead of sizing to the child.
    pub fn fill(mut self, fill: bool) -> Self {
        self.fill = fill;
        self
    }

    /// Handles clicks.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

/// `CombinedStates`: the `PART_CommonVisual` fill and stroke.
fn common_visual(selected: bool, pressed: bool, pointer_over: bool) -> (ResourceKey, ResourceKey) {
    match (selected, pressed, pointer_over) {
        (false, false, false) => (
            keys::ITEM_CONTAINER_BACKGROUND,
            keys::ITEM_CONTAINER_BORDER_BRUSH,
        ),
        (false, false, true) => (
            keys::ITEM_CONTAINER_POINTER_OVER_BACKGROUND,
            keys::ITEM_CONTAINER_POINTER_OVER_BORDER_BRUSH,
        ),
        (false, true, _) => (
            keys::ITEM_CONTAINER_PRESSED_BACKGROUND,
            keys::ITEM_CONTAINER_PRESSED_BORDER_BRUSH,
        ),
        (true, false, false) => (
            keys::ITEM_CONTAINER_SELECTED_BACKGROUND,
            keys::ITEM_CONTAINER_SELECTED_INNER_BORDER_BRUSH,
        ),
        (true, false, true) => (
            keys::ITEM_CONTAINER_SELECTED_POINTER_OVER_BACKGROUND,
            keys::ITEM_CONTAINER_SELECTED_INNER_BORDER_BRUSH,
        ),
        (true, true, _) => (
            keys::ITEM_CONTAINER_SELECTED_PRESSED_BACKGROUND,
            keys::ITEM_CONTAINER_SELECTED_INNER_BORDER_BRUSH,
        ),
    }
}

/// `PART_SelectionVisual` `BorderBrush` in the selected states.
fn selection_visual(pressed: bool, pointer_over: bool) -> ResourceKey {
    if pressed {
        keys::ITEM_CONTAINER_SELECTION_VISUAL_PRESSED_BACKGROUND
    } else if pointer_over {
        keys::ITEM_CONTAINER_SELECTION_VISUAL_POINTER_OVER_BACKGROUND
    } else {
        keys::ITEM_CONTAINER_SELECTION_VISUAL_BACKGROUND
    }
}

impl RenderOnce for ItemContainer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx).clone();
        let style = theme.control_style("ItemContainer", None);
        let radius = style
            .corner_radius("CornerRadius")
            .unwrap_or_else(|| theme.corner_radius(keys::CONTROL_CORNER_RADIUS));
        let pointer = pointer_state((self.id.clone(), "pointer"), window, cx);
        let flags = *pointer.read(cx);
        let pointer_over = flags.hovered && !self.disabled;
        let pressed = flags.pressed() && !self.disabled;
        let (fill, stroke) = common_visual(self.selected, pressed, pointer_over);
        let inner = if self.selected {
            theme.thickness(keys::ITEM_CONTAINER_SELECTED_INNER_MARGIN)
        } else {
            Thickness::default()
        };
        let stroke_thickness = theme
            .thickness(keys::ITEM_CONTAINER_SELECTED_INNER_THICKNESS)
            .left;
        let focus_visual = self
            .focus
            .as_ref()
            .is_some_and(|focus| keyboard_focused(focus, window));
        let text = TextSpec::control(&theme);
        let check_mark = self.multi_select.then(|| {
            icon(
                (self.id.clone(), "check-mark"),
                &ACCEPT,
                if self.selected {
                    "NormalOn"
                } else {
                    "NormalOff"
                },
                theme.double(keys::CHECK_BOX_SIZE) as f32,
                window,
                cx,
            )
        });

        let mut base = div();
        *base.style() = self.style;
        let mut root = base
            .id(self.id.clone())
            .role(Role::ListItem)
            .aria_selected(self.selected)
            .when_some(self.label, |root, label| root.aria_label(label))
            .test_support();
        if let Some(focus) = &self.focus {
            root = root.track_focus(focus);
        }
        let root = track_pointer(root, &pointer);
        let disabled = self.disabled;
        root.when_some(self.on_click.filter(|_| !disabled), |root, on_click| {
            root.on_click(move |event, window, cx| on_click(event, window, cx))
        })
        .relative()
        .when(self.fill, |root| root.size_full())
        .rounded(px(radius.top_left))
        .bg(gpui_winui_core::paint::hsla(
            style
                .brush("Background")
                .map(|brush| brush.representative_color())
                .unwrap_or_else(|| theme.color(keys::ITEM_CONTAINER_BACKGROUND)),
        ))
        .overflow_hidden()
        .font(text.font())
        .text_size(text.size)
        .line_height(text.line_height(window))
        .text_color(color(&theme, keys::TEXT_FILL_COLOR_PRIMARY_BRUSH))
        .when(disabled, |root| {
            root.opacity(theme.double(keys::ITEM_CONTAINER_DISABLED_OPACITY) as f32)
        })
        .children(self.content)
        // PART_SelectionVisual (collapsed while disabled).
        .when(self.selected && !disabled, |root| {
            root.child(
                div()
                    .absolute()
                    .inset_0()
                    .border(px(SELECTION_VISUAL_THICKNESS))
                    .border_color(color(&theme, selection_visual(pressed, pointer_over)))
                    .rounded(px(radius.top_left)),
            )
        })
        // PART_CommonVisual: RadiusX/RadiusY from the corner radius.
        .child(
            div()
                .absolute()
                .top(px(inner.top))
                .left(px(inner.left))
                .right(px(inner.right))
                .bottom(px(inner.bottom))
                .bg(color(&theme, fill))
                .border(px(stroke_thickness))
                .border_color(color(&theme, stroke))
                .rounded(px(radius.top_left)),
        )
        .children(
            check_mark
                .map(|check_mark| selection_check_box(&theme, self.selected, disabled, check_mark)),
        )
        .when(focus_visual, |root| {
            let theme = theme.clone();
            root.child(
                canvas(
                    |_, _, _| {},
                    move |bounds, _, window, _| {
                        paint_focus_visual(bounds, radius, Thickness::default(), &theme, window)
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

/// `PART_SelectionCheckbox`: a `CheckBoxSize` square, right and top aligned with
/// `ItemContainerCheckboxMargin`, centered in the `CheckBox` default `MinHeight`.
fn selection_check_box(
    theme: &Theme,
    checked: bool,
    disabled: bool,
    check_mark: Div,
) -> impl IntoElement {
    let margin = theme.thickness(keys::ITEM_CONTAINER_CHECKBOX_MARGIN);
    let size = theme.double(keys::CHECK_BOX_SIZE) as f32;
    let min_height = theme
        .control_style("CheckBox", None)
        .number("MinHeight")
        .unwrap_or(size as f64) as f32;
    let top = margin.top + (min_height - size).max(0.0) / 2.0;
    let (background, border, glyph) = match (checked, disabled) {
        (false, false) => (
            keys::ITEM_CONTAINER_CHECKBOX_BACKGROUND_UNCHECKED,
            keys::CHECK_BOX_CHECK_BACKGROUND_STROKE_UNCHECKED,
            keys::CHECK_BOX_CHECK_GLYPH_FOREGROUND_UNCHECKED,
        ),
        (false, true) => (
            keys::CHECK_BOX_CHECK_BACKGROUND_FILL_UNCHECKED_DISABLED,
            keys::CHECK_BOX_CHECK_BACKGROUND_STROKE_UNCHECKED_DISABLED,
            keys::CHECK_BOX_CHECK_GLYPH_FOREGROUND_UNCHECKED_DISABLED,
        ),
        (true, _) => (
            keys::CHECK_BOX_CHECK_BACKGROUND_FILL_CHECKED,
            keys::CHECK_BOX_CHECK_BACKGROUND_STROKE_CHECKED,
            keys::CHECK_BOX_CHECK_GLYPH_FOREGROUND_CHECKED,
        ),
    };
    let radius = theme.corner_radius(keys::CONTROL_CORNER_RADIUS).top_left;
    let stroke = theme.thickness(keys::CHECK_BOX_BORDER_THICKNESS).left;
    div()
        .absolute()
        .top(px(top))
        .right(px(margin.right))
        .size(px(size))
        .rounded(px(radius))
        .bg(color(theme, background))
        .border(px(stroke))
        .border_color(color(theme, border))
        .child({
            // `AnimatedIcon Margin="0,1,0,-1"`, over the border.
            check_mark
                .absolute()
                .left(px(-stroke))
                .top(px(1.0 - stroke))
                .text_color(color(theme, glyph))
        })
}
