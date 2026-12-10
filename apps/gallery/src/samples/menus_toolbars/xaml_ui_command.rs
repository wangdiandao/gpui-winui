//! Port of WinUI-Gallery `Samples/XamlUICommand/XamlUICommandPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, SharedString, Styled,
    Window, div, px,
};
use gpui_winui::{AppBarButton, KeyboardAccelerator, XamlUICommand, icons::glyphs};

use crate::{control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    let entity = cx.new(|_| XamlUICommandPage {
        output: SharedString::default(),
        command: XamlUICommand::new(),
    });
    let weak = entity.downgrade();
    // `CustomXamlUICommand`: `SymbolIconSource Symbol="Favorite"` and Ctrl+D.
    let command = XamlUICommand::new()
        .with_label("Custom XamlUICommand")
        .with_description("This is a custom command")
        .with_icon(glyphs::FAVORITE_STAR)
        .with_keyboard_accelerator(KeyboardAccelerator::control("D"))
        .on_execute_requested(move |_, _, cx| {
            if let Some(entity) = weak.upgrade() {
                entity.update(cx, |page, cx| {
                    page.output = "You fired the custom command".into();
                    cx.notify();
                });
            }
        });
    entity.update(cx, |page, _| page.command = command);
    entity.into()
}

struct XamlUICommandPage {
    output: SharedString,
    command: XamlUICommand,
}

impl Render for XamlUICommandPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let example = div()
            .flex()
            .flex_col()
            .w_full()
            .child(div().mb(px(12.0)).child(
                "XamlUICommand allows the sharing of the UX associated with a command. In \
                     this instance we create a simple Custom Command with a label, icon, \
                     shortcut, and description. It's defined as a resource and could be used in \
                     many controls, like this AppBarButton. The button (and other controls) \
                     automatically gets all these UI properties, without the need to define the \
                     properties again.",
            ))
            .child(
                // `RelativePanel`: the output right of the button, centered on it.
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .child(AppBarButton::new("CustomButton").command(&self.command))
                    .child(div().ml(px(8.0)).child(self.output.clone())),
            );
        div().flex().flex_col().child(
            ControlExample::new(
                "Example1",
                sample_definition!("XamlUICommand/CreatingReusableCommandXamluicommand.txt"),
            )
            .example(example)
            .source(include_str!("xaml_ui_command.rs")),
        )
    }
}
