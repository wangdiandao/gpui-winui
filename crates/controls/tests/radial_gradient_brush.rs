//! `RadialGradientBrush`: the fill element renders at its styled size.

use gpui::{AppContext, Context, IntoElement, Render, TestAppContext, Window, div, prelude::*, px};
use gpui_base::Root;
use gpui_winui_controls::styles::{GradientStop, RadialGradientBrush};
use gpui_winui_theme::Color;

struct View;

impl Render for View {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().flex().items_start().child(
            div().debug_selector(|| "host".into()).child(
                RadialGradientBrush {
                    center: (0.25, 0.25),
                    gradient_origin: (0.5, 0.25),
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
                    ..Default::default()
                }
                .fill("Rect")
                .w(px(200.0))
                .h(px(200.0)),
            ),
        )
    }
}

#[gpui::test]
fn fill_takes_its_styled_size(cx: &mut TestAppContext) {
    cx.update(gpui_winui_core::init);
    let (_root, cx) = cx.add_window_view(|window, cx| {
        let view = cx.new(|_| View);
        Root::new(view, window, cx)
    });
    // The second frame reuses the cached raster.
    for _ in 0..2 {
        cx.update(|window, cx| window.draw(cx).clear(cx));
    }
    let bounds = cx.debug_bounds("host").expect("host is rendered");
    assert_eq!(bounds.size.width, px(200.0));
    assert_eq!(bounds.size.height, px(200.0));
}
