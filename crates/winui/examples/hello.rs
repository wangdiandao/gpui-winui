//! A window with one button: `cargo run -p gpui-winui --example hello`.

use gpui::*;
use gpui_winui::{Button, ButtonStyle, SystemBackdrop, WinUiRoot};

struct Hello;

impl Render for Hello {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child(
                Button::new("hello")
                    .style(ButtonStyle::Accent)
                    .content("Hello, WinUI")
                    .on_click(|_, _, _| println!("Clicked")),
            )
    }
}

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        gpui_winui::init(cx);
        WinUiRoot::open_window(
            WindowOptions::default(),
            SystemBackdrop::Mica,
            cx,
            |_, cx| cx.new(|_| Hello),
        )
        .detach();
    });
}
