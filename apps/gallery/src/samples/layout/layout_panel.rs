//! Port of WinUI-Gallery `Samples/LayoutPanel/LayoutPanelPage.xaml(.cs)` with
//! `FeaturedTileLayout.cs`.

use std::rc::Rc;

use gpui::{
    AnyElement, AnyView, App, AppContext, Context, IntoElement, ParentElement, Pixels, Render,
    Styled, Window, div, px,
};
use gpui_winui::{
    Border, Layout, LayoutPanel, NonVirtualizingLayout, Orientation, RadioButtons, Slider, SnapsTo,
    StackLayout, active_theme,
    paint::hsla,
    text::{TextSpec, TypeRamp},
    theme::{Thickness, keys},
};

use crate::{control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    // "Featured tile" is checked; the Spacing slider's Value="8".
    cx.new(|_| LayoutPanelPage {
        stack: false,
        spacing: 8.0,
    })
    .into()
}

struct LayoutPanelPage {
    stack: bool,
    spacing: f64,
}

/// `FeaturedTileLayout`: the first child spans the width; the others are arranged
/// in pairs of equal-width columns, each row as tall as its taller child.
struct FeaturedTileLayout {
    spacing: f32,
}

impl NonVirtualizingLayout for FeaturedTileLayout {
    fn arrange(&self, children: Vec<AnyElement>, width: Pixels) -> AnyElement {
        let column = ((f32::from(width) - self.spacing) / 2.0).max(0.0);
        let mut children = children.into_iter();
        let mut panel = div().flex().flex_col().w_full().gap(px(self.spacing));
        if let Some(featured) = children.next() {
            panel = panel.child(featured);
        }
        let rest: Vec<AnyElement> = children.collect();
        let mut rest = rest.into_iter().peekable();
        while rest.peek().is_some() {
            // A shorter child is centered in its row: its `Height` is set and its
            // `VerticalAlignment` is `Stretch`.
            panel = panel.child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(self.spacing))
                    .children(
                        rest.by_ref()
                            .take(2)
                            .map(|child| div().flex_none().w(px(column)).child(child)),
                    ),
            );
        }
        panel.into_any_element()
    }
}

/// A `Border` tile of the panel: `Height`, `Padding="12"`,
/// `ControlFillColorDefaultBrush`, `ControlCornerRadius`, and a centered text.
fn tile(height: f32, text: &'static str, cx: &App) -> Border {
    let theme = active_theme(cx);
    Border::new()
        .h(px(height))
        .justify_center()
        .padding(Thickness::uniform(12.0))
        .background(theme.brush(keys::CONTROL_FILL_COLOR_DEFAULT_BRUSH))
        .corner_radius(theme.corner_radius(keys::CONTROL_CORNER_RADIUS))
        .child(text)
}

impl Render for LayoutPanelPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = active_theme(cx).clone();
        let spacing = self.spacing as f32;
        let layout = if self.stack {
            Layout::Stack(StackLayout {
                orientation: Orientation::Vertical,
                spacing,
            })
        } else {
            Layout::Custom(Rc::new(FeaturedTileLayout { spacing }))
        };
        let strong = TextSpec::ramp(&theme, TypeRamp::BodyStrong);
        let featured = Border::new()
            .h(px(96.0))
            .justify_center()
            .padding(Thickness::uniform(16.0))
            .background(theme.brush(keys::ACCENT_FILL_COLOR_DEFAULT_BRUSH))
            .corner_radius(theme.corner_radius(keys::CONTROL_CORNER_RADIUS))
            .child(
                div()
                    .font(strong.font())
                    .text_size(strong.size)
                    .line_height(strong.line_height(window))
                    .text_color(hsla(
                        theme.color(keys::TEXT_ON_ACCENT_FILL_COLOR_PRIMARY_BRUSH),
                    ))
                    .child("Featured item"),
            )
            .child(
                div()
                    .text_color(hsla(
                        theme.color(keys::TEXT_ON_ACCENT_FILL_COLOR_SECONDARY_BRUSH),
                    ))
                    .child("The first child spans the available width."),
            );
        let panel = LayoutPanel::new("LayoutPanel1", layout)
            .w_full()
            .max_w(px(560.0))
            .border_brush(theme.brush(keys::CARD_STROKE_COLOR_DEFAULT_BRUSH))
            .border_thickness(Thickness::uniform(1.0))
            .corner_radius(theme.corner_radius(keys::CONTROL_CORNER_RADIUS))
            .padding(Thickness::uniform(12.0))
            .child(featured)
            .child(tile(72.0, "Second", cx))
            .child(tile(92.0, "Third (taller)", cx))
            .child(tile(80.0, "Fourth", cx))
            .child(tile(64.0, "Fifth", cx))
            .child(tile(88.0, "Sixth (taller)", cx))
            .child(tile(68.0, "Seventh", cx))
            .child(tile(76.0, "Eighth", cx))
            .child(tile(96.0, "Ninth (taller)", cx));

        let select = cx.entity();
        let space = cx.entity();
        div().flex().flex_col().child(
            ControlExample::new(
                "layout-panel-1",
                sample_definition!("LayoutPanel/LayoutPanelCustomLayout.txt"),
            )
            .stretch()
            .example(div().w_full().child(panel))
            .options(
                div()
                    .w(px(220.0))
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .child(
                        RadioButtons::new("LayoutPanelLayoutSelector")
                            .header("Layout")
                            .items(["Featured tile", "Vertical stack"])
                            .selected_index(Some(usize::from(self.stack)))
                            .on_change(move |index, _, cx| {
                                select.update(cx, |page, cx| {
                                    page.stack = index == 1;
                                    cx.notify();
                                })
                            }),
                    )
                    .child(
                        Slider::new("LayoutPanelSpacing")
                            .header("Spacing")
                            .accessibility_label("Layout spacing")
                            .range(0.0, 24.0)
                            .snaps_to(SnapsTo::Ticks)
                            .step_frequency(2.0)
                            .tick_frequency(2.0)
                            .value(self.spacing)
                            .on_change(move |value, _, cx| {
                                space.update(cx, |page, cx| {
                                    page.spacing = value;
                                    cx.notify();
                                })
                            }),
                    )
                    .child("LayoutPanel also applies its BorderBrush, BorderThickness, CornerRadius, and Padding around the layout."),
            )
            .source(include_str!("layout_panel.rs")),
        )
    }
}
