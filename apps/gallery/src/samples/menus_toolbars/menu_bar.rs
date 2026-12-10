//! Port of WinUI-Gallery `Samples/MenuBar/MenuBarPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, Entity, IntoElement, ParentElement, Render, SharedString,
    Styled, Window, div,
};
use gpui_winui::{
    KeyboardAccelerator, MenuBar, MenuBarItem, MenuFlyoutItem, MenuFlyoutSeparator,
    MenuFlyoutSubItem, RadioMenuFlyoutItem,
};

use crate::{control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| MenuBarPage {
        selected: Default::default(),
        orientation: "Portrait",
        size: "Medium icons",
    })
    .into()
}

struct MenuBarPage {
    /// `SelectedOptionText`, `SelectedOptionText1`, `SelectedOptionText2`.
    selected: [SharedString; 3],
    orientation: &'static str,
    size: &'static str,
}

/// A `MenuFlyoutItem` whose `Click` is `OnElementClicked` for example `example`.
fn item(entity: &Entity<MenuBarPage>, example: usize, text: &'static str) -> MenuFlyoutItem {
    let entity = entity.clone();
    MenuFlyoutItem::new(text).on_click(move |_, cx| {
        entity.update(cx, |page, cx| {
            page.selected[example] = format!("You clicked: {text}").into();
            cx.notify();
        })
    })
}

impl Render for MenuBarPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let simple = MenuBar::new("Example1")
            .item(
                MenuBarItem::new("File")
                    .item(item(&entity, 0, "New"))
                    .item(item(&entity, 0, "Open"))
                    .item(item(&entity, 0, "Save"))
                    .item(item(&entity, 0, "Exit")),
            )
            .item(
                MenuBarItem::new("Edit")
                    .item(item(&entity, 0, "Undo"))
                    .item(item(&entity, 0, "Cut"))
                    .item(item(&entity, 0, "Copy"))
                    .item(item(&entity, 0, "Paste")),
            )
            .item(MenuBarItem::new("Help").item(item(&entity, 0, "About")));

        let accelerated = |text: &'static str, key: &'static str| {
            item(&entity, 1, text).keyboard_accelerator(KeyboardAccelerator::control(key))
        };
        let accelerators = MenuBar::new("Example2")
            .item(
                MenuBarItem::new("File")
                    .item(accelerated("New", "N"))
                    .item(accelerated("Open", "O"))
                    .item(accelerated("Save", "S"))
                    .item(accelerated("Exit", "E")),
            )
            .item(
                MenuBarItem::new("Edit")
                    .item(accelerated("Undo", "Z"))
                    .item(accelerated("Cut", "X"))
                    .item(accelerated("Copy", "C"))
                    .item(accelerated("Paste", "V")),
            )
            .item(MenuBarItem::new("Help").item(accelerated("About", "I")));

        let radio = |group: &'static str, text: &'static str| {
            let entity = entity.clone();
            let checked = if group == "OrientationGroup" {
                self.orientation == text
            } else {
                self.size == text
            };
            RadioMenuFlyoutItem::new(text)
                .group(group)
                .checked(checked)
                .on_check(move |_, cx| {
                    entity.update(cx, |page, cx| {
                        if group == "OrientationGroup" {
                            page.orientation = text;
                        } else {
                            page.size = text;
                        }
                        page.selected[2] = format!("You clicked: {text}").into();
                        cx.notify();
                    })
                })
        };
        let submenus = MenuBar::new("Example3")
            .item(
                MenuBarItem::new("File")
                    .item(
                        MenuFlyoutSubItem::new("New")
                            .item(item(&entity, 2, "Plain Text Document"))
                            .item(item(&entity, 2, "Rich Text Document"))
                            .item(item(&entity, 2, "Other Formats")),
                    )
                    .item(item(&entity, 2, "Open"))
                    .item(item(&entity, 2, "Save"))
                    .item(MenuFlyoutSeparator)
                    .item(item(&entity, 2, "Exit")),
            )
            .item(
                MenuBarItem::new("Edit")
                    .item(item(&entity, 2, "Undo"))
                    .item(item(&entity, 2, "Cut"))
                    .item(item(&entity, 2, "Copy"))
                    .item(item(&entity, 2, "Paste")),
            )
            .item(
                MenuBarItem::new("View")
                    .item(item(&entity, 2, "Output"))
                    .item(MenuFlyoutSeparator)
                    .item(radio("OrientationGroup", "Landscape"))
                    .item(radio("OrientationGroup", "Portrait"))
                    .item(MenuFlyoutSeparator)
                    .item(radio("SizeGroup", "Small icons"))
                    .item(radio("SizeGroup", "Medium icons"))
                    .item(radio("SizeGroup", "Large icons")),
            )
            .item(MenuBarItem::new("Help").item(item(&entity, 2, "About")));

        let example = |text: SharedString, bar: MenuBar| {
            div()
                .flex()
                .flex_col()
                .w_full()
                .child(div().child(text))
                .child(bar)
        };
        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new("Example1", sample_definition!("MenuBar/SimpleMenubar.txt"))
                    .example(example(self.selected[0].clone(), simple))
                    .source(include_str!("menu_bar.rs")),
            )
            .child(
                ControlExample::new(
                    "Example2",
                    sample_definition!("MenuBar/MenubarKeyboardAccelerators.txt"),
                )
                .example(example(self.selected[1].clone(), accelerators)),
            )
            .child(
                ControlExample::new(
                    "Example3",
                    sample_definition!("MenuBar/MenubarSubmenusSeparatorsRadio.txt"),
                )
                .example(example(self.selected[2].clone(), submenus)),
            )
    }
}
