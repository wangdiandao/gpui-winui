//! `Viewbox` and `SystemBackdropElement`.

use gpui::{
    AnyElement, AppContext, Bounds, Context, IntoElement, Pixels, Render, TestAppContext, Window,
    div, prelude::*, px,
};
use gpui_base::Root;
use gpui_winui_controls::{
    layout::{Stretch, StretchDirection, Viewbox},
    styles::SystemBackdropElement,
};
use gpui_winui_core::SystemBackdrop;
use gpui_winui_theme::keys;

struct View(fn() -> AnyElement);

impl Render for View {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().flex().flex_col().items_start().child((self.0)())
    }
}

fn layout(cx: &mut TestAppContext, build: fn() -> AnyElement) -> &mut gpui::VisualTestContext {
    cx.update(gpui_winui_core::init);
    let (_root, cx) = cx.add_window_view(move |window, cx| {
        let view = cx.new(|_| View(build));
        Root::new(view, window, cx)
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx
}

fn rect(cx: &mut gpui::VisualTestContext) -> (f32, f32, f32, f32) {
    let b: Bounds<Pixels> = cx.debug_bounds("content").expect("content is rendered");
    (
        f32::from(b.origin.x),
        f32::from(b.origin.y),
        f32::from(b.size.width),
        f32::from(b.size.height),
    )
}

fn viewbox(stretch: Stretch, direction: StretchDirection) -> AnyElement {
    Viewbox::new(200.0, 200.0, |scale, _, _| {
        div()
            .w(px(100.0 * scale.x))
            .h(px(50.0 * scale.y))
            .debug_selector(|| "content".into())
    })
    .stretch(stretch)
    .stretch_direction(direction)
    .into_any_element()
}

#[gpui::test]
fn uniform_scales_and_centers_content(cx: &mut TestAppContext) {
    let cx = layout(cx, || viewbox(Stretch::Uniform, StretchDirection::Both));
    assert_eq!(rect(cx), (0.0, 50.0, 200.0, 100.0));
}

#[gpui::test]
fn fill_scales_each_axis(cx: &mut TestAppContext) {
    let cx = layout(cx, || viewbox(Stretch::Fill, StretchDirection::Both));
    assert_eq!(rect(cx), (0.0, 0.0, 200.0, 200.0));
}

#[gpui::test]
fn down_only_keeps_small_content_at_its_size(cx: &mut TestAppContext) {
    let cx = layout(cx, || viewbox(Stretch::Uniform, StretchDirection::DownOnly));
    assert_eq!(rect(cx), (50.0, 75.0, 100.0, 50.0));
}

#[gpui::test]
fn system_backdrop_element_falls_back_to_resources(cx: &mut TestAppContext) {
    let cx = layout(cx, || {
        div()
            .debug_selector(|| "content".into())
            .child(
                SystemBackdropElement::new(SystemBackdrop::Mica)
                    .w(px(30.0))
                    .h(px(20.0)),
            )
            .into_any_element()
    });
    assert_eq!(rect(cx), (0.0, 0.0, 30.0, 20.0));
    assert_eq!(
        SystemBackdropElement::fallback_key(SystemBackdrop::MicaAlt),
        Some(keys::SOLID_BACKGROUND_FILL_COLOR_BASE_ALT_BRUSH)
    );
    assert_eq!(
        SystemBackdropElement::fallback_key(SystemBackdrop::None),
        None
    );
}
