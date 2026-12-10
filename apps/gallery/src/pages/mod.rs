//! Ports of the WinUI-Gallery pages that list control tiles: `Pages/AllControlsPage.xaml`
//! and `Pages/SectionPage.xaml`.

pub mod home;
pub mod search;
pub mod settings;

use std::rc::Rc;

use gpui::{App, IntoElement, ParentElement, SharedString, Styled, Window, div, px};
use gpui_winui::{
    active_theme,
    text::{TextSpec, TypeRamp},
    theme::Thickness,
};

use crate::{
    catalog::{self, Group, Item},
    ui::tile_grid,
};

/// Opens an item page.
pub type OpenItem = Rc<dyn Fn(&'static Item, &mut Window, &mut App)>;

/// `ControlsName` in `App.xaml`.
const CONTROLS_NAME: &str = "All";

fn title(
    text: impl Into<SharedString>,
    margin: Thickness,
    window: &mut Window,
    cx: &App,
) -> impl IntoElement {
    let spec = TextSpec::ramp(active_theme(cx), TypeRamp::Title);
    div()
        .ml(px(margin.left))
        .mt(px(margin.top))
        .mr(px(margin.right))
        .mb(px(margin.bottom))
        .font(spec.font())
        .text_size(spec.size)
        .line_height(spec.line_height(window))
        .child(text.into())
}

/// Every item outside the special sections, ordered by title (`AllControlsPage.OnNavigatedTo`).
pub fn all_items() -> Vec<&'static Item> {
    let mut items: Vec<&'static Item> = catalog::groups()
        .iter()
        .filter(|group| !group.is_special_section)
        .flat_map(|group| &group.items)
        .filter(|item| crate::samples::page(&item.unique_id).is_some())
        .collect();
    items.sort_by(|a, b| a.title.cmp(&b.title));
    items
}

/// `AllControlsPage`: the "All" title and every control tile.
pub fn all_controls(open: OpenItem, window: &mut Window, cx: &mut App) -> impl IntoElement {
    div()
        .size_full()
        .flex()
        .flex_col()
        // smallHeaderText: Margin="36,24,16,0", TitleTextBlockStyle.
        .child(title(
            CONTROLS_NAME,
            Thickness::new(36.0, 24.0, 16.0, 0.0),
            window,
            cx,
        ))
        // itemGridView: Padding="24,16,24,36", IndentedGridViewItemStyle (Margin="12,0,0,12").
        .child(
            div().flex_1().min_h_0().child(
                tile_grid(
                    "all-controls",
                    all_items(),
                    Thickness::new(24.0, 16.0, 24.0, 36.0),
                    Thickness::new(12.0, 0.0, 0.0, 12.0),
                    move |item, window, cx| open(item, window, cx),
                )
                .size_full(),
            ),
        )
}

/// `SectionPage`: a group's title and its control tiles.
pub fn section(
    group: &'static Group,
    open: OpenItem,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let items: Vec<&'static Item> = group
        .items
        .iter()
        .filter(|item| crate::samples::page(&item.unique_id).is_some())
        .collect();
    div()
        .size_full()
        .flex()
        .flex_col()
        // TitleTxt: Margin="36,24,16,24", TitleTextBlockStyle.
        .child(title(
            group.title.clone(),
            Thickness::new(36.0, 24.0, 16.0, 24.0),
            window,
            cx,
        ))
        // itemGridView: Padding="36,0,36,0", GridViewItemStyle (Margin="0,0,12,12").
        .child(
            div().flex_1().min_h_0().child(
                tile_grid(
                    "section-items",
                    items,
                    Thickness::new(36.0, 0.0, 36.0, 0.0),
                    Thickness::new(0.0, 0.0, 12.0, 12.0),
                    move |item, window, cx| open(item, window, cx),
                )
                .size_full(),
            ),
        )
}
