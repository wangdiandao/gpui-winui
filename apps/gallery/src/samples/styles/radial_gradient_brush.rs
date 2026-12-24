//! Port of WinUI-Gallery `Samples/RadialGradientBrush/RadialGradientBrushPage.xaml(.cs)`.

use gpui::{
    AnyView, App, AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Window,
    div, px,
};
use gpui_winui::{
    BrushMappingMode, ComboBox, GradientSpreadMethod, GradientStop, RadialGradientBrush, Slider,
    theme::Color,
};

use crate::{
    control_example::{ControlExample, horizontal_stack},
    sample_definition,
};

/// `Rect`: `Width="200" Height="200"`.
const RECT_SIZE: f64 = 200.0;
const MAPPING_MODES: [&str; 2] = ["RelativeToBoundingBox", "Absolute"];
const SPREAD_METHODS: [&str; 3] = ["Pad", "Reflect", "Repeat"];

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| {
        let mut page = RadialGradientBrushPage {
            absolute: false,
            spread: 0,
            values: [0.0; 6],
        };
        // `OnPageLoaded` calls `InitializeSliders`.
        page.initialize_sliders();
        page
    })
    .into()
}

/// Slider indices into `values`.
const CENTER_X: usize = 0;
const CENTER_Y: usize = 1;
const RADIUS_X: usize = 2;
const RADIUS_Y: usize = 3;
const ORIGIN_X: usize = 4;
const ORIGIN_Y: usize = 5;

struct RadialGradientBrushPage {
    absolute: bool,
    spread: usize,
    values: [f64; 6],
}

impl RadialGradientBrushPage {
    /// `InitializeSliders`: every slider in the middle of its range.
    fn initialize_sliders(&mut self) {
        let middle = if self.absolute { RECT_SIZE / 2.0 } else { 0.5 };
        self.values = [middle; 6];
    }

    /// `Maximum`, `StepFrequency`, and `SmallChange` of every slider.
    fn slider_range(&self) -> (f64, f64, f64) {
        if self.absolute {
            (RECT_SIZE, RECT_SIZE / 50.0, 10.0)
        } else {
            (1.0, 0.02, 0.05)
        }
    }

    fn brush(&self) -> RadialGradientBrush {
        let v = |index: usize| self.values[index] as f32;
        RadialGradientBrush {
            center: (v(CENTER_X), v(CENTER_Y)),
            gradient_origin: (v(ORIGIN_X), v(ORIGIN_Y)),
            radius_x: v(RADIUS_X),
            radius_y: v(RADIUS_Y),
            mapping_mode: if self.absolute {
                BrushMappingMode::Absolute
            } else {
                BrushMappingMode::RelativeToBoundingBox
            },
            spread_method: [
                GradientSpreadMethod::Pad,
                GradientSpreadMethod::Reflect,
                GradientSpreadMethod::Repeat,
            ][self.spread],
            gradient_stops: vec![
                GradientStop {
                    color: Color::from_argb(0xFFFF_FF00),
                    offset: 0.0,
                },
                GradientStop {
                    color: Color::from_argb(0xFF00_00FF),
                    offset: 1.0,
                },
            ],
        }
    }
}

fn slider(
    page: &RadialGradientBrushPage,
    entity: Entity<RadialGradientBrushPage>,
    id: &'static str,
    index: usize,
) -> impl IntoElement {
    let (maximum, step, small) = page.slider_range();
    div().flex_1().min_w_0().child(
        Slider::new(id)
            .header(id)
            .range(0.0, maximum)
            .step_frequency(step)
            .small_change(small)
            .value(page.values[index])
            .on_change(move |value, _, cx| {
                entity.update(cx, |page, cx| {
                    page.values[index] = value;
                    cx.notify();
                })
            }),
    )
}

impl Render for RadialGradientBrushPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let row = |a: &'static str, ai: usize, b: &'static str, bi: usize| {
            div()
                .flex()
                .flex_row()
                .child(slider(self, entity.clone(), a, ai))
                .child(slider(self, entity.clone(), b, bi))
        };
        let mapping = entity.clone();
        let spread = entity.clone();
        let options = div()
            .flex()
            .flex_col()
            .child(
                ComboBox::new("MappingModeComboBox")
                    .header("MappingMode")
                    .items(MAPPING_MODES)
                    .selected_index(Some(usize::from(self.absolute)))
                    .on_selection_changed(move |index, _, cx| {
                        mapping.update(cx, |page, cx| {
                            page.absolute = index == Some(1);
                            page.initialize_sliders();
                            cx.notify();
                        })
                    }),
            )
            .child(row("Center.X", CENTER_X, "Center.Y", CENTER_Y))
            .child(row("RadiusX", RADIUS_X, "RadiusY", RADIUS_Y))
            .child(row(
                "GradientOrigin.X",
                ORIGIN_X,
                "GradientOrigin.Y",
                ORIGIN_Y,
            ))
            .child(
                div().mt(px(10.0)).child(
                    ComboBox::new("SpreadMethodComboBox")
                        .header("SpreadMethod")
                        .items(SPREAD_METHODS)
                        .selected_index(Some(self.spread))
                        .on_selection_changed(move |index, _, cx| {
                            spread.update(cx, |page, cx| {
                                page.spread = index.unwrap_or(0);
                                cx.notify();
                            })
                        }),
                ),
            );
        div().flex().flex_col().child(
            ControlExample::new(
                "radial-gradient-brush-1",
                sample_definition!("RadialGradientBrush/RadialgradientbrushSample.txt"),
            )
            .example(
                horizontal_stack().child(
                    self.brush()
                        .fill("Rect")
                        .w(px(RECT_SIZE as f32))
                        .h(px(RECT_SIZE as f32)),
                ),
            )
            .options(options)
            .source(include_str!("radial_gradient_brush.rs")),
        )
    }
}
