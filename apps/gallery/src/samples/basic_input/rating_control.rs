//! Port of WinUI-Gallery `Samples/RatingControl/RatingControlPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, FontWeight, IntoElement, ParentElement, Render,
    SharedString, Styled, Window, div, px,
};
use gpui_winui::{CheckBox, RatingControl, Slider, ToggleState};

use crate::{control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| RatingControlPage {
        value: None,
        caption: "312 ratings".into(),
        clear_enabled: false,
        read_only: false,
        value2: None,
        placeholder: 0.0,
    })
    .into()
}

struct RatingControlPage {
    value: Option<f64>,
    caption: SharedString,
    clear_enabled: bool,
    read_only: bool,
    /// `RatingControl2.Value`.
    value2: Option<f64>,
    placeholder: f64,
}

impl Render for RatingControlPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let rating = cx.entity();
        let clear = cx.entity();
        let read_only = cx.entity();
        let rating2 = cx.entity();
        let placeholder = cx.entity();
        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "rating-1",
                    sample_definition!("RatingControl/RatingControlSimple.txt"),
                )
                .example(
                    RatingControl::new("RatingControl1")
                        .accessibility_label("Simple RatingControl")
                        .caption(self.caption.clone())
                        .clear_enabled(self.clear_enabled)
                        .read_only(self.read_only)
                        .value(self.value)
                        .on_change(move |value, _, cx| {
                            rating.update(cx, |page, cx| {
                                page.value = value;
                                // RatingControl1_ValueChanged.
                                page.caption = "Your rating".into();
                                cx.notify();
                            })
                        }),
                )
                // {x:Bind RatingControl1.Value}: -1 when unset.
                .output(
                    div()
                        .font_weight(FontWeight::BOLD)
                        .child(format!("{}", self.value.unwrap_or(-1.0))),
                )
                .options(
                    div()
                        .w(px(220.0))
                        .flex()
                        .flex_col()
                        .child(
                            CheckBox::new("clearEnabledCheck")
                                .content("IsClearEnabled")
                                .checked(self.clear_enabled)
                                .on_change(move |state: ToggleState, _, cx| {
                                    clear.update(cx, |page, cx| {
                                        page.clear_enabled = state.is_checked();
                                        cx.notify();
                                    })
                                }),
                        )
                        .child("Swipe left or click again to clear your rating.")
                        .child(
                            CheckBox::new("readOnlyCheck")
                                .content("IsReadOnly")
                                .mt(px(12.0))
                                .checked(self.read_only)
                                .on_change(move |state: ToggleState, _, cx| {
                                    read_only.update(cx, |page, cx| {
                                        page.read_only = state.is_checked();
                                        cx.notify();
                                    })
                                }),
                        ),
                )
                .source(include_str!("rating_control.rs")),
            )
            .child(
                ControlExample::new(
                    "rating-2",
                    sample_definition!("RatingControl/RatingControlPlaceholder.txt"),
                )
                .example(
                    RatingControl::new("RatingControl2")
                        .accessibility_label("RatingControl with placeholder")
                        .placeholder_value(Some(self.placeholder))
                        .value(self.value2)
                        .on_change(move |value, _, cx| {
                            rating2.update(cx, |page, cx| {
                                page.value2 = value;
                                cx.notify();
                            })
                        }),
                )
                .options(
                    Slider::new("slider")
                        .header("PlaceholderValue")
                        .w(px(220.0))
                        .range(0.0, 5.0)
                        .small_change(0.5)
                        .step_frequency(0.5)
                        .value(self.placeholder)
                        .on_change(move |value, _, cx| {
                            placeholder.update(cx, |page, cx| {
                                page.placeholder = value;
                                cx.notify();
                            })
                        }),
                ),
            )
    }
}
