//! Filterable, searchable WinUI 3 Gallery **All controls** page ([`AllControlsPage`]).
//!
//! Renders every entry in [`crate::catalog::CATALOG`] (excluding WebView2) inside a responsive
//! [`WrapPanel`] tile grid with live [`TextBox`] search, [`SelectorBar`] status filtering,
//! [`ToggleButton`] category filter chips, [`InfoBadge`] `New`/`Updated` indicators, and direct
//! click-to-navigate cards.

use gpui::{
    AnyView, App, AppContext as _, Context, Entity, InteractiveElement, IntoElement,
    ParentElement as _, Render, SharedString, Styled, Subscription, Window, div, px,
};
use gpui_base::{LogicalStyledExt as _, TestSupportExt as _};
use gpui_winui::{
    Button, Card, ColorRole, CornerRadiusRole, Icon, IconName, InfoBadge, InfoBadgeSeverity,
    SelectorBar, SelectorBarItem, StackPanel, Surface, TextBlock, TextBox, TextBoxEvent,
    TextBoxState, ToggleButton, WrapPanel,
};

use crate::{
    catalog::{CatalogItem, GalleryCategory, all_catalog_items, items_in_category, search_catalog},
    pages::PageContext,
};

/// Status filter scope applied by the All Controls [`SelectorBar`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CatalogStatusFilter {
    /// Show every matching entry in the catalog.
    #[default]
    All,
    /// Show only newly added entries (`item.is_new`).
    New,
    /// Show only recently updated entries (`item.is_updated`).
    Updated,
}

impl CatalogStatusFilter {
    /// Stable [`SelectorBarItem`] key for this filter scope.
    pub const fn key(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::New => "new",
            Self::Updated => "updated",
        }
    }

    /// Parses a [`SelectorBarItem`] key back into a [`CatalogStatusFilter`].
    pub fn from_key(key: &str) -> Self {
        match key {
            "new" => Self::New,
            "updated" => Self::Updated,
            _ => Self::All,
        }
    }
}

/// Filters [`crate::catalog::CATALOG`] by live search query, optional [`GalleryCategory`], and
/// [`CatalogStatusFilter`].
pub fn filter_catalog_items(
    query: &str,
    category: Option<GalleryCategory>,
    status: CatalogStatusFilter,
) -> Vec<&'static CatalogItem> {
    let base: Vec<&'static CatalogItem> = if query.trim().is_empty() {
        all_catalog_items().iter().collect()
    } else {
        search_catalog(query)
    };

    base.into_iter()
        .filter(|item| category.is_none_or(|cat| item.category == cat))
        .filter(|item| match status {
            CatalogStatusFilter::All => true,
            CatalogStatusFilter::New => item.is_new,
            CatalogStatusFilter::Updated => item.is_updated,
        })
        .collect()
}

/// Constructs the Gallery [`AllControlsPage`] view.
pub fn build(page_ctx: PageContext, window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| AllControlsPage::new(page_ctx, window, cx))
        .into()
}

/// Interactive All Controls catalog browser view.
pub struct AllControlsPage {
    page_ctx: PageContext,
    filter_state: Entity<TextBoxState>,
    selected_category: Option<GalleryCategory>,
    status_filter: CatalogStatusFilter,
    _subscriptions: Vec<Subscription>,
}

impl AllControlsPage {
    /// Creates a new [`AllControlsPage`] with live search state subscribed to text changes.
    pub fn new(page_ctx: PageContext, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let filter_state = cx.new(|cx| {
            TextBoxState::new(window, cx)
                .placeholder("Filter controls by name, category, or keyword...")
        });
        let sub = cx.subscribe(&filter_state, |_this, _state, event: &TextBoxEvent, cx| {
            if matches!(event, TextBoxEvent::Change) {
                cx.notify();
            }
        });
        Self {
            page_ctx,
            filter_state,
            selected_category: None,
            status_filter: CatalogStatusFilter::All,
            _subscriptions: vec![sub],
        }
    }

    /// Returns the live [`TextBoxState`] driving the filter input.
    pub const fn filter_state(&self) -> &Entity<TextBoxState> {
        &self.filter_state
    }

    /// Returns the currently selected category filter, if any.
    pub const fn selected_category(&self) -> Option<GalleryCategory> {
        self.selected_category
    }

    /// Returns the active [`CatalogStatusFilter`].
    pub const fn status_filter(&self) -> CatalogStatusFilter {
        self.status_filter
    }

    /// Resets search query, category chip, and status filter back to defaults.
    pub fn reset_filters(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.filter_state.update(cx, |input, cx| {
            input.set_value(SharedString::new_static(""), window, cx);
        });
        self.selected_category = None;
        self.status_filter = CatalogStatusFilter::All;
        cx.notify();
    }

    fn render_tile(&self, item: &'static CatalogItem, cx: &App) -> impl IntoElement {
        let ctx_nav = self.page_ctx.clone();
        let card_id = SharedString::from(format!("all-controls-tile-{}", item.id));
        let a11y_id = SharedString::from(format!("gallery.all-controls.tile.{}", item.id));

        let status_badge = if item.is_new {
            Some((
                "New",
                IconName::Sparkle,
                InfoBadgeSeverity::Attention,
                ColorRole::AccentTextFillPrimary,
            ))
        } else if item.is_updated {
            Some((
                "Updated",
                IconName::Sync,
                InfoBadgeSeverity::Informational,
                ColorRole::TextFillSecondary,
            ))
        } else {
            None
        };

        let badge_el = status_badge.map(|(label, icon, severity, text_role)| {
            div()
                .flex_row_dir(cx)
                .items_center()
                .gap(px(4.0))
                .flex_shrink_0()
                .whitespace_nowrap()
                .child(
                    InfoBadge::icon(icon)
                        .id(SharedString::from(format!(
                            "all-controls-badge-{}",
                            item.id
                        )))
                        .severity(severity)
                        .accessibility_label(label)
                        .accessibility_id(format!("gallery.all-controls.tile.{}.badge", item.id)),
                )
                .child(
                    div()
                        .flex_shrink_0()
                        .whitespace_nowrap()
                        .child(TextBlock::caption(label).color(text_role)),
                )
        });

        Card::interactive(card_id)
            .w_full()
            .padding(px(14.0))
            .accessibility_label(format!("Open {}", item.title))
            .accessibility_id(a11y_id)
            .on_click(move |window, cx| {
                ctx_nav.navigate_to(item.route, window, cx);
            })
            .child(
                div()
                    .w_full()
                    .flex_row_dir(cx)
                    .items_start()
                    .gap(px(12.0))
                    .child(
                        div().flex_shrink_0().child(
                            Surface::card_solid()
                                .corner_radius(CornerRadiusRole::Control)
                                .padding(px(9.0))
                                .child(
                                    Icon::new(item.icon)
                                        .size(px(20.0))
                                        .color_spec(ColorRole::AccentTextFillPrimary),
                                ),
                        ),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(px(4.0))
                            .child(
                                div()
                                    .w_full()
                                    .flex_row_dir(cx)
                                    .items_center()
                                    .justify_between()
                                    .gap(px(8.0))
                                    .child(
                                        div().flex_1().min_w_0().child(
                                            TextBlock::body_strong(item.title).truncate(true),
                                        ),
                                    )
                                    .children(badge_el),
                            )
                            .child(TextBlock::caption(item.subtitle).wrap(true))
                            .child(
                                TextBlock::caption(item.category.title())
                                    .color(ColorRole::TextFillTertiary),
                            ),
                    ),
            )
    }
}

impl Render for AllControlsPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let viewport_w = f32::from(window.viewport_size().width);
        let grid_cols: u16 = if viewport_w < 720.0 {
            1
        } else if viewport_w < 1040.0 {
            2
        } else if viewport_w < 1440.0 {
            3
        } else {
            4
        };
        let query = self.filter_state.read(cx).value();
        let total_items = all_catalog_items().len();
        let filtered =
            filter_catalog_items(query.as_ref(), self.selected_category, self.status_filter);
        let match_count = filtered.len();
        let has_active_filter = !query.trim().is_empty()
            || self.selected_category.is_some()
            || self.status_filter != CatalogStatusFilter::All;

        let filter_box = TextBox::new("all-controls-filter", &self.filter_state)
            .placeholder("Filter controls by name, category, or keyword...")
            .clear_button(true)
            .leading(
                Icon::new(IconName::Search)
                    .size(px(16.0))
                    .color_spec(ColorRole::TextFillSecondary),
            )
            .accessibility_label("Filter all controls")
            .accessibility_id("gallery.all-controls.filter");

        let status_bar = SelectorBar::new("all-controls-status-bar")
            .selected_key(self.status_filter.key())
            .accessibility_label("Filter controls by status")
            .accessibility_id("gallery.all-controls.status-bar")
            .item(
                SelectorBarItem::new("all", "All")
                    .icon(IconName::AllApps)
                    .accessibility_id("gallery.all-controls.status.all"),
            )
            .item(
                SelectorBarItem::new("new", "New")
                    .icon(IconName::Sparkle)
                    .accessibility_id("gallery.all-controls.status.new"),
            )
            .item(
                SelectorBarItem::new("updated", "Updated")
                    .icon(IconName::Sync)
                    .accessibility_id("gallery.all-controls.status.updated"),
            )
            .on_select(cx.listener(|this, key: &SharedString, _, cx| {
                this.status_filter = CatalogStatusFilter::from_key(key.as_ref());
                cx.notify();
            }));

        let page_all = cx.entity().clone();
        let mut category_chips = WrapPanel::new()
            .horizontal_spacing(px(8.0))
            .vertical_spacing(px(8.0))
            .child(
                ToggleButton::new("all-controls-category-all")
                    .label(format!("All categories ({total_items})"))
                    .checked(self.selected_category.is_none())
                    .accessibility_label("Show all categories")
                    .accessibility_id("gallery.all-controls.category.all")
                    .on_change(move |_, _, _, cx| {
                        page_all.update(cx, |this, cx| {
                            this.selected_category = None;
                            cx.notify();
                        });
                    }),
            );

        for category in std::iter::once(GalleryCategory::DesignGuidance)
            .chain(GalleryCategory::CONTROL_CATEGORIES.iter().copied())
        {
            let count = items_in_category(category).len();
            let is_selected = self.selected_category == Some(category);
            let page_cat = cx.entity().clone();
            category_chips = category_chips.child(
                ToggleButton::new(SharedString::from(format!(
                    "all-controls-category-{}",
                    category.id()
                )))
                .leading_icon(category.icon())
                .label(format!("{} ({count})", category.title()))
                .checked(is_selected)
                .accessibility_label(format!("Filter by {} ({count} items)", category.title()))
                .accessibility_id(format!("gallery.all-controls.category.{}", category.id()))
                .on_change(move |checked, _, _, cx| {
                    page_cat.update(cx, |this, cx| {
                        this.selected_category = if checked { Some(category) } else { None };
                        cx.notify();
                    });
                }),
            );
        }

        let summary_row = div()
            .id("all-controls-summary")
            .test_support()
            .w_full()
            .flex_row_dir(cx)
            .items_center()
            .justify_between()
            .gap(px(12.0))
            .child(
                div()
                    .flex_row_dir(cx)
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        InfoBadge::value(match_count as i32)
                            .id("all-controls-match-count")
                            .severity(InfoBadgeSeverity::Informational)
                            .accessibility_label(format!("{match_count} matching items"))
                            .accessibility_id("gallery.all-controls.match-count"),
                    )
                    .child(TextBlock::caption(format!(
                        "Showing {match_count} of {total_items} WinUI 3 catalog items (WebView2 excluded)"
                    ))),
            )
            .children(has_active_filter.then(|| {
                Button::new("all-controls-reset-filters")
                    .subtle()
                    .leading_icon(IconName::Dismiss)
                    .label("Reset filters")
                    .accessibility_label("Reset All Controls filters")
                    .accessibility_id("gallery.all-controls.reset")
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.reset_filters(window, cx);
                    }))
            }));

        let results_section = if filtered.is_empty() {
            Card::new()
                .w_full()
                .padding(px(28.0))
                .child(
                    StackPanel::vertical()
                        .spacing(px(10.0))
                        .child(
                            div()
                                .flex_row_dir(cx)
                                .items_center()
                                .gap(px(8.0))
                                .child(
                                    Icon::new(IconName::Search)
                                        .size(px(20.0))
                                        .color_spec(ColorRole::TextFillSecondary),
                                )
                                .child(TextBlock::subtitle("No matching controls")),
                        )
                        .child(
                            TextBlock::caption(
                                "Try clearing your search query or selecting a different category.",
                            )
                            .wrap(true),
                        )
                        .child(
                            Button::new("all-controls-empty-reset")
                                .accent()
                                .leading_icon(IconName::Refresh)
                                .label("Clear filters")
                                .accessibility_label("Clear All Controls filters")
                                .accessibility_id("gallery.all-controls.empty-reset")
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.reset_filters(window, cx);
                                })),
                        ),
                )
                .into_any_element()
        } else {
            let tiles = filtered.into_iter().map(|item| self.render_tile(item, cx));
            div()
                .w_full()
                .grid()
                .grid_cols(grid_cols)
                .gap(px(12.0))
                .children(tiles)
                .into_any_element()
        };

        StackPanel::vertical()
            .spacing(px(16.0))
            .w_full()
            .child(
                Card::new().w_full().padding(px(16.0)).child(
                    StackPanel::vertical()
                        .spacing(px(12.0))
                        .w_full()
                        .child(
                            div()
                                .w_full()
                                .flex_row_dir(cx)
                                .flex_wrap()
                                .items_center()
                                .justify_between()
                                .gap(px(12.0))
                                .child(div().flex_1().min_w(px(260.0)).child(filter_box))
                                .child(status_bar),
                        )
                        .child(category_chips),
                ),
            )
            .child(summary_row)
            .child(results_section)
    }
}
