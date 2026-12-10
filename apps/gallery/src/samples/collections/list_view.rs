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
    Button, ContentAlignment, ItemsAlignment, ListView, ListViewScrollHandle,
    ScrollIntoViewAlignment, ScrollPosition, SelectionChangedEvent, SelectionMode, active_theme,
    paint::hsla, text::TypeRamp, theme::keys,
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
        };
        page.add_message(true);
        page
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
                    .selection_mode(SelectionMode::Single),
            );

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

        // 5. Filtering (the filter boxes are pending the TextBox port).
        let filtered = self
            .contact_list("FilteredListView", &self.contacts, &entity, cx)
            .w(px(400.0))
            .h(px(400.0));

        // 6. Messaging: inverted list growing from the bottom.
        let messages: Rc<Vec<(SharedString, SharedString, bool)>> = Rc::new(
            self.messages
                .iter()
                .map(|m| (m.text.clone(), m.time.clone(), m.right))
                .collect(),
        );
        let message_list = {
            let data = messages.clone();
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
            .h(px(400.0))
            .min_w(px(550.0))
            .border(stroke, 1.0)
            .selected(selected)
            .on_selection_changed(on_change)
        };

        // 8. Context menus (the MenuFlyout is pending its port).
        let context = div()
            .flex()
            .flex_col()
            .child(div().mb(px(15.0)).child(
                "This ListView allows users to right click to open a context menu. In this case, the context menu provides the option to delete an entry.",
            ))
            .child({
                let (selected, on_change) = self.bind("ContextMenuList", &entity);
                let data = self.contacts.clone();
                ListView::new("ContextMenuList", data.len(), move |ix, window, cx| {
                    contact_template(&data[ix], window, cx)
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
            ListView::new(id, data.len(), move |ix, _, _| {
                div().my(px(8.0)).child(data[ix].clone()).into_any_element()
            })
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

        // 10. Scroll into view (Index and Alignment are pending NumberBox and ComboBox).
        let scroll_into_view = {
            let handle = self.scroll_into_view.clone();
            let count = self.many.len();
            move |_: &gpui::ClickEvent, window: &mut Window, _: &mut App| {
                let index = 10;
                if index < count {
                    handle.scroll_into_view(index, ScrollIntoViewAlignment::Default);
                    window.refresh();
                }
            }
        };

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
                .example(selection),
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
                    div().w(px(200.0)).child(
                        text(TypeRamp::BodyStrong, "Filter by...", window, cx)
                            .mx(px(8.0))
                            .mt(px(8.0))
                            .mb(px(4.0)),
                    ),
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
                    div().flex().flex_col().gap(px(8.0)).child(
                        Button::new("ScrollIntoView")
                            .content("Scroll into view")
                            .on_click(scroll_into_view),
                    ),
                ),
            )
    }
}
