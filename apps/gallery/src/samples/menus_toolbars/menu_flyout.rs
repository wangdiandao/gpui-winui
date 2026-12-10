//! Port of WinUI-Gallery `Samples/MenuFlyout/MenuFlyoutPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, Entity, IntoElement, Modifiers, ParentElement, Render,
    SharedString, Styled, Window, div, px,
};
use gpui_winui::{
    Button, KeyboardAccelerator, MenuFlyout, MenuFlyoutItem, MenuFlyoutSeparator,
    MenuFlyoutSubItem, RadioMenuFlyoutItem, ToggleMenuFlyoutItem, active_theme,
    icons::{Glyph, glyphs},
    text::TextSpec,
};

use crate::{control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| MenuFlyoutPage {
        output1: SharedString::default(),
        repeat: true,
        shuffle: true,
        orientation: "Portrait",
        size: "Medium icons",
    })
    .into()
}

struct MenuFlyoutPage {
    output1: SharedString,
    repeat: bool,
    shuffle: bool,
    orientation: &'static str,
    size: &'static str,
}

fn symbol(name: &str) -> Glyph {
    Glyph::from_name(name).unwrap_or(glyphs::CHECK_MARK)
}

fn opener(
    id: &'static str,
    text: &'static str,
) -> impl FnOnce(&gpui_winui::FlyoutHandle, &mut Window, &mut App) -> Button {
    move |handle, _, _| {
        let handle = handle.clone();
        Button::new(id)
            .content(text)
            .on_click(move |_, window, cx| handle.show(window, cx))
    }
}

fn update(entity: &Entity<MenuFlyoutPage>, cx: &mut App, f: impl FnOnce(&mut MenuFlyoutPage)) {
    entity.update(cx, |page, cx| {
        f(page);
        cx.notify();
    });
}

impl Render for MenuFlyoutPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();

        let sort = |tag: &'static str, text: &'static str| {
            let entity = entity.clone();
            MenuFlyoutItem::new(text).on_click(move |_, cx| {
                update(&entity, cx, |page| {
                    page.output1 = format!("Sort by: {tag}").into()
                })
            })
        };
        // pending: AppBarButton (menus & toolbars family); a subtle Button with the Sort
        // symbol stands in for the compact AppBarButton.
        let example1 = div()
            .flex()
            .items_center()
            .child(
                MenuFlyout::new("Control1Flyout")
                    .target(|handle, window, cx| {
                        let handle = handle.clone();
                        let icon = TextSpec::symbol(active_theme(cx), 16.0);
                        Button::new("Control1Sort")
                            .subtle()
                            .accessibility_label("Sort")
                            .content(
                                div()
                                    .font(icon.font())
                                    .text_size(icon.size)
                                    .line_height(icon.line_height(window))
                                    .child(symbol("Sort").char().to_string())
                                    .into_any_element(),
                            )
                            .on_click(move |_, window, cx| handle.show(window, cx))
                    })
                    .item(sort("rating", "By rating"))
                    .item(sort("match", "By match"))
                    .item(sort("distance", "By distance")),
            )
            .child(div().ml(px(8.0)).mt(px(8.0)).child(self.output1.clone()));

        let repeat_entity = entity.clone();
        let shuffle_entity = entity.clone();
        let example2 = MenuFlyout::new("Control2Flyout")
            .target(opener("Control2", "Options"))
            .item(MenuFlyoutItem::new("Reset"))
            .item(MenuFlyoutSeparator)
            .item(
                ToggleMenuFlyoutItem::new("Repeat")
                    .checked(self.repeat)
                    .on_change(move |checked, _, cx| {
                        update(&repeat_entity, cx, |page| page.repeat = checked)
                    }),
            )
            .item(
                ToggleMenuFlyoutItem::new("Shuffle")
                    .checked(self.shuffle)
                    .on_change(move |checked, _, cx| {
                        update(&shuffle_entity, cx, |page| page.shuffle = checked)
                    }),
            );

        let example3 = MenuFlyout::new("Control3Flyout")
            .target(opener("Control3", "File Options"))
            .item(MenuFlyoutItem::new("Open"))
            .item(
                MenuFlyoutSubItem::new("Send to")
                    .item(MenuFlyoutItem::new("Bluetooth"))
                    .item(MenuFlyoutItem::new("Desktop (shortcut)"))
                    .item(
                        MenuFlyoutSubItem::new("Compressed file")
                            .item(MenuFlyoutItem::new("Compress and email"))
                            .item(MenuFlyoutItem::new("Compress to .7z"))
                            .item(MenuFlyoutItem::new("Compress to .zip")),
                    ),
            );

        let example4 = MenuFlyout::new("Control4Flyout")
            .target(opener("Control4", "Edit Options"))
            .item(MenuFlyoutItem::new("Share").icon(Glyph::new('\u{E72D}')))
            .item(MenuFlyoutItem::new("Copy").icon(symbol("Copy")))
            .item(MenuFlyoutItem::new("Delete").icon(symbol("Delete")))
            .item(MenuFlyoutSeparator)
            .item(MenuFlyoutItem::new("Rename"))
            .item(MenuFlyoutItem::new("Select"));

        let control = Modifiers {
            control: true,
            ..Modifiers::default()
        };
        let example5 = MenuFlyout::new("Control5Flyout")
            .target(opener("Control5", "Edit Options"))
            .item(
                MenuFlyoutItem::new("Share")
                    .icon(Glyph::new('\u{E72D}'))
                    .keyboard_accelerator(KeyboardAccelerator::new("S", control)),
            )
            .item(
                MenuFlyoutItem::new("Copy")
                    .icon(symbol("Copy"))
                    .keyboard_accelerator(KeyboardAccelerator::new("C", control)),
            )
            .item(
                MenuFlyoutItem::new("Delete")
                    .icon(symbol("Delete"))
                    .keyboard_accelerator(KeyboardAccelerator::new("Delete", Modifiers::default())),
            )
            .item(MenuFlyoutSeparator)
            .item(MenuFlyoutItem::new("Rename"))
            .item(MenuFlyoutItem::new("Select"));

        let radio = |group: &'static str, text: &'static str, checked: bool| {
            let entity = entity.clone();
            RadioMenuFlyoutItem::new(text)
                .group(group)
                .checked(checked)
                .on_check(move |_, cx| {
                    update(&entity, cx, |page| {
                        if group == "OrientationGroup" {
                            page.orientation = text;
                        } else {
                            page.size = text;
                        }
                    })
                })
        };
        let example6 = MenuFlyout::new("Control6Flyout")
            .target(opener("Control6", "Options"))
            .item(radio(
                "OrientationGroup",
                "Landscape",
                self.orientation == "Landscape",
            ))
            .item(radio(
                "OrientationGroup",
                "Portrait",
                self.orientation == "Portrait",
            ))
            .item(MenuFlyoutSeparator)
            .item(radio(
                "SizeGroup",
                "Small icons",
                self.size == "Small icons",
            ))
            .item(radio(
                "SizeGroup",
                "Medium icons",
                self.size == "Medium icons",
            ))
            .item(radio(
                "SizeGroup",
                "Large icons",
                self.size == "Large icons",
            ));

        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "Example1",
                    sample_definition!("MenuFlyout/AppbarbuttonMenuflyout.txt"),
                )
                .example(example1)
                .source(include_str!("menu_flyout.rs")),
            )
            .child(
                ControlExample::new(
                    "Example2",
                    sample_definition!(
                        "MenuFlyout/MenuflyoutTogglemenuflyoutitemsMenuflyoutseparator.txt"
                    ),
                )
                .example(example2),
            )
            .child(
                ControlExample::new(
                    "Example3",
                    sample_definition!("MenuFlyout/MenuflyoutCascadingMenus.txt"),
                )
                .example(example3),
            )
            // pending: the SplitMenuFlyoutItem example (`MenuflyoutSplitmenuflyoutitems.txt`).
            .child(
                ControlExample::new(
                    "Example4",
                    sample_definition!("MenuFlyout/MenuflyoutIcons.txt"),
                )
                .example(example4),
            )
            .child(
                ControlExample::new(
                    "Example5",
                    sample_definition!("MenuFlyout/MenuflyoutIconsKeyboardAccelerators.txt"),
                )
                .example(example5),
            )
            .child(
                ControlExample::new(
                    "Example6",
                    sample_definition!("MenuFlyout/MenuflyoutRadiomenuflyoutitems.txt"),
                )
                .example(example6),
            )
    }
}
