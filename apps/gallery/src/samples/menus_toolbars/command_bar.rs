//! Port of WinUI-Gallery `Samples/CommandBar/CommandBarPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, Entity, IntoElement, Modifiers, ParentElement, Render,
    SharedString, Styled, Window, div, px,
};
use gpui_winui::{
    AppBarButton, AppBarSeparator, Button, CommandBar, CommandBarDefaultLabelPosition,
    KeyboardAccelerator, icons::glyphs,
};

use crate::{control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| CommandBarPage {
        open: false,
        sticky: false,
        multiple_buttons: false,
        selected: SharedString::default(),
    })
    .into()
}

struct CommandBarPage {
    open: bool,
    sticky: bool,
    multiple_buttons: bool,
    selected: SharedString,
}

fn update(entity: &Entity<CommandBarPage>, cx: &mut App, f: impl FnOnce(&mut CommandBarPage)) {
    entity.update(cx, |page, cx| {
        f(page);
        cx.notify();
    });
}

/// `OnElementClicked`: "You clicked: " + the button's label.
fn clicked(
    entity: &Entity<CommandBarPage>,
    label: &'static str,
) -> impl Fn(&mut Window, &mut App) + 'static {
    let entity = entity.clone();
    move |_, cx| {
        update(&entity, cx, |page| {
            page.selected = format!("You clicked: {label}").into()
        })
    }
}

fn key(key: &'static str) -> KeyboardAccelerator {
    KeyboardAccelerator::new(key, Modifiers::default())
}

impl Render for CommandBarPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let mut bar = CommandBar::new("PrimaryCommandBar")
            .default_label_position(CommandBarDefaultLabelPosition::Right)
            .open(self.open)
            .sticky(self.sticky)
            .on_open_change({
                let entity = entity.clone();
                move |open, _, cx| update(&entity, cx, |page| page.open = open)
            })
            .primary(
                AppBarButton::new("addButton")
                    .icon(glyphs::ADD)
                    .label("Add")
                    .keyboard_accelerator(KeyboardAccelerator::control("A"))
                    .on_click(clicked(&entity, "Add")),
            )
            .primary(
                AppBarButton::new("editButton")
                    .icon(glyphs::EDIT)
                    .label("Edit")
                    .keyboard_accelerator(KeyboardAccelerator::control("E"))
                    .on_click(clicked(&entity, "Edit")),
            )
            .primary(
                AppBarButton::new("shareButton")
                    .icon(glyphs::SHARE)
                    .label("Share")
                    .keyboard_accelerator(key("F4"))
                    .on_click(clicked(&entity, "Share")),
            )
            .secondary(
                AppBarButton::new("settingsButton")
                    .icon(glyphs::SETTINGS)
                    .label("Settings")
                    .keyboard_accelerator(KeyboardAccelerator::control("I"))
                    .on_click(clicked(&entity, "Settings")),
            );
        if self.multiple_buttons {
            // `AddSecondaryCommands_Click`.
            bar = bar
                .secondary(
                    AppBarButton::new("Button1")
                        .icon(glyphs::ADD)
                        .label("Button 1")
                        .keyboard_accelerator(KeyboardAccelerator::control("N"))
                        .on_click(clicked(&entity, "Button 1")),
                )
                .secondary(
                    AppBarButton::new("Button2")
                        .icon(glyphs::DELETE)
                        .label("Button 2")
                        .keyboard_accelerator(key("Delete"))
                        .on_click(clicked(&entity, "Button 2")),
                )
                .secondary(AppBarSeparator::new("Separator"))
                .secondary(
                    AppBarButton::new("Button3")
                        .icon(glyphs::FONT_DECREASE)
                        .label("Button 3")
                        .keyboard_accelerator(KeyboardAccelerator::control("Subtract"))
                        .on_click(clicked(&entity, "Button 3")),
                )
                .secondary(
                    AppBarButton::new("Button4")
                        .icon(glyphs::FONT_INCREASE)
                        .label("Button 4")
                        .keyboard_accelerator(KeyboardAccelerator::control("Add"))
                        .on_click(clicked(&entity, "Button 4")),
                );
        }

        let example = div()
            .flex()
            .flex_col()
            .child(bar)
            .child(div().pt(px(8.0)).child(self.selected.clone()));

        let button = |id: &'static str, text: &'static str, f: fn(&mut CommandBarPage)| {
            let entity = entity.clone();
            div().mt(px(12.0)).child(
                Button::new(id)
                    .content(text)
                    .on_click(move |_, _, cx| update(&entity, cx, f)),
            )
        };
        let options = div()
            .flex()
            .flex_col()
            .items_start()
            .child("Show or hide")
            .child(button("OpenButton", "Open command bar", |page| {
                page.open = true;
                page.sticky = true;
            }))
            .child(button("CloseButton", "Close command bar", |page| {
                page.open = false;
                page.sticky = false;
            }))
            .child(div().mt(px(16.0)).child("Modify content"))
            .child(button(
                "AddSecondaryCommands",
                "Add secondary commands",
                |page| page.multiple_buttons = true,
            ))
            .child(button(
                "RemoveSecondaryCommands",
                "Remove secondary commands",
                |page| page.multiple_buttons = false,
            ));

        div().flex().flex_col().child(
            ControlExample::new(
                "Example3",
                sample_definition!("CommandBar/CommandBarLabelsSide.txt"),
            )
            .example(example)
            .options(options)
            .source(include_str!("command_bar.rs")),
        )
    }
}
