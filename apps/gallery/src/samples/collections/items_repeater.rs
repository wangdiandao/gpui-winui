//! Port of WinUI-Gallery `Samples/ItemsRepeater/ItemsRepeaterPage.xaml`.

use std::rc::Rc;

use gpui::{
    AnyElement, AnyView, App, AppContext, Context, InteractiveElement, IntoElement, ParentElement,
    Render, StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_winui::{
    Button, ItemsRepeater, Layout, Orientation, RadioButtons, StackLayout, UniformGridLayout,
    active_theme,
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

/// The `Layout` RadioButtons tags, each with its item template and the repeater's
/// `MaxWidth` set by `RadioBtn_Click`.
#[derive(Clone, Copy, PartialEq)]
enum BarLayout {
    /// `VerticalStackLayout` with `HorizontalBarTemplate`, `MaxWidth = MaxLength + 12`.
    VerticalStack,
    /// `HorizontalStackLayout` with `VerticalBarTemplate`, `MaxWidth = 6000`.
    HorizontalStack,
    /// `UniformGridLayout` with `CircularTemplate`, `MaxWidth = 540`.
    UniformGrid,
}

const BAR_LAYOUTS: [(&str, BarLayout); 3] = [
    ("StackLayout - Vertical", BarLayout::VerticalStack),
    ("StackLayout - Horizontal", BarLayout::HorizontalStack),
    ("UniformGridLayout", BarLayout::UniformGrid),
];

struct ItemsRepeaterPage {
    bars: Vec<f32>,
    seed: u32,
    /// `VStackBtn` has `IsChecked="True"`.
    layout: usize,
}

impl ItemsRepeaterPage {
    fn new() -> Self {
        Self {
            bars: vec![300.0, 25.0, 175.0],
            seed: 0x1234_5678,
            layout: 0,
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
        let bar_layout = BAR_LAYOUTS[self.layout].1;
        let bar_repeater = {
            let bars = bars.clone();
            ItemsRepeater::new("repeater", bars.len(), move |ix, _, cx| {
                let theme = active_theme(cx);
                let chrome = hsla(theme.color(keys::SYSTEM_CHROME_LOW_COLOR));
                let accent = hsla(theme.color(keys::SYSTEM_ACCENT_COLOR));
                // `Bar`: Height = Length / 4, Diameter = Length / 6, and the same for
                // the maximums.
                let length = bars[ix];
                match bar_layout {
                    // HorizontalBarTemplate.
                    BarLayout::VerticalStack => div()
                        .w(px(MAX_LENGTH))
                        .bg(chrome)
                        .child(div().w(px(length)).h(px(24.0)).bg(accent)),
                    // VerticalBarTemplate.
                    BarLayout::HorizontalStack => div()
                        .h(px(MAX_LENGTH / 4.0))
                        .bg(chrome)
                        .child(div().w(px(48.0)).h(px(length / 4.0)).bg(accent)),
                    // CircularTemplate: two centered ellipses.
                    BarLayout::UniformGrid => div()
                        .size(px(MAX_LENGTH / 6.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            div()
                                .size(px(MAX_LENGTH / 6.0))
                                .rounded_full()
                                .bg(chrome)
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(div().size(px(length / 6.0)).rounded_full().bg(accent)),
                        ),
                }
                .into_any_element()
            })
            .layout(match bar_layout {
                BarLayout::VerticalStack => Layout::Stack(StackLayout {
                    orientation: Orientation::Vertical,
                    spacing: 8.0,
                }),
                BarLayout::HorizontalStack => Layout::Stack(StackLayout {
                    orientation: Orientation::Horizontal,
                    spacing: 8.0,
                }),
                BarLayout::UniformGrid => Layout::UniformGrid(UniformGridLayout {
                    min_column_spacing: 8.0,
                    min_row_spacing: 8.0,
                    ..UniformGridLayout::default()
                }),
            })
            .max_w(px(match bar_layout {
                BarLayout::VerticalStack => MAX_LENGTH + 12.0,
                BarLayout::HorizontalStack => 6000.0,
                BarLayout::UniformGrid => 540.0,
            }))
        };
        let select_layout = {
            let entity = entity.clone();
            move |index: usize, _: &mut Window, cx: &mut App| {
                entity.update(cx, |page, cx| {
                    page.layout = index;
                    cx.notify();
                })
            }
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
                        .overflow_scroll()
                        .child(bar_repeater),
                )
                .options(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(12.0))
                        .child(
                            Button::new("AddBtn")
                                .content("Add Item")
                                .min_w(px(150.0))
                                .on_click(add),
                        )
                        .child(
                            Button::new("DeleteBtn")
                                .content("Remove Item")
                                .min_w(px(150.0))
                                .on_click(remove),
                        )
                        .child(
                            RadioButtons::new("LayoutRadioButtons")
                                .header("Layout")
                                .items(BAR_LAYOUTS.map(|(name, _)| name))
                                .selected_index(Some(self.layout))
                                .on_change(select_layout),
                        ),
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
