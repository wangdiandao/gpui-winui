//! Port of WinUI-Gallery `Samples/ProgressRing/ProgressRingPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div, px,
};
use gpui_winui::{
    ComboBox, NumberBox, ProgressRing, SpinButtonPlacement, ToggleSwitch, theme::Color,
};

use crate::{control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| ProgressRingPage {
        active: true,
        value: 0.0,
        backgrounds: [None; 2],
    })
    .into()
}

struct ProgressRingPage {
    active: bool,
    value: f64,
    /// `BackgroundComboBox1` and `BackgroundComboBox2` (no initial selection).
    backgrounds: [Option<usize>; 2],
}

/// `Background_SelectionChanged`: `Colors.Transparent` and `Colors.LightGray`.
const BACKGROUNDS: [(&str, Color); 2] = [
    ("Transparent", Color::TRANSPARENT),
    ("LightGray", Color::from_argb(0xFFD3_D3D3)),
];

impl ProgressRingPage {
    fn background_combo(&self, slot: usize, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        ComboBox::new(if slot == 0 {
            "BackgroundComboBox1"
        } else {
            "BackgroundComboBox2"
        })
        .width(200.0)
        .header("Background color")
        .placeholder("Pick a color")
        .items(BACKGROUNDS.map(|(name, _)| name))
        .selected_index(self.backgrounds[slot])
        .on_selection_changed(move |index, _, cx| {
            entity.update(cx, |page, cx| {
                page.backgrounds[slot] = index;
                cx.notify();
            })
        })
    }

    fn ring(&self, id: &'static str, slot: usize) -> ProgressRing {
        let ring = ProgressRing::new(id);
        match self.backgrounds[slot] {
            Some(index) => ring.background(BACKGROUNDS[index].1),
            None => ring,
        }
    }
}

impl Render for ProgressRingPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "progressring-1",
                    sample_definition!("ProgressRing/IndeterminateProgressRing.txt"),
                )
                .example(
                    self.ring("ProgressRing1", 0)
                        .accessibility_label("Progress image")
                        .active(self.active)
                        .size(px(60.0))
                        .ml(px(10.0))
                        .mt(px(10.0)),
                )
                .options(
                    div()
                        .flex()
                        .flex_col()
                        .child(
                            ToggleSwitch::new("ProgressToggle")
                                .accessibility_label("Progress Options")
                                .header("Progress Options")
                                .is_on(self.active)
                                .off_content("Do work")
                                .on_content("Working")
                                .on_change(move |on, _, cx| {
                                    entity.update(cx, |page, cx| {
                                        page.active = on;
                                        cx.notify();
                                    })
                                }),
                        )
                        .child(self.background_combo(0, cx)),
                )
                .source(include_str!("progress_ring.rs")),
            )
            .child(
                ControlExample::new(
                    "progressring-2",
                    sample_definition!("ProgressRing/DeterminateProgressRing.txt"),
                )
                .example(
                    crate::control_example::horizontal_stack()
                        .child(
                            self.ring("ProgressRing2", 1)
                                .accessibility_label("Progress image")
                                .indeterminate(false)
                                .value(self.value)
                                .size(px(60.0))
                                .mr(px(60.0)),
                        )
                        .child({
                            let entity = cx.entity();
                            div().min_w(px(120.0)).child(
                                NumberBox::new("ProgressValue")
                                    .accessibility_label("Progress amount")
                                    .header("Progress")
                                    .minimum(0.0)
                                    .maximum(100.0)
                                    .spin_button_placement(SpinButtonPlacement::Inline)
                                    .value(self.value)
                                    .on_value_changed(move |value, _, cx| {
                                        entity.update(cx, |page, cx| {
                                            page.value = if value.is_nan() { 0.0 } else { value };
                                            cx.notify();
                                        })
                                    }),
                            )
                        }),
                )
                .options(self.background_combo(1, cx)),
            )
    }
}
