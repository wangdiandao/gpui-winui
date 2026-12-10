//! Port of WinUI-Gallery `Pages/SearchResultsPage.xaml`: results grouped by
//! filters in a top `NavigationView`, or the "no results" panel.

use gpui::{
    App, Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div, img, px,
};
use gpui_winui::{
    Button, ButtonStyle, FontIcon, InfoBar, NavigationView, NavigationViewBackButtonVisible,
    NavigationViewItem, NavigationViewPaneDisplayMode, active_theme,
    icons::Glyph,
    paint::hsla,
    text::TypeRamp,
    theme::{CornerRadius, Thickness, keys},
};

use crate::{
    catalog::{self, GALLERY_ROOT, Item},
    shell::{Route, navigate_to, open_item},
    ui::{is_light, ramp_text, tile_grid},
};

/// A result category: `Filter` with its `Description` "Name (Count)".
struct Filter {
    name: SharedString,
    items: Vec<&'static Item>,
}

pub struct SearchResultsPage {
    query: SharedString,
    filters: Vec<Filter>,
    selected: usize,
}

/// `BuildFilterList`: items whose title, subtitle, or a tag contains every token.
fn build_filters(query: &str) -> Vec<Filter> {
    let query = query.to_lowercase();
    let tokens: Vec<&str> = query.split(' ').collect();
    let mut filters: Vec<Filter> = catalog::groups()
        .iter()
        .filter_map(|group| {
            let items: Vec<&'static Item> = group
                .items
                .iter()
                .filter(|item| crate::samples::page(&item.unique_id).is_some())
                .filter(|item| {
                    let title = item.title.to_lowercase();
                    let subtitle = item.subtitle.to_lowercase();
                    tokens.iter().all(|token| {
                        title.contains(token)
                            || subtitle.contains(token)
                            || item
                                .tags
                                .iter()
                                .any(|tag| tag.to_lowercase().contains(token))
                    })
                })
                .collect();
            (!items.is_empty()).then(|| Filter {
                name: group.title.clone().into(),
                items,
            })
        })
        .collect();
    if !filters.is_empty() {
        let all: Vec<&'static Item> = filters
            .iter()
            .flat_map(|f| f.items.iter().copied())
            .collect();
        filters.insert(
            0,
            Filter {
                name: "All".into(),
                items: all,
            },
        );
    }
    filters
}

impl SearchResultsPage {
    pub fn new(query: SharedString, _: &mut Window, _: &mut Context<Self>) -> Self {
        let filters = build_filters(&query);
        Self {
            query,
            filters,
            selected: 0,
        }
    }

    fn no_results(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = active_theme(cx).clone();
        let image = if is_light(&theme) {
            "Assets/NoResults.light.png"
        } else {
            "Assets/NoResults.dark.png"
        };
        let primary = hsla(theme.color(keys::TEXT_FILL_COLOR_PRIMARY_BRUSH));
        // RichTextBlock Margin="0,-16,16,16" Foreground="TextFillColorPrimaryBrush".
        let tips = div()
            .mt(px(-16.0))
            .mr(px(16.0))
            .mb(px(16.0))
            .flex()
            .flex_col()
            .text_color(primary)
            .child("• Search by sample name, for example, Button.")
            .child("• Search by concept, for example, Data binding.")
            .child("• Search by keyword, for example, Animation.");
        // noResultsPanel: VerticalAlignment="Center" Spacing="12".
        div()
            .size_full()
            .flex()
            .flex_col()
            .justify_center()
            .items_center()
            .gap(px(12.0))
            .child(img(std::path::Path::new(GALLERY_ROOT).join(image)).h(px(160.0)))
            .child(ramp_text(
                TypeRamp::Title,
                format!("No results found for \"{}\"", self.query),
                window,
                cx,
            ))
            .child(
                ramp_text(
                    TypeRamp::Body,
                    "Try a different search term or browse the samples below.",
                    window,
                    cx,
                )
                .max_w(px(500.0))
                .text_center(),
            )
            .child(
                div().w_full().max_w(px(500.0)).child(
                    InfoBar::new("searchTips")
                        .title("Search tips")
                        .is_open(true)
                        .foreground(theme.color(keys::ACCENT_TEXT_FILL_COLOR_PRIMARY_BRUSH))
                        .closable(false)
                        .icon(Glyph::new('\u{EA80}'))
                        .content(tips),
                ),
            )
            .child(
                div().mt(px(12.0)).child(
                    Button::new("AllSamplesButton")
                        .style(ButtonStyle::Accent)
                        .padding(Thickness::new(15.0, 9.0, 15.0, 10.0))
                        .corner_radius(CornerRadius::new(20.0, 20.0, 20.0, 20.0))
                        .accessibility_label("View all samples")
                        .content(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(8.0))
                                .child(FontIcon::new(Glyph::new('\u{F0E2}')).font_size(14.0))
                                .child("View all samples")
                                .into_any_element(),
                        )
                        .on_click(|_, window, cx| navigate_to(Route::AllControls, window, cx)),
                ),
            )
    }
}

impl Render for SearchResultsPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.filters.is_empty() {
            return self.no_results(window, cx).into_any_element();
        }
        let entity = cx.entity();
        let selected = self.selected.min(self.filters.len() - 1);
        let items = self.filters[selected].items.clone();
        let menu: Vec<NavigationViewItem> = self
            .filters
            .iter()
            .enumerate()
            .map(|(index, filter)| {
                NavigationViewItem::new(
                    format!("filter-{index}"),
                    format!("{} ({})", filter.name, filter.items.len()),
                )
            })
            .collect();
        NavigationView::new("resultsNavView")
            .pane_display_mode(NavigationViewPaneDisplayMode::Top)
            .back_button_visible(NavigationViewBackButtonVisible::Collapsed)
            .settings_visible(false)
            .menu_items(menu)
            .selected(Some(format!("filter-{selected}")))
            .on_selection_changed(move |event, _, cx| {
                let index = event
                    .selected_key
                    .strip_prefix("filter-")
                    .and_then(|index| index.parse().ok());
                if let Some(index) = index {
                    entity.update(cx, |page, cx| {
                        page.selected = index;
                        cx.notify();
                    });
                }
            })
            .content(
                // resultsGridView: Padding="36,24,36,36", GridViewItemStyle.
                tile_grid(
                    ("ResultsGridView", selected),
                    items,
                    Thickness::new(36.0, 24.0, 36.0, 36.0),
                    Thickness::new(0.0, 0.0, 12.0, 12.0),
                    |item, window, cx: &mut App| open_item()(item, window, cx),
                )
                .accessibility_label("Search Results")
                .size_full(),
            )
            .into_any_element()
    }
}
