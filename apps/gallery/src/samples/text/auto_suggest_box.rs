//! Port of WinUI-Gallery `Samples/AutoSuggestBox/AutoSuggestBoxPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, SharedString, Styled,
    Window, div, img, px,
};
use gpui_winui::{
    AutoSuggestBox, TextBlock, TextChangeReason, TextWrapping, icons::Glyph, text::TypeRamp,
};

use crate::{
    catalog::{self, Item},
    control_example::ControlExample,
    sample_definition,
};

/// `QueryIcon="Find"`: `Symbol.Find`.
const FIND: Glyph = Glyph::new('\u{E11A}');

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| AutoSuggestBoxPage::default()).into()
}

const CATS: &[&str] = &[
    "Abyssinian",
    "Aegean",
    "American Bobtail",
    "American Curl",
    "American Ringtail",
    "American Shorthair",
    "American Wirehair",
    "Aphrodite Giant",
    "Arabian Mau",
    "Asian cat",
    "Asian Semi-longhair",
    "Australian Mist",
    "Balinese",
    "Bambino",
    "Bengal",
    "Birman",
    "Brazilian Shorthair",
    "British Longhair",
    "British Shorthair",
    "Burmese",
    "Burmilla",
    "California Spangled",
    "Chantilly-Tiffany",
    "Chartreux",
    "Chausie",
    "Colorpoint Shorthair",
    "Cornish Rex",
    "Cymric",
    "Cyprus",
    "Devon Rex",
    "Donskoy",
    "Dragon Li",
    "Dwelf",
    "Egyptian Mau",
    "European Shorthair",
    "Exotic Shorthair",
    "Foldex",
    "German Rex",
    "Havana Brown",
    "Highlander",
    "Himalayan",
    "Japanese Bobtail",
    "Javanese",
    "Kanaani",
    "Khao Manee",
    "Kinkalow",
    "Korat",
    "Korean Bobtail",
    "Korn Ja",
    "Kurilian Bobtail",
    "Lambkin",
    "LaPerm",
    "Lykoi",
    "Maine Coon",
    "Manx",
    "Mekong Bobtail",
    "Minskin",
    "Napoleon",
    "Munchkin",
    "Nebelung",
    "Norwegian Forest Cat",
    "Ocicat",
    "Ojos Azules",
    "Oregon Rex",
    "Persian (modern)",
    "Persian (traditional)",
    "Peterbald",
    "Pixie-bob",
    "Ragamuffin",
    "Ragdoll",
    "Raas",
    "Russian Blue",
    "Russian White",
    "Sam Sawet",
    "Savannah",
    "Scottish Fold",
    "Selkirk Rex",
    "Serengeti",
    "Serrade Petit",
    "Siamese",
    "Siberian or´Siberian Forest Cat",
    "Singapura",
    "Snowshoe",
    "Sokoke",
    "Somali",
    "Sphynx",
    "Suphalak",
    "Thai",
    "Thai Lilac",
    "Tonkinese",
    "Toyger",
    "Turkish Angora",
    "Turkish Van",
    "Turkish Vankedisi",
    "Ukrainian Levkoy",
    "Wila Krungthep",
    "York Chocolate",
];

#[derive(Default)]
struct AutoSuggestBoxPage {
    cats: Vec<SharedString>,
    suggestion_output: SharedString,
    /// Control2's items: catalog items, or `None` for "No results found".
    controls: Vec<Option<&'static Item>>,
    control2_text: Option<SharedString>,
    selected_control: Option<&'static Item>,
}

/// `SearchControls`.
fn search_controls(query: &str) -> Vec<&'static Item> {
    let tokens: Vec<String> = query.split(' ').map(str::to_lowercase).collect();
    let mut items: Vec<&'static Item> = catalog::groups()
        .iter()
        .flat_map(|group| &group.items)
        .filter(|item| {
            let title = item.title.to_lowercase();
            tokens.iter().all(|token| title.contains(token.as_str()))
        })
        .collect();
    let query = query.to_lowercase();
    items.sort_by(|a, b| {
        let a_starts = a.title.to_lowercase().starts_with(&query);
        let b_starts = b.title.to_lowercase().starts_with(&query);
        b_starts.cmp(&a_starts).then_with(|| a.title.cmp(&b.title))
    });
    items
}

impl Render for AutoSuggestBoxPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let control1 = {
            let changed = entity.clone();
            let chosen = entity.clone();
            AutoSuggestBox::new("Control1")
                .width(300.0)
                .accessibility_label("Basic AutoSuggestBox")
                .suggestions(self.cats.clone())
                // AutoSuggestBox_TextChanged.
                .on_text_changed(move |text, reason, _, cx| {
                    if reason != TextChangeReason::UserInput {
                        return;
                    }
                    let split: Vec<String> =
                        text.to_lowercase().split(' ').map(str::to_owned).collect();
                    let mut items: Vec<SharedString> = CATS
                        .iter()
                        .filter(|cat| {
                            let cat = cat.to_lowercase();
                            split.iter().all(|key| cat.contains(key.as_str()))
                        })
                        .map(|cat| SharedString::from(*cat))
                        .collect();
                    if items.is_empty() {
                        items.push("No results found".into());
                    }
                    changed.update(cx, |page, cx| {
                        page.cats = items;
                        cx.notify();
                    });
                })
                // AutoSuggestBox_SuggestionChosen.
                .on_suggestion_chosen(move |index, _, cx| {
                    chosen.update(cx, |page, cx| {
                        if let Some(item) = page.cats.get(index) {
                            page.suggestion_output = item.clone();
                        }
                        cx.notify();
                    });
                })
        };

        let control2 = {
            let changed = entity.clone();
            let chosen = entity.clone();
            let submitted = entity.clone();
            let mut control = AutoSuggestBox::new("Control2")
                .width(300.0)
                .placeholder("Type a control name")
                .query_icon(FIND)
                .suggestions(self.controls.iter().map(|item| {
                    item.map_or_else(
                        || SharedString::from("No results found"),
                        |item| item.title.clone().into(),
                    )
                }))
                // Control2_TextChanged.
                .on_text_changed(move |text, reason, _, cx| {
                    changed.update(cx, |page, cx| {
                        page.control2_text = Some(text.clone());
                        if reason == TextChangeReason::UserInput {
                            let suggestions = search_controls(text);
                            page.controls = if suggestions.is_empty() {
                                vec![None]
                            } else {
                                suggestions.into_iter().map(Some).collect()
                            };
                        }
                        cx.notify();
                    });
                })
                // Control2_SuggestionChosen: sender.Text = control.Title.
                .on_suggestion_chosen(move |index, _, cx| {
                    chosen.update(cx, |page, cx| {
                        if let Some(Some(item)) = page.controls.get(index) {
                            page.control2_text = Some(item.title.clone().into());
                        }
                        cx.notify();
                    });
                })
                // Control2_QuerySubmitted.
                .on_query_submitted(move |args, _, cx| {
                    submitted.update(cx, |page, cx| {
                        if let Some(Some(item)) =
                            args.chosen_suggestion.and_then(|i| page.controls.get(i))
                        {
                            page.selected_control = Some(item);
                        } else if !args.query_text.is_empty()
                            && let Some(first) = search_controls(&args.query_text).first()
                        {
                            page.selected_control = Some(first);
                        }
                        cx.notify();
                    });
                });
            if let Some(text) = &self.control2_text {
                control = control.text(text.clone());
            }
            control
        };

        // ControlDetails: Image Height="75", then the title (BaseTextBlockStyle) and
        // subtitle (WrapWholeWords) to its right with Margin="8,0,0,0".
        let details = self.selected_control.map(|item| {
            div()
                .mt(px(8.0))
                .flex()
                .flex_row()
                .children(item.image_file().map(|path| img(path).h(px(75.0))))
                .child(
                    div()
                        .ml(px(8.0))
                        .flex()
                        .flex_col()
                        .child(TextBlock::new(item.title.clone()).style(TypeRamp::BodyStrong))
                        .child(
                            TextBlock::new(item.subtitle.clone())
                                .wrapping(TextWrapping::WrapWholeWords),
                        ),
                )
        });

        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "Example1",
                    sample_definition!("AutoSuggestBox/BasicAutosuggestBox.txt"),
                )
                .example(div().flex().flex_row().child(control1).child(
                    // OutputTextBlockStyle: BodyTextBlockStyle, Margin="8,8,0,0".
                    div().ml(px(8.0)).mt(px(8.0)).child(
                        TextBlock::new(self.suggestion_output.clone()).style(TypeRamp::Body),
                    ),
                ))
                .source(include_str!("auto_suggest_box.rs")),
            )
            .child(
                ControlExample::new(
                    "Example2",
                    sample_definition!(
                        "AutoSuggestBox/AutosuggestboxProvidesSearchboxExperience.txt"
                    ),
                )
                .example(div().flex().flex_col().child(control2).children(details)),
            )
    }
}
