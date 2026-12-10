//! Port of WinUI-Gallery `Samples/ItemsRepeater/ItemsRepeaterPage.xaml`.

use std::rc::Rc;

use gpui::{
    AnyElement, AnyView, App, AppContext, Context, InteractiveElement, IntoElement, ParentElement,
    Render, StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_winui::{
    Button, ItemsRepeater, Layout, Orientation, StackLayout, UniformGridLayout, active_theme,
    paint::hsla,
    text::{TextSpec, TypeRamp},
    theme::{keys, styles},
};

use super::data::text;
use crate::{control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| ItemsRepeaterPage::new()).into()
}

/// `MaxLength` of the bars.
const MAX_LENGTH: f32 = 425.0;

struct ItemsRepeaterPage {
    bars: Vec<f32>,
    seed: u32,
}

impl ItemsRepeaterPage {
    fn new() -> Self {
        Self {
            bars: vec![300.0, 25.0, 175.0],
            seed: 0x1234_5678,
        }
    }

    fn random_length(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed % MAX_LENGTH as u32) as f32
    }
}

enum Mixed {
    Int(u32),
    Text(&'static str),
}

const MIXED: [Mixed; 9] = [
    Mixed::Int(64),
    Mixed::Text(
        "Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua.",
    ),
    Mixed::Int(128),
    Mixed::Text(
        "Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea commodo consequat.",
    ),
    Mixed::Int(256),
    Mixed::Text(
        "Duis aute irure dolor in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla pariatur.",
    ),
    Mixed::Int(512),
    Mixed::Text(
        "Excepteur sint occaecat cupidatat non proident, sunt in culpa qui officia deserunt mollit anim id est laborum.",
    ),
    Mixed::Int(1024),
];

const CATEGORIES: [(&str, [&str; 7]); 4] = [
    (
        "Fruits",
        [
            "Apricots",
            "Bananas",
            "Grapes",
            "Strawberries",
            "Watermelon",
            "Plums",
            "Blueberries",
        ],
    ),
    (
        "Vegetables",
        [
            "Broccoli",
            "Spinach",
            "Sweet potato",
            "Cauliflower",
            "Onion",
            "Brussels sprouts",
            "Carrots",
        ],
    ),
    (
        "Grains",
        [
            "Rice", "Quinoa", "Pasta", "Bread", "Farro", "Oats", "Barley",
        ],
    ),
    (
        "Proteins",
        [
            "Steak",
            "Chicken",
            "Tofu",
            "Salmon",
            "Pork",
            "Chickpeas",
            "Eggs",
        ],
    ),
];

/// `StringDataTemplate`: accent tile with wrapped white text, `Margin="10"`.
fn string_template(value: &'static str, fill: bool, cx: &App) -> AnyElement {
    let theme = active_theme(cx);
    let tile = div()
        .flex()
        .items_center()
        .justify_center()
        .bg(hsla(
            theme.color(keys::SYSTEM_CONTROL_BACKGROUND_ACCENT_BRUSH),
        ))
        .text_color(hsla(
            theme.color(keys::SYSTEM_CONTROL_FOREGROUND_CHROME_WHITE_BRUSH),
        ))
        .child(div().w_full().p(px(10.0)).text_center().child(value));
    if fill {
        div()
            .size_full()
            .p(px(10.0))
            .child(tile.size_full())
            .into_any_element()
    } else {
        tile.m(px(10.0)).into_any_element()
    }
}

/// `IntDataTemplate`: a number in `HeaderTextBlockStyle`, `Margin="10"`.
fn int_template(value: u32, window: &Window, cx: &App) -> AnyElement {
    let theme = active_theme(cx);
    let style = theme.style(styles::HEADER_TEXT_BLOCK_STYLE);
    let size = style
        .and_then(|s| s.get("FontSize"))
        .and_then(|v| v.double())
        .unwrap_or(46.0) as f32;
    let weight = style
        .and_then(|s| s.get("FontWeight"))
        .and_then(|v| v.font_weight())
        .map_or(400.0, |w| f32::from(w.0));
    let spec = TextSpec::control(theme).with_size(size).with_weight(weight);
    div()
        .size_full()
        .p(px(10.0))
        .child(
            div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .bg(hsla(
                    theme.color(keys::SYSTEM_CONTROL_BACKGROUND_CHROME_MEDIUM_BRUSH),
                ))
                .child(
                    div()
                        .p(px(10.0))
                        .font(spec.font())
                        .text_size(spec.size)
                        .line_height(spec.line_height(window))
                        .child(value.to_string()),
                ),
        )
        .into_any_element()
}

impl Render for ItemsRepeaterPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let bars = Rc::new(self.bars.clone());
        let bar_repeater = {
            let bars = bars.clone();
            ItemsRepeater::new("repeater", bars.len(), move |ix, _, cx| {
                // HorizontalBarTemplate.
                let theme = active_theme(cx);
                div()
                    .w(px(MAX_LENGTH))
                    .bg(hsla(theme.color(keys::SYSTEM_CHROME_LOW_COLOR)))
                    .child(
                        div()
                            .w(px(bars[ix]))
                            .h(px(24.0))
                            .bg(hsla(theme.color(keys::SYSTEM_ACCENT_COLOR))),
                    )
                    .into_any_element()
            })
            .layout(Layout::Stack(StackLayout {
                orientation: Orientation::Vertical,
                spacing: 8.0,
            }))
            .max_w(px(MAX_LENGTH + 12.0))
        };
        let add = {
            let entity = entity.clone();
            move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| {
                entity.update(cx, |page, cx| {
                    let length = page.random_length();
                    page.bars.push(length);
                    cx.notify();
                })
            }
        };
        let remove = {
            let entity = entity.clone();
            move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| {
                entity.update(cx, |page, cx| {
                    if !page.bars.is_empty() {
                        page.bars.remove(0);
                    }
                    cx.notify();
                })
            }
        };

        let mixed =
            ItemsRepeater::new(
                "MixedTypeRepeater",
                MIXED.len(),
                |ix, window, cx| match MIXED[ix] {
                    Mixed::Int(value) => int_template(value, window, cx),
                    Mixed::Text(value) => string_template(value, true, cx),
                },
            )
            .layout(Layout::UniformGrid(UniformGridLayout {
                min_item_width: 200.0,
                min_item_height: 200.0,
                ..UniformGridLayout::default()
            }))
            .mr(px(12.0))
            .w_full();

        let nested = ItemsRepeater::new("outerRepeater", CATEGORIES.len(), |ix, window, cx| {
            let (name, items) = CATEGORIES[ix];
            div()
                .flex()
                .flex_col()
                .child(text(TypeRamp::Title, name, window, cx).p(px(8.0)))
                .child(
                    ItemsRepeater::new(("innerRepeater", ix), items.len(), move |item, _, cx| {
                        string_template(items[item], false, cx)
                    })
                    .layout(Layout::Stack(StackLayout {
                        orientation: Orientation::Horizontal,
                        spacing: 0.0,
                    })),
                )
                .into_any_element()
        });

        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "itemsrepeater-1",
                    sample_definition!("ItemsRepeater/ItemsRepeaterBasicNonInteractiveItems.txt"),
                )
                .example(
                    div()
                        .id("repeater-scroll")
                        .max_h(px(500.0))
                        .overflow_y_scroll()
                        .child(bar_repeater),
                )
                .options(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(12.0))
                        .child(Button::new("AddBtn").content("Add Item").on_click(add))
                        .child(Button::new("DeleteBtn").content("Remove Item").on_click(remove)),
                )
                .source(include_str!("items_repeater.rs")),
            )
            .child(
                ControlExample::new(
                    "itemsrepeater-4",
                    sample_definition!("ItemsRepeater/ItemsrepeaterMixedTypeCollection.txt"),
                )
                .example(
                    div()
                        .flex()
                        .flex_col()
                        .w_full()
                        .child(div().child(
                            "This is an ItemsRepeater that displays both integer and string items. It uses a DataTemplateSelector to choose the correct layout for each of its items.",
                        ))
                        .child(mixed),
                ),
            )
            .child(
                ControlExample::new(
                    "itemsrepeater-5",
                    sample_definition!("ItemsRepeater/LayingOutNestedItemsrepeaters.txt"),
                )
                .example(div().id("nested-scroll").overflow_x_scroll().child(nested)),
            )
    }
}
