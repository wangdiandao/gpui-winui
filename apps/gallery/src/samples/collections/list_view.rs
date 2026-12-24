//! Port of WinUI-Gallery `Samples/ListView/ListViewPage.xaml`.

use std::{
    collections::HashMap,
    rc::Rc,
    time::{SystemTime, UNIX_EPOCH},
};

use gpui::{
    AnyElement, AnyView, App, AppContext, Context, Entity, IntoElement, ParentElement, Render,
    SharedString, Styled, Window, div, prelude::FluentBuilder, px,
};
use gpui_winui::{
    Button, ComboBox, ContentAlignment, ItemsAlignment, ListView, ListViewScrollHandle, MenuFlyout,
    MenuFlyoutItem, NumberBox, ScrollIntoViewAlignment, ScrollPosition, SelectionChangedEvent,
    SelectionMode, SpinButtonPlacement, TextBox, ValidationMode, active_theme, paint::hsla,
    text::TypeRamp, theme::keys,
};

use super::data::{Contact, DataObject, fill_image, paragraph, text};
use crate::{control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| ListViewPage::new()).into()
}

struct Message {
    text: SharedString,
    time: SharedString,
    right: bool,
}

struct ListViewPage {
    contacts: Rc<Vec<Contact>>,
    drag_contacts: Rc<Vec<Contact>>,
    objects: Rc<Vec<DataObject>>,
    numbered: Rc<Vec<SharedString>>,
    many: Rc<Vec<SharedString>>,
    messages: Vec<Message>,
    message_number: usize,
    selection: HashMap<&'static str, Vec<usize>>,
    restore_scroll: ListViewScrollHandle,
    saved_position: Option<ScrollPosition>,
    scroll_into_view: ListViewScrollHandle,
    /// The `SelectionMode` `ComboBox` of the selection example (`SelectedIndex="1"`).
    selection_mode: usize,
    /// `FilterByFirstName`, `FilterByLastName`, and `FilterByCompany`.
    filters: [SharedString; 3],
    /// `contacts4ContextMenu`: the context menu deletes from it.
    context_contacts: Rc<Vec<Contact>>,
    /// `ScrollIndexNumberBox` (`Value="10"`) and `ScrollAlignmentComboBox`.
    scroll_index: f64,
    scroll_alignment: usize,
}

impl ListViewPage {
    fn new() -> Self {
        let contacts = Contact::all();
        let numbered = contacts
            .iter()
            .enumerate()
            .map(|(i, c)| SharedString::from(format!("{}. {}", i + 1, c.name())))
            .collect();
        let many = (0..10)
            .flat_map(|_| contacts.iter())
            .enumerate()
            .map(|(i, c)| SharedString::from(format!("{}. {}", i + 1, c.name())))
            .collect();
        let context_contacts = Rc::new(contacts.clone());
        let mut page = Self {
            contacts: Rc::new(contacts),
            drag_contacts: Rc::new(vec![
                Contact::new("John", "Doe", "ABC Printers"),
                Contact::new("Jane", "Doe", "XYZ Refrigerators"),
                Contact::new("Santa", "Claus", "North Pole Toy Factory Inc."),
            ]),
            objects: Rc::new(DataObject::all(false)),
            numbered: Rc::new(numbered),
            many: Rc::new(many),
            messages: Vec::new(),
            message_number: 0,
            selection: HashMap::new(),
            restore_scroll: ListViewScrollHandle::new(),
            saved_position: None,
            scroll_into_view: ListViewScrollHandle::new(),
            selection_mode: 1,
            filters: Default::default(),
            context_contacts,
            scroll_index: 10.0,
            scroll_alignment: 0,
        };
        page.add_message(true);
        page
    }

    /// The indices of the contacts that pass the three filters.
    fn matching_contacts(&self) -> Vec<usize> {
        let filters = self.filters.clone().map(|filter| filter.to_lowercase());
        let matches = |contact: &Contact| {
            contact.first_name.to_lowercase().contains(&filters[0])
                && contact.last_name.to_lowercase().contains(&filters[1])
                && contact.company.to_lowercase().contains(&filters[2])
        };
        (0..self.contacts.len())
            .filter(|&ix| matches(&self.contacts[ix]))
            .collect()
    }

    /// `OnFilterChanged`: selected contacts that still match stay selected.
    fn set_filter(&mut self, slot: usize, text: SharedString) {
        let before = self.matching_contacts();
        self.filters[slot] = text;
        let after = self.matching_contacts();
        if let Some(selected) = self.selection.get_mut("FilteredListView") {
            *selected = selected
                .iter()
                .filter_map(|&ix| after.binary_search(before.get(ix)?).ok())
                .collect();
        }
    }

    /// `ContactDeleteMenuItem_Click`: the other contacts keep their selection.
    fn delete_context_contact(&mut self, ix: usize) {
        Rc::make_mut(&mut self.context_contacts).remove(ix);
        if let Some(selected) = self.selection.get_mut("ContextMenuList") {
            selected.retain(|&other| other != ix);
            for other in selected {
                *other -= usize::from(*other > ix);
            }
        }
    }

    fn add_message(&mut self, right: bool) {
        self.message_number += 1;
        self.messages.push(Message {
            text: format!("Message {}", self.message_number).into(),
            time: now(),
            right,
        });
    }
}

/// `DateTime.Now.ToString()` in the en-US format (UTC).
fn now() -> SharedString {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or_default();
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    // Civil date from days since 1970-01-01.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    let (h, m, s) = (rem / 3600, rem % 3600 / 60, rem % 60);
    let (h12, ampm) = match h {
        0 => (12, "AM"),
        1..=11 => (h, "AM"),
        12 => (12, "PM"),
        _ => (h - 12, "PM"),
    };
    format!("{month}/{day}/{year} {h12}:{m:02}:{s:02} {ampm}").into()
}

/// `ContactListViewTemplate`.
fn contact_template(contact: &Contact, window: &Window, cx: &App) -> AnyElement {
    let theme = active_theme(cx);
    div()
        .flex()
        .flex_row()
        .items_center()
        .child(div().size(px(32.0)).m(px(6.0)).rounded_full().bg(hsla(
            theme.color(keys::CONTROL_STRONG_FILL_COLOR_DEFAULT_BRUSH),
        )))
        .child(
            div()
                .flex()
                .flex_col()
                .child(
                    text(TypeRamp::BodyStrong, contact.name(), window, cx)
                        .ml(px(12.0))
                        .mt(px(6.0)),
                )
                .child(
                    text(TypeRamp::Body, contact.company.clone(), window, cx)
                        .ml(px(12.0))
                        .mb(px(6.0)),
                ),
        )
        .into_any_element()
}

fn strong_stroke(cx: &App) -> gpui_winui::theme::Color {
    active_theme(cx).color(keys::CONTROL_STRONG_STROKE_COLOR_DEFAULT_BRUSH)
}

impl ListViewPage {
    fn bind(
        &self,
        key: &'static str,
        entity: &Entity<Self>,
    ) -> (
        Vec<usize>,
        impl Fn(&SelectionChangedEvent, &mut Window, &mut App) + 'static,
    ) {
        let selected = self.selection.get(key).cloned().unwrap_or_default();
        let entity = entity.clone();
        (
            selected,
            move |event: &SelectionChangedEvent, _: &mut Window, cx: &mut App| {
                entity.update(cx, |page, cx| {
                    page.selection.insert(key, event.selected.clone());
                    cx.notify();
                })
            },
        )
    }

    fn contact_list(
        &self,
        id: &'static str,
        contacts: &Rc<Vec<Contact>>,
        entity: &Entity<Self>,
        cx: &App,
    ) -> gpui_winui::ListViewBase {
        let (selected, on_change) = self.bind(id, entity);
        let data = contacts.clone();
        ListView::new(id, contacts.len(), move |ix, window, cx| {
            contact_template(&data[ix], window, cx)
        })
        .item_label({
            let contacts = contacts.clone();
            move |ix| contacts[ix].name().into()
        })
        .border(strong_stroke(cx), 1.0)
        .selected(selected)
        .on_selection_changed(on_change)
    }
}

impl Render for ListViewPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let stroke = strong_stroke(cx);

        // 1. Basic ListView with a simple DataTemplate.
        let basic = {
            let (selected, on_change) = self.bind("BaseExample", &entity);
            let data = self.contacts.clone();
            ListView::new("BaseExample", data.len(), move |ix, _, _| {
                div().my(px(5.0)).child(data[ix].name()).into_any_element()
            })
            .item_label({
                let contacts = self.contacts.clone();
                move |ix| contacts[ix].name().into()
            })
            .w(px(350.0))
            .h(px(400.0))
            .border(stroke, 1.0)
            .selected(selected)
            .on_selection_changed(on_change)
        };

        // 2. Selection support.
        let selection = div()
            .flex()
            .flex_col()
            .child(
                div()
                    .mb(px(15.0))
                    .child(paragraph(None, "You can enable four different selection modes on the right."))
                    .child(paragraph(Some("None"), "disables selection all together."))
                    .child(paragraph(Some("Single"), "allows for only one item to be selected in the list."))
                    .child(paragraph(
                        Some("Multiple"),
                        "causes checkboxes to appear next to items, so that multiple items can be chosen from the list.",
                    ))
                    .child(paragraph(
                        Some("Extended"),
                        "allows the user to select multiple items by using Ctrl+Click to select the individual items they want, or Shift+Click to select a range of contiguous items.",
                    )),
            )
            .child(
                self.contact_list("Control2", &self.contacts, &entity, cx)
                    .w(px(400.0))
                    .h(px(400.0))
                    .selection_mode(
                        [
                            SelectionMode::None,
                            SelectionMode::Single,
                            SelectionMode::Multiple,
                            SelectionMode::Extended,
                        ][self.selection_mode],
                    ),
            );
        let selection_options = {
            let entity = entity.clone();
            div().mt(px(12.0)).child(
                ComboBox::new("SelectionModeComboBox")
                    .header("SelectionMode")
                    .items(["None", "Single", "Multiple", "Extended"])
                    .selected_index(Some(self.selection_mode))
                    .on_selection_changed(move |index, _, cx| {
                        // SelectionModeComboBox_SelectionChanged.
                        if let Some(index) = index {
                            entity.update(cx, |page, cx| {
                                page.selection_mode = index;
                                cx.notify();
                            })
                        }
                    }),
            )
        };

        // 3. Drag and drop (reordering is not available; the lists show the same data).
        let drag = div()
            .flex()
            .flex_col()
            .child(text(
                TypeRamp::Body,
                "In these ListView controls, you can drag and drop within a list to reorder items, or drag and drop between lists to move items.",
                window,
                cx,
            ))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .child(
                        div().flex_1().m(px(12.0)).child(
                            self.contact_list("DragDropListView", &self.contacts, &entity, cx)
                                .h(px(400.0))
                                .min_w(px(350.0)),
                        ),
                    )
                    .child(
                        div().flex_1().child(
                            self.contact_list("DragDropListView2", &self.drag_contacts, &entity, cx)
                                .h(px(400.0))
                                .min_w(px(350.0)),
                        ),
                    ),
            );

        // 4. Grouped headers: contacts grouped by the first letter of the last name.
        let mut grouped: Vec<Contact> = self.contacts.as_ref().clone();
        grouped.sort_by(|a, b| {
            a.last_name[..1]
                .to_uppercase()
                .cmp(&b.last_name[..1].to_uppercase())
        });
        let grouped = Rc::new(grouped);
        let group_data = grouped.clone();
        let groups = {
            let (selected, on_change) = self.bind("GroupedListViewCtrl", &entity);
            let data = grouped.clone();
            ListView::new("GroupedListViewCtrl", data.len(), move |ix, window, cx| {
                contact_template(&data[ix], window, cx)
            })
            .item_label({
                let contacts = grouped.clone();
                move |ix| contacts[ix].name().into()
            })
            .group_header(move |ix, window, cx| {
                let key = group_data[ix].last_name[..1].to_uppercase();
                let starts = ix == 0 || group_data[ix - 1].last_name[..1].to_uppercase() != key;
                starts.then(|| text(TypeRamp::Title, key, window, cx).into_any_element())
            })
            .w(px(400.0))
            .h(px(400.0))
            .border(stroke, 1.0)
            .selected(selected)
            .on_selection_changed(on_change)
        };
        let grouped_example = div()
            .flex()
            .flex_col()
            .child(div().mb(px(15.0)).child(
                "Switch the toggle on the right to enable sticky group headers, which makes the headers stay put at the top of the ListView while scrolling.",
            ))
            .child(groups);

        // 5. Filtering: OnFilterChanged keeps the contacts whose first name, last name,
        // and company contain the filters (case-insensitive).
        let matching: Rc<Vec<Contact>> = Rc::new(
            self.matching_contacts()
                .into_iter()
                .map(|ix| self.contacts[ix].clone())
                .collect(),
        );
        let filtered = self
            .contact_list("FilteredListView", &matching, &entity, cx)
            .w(px(400.0))
            .h(px(400.0));
        let filter_box = |id: &'static str, header: &'static str, slot: usize| {
            let entity = entity.clone();
            div().m(px(8.0)).child(
                TextBox::new(id)
                    .header(header)
                    .width(184.0)
                    .on_text_changed(move |text, _, cx| {
                        let text = text.clone();
                        entity.update(cx, |page, cx| {
                            page.set_filter(slot, text);
                            cx.notify();
                        })
                    }),
            )
        };

        // 6. Messaging: inverted list growing from the bottom.
        let messages: Rc<Vec<(SharedString, SharedString, bool)>> = Rc::new(
            self.messages
                .iter()
                .map(|m| (m.text.clone(), m.time.clone(), m.right))
                .collect(),
        );
        let message_list = {
            let data = messages.clone();
            let labels = data.clone();
            ListView::new("InvertedListView", data.len(), move |ix, _, cx| {
                let theme = active_theme(cx);
                let (msg, time, right) = data[ix].clone();
                let radius = theme.corner_radius(keys::CONTROL_CORNER_RADIUS).top_left;
                let fg = hsla(theme.color(keys::SYSTEM_COLOR_HIGHLIGHT_TEXT_COLOR));
                div()
                    .m(px(4.0))
                    .flex()
                    .when(right, |row| row.justify_end())
                    .child(
                        div()
                            .w(px(350.0))
                            .min_h(px(75.0))
                            .pl(px(10.0))
                            .pb(px(10.0))
                            .rounded(px(radius))
                            .bg(hsla(theme.color(keys::SYSTEM_COLOR_HIGHLIGHT_COLOR)))
                            .text_color(fg)
                            .child(div().pt(px(10.0)).text_size(px(20.0)).child(msg))
                            .child(div().pb(px(10.0)).text_size(px(15.0)).child(time)),
                    )
                    .into_any_element()
            })
            .item_label(move |ix| labels[ix].0.clone())
            .h(px(400.0))
            .border(stroke, 1.0)
            .selection_mode(SelectionMode::None)
            .item_content_alignment(ContentAlignment::Stretch)
            .items_alignment(ItemsAlignment::Bottom)
        };
        let send = {
            let entity = entity.clone();
            move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| {
                entity.update(cx, |page, cx| {
                    page.add_message(true);
                    cx.notify();
                })
            }
        };
        let receive = {
            let entity = entity.clone();
            move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| {
                entity.update(cx, |page, cx| {
                    page.add_message(false);
                    cx.notify();
                })
            }
        };

        // 7. Images.
        let images = {
            let (selected, on_change) = self.bind("Control4", &entity);
            let data = self.objects.clone();
            let labels = data.clone();
            ListView::new("Control4", data.len(), move |ix, window, cx| {
                let item = &data[ix];
                div()
                    .my(px(12.0))
                    .flex()
                    .flex_row()
                    .child(
                        div()
                            .min_w(px(150.0))
                            .max_h(px(100.0))
                            .child(fill_image(item.image.clone()).w(px(150.0)).h(px(100.0))),
                    )
                    .child(
                        div()
                            .ml(px(12.0))
                            .flex()
                            .flex_col()
                            .child(
                                text(TypeRamp::BodyStrong, item.title.clone(), window, cx)
                                    .line_height(px(20.0))
                                    .mb(px(6.0)),
                            )
                            .child(
                                text(TypeRamp::Body, item.description.clone(), window, cx)
                                    .font_family("Segoe UI")
                                    .w(px(350.0))
                                    .max_h(px(60.0))
                                    .overflow_hidden()
                                    .mb(px(10.0)),
                            )
                            .child(text(
                                TypeRamp::Caption,
                                format!("{} Views  \u{22C5}  {} Likes", item.views, item.likes),
                                window,
                                cx,
                            )),
                    )
                    .into_any_element()
            })
            .item_label(move |ix| labels[ix].title.clone().into())
            .h(px(400.0))
            .min_w(px(550.0))
            .border(stroke, 1.0)
            .selected(selected)
            .on_selection_changed(on_change)
        };

        // 8. Context menus: each contact has a ContextFlyout with a "Delete" item.
        let context = div()
            .flex()
            .flex_col()
            .child(div().mb(px(15.0)).child(
                "This ListView allows users to right click to open a context menu. In this case, the context menu provides the option to delete an entry.",
            ))
            .child({
                let (selected, on_change) = self.bind("ContextMenuList", &entity);
                let data = self.context_contacts.clone();
                let delete_entity = entity.clone();
                ListView::new("ContextMenuList", data.len(), move |ix, window, cx| {
                    let entity = delete_entity.clone();
                    let name = data[ix].name();
                    MenuFlyout::new(SharedString::from(format!("ContactMenu-{name}")))
                        .item(MenuFlyoutItem::new("Delete").on_click(move |_, cx| {
                            // ContactDeleteMenuItem_Click: contacts4ContextMenu.Remove(contact).
                            entity.update(cx, |page, cx| {
                                page.delete_context_contact(ix);
                                cx.notify();
                            })
                        }))
                        .context_target(contact_template(&data[ix], window, cx))
                        .into_any_element()
                })
                .item_label({
                    let contacts = self.context_contacts.clone();
                    move |ix| contacts[ix].name().into()
                })
                .w(px(400.0))
                .h(px(400.0))
                .selected(selected)
                .on_selection_changed(on_change)
            });

        let string_list = |id: &'static str,
                           data: &Rc<Vec<SharedString>>,
                           handle: &ListViewScrollHandle,
                           page: &Self| {
            let (selected, on_change) = page.bind(id, &entity);
            let data = data.clone();
            let labels = data.clone();
            ListView::new(id, data.len(), move |ix, _, _| {
                div().my(px(8.0)).child(data[ix].clone()).into_any_element()
            })
            .item_label(move |ix| labels[ix].clone())
            .w(px(400.0))
            .h(px(220.0))
            .border(stroke, 1.0)
            .track_scroll(handle)
            .selected(selected)
            .on_selection_changed(on_change)
        };

        // 9. Restore scroll position.
        let save = {
            let entity = entity.clone();
            let handle = self.restore_scroll.clone();
            move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| {
                let position = handle.position();
                entity.update(cx, |page, cx| {
                    page.saved_position = position;
                    cx.notify();
                })
            }
        };
        let restore = {
            let handle = self.restore_scroll.clone();
            let position = self.saved_position;
            move |_: &gpui::ClickEvent, window: &mut Window, _: &mut App| {
                if let Some(position) = position {
                    handle.set_position(position);
                    window.refresh();
                }
            }
        };

        // 10. Scroll into view: ScrollIntoViewButton_Click.
        let scroll_into_view = {
            let handle = self.scroll_into_view.clone();
            let count = self.many.len();
            let index = self.scroll_index;
            let alignment = if self.scroll_alignment == 1 {
                ScrollIntoViewAlignment::Leading
            } else {
                ScrollIntoViewAlignment::Default
            };
            move |_: &gpui::ClickEvent, window: &mut Window, _: &mut App| {
                if index >= 0.0 && (index as usize) < count {
                    handle.scroll_into_view(index as usize, alignment);
                    window.refresh();
                }
            }
        };
        let index_entity = entity.clone();
        let alignment_entity = entity.clone();

        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "listview-1",
                    sample_definition!("ListView/BasicListviewSimpleDatatemplate.txt"),
                )
                .example(
                    div()
                        .flex()
                        .flex_col()
                        .child(div().mb(px(16.0)).child(
                            "This is a basic ListView that has the full source code below. Other samples on this page display only the additional markup needed to customize a simple ListView like this one.",
                        ))
                        .child(basic),
                )
                .source(include_str!("list_view.rs")),
            )
            .child(
                ControlExample::new(
                    "listview-2",
                    sample_definition!("ListView/ListviewSelectionSupport.txt"),
                )
                .example(selection)
                .options(selection_options),
            )
            .child(
                ControlExample::new(
                    "listview-3",
                    sample_definition!("ListView/ListviewsDragDropReordering.txt"),
                )
                .example(drag),
            )
            .child(
                ControlExample::new(
                    "listview-4",
                    sample_definition!("ListView/ListviewGroupedHeaders.txt"),
                )
                .example(grouped_example),
            )
            .child(
                ControlExample::new(
                    "listview-5",
                    sample_definition!("ListView/ListviewFiltering.txt"),
                )
                .example(filtered)
                .options(
                    div()
                        .w(px(200.0))
                        .flex()
                        .flex_col()
                        .child(
                            text(TypeRamp::BodyStrong, "Filter by...", window, cx)
                                .mx(px(8.0))
                                .mt(px(8.0))
                                .mb(px(4.0)),
                        )
                        .child(filter_box("FilterByFirstName", "First name", 0))
                        .child(filter_box("FilterByLastName", "Last name", 1))
                        .child(filter_box("FilterByCompany", "Company", 2)),
                ),
            )
            .child(
                ControlExample::new(
                    "listview-6",
                    sample_definition!("ListView/ListviewMessagingDataLogging.txt"),
                )
                .example(
                    div()
                        .flex()
                        .flex_col()
                        .w_full()
                        .child(div().mb(px(15.0)).child(
                            "This ListView is inverted to grow from the bottom up. It's a good way to display logs or messages, with most recent at the bottom.",
                        ))
                        .child(message_list),
                )
                .options(
                    div()
                        .flex()
                        .flex_col()
                        .items_end()
                        .child(
                            div()
                                .mb(px(10.0))
                                .child(Button::new("SendMessage").content("Send Message").on_click(send)),
                        )
                        .child(Button::new("ReceiveMessage").content("Receive Message").on_click(receive)),
                ),
            )
            .child(
                ControlExample::new("listview-7", sample_definition!("ListView/ListviewImages.txt"))
                    .example(images),
            )
            .child(
                ControlExample::new(
                    "listview-8",
                    sample_definition!("ListView/ListviewContextMenus.txt"),
                )
                .example(context),
            )
            .child(
                ControlExample::new(
                    "listview-9",
                    sample_definition!("ListView/ListviewRestoreScrollPosition.txt"),
                )
                .example(string_list("RestoreScrollListView", &self.numbered, &self.restore_scroll, self))
                .options(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(8.0))
                        .child(Button::new("SavePositionButton").content("Save position").on_click(save))
                        .child(
                            Button::new("RestorePositionButton")
                                .content("Restore position")
                                .disabled(self.saved_position.is_none())
                                .on_click(restore),
                        ),
                ),
            )
            .child(
                ControlExample::new(
                    "listview-10",
                    sample_definition!("ListView/ListviewScrollIntoView.txt"),
                )
                .example(string_list("ScrollIntoViewListView", &self.many, &self.scroll_into_view, self))
                .options(
                    div()
                        .flex()
                        .flex_col()
                        .items_start()
                        .gap(px(8.0))
                        .child(
                            NumberBox::new("ScrollIndexNumberBox")
                                .header("Index")
                                .spin_button_placement(SpinButtonPlacement::Inline)
                                .minimum(0.0)
                                .maximum(999.0)
                                .small_change(1.0)
                                .large_change(10.0)
                                .validation_mode(ValidationMode::InvalidInputOverwritten)
                                .value(self.scroll_index)
                                .on_value_changed(move |value, _, cx| {
                                    if value.is_finite() {
                                        index_entity.update(cx, |page, cx| {
                                            page.scroll_index = value;
                                            cx.notify();
                                        })
                                    }
                                }),
                        )
                        .child(
                            ComboBox::new("ScrollAlignmentComboBox")
                                .header("Alignment")
                                .items(["Default", "Leading"])
                                .selected_index(Some(self.scroll_alignment))
                                .on_selection_changed(move |index, _, cx| {
                                    if let Some(index) = index {
                                        alignment_entity.update(cx, |page, cx| {
                                            page.scroll_alignment = index;
                                            cx.notify();
                                        })
                                    }
                                }),
                        )
                        .child(
                            Button::new("ScrollIntoView")
                                .content("Scroll into view")
                                .on_click(scroll_into_view),
                        ),
                ),
            )
    }
}
