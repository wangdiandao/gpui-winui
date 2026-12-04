//! Shared builders for Gallery story `ControlExample` cards and Option panels.
//!
//! All controls here are built exclusively from `gpui-winui` primitives and semantic tokens
//! (zero hand-rolled `div()` buttons and zero hardcoded `px(4.0)`/`px(8.0)` corner radii).

use gpui::{
    AnyElement, App, ElementId, IntoElement, ParentElement as _, SharedString, Styled, Window, px,
};
use gpui_winui::{
    Border, Button, CheckBox, CheckboxState, ColorRole, CornerRadiusRole, Density, StackPanel,
    TextBlock, ThemeScope, WrapPanel,
};

use crate::ControlExample;

/// Standard vertical stack container for a story's `ControlExample` cards.
pub fn story_container() -> StackPanel {
    StackPanel::vertical().spacing(px(20.0)).w_full()
}

/// Renders `examples` inside [`story_container()`]. When `focus_control` is `Some(id)`,
/// only the [`ControlExample`] card(s) whose control ID list matches `id` are included
/// (falling back to all examples if no card matches).
pub fn story_examples(
    focus_control: Option<&'static str>,
    examples: Vec<(&'static [&'static str], ControlExample)>,
) -> StackPanel {
    let mut container = story_container();
    if let Some(target) = focus_control {
        let has_match = examples
            .iter()
            .any(|(ids, _)| ids.iter().any(|id| id.eq_ignore_ascii_case(target)));
        if has_match {
            for (ids, example) in examples {
                if ids.iter().any(|id| id.eq_ignore_ascii_case(target)) {
                    container = container.child(example);
                }
            }
            return container;
        }
    }
    for (_, example) in examples {
        container = container.child(example);
    }
    container
}

/// Wraps `child` in a [`ThemeScope`] toggling between `Density::Standard` and `Density::Compact`.
pub fn density_scope(compact: bool, child: impl IntoElement) -> AnyElement {
    ThemeScope::new(child)
        .density(if compact {
            Density::Compact
        } else {
            Density::Standard
        })
        .into_any_element()
}

/// Convenience [`CheckBox`] knob for a `ControlExample`'s right-side Options panel.
pub fn option_checkbox(
    id: impl Into<ElementId>,
    a11y_id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    checked: bool,
    on_change: impl Fn(bool, &mut Window, &mut App) + 'static,
) -> CheckBox {
    let label_str: SharedString = label.into();
    CheckBox::new(id)
        .label(label_str.clone())
        .state(if checked {
            CheckboxState::Checked
        } else {
            CheckboxState::Unchecked
        })
        .accessibility_label(label_str)
        .accessibility_id(a11y_id)
        .on_change(move |next, _, window, cx| {
            on_change(next == CheckboxState::Checked, window, cx);
        })
}

/// Convenience variant-selector button (`Accent` when active, `Standard` otherwise) for Option panels.
pub fn option_choice_button(
    id: impl Into<ElementId>,
    a11y_id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    active: bool,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> Button {
    let label_str: SharedString = label.into();
    let mut btn = Button::new(id)
        .label(label_str.clone())
        .accessibility_label(label_str)
        .accessibility_id(a11y_id)
        .on_click(move |_, window, cx| on_click(window, cx));
    if active {
        btn = btn.accent();
    }
    btn
}

/// Labeled group of wrapped choice buttons inside an Options panel.
pub fn option_choice_group(
    heading: impl Into<SharedString>,
    buttons: impl IntoIterator<Item = Button>,
) -> StackPanel {
    StackPanel::vertical()
        .spacing(px(6.0))
        .child(TextBlock::caption(heading))
        .child(
            WrapPanel::new()
                .horizontal_spacing(px(6.0))
                .vertical_spacing(px(6.0))
                .children(buttons),
        )
}

/// Compact themed demo swatch/tile using semantic `ColorRole` and `CornerRadiusRole::Control`.
pub fn demo_tile(label: impl Into<SharedString>, bg: ColorRole, fg: ColorRole) -> Border {
    Border::new()
        .background(bg)
        .border_color_spec(ColorRole::ControlStrokeDefault)
        .border_thickness(px(1.0))
        .corner_radius(CornerRadiusRole::Control)
        .padding(px(10.0))
        .child(TextBlock::body_strong(label).color(fg))
}
