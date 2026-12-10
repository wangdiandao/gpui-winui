//! Port of WinUI-Gallery `Samples/CommandBarFlyout/CommandBarFlyoutPage.xaml`.

use std::path::Path;

use gpui::{
    AnyView, App, AppContext, Context, Entity, InteractiveElement, IntoElement, MouseButton,
    ParentElement, Render, SharedString, Styled, Window, div, img, px,
};
use gpui_winui::{
    AppBarButton, Button, CommandBarFlyout, FlyoutPlacementMode, FlyoutShowMode, icons::glyphs,
    theme::Thickness,
};

use crate::{catalog::GALLERY_ROOT, control_example::ControlExample, sample_definition};

/// `Image Height="300"` of the 1024 × 681 px `rainier.jpg`.
const IMAGE_HEIGHT: f32 = 300.0;
const IMAGE_WIDTH: f32 = IMAGE_HEIGHT * 1024.0 / 681.0;

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| CommandBarFlyoutPage {
        selected: SharedString::default(),
    })
    .into()
}

struct CommandBarFlyoutPage {
    selected: SharedString,
}

/// `OnElementClicked`.
fn clicked(
    entity: &Entity<CommandBarFlyoutPage>,
    label: &'static str,
) -> impl Fn(&mut Window, &mut App) + 'static {
    let entity = entity.clone();
    move |_, cx| {
        entity.update(cx, |page, cx| {
            page.selected = format!("You clicked: {label}").into();
            cx.notify();
        })
    }
}

impl Render for CommandBarFlyoutPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        // `ShowMenu`: `Placement = RightEdgeAlignedTop`; a click shows the flyout
        // `Transient`, a context request shows it `Standard`.
        let flyout = CommandBarFlyout::new("CommandBarFlyout1")
            .placement(FlyoutPlacementMode::RightEdgeAlignedTop)
            .primary(
                AppBarButton::new("Share")
                    .icon(glyphs::SHARE)
                    .label("Share")
                    .tool_tip("Share")
                    .on_click(clicked(&entity, "Share")),
            )
            .primary(
                AppBarButton::new("Save")
                    .icon(glyphs::SAVE)
                    .label("Save")
                    .tool_tip("Save")
                    .on_click(clicked(&entity, "Save")),
            )
            .primary(
                AppBarButton::new("Delete")
                    .icon(glyphs::DELETE)
                    .label("Delete")
                    .tool_tip("Delete")
                    .on_click(clicked(&entity, "Delete")),
            )
            .secondary(
                AppBarButton::new("Resize")
                    .label("Resize")
                    .on_click(clicked(&entity, "Resize")),
            )
            .secondary(
                AppBarButton::new("Move")
                    .label("Move")
                    .on_click(clicked(&entity, "Move")),
            )
            .target(|handle, _, _| {
                let click = handle.clone();
                let context = handle.clone();
                let keyboard = handle.clone();
                div()
                    .id("myImageButtonContext")
                    .my(px(12.0))
                    .on_mouse_up(MouseButton::Right, move |_, window, cx| {
                        context.show(FlyoutShowMode::Standard, window, cx);
                        cx.stop_propagation();
                    })
                    .on_key_down(move |event, window, cx| {
                        let key = event.keystroke.key.as_str();
                        if (key == "f10" && event.keystroke.modifiers.shift) || key == "menu" {
                            keyboard.show(FlyoutShowMode::Standard, window, cx);
                            cx.stop_propagation();
                        }
                    })
                    .child(
                        Button::new("myImageButton")
                            .padding(Thickness::uniform(0.0))
                            .accessibility_label("mountain")
                            .content(
                                img(Path::new(GALLERY_ROOT).join("Assets/SampleMedia/rainier.jpg"))
                                    .h(px(IMAGE_HEIGHT))
                                    .w(px(IMAGE_WIDTH))
                                    .into_any_element(),
                            )
                            .on_click(move |_, window, cx| {
                                click.show(FlyoutShowMode::Transient, window, cx)
                            }),
                    )
            });

        let example = div()
            .flex()
            .flex_col()
            .items_start()
            .child("Click or right click the image to open a CommandBarFlyout")
            .child(flyout)
            .child(self.selected.clone());

        div().flex().flex_col().child(
            ControlExample::new(
                "Example1",
                sample_definition!("CommandBarFlyout/CommandbarflyoutCommandsAppObject.txt"),
            )
            .example(example)
            .source(include_str!("command_bar_flyout.rs")),
        )
    }
}
