//! The pages navigation samples host: ports of WinUI-Gallery
//! `SampleSupport/SamplePages/SamplePage1..6.xaml` and `SampleSettingsPage.xaml`.

use gpui::{
    AnyElement, App, Div, ElementId, Hsla, InteractiveElement, IntoElement, ParentElement, Styled,
    Window, div, px, rgb,
};
use gpui_winui::{
    ScrollBarVisibility, ScrollViewHandle, ScrollViewer, active_theme,
    paint::hsla,
    text::{TextSpec, TypeRamp},
    theme::keys,
};

/// XAML named colors (`Colors.*`) used by the sample pages.
mod colors {
    pub const DARK_GRAY: u32 = 0xA9A9A9;
    pub const LIGHT_GRAY: u32 = 0xD3D3D3;
    pub const GRAY: u32 = 0x808080;
    pub const DARK_SALMON: u32 = 0xE9967A;
    pub const DARK_RED: u32 = 0x8B0000;
    pub const LIGHT_CORAL: u32 = 0xF08080;
    pub const INDIAN_RED: u32 = 0xCD5C5C;
    pub const KHAKI: u32 = 0xF0E68C;
    pub const DARK_KHAKI: u32 = 0xBDB76B;
    pub const DARK_SEA_GREEN: u32 = 0x8FBC8F;
    pub const MEDIUM_SEA_GREEN: u32 = 0x3CB371;
    pub const DARK_OLIVE_GREEN: u32 = 0x556B2F;
    pub const MEDIUM_TURQUOISE: u32 = 0x48D1CC;
    pub const STEEL_BLUE: u32 = 0x4682B4;
    pub const SKY_BLUE: u32 = 0x87CEEB;
    pub const POWDER_BLUE: u32 = 0xB0E0E6;
}

/// `TileHeight` in the sample pages' resources.
const TILE_HEIGHT: f32 = 150.0;
const LOREM: &str = "Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla pariatur. Excepteur sint occaecat cupidatat non proident, sunt in culpa qui officia deserunt mollit anim id est laborum.";

fn named(color: u32) -> Hsla {
    rgb(color).into()
}

/// A `Grid` tile: `MinHeight="{StaticResource TileHeight}"` with a margin.
fn tile(color: u32, margin: f32) -> Div {
    div()
        .flex_1()
        .min_h(px(TILE_HEIGHT))
        .m(px(margin))
        .bg(named(color))
        .debug_selector(|| "sample-tile".into())
}

/// The text below the tiles.
fn paragraph() -> Div {
    div()
        .child(LOREM)
        .debug_selector(|| "sample-paragraph".into())
}

/// An `Ellipse` centered in its cell.
fn ellipse(color: u32, size: f32) -> Div {
    div()
        .flex_1()
        .flex()
        .items_center()
        .justify_center()
        .child(div().size(px(size)).rounded_full().bg(named(color)))
}

fn row() -> Div {
    div().flex().flex_row()
}

/// A `ScrollViewer` that keeps its position under `id`.
pub fn scroll_viewer(id: impl Into<ElementId>, window: &mut Window, cx: &mut App) -> ScrollViewer {
    let id = id.into();
    let scroll = window
        .use_keyed_state(id.clone(), cx, |_, _| ScrollViewHandle::new())
        .read(cx)
        .clone();
    ScrollViewer::new(id).track_scroll(&scroll)
}

/// A `ScrollViewer` with `HorizontalScrollBarVisibility="Auto"`, as tall as its content.
pub fn horizontal_viewer(
    id: impl Into<ElementId>,
    window: &mut Window,
    cx: &mut App,
) -> ScrollViewer {
    scroll_viewer(id, window, cx)
        .horizontal_scroll_bar_visibility(ScrollBarVisibility::Auto)
        .vertical_scroll_bar_visibility(ScrollBarVisibility::Disabled)
}

/// `SamplePage1`..`SamplePage6` (by `number`), each in its `ScrollViewer`.
pub fn sample_page(number: usize, id: ElementId, window: &mut Window, cx: &mut App) -> AnyElement {
    use colors::*;
    let theme = active_theme(cx).clone();
    let accent = hsla(theme.color(keys::SYSTEM_ACCENT_COLOR));
    let content = match number {
        1 => div()
            .flex()
            .flex_col()
            .child(
                row()
                    // `SourceElement`: MinWidth="250", spans rows 1 and 2.
                    .child(div().flex_none().min_w(px(250.0)).m(px(5.0)).bg(accent))
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .child(
                                row()
                                    .child(tile(DARK_GRAY, 6.0))
                                    .child(tile(LIGHT_GRAY, 6.0)),
                            )
                            .child(
                                row()
                                    .child(tile(LIGHT_GRAY, 6.0))
                                    .child(tile(DARK_GRAY, 6.0)),
                            ),
                    ),
            )
            .child(paragraph().mx(px(6.0)).my(px(12.0))),
        2 => {
            let title = TextSpec::ramp(&theme, TypeRamp::Title);
            row()
                .items_start()
                // `DestinationElement`: 150x200, Margin="12".
                .child(
                    div()
                        .flex_none()
                        .w(px(150.0))
                        .h(px(200.0))
                        .m(px(12.0))
                        .bg(accent),
                )
                .child(
                    div()
                        .flex_1()
                        // Lets the text wrap: a flex item is at least as wide as its text.
                        .min_w_0()
                        .whitespace_normal()
                        .min_h(px(200.0))
                        .debug_selector(|| "sample-text".into())
                        .m(px(12.0))
                        .child(
                            div()
                                .mb(px(12.0))
                                .font(title.font())
                                .text_size(title.size)
                                .line_height(title.line_height(window))
                                .child("Lorem ipsum dolor sit amet, consectetur adipiscing elit"),
                        )
                        .child(LOREM),
                )
        }
        3 => div()
            .flex()
            .flex_col()
            .child(
                row()
                    // Column 0 is `2*`, columns 1 and 2 are `*`.
                    .child(tile(LIGHT_GRAY, 5.0).flex_grow(2.0))
                    .child(
                        row()
                            .flex_1()
                            .flex_grow(2.0)
                            // The rows are `Auto`: `flex_1` would shrink the tiles to 0.
                            .child(
                                div()
                                    .flex_1()
                                    .flex()
                                    .flex_col()
                                    .child(tile(DARK_GRAY, 5.0).flex_none())
                                    .child(tile(GRAY, 5.0).flex_none()),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .flex()
                                    .flex_col()
                                    .child(tile(LIGHT_GRAY, 5.0).flex_none())
                                    .child(tile(DARK_GRAY, 5.0).flex_none()),
                            ),
                    ),
            )
            .child(paragraph().m(px(5.0))),
        4 => div()
            .flex()
            .flex_col()
            // Columns `2*`, `*`, `*`.
            .child(
                row()
                    .child(tile(DARK_SALMON, 5.0).flex_grow(2.0))
                    .child(tile(DARK_RED, 5.0))
                    .child(tile(LIGHT_CORAL, 5.0)),
            )
            // Columns `*`, `*`, `2*`.
            .child(
                row()
                    .child(tile(LIGHT_CORAL, 5.0))
                    .child(tile(DARK_RED, 5.0))
                    .child(tile(INDIAN_RED, 5.0).flex_grow(2.0)),
            )
            .child(paragraph().m(px(5.0))),
        5 => div()
            .flex()
            .flex_col()
            // Columns `1*`, `1*`, `4*`.
            .child(
                row()
                    .child(tile(KHAKI, 5.0))
                    .child(tile(DARK_KHAKI, 5.0))
                    .child(ellipse(DARK_SEA_GREEN, 150.0).flex_grow(4.0)),
            )
            .child(
                row()
                    .child(ellipse(MEDIUM_SEA_GREEN, 75.0).flex_grow(2.0))
                    .child(tile(DARK_OLIVE_GREEN, 5.0).flex_grow(4.0)),
            )
            .child(paragraph().m(px(5.0))),
        _ => div()
            .flex()
            .flex_col()
            .child(
                row()
                    .child(ellipse(MEDIUM_TURQUOISE, 20.0))
                    .child(ellipse(STEEL_BLUE, 50.0))
                    .child(tile(SKY_BLUE, 5.0).flex_grow(4.0)),
            )
            .child(
                row()
                    .child(ellipse(POWDER_BLUE, 50.0))
                    .child(ellipse(MEDIUM_TURQUOISE, 20.0))
                    .child(tile(STEEL_BLUE, 5.0).flex_grow(4.0)),
            )
            .child(paragraph().m(px(5.0))),
    };
    scroll_viewer(id, window, cx)
        .flex_1()
        .min_h_0()
        .child(content)
        .into_any_element()
}

/// `SampleSettingsPage`: a centered `TitleTextBlockStyle` text.
pub fn settings_page(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = active_theme(cx).clone();
    let title = TextSpec::ramp(&theme, TypeRamp::Title);
    div()
        .flex_1()
        .flex()
        .items_center()
        .justify_center()
        .font(title.font())
        .text_size(title.size)
        .line_height(title.line_height(window))
        .child("Sample Settings Page")
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use gpui::{Context, Render, TestAppContext, size};

    use super::*;

    struct Host(usize);

    impl Render for Host {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div().size_full().flex().flex_col().child(sample_page(
                self.0,
                "page".into(),
                window,
                cx,
            ))
        }
    }

    #[gpui::test]
    fn the_text_of_page_2_wraps(cx: &mut TestAppContext) {
        cx.update(gpui_winui::init);
        let (_, cx) = cx.add_window_view(|_, _| Host(2));
        cx.simulate_resize(size(px(600.0), px(400.0)));
        cx.run_until_parked();
        let text = cx.debug_bounds("sample-text").unwrap();
        assert!(text.right() <= px(600.0), "{text:?}");
    }

    #[gpui::test]
    fn the_paragraph_is_below_the_tiles(cx: &mut TestAppContext) {
        cx.update(gpui_winui::init);
        for number in [1, 3, 4, 5, 6] {
            let (_, cx) = cx.add_window_view(|_, _| Host(number));
            cx.simulate_resize(size(px(600.0), px(400.0)));
            cx.run_until_parked();
            // The last tile is in the last row.
            let tile = cx.debug_bounds("sample-tile").unwrap();
            let paragraph = cx.debug_bounds("sample-paragraph").unwrap();
            assert_eq!(tile.size.height, px(TILE_HEIGHT), "page {number}");
            assert!(paragraph.top() >= tile.bottom(), "page {number}");
        }
    }
}
