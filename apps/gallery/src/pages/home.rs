//! Port of WinUI-Gallery `Pages/HomePage.xaml` with `Controls/HomePage/HomePageHeader.xaml`:
//! the hero image header with the link tiles, and the Recent and Favorites samples.

use gpui::{
    AnyElement, App, Context, Hsla, IntoElement, ObjectFit, ParentElement, Render, Styled,
    StyledImage as _, Window, div, img, linear_color_stop, linear_gradient, px, rgb,
};
use gpui_winui::{
    FontIcon, Geometry, ScrollViewHandle, ScrollViewer, active_theme,
    icons::Glyph,
    paint::hsla,
    text::TypeRamp,
    theme::{Color, Thickness, keys},
};

use crate::{
    catalog::{self, GALLERY_ROOT, Item},
    settings,
    shell::open_item,
    ui::{
        horizontal_scroll_container, is_light, ramp_text, tile_grid, token_selector_bar,
        viewbox_path,
    },
};

/// `GitHubIconPath` in `App.xaml`.
pub const GITHUB_ICON_PATH: &str = "M48.854 0C21.839 0 0 22 0 49.217c0 21.756 13.993 40.172 33.405 46.69 2.427.49 3.316-1.059 3.316-2.362 0-1.141-.08-5.052-.08-9.127-13.59 2.934-16.42-5.867-16.42-5.867-2.184-5.704-5.42-7.17-5.42-7.17-4.448-3.015.324-3.015.324-3.015 4.934.326 7.523 5.052 7.523 5.052 4.367 7.496 11.404 5.378 14.235 4.074.404-3.178 1.699-5.378 3.074-6.6-10.839-1.141-22.243-5.378-22.243-24.283 0-5.378 1.94-9.778 5.014-13.2-.485-1.222-2.184-6.275.486-13.038 0 0 4.125-1.304 13.426 5.052a46.97 46.97 0 0 1 12.214-1.63c4.125 0 8.33.571 12.213 1.63 9.302-6.356 13.427-5.052 13.427-5.052 2.67 6.763.97 11.816.485 13.038 3.155 3.422 5.015 7.822 5.015 13.2 0 18.905-11.404 23.06-22.324 24.283 1.78 1.548 3.316 4.481 3.316 9.126 0 6.6-.08 11.897-.08 13.526 0 1.304.89 2.853 3.316 2.364 19.412-6.52 33.405-24.935 33.405-46.691C97.707 22 75.788 0 48.854 0z";

/// `AppTitleName`.
pub const APP_TITLE_NAME: &str = "WinUI Gallery";

/// `VersionHelper.WinAppSdkDetails` for the Windows App SDK of the vendored
/// WinUI-Gallery release.
pub const WIN_APP_SDK_DETAILS: &str = "Windows App SDK 2.5 (experimental)";

/// `HomePageHeader` height and `OpacityMaskView` gradient stops: opaque to 0.75,
/// transparent from 0.85.
const HEADER_HEIGHT: f32 = 400.0;
const MASK_OPAQUE_END: f32 = 0.75;
const MASK_TRANSPARENT_START: f32 = 0.85;
/// `ImageGrid` `Margin="0,-100,0,0"`.
const IMAGE_TOP: f32 = -100.0;

pub struct HomePage {
    filter: usize,
    scroll: ScrollViewHandle,
    tiles_scroll: ScrollViewHandle,
    recent_scroll: ScrollViewHandle,
}

impl HomePage {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            filter: 0,
            scroll: ScrollViewHandle::new(),
            tiles_scroll: ScrollViewHandle::new(),
            recent_scroll: ScrollViewHandle::new(),
        }
    }
}

/// Every catalog item with a ported page, ordered by title (`HomePage.Items`).
fn items() -> Vec<&'static Item> {
    let mut items: Vec<&'static Item> = catalog::groups()
        .iter()
        .flat_map(|group| &group.items)
        .filter(|item| crate::samples::page(&item.unique_id).is_some())
        .collect();
    items.sort_by(|a, b| a.title.cmp(&b.title));
    items
}

/// `GetValidItems`: the items for stored identifiers, in stored order.
fn valid_items(ids: &[String]) -> Vec<&'static Item> {
    let all = items();
    ids.iter()
        .filter_map(|id| all.iter().find(|item| &item.unique_id == id).copied())
        .collect()
}

/// The header background (`BackgroundGradient`) and hero image (`ImageOpacity`),
/// clipped to the `OpacityMaskView` and faded by its `OverlayRadialGradient`. GPUI
/// has no opacity masks, so the fade is drawn as one-pixel bands of decreasing opacity.
fn header_backdrop(light: bool) -> impl IntoElement {
    let image_opacity = if light { 0.9 } else { 0.8 };
    let layer = move || {
        let background = if light {
            linear_gradient(
                180.0,
                linear_color_stop(Hsla::from(rgb(0xCED8E4)), 0.0),
                linear_color_stop(Hsla::from(rgb(0xD5DBE3)), 1.0),
            )
        } else {
            Hsla::from(rgb(0x020B20)).into()
        };
        div()
            .absolute()
            .left_0()
            .right_0()
            .h(px(HEADER_HEIGHT - IMAGE_TOP))
            .bg(background)
            .child(
                img(std::path::Path::new(GALLERY_ROOT).join("Assets/GalleryHeaderImage.png"))
                    .size_full()
                    .object_fit(ObjectFit::Cover)
                    .opacity(image_opacity),
            )
    };
    let opaque_end = HEADER_HEIGHT * MASK_OPAQUE_END;
    let fade_end = HEADER_HEIGHT * MASK_TRANSPARENT_START;
    let mut root = div()
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .h(px(HEADER_HEIGHT));
    // The opaque part.
    root = root.child(
        div()
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .h(px(opaque_end))
            .overflow_hidden()
            .child(layer().top(px(IMAGE_TOP))),
    );
    // The fade, one band per pixel.
    let mut y = opaque_end;
    while y < fade_end {
        let alpha = 1.0 - (y + 0.5 - opaque_end) / (fade_end - opaque_end);
        root = root.child(
            div()
                .absolute()
                .top(px(y))
                .left_0()
                .right_0()
                .h(px(1.0))
                .overflow_hidden()
                .opacity(alpha)
                .child(layer().top(px(IMAGE_TOP - y))),
        );
        y += 1.0;
    }
    root
}

fn image_source(path: &str, height: f32) -> AnyElement {
    img(std::path::Path::new(GALLERY_ROOT).join(path))
        .h(px(height))
        .object_fit(ObjectFit::Contain)
        .into_any_element()
}

impl HomePage {
    fn header(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = active_theme(cx).clone();
        let light = is_light(&theme);
        // `ForegroundBrush`: Black in Light, White otherwise.
        let foreground: Hsla = if light {
            rgb(0x000000).into()
        } else {
            rgb(0xFFFFFF).into()
        };
        let primary = theme.color(keys::TEXT_FILL_COLOR_PRIMARY_BRUSH);
        let store = if light {
            "Assets/HomeHeaderTiles/Header-Store.light.png"
        } else {
            "Assets/HomeHeaderTiles/Header-Store.dark.png"
        };
        let tile = |id,
                    title,
                    description,
                    link,
                    source: AnyElement,
                    window: &mut Window,
                    cx: &mut App| {
            crate::ui::home_tile(id, title, description, link, source, window, cx)
                .into_any_element()
        };
        let tiles = div()
            .flex()
            .flex_row()
            .gap(px(12.0))
            .child(tile(
                "tile-getting-started",
                "Getting started",
                "Get started with WinUI and explore detailed documentation.",
                "https://aka.ms/winui-getstarted",
                image_source("Assets/HomeHeaderTiles/Header-WinUI.png", 36.0),
                window,
                cx,
            ))
            .child(tile(
                "tile-design",
                "Design",
                "Guidelines and toolkits for creating stunning WinUI experiences.",
                "https://learn.microsoft.com/windows/apps/design/",
                image_source("Assets/HomeHeaderTiles/Header-WindowsDesign.png", 36.0),
                window,
                cx,
            ))
            .child(tile(
                "tile-github",
                "WinUI on GitHub",
                "Explore the WinUI source code and repository.",
                "https://github.com/microsoft/microsoft-ui-xaml",
                Geometry::parse(GITHUB_ICON_PATH)
                    .map(|geometry| viewbox_path(geometry, 36.0, primary).into_any_element())
                    .unwrap_or_else(|| div().into_any_element()),
                window,
                cx,
            ))
            .child(tile(
                "tile-toolkit",
                "Community Toolkit",
                "A collection of helper functions, controls, and app services.",
                "https://apps.microsoft.com/store/detail/windows-community-toolkit-sample-app/9NBLGGH4TLCQ",
                image_source("Assets/HomeHeaderTiles/Header-Toolkit.png", 36.0),
                window,
                cx,
            ))
            .child(tile(
                "tile-samples",
                "Code samples",
                "Find samples that demonstrate specific tasks, features, and APIs.",
                "https://learn.microsoft.com/windows/apps/get-started/samples",
                div()
                    .mt(px(8.0))
                    .child(FontIcon::new(Glyph::new('\u{E943}')).font_size(24.0).foreground(primary))
                    .into_any_element(),
                window,
                cx,
            ))
            .child(tile(
                "tile-partner-center",
                "Partner Center",
                "Upload your app to the Store.",
                "https://developer.microsoft.com/windows/",
                image_source(store, 36.0),
                window,
                cx,
            ));
        let body_line =
            gpui_winui::text::TextSpec::ramp(&theme, TypeRamp::Body).line_height(window);
        let subtitle = div()
            .text_size(px(18.0))
            .line_height(px((18.0f32 * 1.33).round()))
            .text_color(foreground)
            .child(WIN_APP_SDK_DETAILS);
        div()
            .relative()
            .w_full()
            .min_h(px(HEADER_HEIGHT))
            .child(header_backdrop(light))
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    // StackPanel Margin="36,48,0,0".
                    .child(
                        div()
                            .ml(px(36.0))
                            .mt(px(48.0))
                            .flex()
                            .flex_col()
                            .child(subtitle)
                            .child(
                                ramp_text(TypeRamp::TitleLarge, APP_TITLE_NAME, window, cx)
                                    .text_color(foreground),
                            ),
                    )
                    // Row 1: the empty `__ClickableAreaTextBlock`, one Body line tall.
                    .child(ramp_text(TypeRamp::Body, "", window, cx).h(body_line))
                    // HorizontalScrollContainer Grid.Row="2" Margin="0,56,0,0".
                    .child(div().mt(px(56.0)).child(horizontal_scroll_container(
                        "headerTiles",
                        &self.tiles_scroll,
                        tiles,
                        window,
                        cx,
                    ))),
            )
    }

    fn heading(text: &'static str, window: &mut Window, cx: &App) -> gpui::Div {
        // FontSize="16" with BodyStrongTextBlockStyle.
        ramp_text(TypeRamp::BodyStrong, text, window, cx)
            .text_size(px(16.0))
            .line_height(px(22.0))
    }

    fn recent(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let recent = valid_items(&settings::get(cx).recently_visited);
        let mut added: Vec<&'static Item> = items()
            .into_iter()
            .filter(|item| item.is_new || item.is_updated)
            .collect();
        added.dedup_by(|a, b| a.unique_id == b.unique_id);
        let mut panel = div().flex().flex_col().gap(px(12.0));
        if !recent.is_empty() {
            let count = recent.len();
            // SingleRowGridViewItemStyle: Margin="0,0,12,0".
            let row = tile_grid(
                "RecentlyVisitedGridView",
                recent,
                Thickness::default(),
                Thickness::new(0.0, 0.0, 12.0, 0.0),
                |item, window, cx| open_item()(item, window, cx),
            )
            .maximum_columns(count)
            .accessibility_label("Recently visited samples")
            .flex_none()
            .w(px(count as f32 * 312.0));
            panel = panel
                .child(Self::heading("Recently visited", window, cx))
                // Margin="-36,0,-36,12".
                .child(
                    div()
                        .mx(px(-36.0))
                        .mb(px(12.0))
                        .child(horizontal_scroll_container(
                            "RecentlyVisitedContainer",
                            &self.recent_scroll,
                            row,
                            window,
                            cx,
                        )),
                );
        }
        panel
            .child(Self::heading("Recently added or updated", window, cx).mt(px(12.0)))
            .child(
                tile_grid(
                    "RecentlyAddedAndUpdatedGridView",
                    added,
                    Thickness::default(),
                    Thickness::new(0.0, 0.0, 12.0, 12.0),
                    |item, window, cx| open_item()(item, window, cx),
                )
                .accessibility_label("Recently added and updated Samples"),
            )
    }

    fn favorites(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let favorites = valid_items(&settings::get(cx).favorites);
        if favorites.is_empty() {
            let theme = active_theme(cx).clone();
            let secondary: Color = theme.color(keys::TEXT_FILL_COLOR_SECONDARY_BRUSH);
            // FavoriteSamplesFallbackMessage: Margin="24,36".
            return div()
                .mx(px(24.0))
                .my(px(36.0))
                .flex()
                .flex_col()
                .items_center()
                .child(image_source("Assets/ControlImages/RatingControl.png", 36.0))
                .child(ramp_text(TypeRamp::BodyStrong, "No favorites yet", window, cx).my(px(8.0)))
                .child(
                    ramp_text(
                        TypeRamp::Body,
                        "Favorite samples by clicking the star icon on the sample page.",
                        window,
                        cx,
                    )
                    .text_center()
                    .text_color(hsla(secondary)),
                )
                .into_any_element();
        }
        tile_grid(
            "FavoriteSamplesGridView",
            favorites,
            Thickness::default(),
            Thickness::new(0.0, 0.0, 12.0, 12.0),
            |item, window, cx| open_item()(item, window, cx),
        )
        .accessibility_label("Favorite Samples")
        .into_any_element()
    }
}

impl Render for HomePage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        // `Icon="Favorite"`: WinUI 3 draws the Favorite symbol as the outline star (U+E734).
        let filter = token_selector_bar(
            "FilterBar",
            &[
                (Glyph::new('\u{E121}'), "Recent"),
                (Glyph::new('\u{E734}'), "Favorites"),
            ],
            self.filter,
            move |index, _, cx| {
                entity.update(cx, |page, cx| {
                    page.filter = index;
                    cx.notify();
                })
            },
            window,
            cx,
        );
        let body = if self.filter == 0 {
            self.recent(window, cx).into_any_element()
        } else {
            self.favorites(window, cx)
        };
        let header = self.header(window, cx).into_any_element();
        ScrollViewer::new("homeScroller")
            .track_scroll(&self.scroll)
            .size_full()
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_col()
                    .child(header)
                    // FilterBar: Margin="36,24,0,16" HorizontalAlignment="Center".
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .justify_center()
                            .pl(px(36.0))
                            .mt(px(24.0))
                            .mb(px(16.0))
                            .child(filter),
                    )
                    // SwitchPresenter Margin="36,0,36,36".
                    .child(div().mx(px(36.0)).mb(px(36.0)).child(body)),
            )
    }
}

/// `MainWindow.Navigate` for an `ItemPage`: marks the item visited.
pub fn visit(item: &Item, cx: &mut App) {
    settings::visit(&item.unique_id, cx);
}
