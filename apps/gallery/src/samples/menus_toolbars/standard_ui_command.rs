//! Port of WinUI-Gallery `Samples/StandardUICommand/StandardUICommandPage.xaml`.

use std::{cell::RefCell, rc::Rc};

use gpui::{
    AnyView, App, AppContext, Context, Entity, InteractiveElement, IntoElement, MouseButton,
    ParentElement, Render, SharedString, StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_winui::{
    AppBarButton, ContentAlignment, FlyoutHandle, ListView, MenuBar, MenuBarItem, MenuFlyout,
    MenuFlyoutItem, SelectionMode, StandardUICommand, StandardUICommandKind, SwipeControl,
    SwipeItem, SwipeItems, SwipeMode, XamlUICommand,
    text::TextSpec,
    theme::{Brush, Color, Thickness},
};

use crate::{control_example::ControlExample, sample_definition};

/// The `HorizontalSwipe` item container style: `Height="60"`.
const ITEM_HEIGHT: f32 = 60.0;

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    let entity = cx.new(|_| StandardUICommandPage {
        items: Vec::new(),
        selected: None,
        command: XamlUICommand::new(),
    });
    // `ControlExample_Loaded`: one Delete command for every control.
    let weak = entity.downgrade();
    let command = StandardUICommand::new(StandardUICommandKind::Delete).on_execute_requested(
        move |parameter, _, cx| {
            let parameter = parameter
                .and_then(|p| p.downcast_ref::<SharedString>())
                .cloned();
            if let Some(entity) = weak.upgrade() {
                entity.update(cx, |page, cx| {
                    page.delete(parameter);
                    cx.notify();
                });
            }
        },
    );
    entity.update(cx, |page, _| {
        page.command = command;
        page.items = (0..15).map(|i| format!("List item {i}").into()).collect();
    });
    entity.into()
}

struct StandardUICommandPage {
    items: Vec<SharedString>,
    selected: Option<usize>,
    command: XamlUICommand,
}

impl StandardUICommandPage {
    /// `DeleteCommand_ExecuteRequested`: the item named by the parameter, or the selected item.
    fn delete(&mut self, parameter: Option<SharedString>) {
        if let Some(text) = parameter
            && let Some(index) = self.items.iter().position(|item| *item == text)
        {
            self.items.remove(index);
            self.selected = None;
            return;
        }
        if let Some(index) = self.selected.take()
            && index < self.items.len()
        {
            self.items.remove(index);
        }
    }
}

fn select(entity: &Entity<StandardUICommandPage>, index: Option<usize>, cx: &mut App) {
    entity.update(cx, |page, cx| {
        page.selected = index;
        cx.notify();
    });
}

impl Render for StandardUICommandPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let command = self.command.clone();

        let menu_bar = MenuBar::new("StandardUICommandMenuBar")
            .item(
                MenuBarItem::new("File")
                    .item(MenuFlyoutItem::new("New"))
                    .item(MenuFlyoutItem::new("Open..."))
                    .item(MenuFlyoutItem::new("Save"))
                    .item(MenuFlyoutItem::new("Exit")),
            )
            .item(MenuBarItem::new("Edit").item(command.menu_flyout_item()))
            .item(MenuBarItem::new("Help").item(MenuFlyoutItem::new("About")));

        let items = Rc::new(self.items.clone());
        let template_command = command.clone();
        let template_entity = entity.clone();
        let labels = items.clone();
        let list = ListView::new("ListViewRight", items.len(), move |index, window, cx| {
            let text = items[index].clone();
            let parameter: Rc<dyn std::any::Any> = Rc::new(text.clone());
            let hovered = window.use_keyed_state(("HoverButtons", index), cx, |_, _| false);
            let show_hover_button = *hovered.read(cx);
            let large = TextSpec::control(gpui_winui::active_theme(cx)).with_size(18.0);
            let swipe = SwipeControl::new(("ListViewSwipeContainer", index))
                .size_full()
                .right_items(
                    SwipeItems::new(SwipeMode::Execute).item(
                        SwipeItem::new("")
                            // XAML `Red`.
                            .background(Brush::Solid(Color::from_argb(0xFFFF_0000)))
                            .command(&template_command)
                            .command_parameter(parameter.clone()),
                    ),
                )
                .content(
                    div()
                        .relative()
                        .flex()
                        .items_center()
                        .size_full()
                        .child(
                            div()
                                .m(px(10.0))
                                .font(large.font())
                                .text_size(large.size)
                                .line_height(large.line_height(window))
                                .child(text.clone()),
                        )
                        .children(show_hover_button.then(|| {
                            div()
                                .absolute()
                                .right_0()
                                .top_0()
                                .bottom_0()
                                .flex()
                                .items_center()
                                .child(
                                    AppBarButton::new(("HoverButton", index))
                                        .command(&template_command)
                                        .command_parameter(parameter.clone())
                                        .tab_stop(false),
                                )
                        })),
                );
            // `ContainerContentChanging`: a context flyout with the command that
            // selects the item when it opens.
            let menu_handle: Rc<RefCell<Option<FlyoutHandle>>> = Rc::default();
            let slot = menu_handle.clone();
            let open_entity = template_entity.clone();
            let menu = MenuFlyout::new(("ItemContextFlyout", index))
                .item(template_command.menu_flyout_item())
                .on_open_change(move |open, _, cx| {
                    if open {
                        select(&open_entity, Some(index), cx);
                    }
                })
                .target(move |handle, _, _| {
                    *slot.borrow_mut() = Some(handle.clone());
                    div()
                });
            // `ListViewSwipeContainer_PointerEntered`/`PointerExited`.
            div()
                .id(("HoverContainer", index))
                .relative()
                .w_full()
                .h(px(ITEM_HEIGHT))
                .child(div().absolute().top_0().left_0().child(menu))
                .on_mouse_up(MouseButton::Right, move |event, window, cx| {
                    if let Some(handle) = menu_handle.borrow().clone() {
                        handle.show_at(event.position, window, cx);
                    }
                    cx.stop_propagation();
                })
                .on_hover(move |hovered_now, _, cx| {
                    hovered.update(cx, |state, cx| {
                        *state = *hovered_now;
                        cx.notify();
                    })
                })
                .child(swipe)
                .into_any_element()
        })
        .item_label(move |index| labels[index].clone().into())
        .selection_mode(SelectionMode::Single)
        .item_click_enabled(true)
        .selected(self.selected)
        .on_selection_changed({
            let entity = entity.clone();
            move |event, _, cx| select(&entity, event.selected.first().copied(), cx)
        })
        .item_padding(Thickness::default())
        .item_content_alignment(ContentAlignment::Stretch)
        .h(px(500.0));

        let example = div()
            .flex()
            .flex_col()
            .w_full()
            .child(div().mb(px(12.0)).child(
                "StandardUICommand allows the sharing of the UX associated with a command. \
                     In this instance we are using a StandardUICommand to quickly place the delete \
                     command in multiple controls. The StandardUICommand contains the icon, label, \
                     keyboard shortcut, and a description.",
            ))
            .child(menu_bar)
            .child(list);

        div().flex().flex_col().child(
            ControlExample::new(
                "Example1",
                sample_definition!(
                    "StandardUICommand/StandardUICommandExposingCommandMultipleControls.txt"
                ),
            )
            .example(example)
            .source(include_str!("standard_ui_command.rs")),
        )
    }
}
