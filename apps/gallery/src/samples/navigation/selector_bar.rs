//! Port of WinUI-Gallery `Samples/SelectorBar/SelectorBarPage.xaml`, with the
//! `SampleSupport/SamplePages/SamplePage1`–`5` pages its frame navigates to.

use gpui::{
    AnyElement, AnyView, App, AppContext, Context, Hsla, InteractiveElement, IntoElement,
    ParentElement, Render, ScrollHandle, StatefulInteractiveElement, Styled, Window, div, px, rgb,
};
use gpui_winui::{
    SelectorBar, SelectorBarItem, active_theme,
    icons::Glyph,
    paint::hsla,
    text::{TextSpec, TypeRamp},
    theme::{CornerRadius, keys},
};

use crate::{
    control_example::ControlExample,
    page_frame::{NavigationTransition, PageFrame, SlideEffect},
    sample_definition,
};

/// `Symbol.Clock`, `Symbol.Share`, and `Symbol.Favorite` (`SymbolIcon`).
const CLOCK: Glyph = Glyph::new('\u{E121}');
const SHARE: Glyph = Glyph::new('\u{E72D}');
const FAVORITE: Glyph = Glyph::new('\u{E734}');

const LOREM: &str = "Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla pariatur. Excepteur sint occaecat cupidatat non proident, sunt in culpa qui officia deserunt mollit anim id est laborum.";

/// `TileHeight` of the sample pages.
const TILE_HEIGHT: f32 = 150.0;

/// XAML named colors used by the samples.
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
    pub const PINK: u32 = 0xFFC0CB;
    pub const PLUM: u32 = 0xDDA0DD;
    pub const POWDER_BLUE: u32 = 0xB0E0E6;
}

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| SelectorBarPage {
        selected1: None,
        selected2: 0,
        frame: PageFrame::entering(NavigationTransition::Slide(SlideEffect::FromLeft)),
        selected3: 0,
        colors_scroll: ScrollHandle::new(),
    })
    .into()
}

struct SelectorBarPage {
    selected1: Option<usize>,
    selected2: usize,
    /// `ContentFrame`.
    frame: PageFrame<usize>,
    selected3: usize,
    colors_scroll: ScrollHandle,
}

/// A star-sized grid column: `weight*`.
fn star(mut element: gpui::Div, weight: f32) -> gpui::Div {
    let style = element.style();
    style.flex_grow = Some(weight);
    style.flex_shrink = Some(1.0);
    style.flex_basis = Some(px(0.0).into());
    element
}

fn tile(color: impl Into<Hsla>, margin: f32) -> gpui::Div {
    star(div(), 1.0)
        .min_h(px(TILE_HEIGHT))
        .m(px(margin))
        .bg(color.into())
}

fn text(window: &Window, cx: &App) -> gpui::Div {
    let body = TextSpec::ramp(active_theme(cx), TypeRamp::Body);
    div()
        .font(body.font())
        .text_size(body.size)
        .line_height(body.line_height(window))
        .whitespace_normal()
        .child(LOREM)
}

fn ellipse(color: u32, size: f32) -> gpui::Div {
    div().size(px(size)).rounded(px(size / 2.0)).bg(rgb(color))
}

/// `SamplePage1` … `SamplePage5`.
fn sample_page(index: usize, window: &Window, cx: &App) -> AnyElement {
    use colors::*;
    let accent = hsla(active_theme(cx).color(keys::SYSTEM_ACCENT_COLOR));
    match index {
        0 => div()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .flex_row()
                    .child(div().min_w(px(250.0)).m(px(5.0)).bg(accent))
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .flex()
                                    .child(tile(rgb(DARK_GRAY), 6.0))
                                    .child(tile(rgb(LIGHT_GRAY), 6.0)),
                            )
                            .child(
                                div()
                                    .flex()
                                    .child(tile(rgb(LIGHT_GRAY), 6.0))
                                    .child(tile(rgb(DARK_GRAY), 6.0)),
                            ),
                    ),
            )
            .child(text(window, cx).mx(px(6.0)).my(px(12.0)))
            .into_any_element(),
        1 => {
            let title = TextSpec::ramp(active_theme(cx), TypeRamp::Title);
            div()
                .flex()
                .flex_row()
                .items_start()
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
                        .min_w_0()
                        .min_h(px(200.0))
                        .m(px(12.0))
                        .child(
                            div()
                                .mb(px(12.0))
                                .font(title.font())
                                .text_size(title.size)
                                .line_height(title.line_height(window))
                                .whitespace_normal()
                                .child("Lorem ipsum dolor sit amet, consectetur adipiscing elit"),
                        )
                        .child(text(window, cx)),
                )
                .into_any_element()
        }
        // The tiles' rows are `Auto`: as flexible items their height would be 0.
        2 => div()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .flex_row()
                    .child(star(tile(rgb(LIGHT_GRAY), 5.0), 2.0))
                    .child(
                        star(div(), 1.0)
                            .flex()
                            .flex_col()
                            .child(tile(rgb(DARK_GRAY), 5.0).flex_none())
                            .child(tile(rgb(GRAY), 5.0).flex_none()),
                    )
                    .child(
                        star(div(), 1.0)
                            .flex()
                            .flex_col()
                            .child(tile(rgb(LIGHT_GRAY), 5.0).flex_none())
                            .child(tile(rgb(DARK_GRAY), 5.0).flex_none()),
                    ),
            )
            .child(text(window, cx).m(px(5.0)))
            .into_any_element(),
        3 => div()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .flex_row()
                    .child(star(tile(rgb(DARK_SALMON), 5.0), 2.0))
                    .child(tile(rgb(DARK_RED), 5.0))
                    .child(tile(rgb(LIGHT_CORAL), 5.0)),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .child(tile(rgb(LIGHT_CORAL), 5.0))
                    .child(tile(rgb(DARK_RED), 5.0))
                    .child(star(tile(rgb(INDIAN_RED), 5.0), 2.0)),
            )
            .child(text(window, cx).m(px(5.0)))
            .into_any_element(),
        _ => div()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .child(tile(rgb(KHAKI), 5.0))
                    .child(tile(rgb(DARK_KHAKI), 5.0))
                    .child(
                        star(div(), 4.0)
                            .flex()
                            .justify_center()
                            .child(ellipse(DARK_SEA_GREEN, 150.0)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .child(
                        star(div(), 2.0)
                            .flex()
                            .justify_center()
                            .child(ellipse(MEDIUM_SEA_GREEN, 75.0)),
                    )
                    .child(star(tile(rgb(DARK_OLIVE_GREEN), 5.0), 4.0)),
            )
            .child(text(window, cx).m(px(5.0)))
            .into_any_element(),
    }
}

impl Render for SelectorBarPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let set = |apply: fn(&mut SelectorBarPage, usize, &App)| {
            let entity = entity.clone();
            move |index: usize, _: &mut Window, cx: &mut App| {
                entity.update(cx, |page, cx| {
                    apply(page, index, cx);
                    cx.notify();
                })
            }
        };

        let example1 = SelectorBar::new("SelectorBar1")
            .item(SelectorBarItem::new("Recent").icon(CLOCK))
            .item(SelectorBarItem::new("Shared").icon(SHARE))
            .item(SelectorBarItem::new("Favorites").icon(FAVORITE))
            .selected_index(self.selected1)
            .on_selection_changed(set(|page, index, _| page.selected1 = Some(index)));

        let example2 = div()
            .flex()
            .flex_col()
            .w_full()
            .child(
                SelectorBar::new("SelectorBar2")
                    .items((1..=5).map(|i| SelectorBarItem::new(format!("Page{i}"))))
                    .selected_index(Some(self.selected2))
                    .on_selection_changed(set(|page, index, cx| {
                        // `SelectorBar2_SelectionChanged`.
                        let transition = NavigationTransition::slide(page.selected2, index);
                        page.frame.navigate(page.selected2, transition, false, cx);
                        page.selected2 = index;
                    })),
            )
            .child(div().w_full().overflow_hidden().child(self.frame.render(
                &self.selected2,
                div().w_full(),
                window,
                cx,
                |index, window, cx| sample_page(*index, window, cx),
            )));

        // ItemsView3 with ColorsTemplate: 112x82 ItemContainers, Margin="4".
        let (color, count) = match self.selected3 {
            0 => (colors::PINK, 5),
            1 => (colors::PLUM, 7),
            _ => (colors::POWDER_BLUE, 4),
        };
        let radius: CornerRadius = active_theme(cx).corner_radius(keys::CONTROL_CORNER_RADIUS);
        let example3 = div()
            .flex()
            .flex_col()
            .w_full()
            .child(
                SelectorBar::new("SelectorBar3")
                    .item(SelectorBarItem::new("Pink"))
                    .item(SelectorBarItem::new("Plum"))
                    .item(SelectorBarItem::new("PowderBlue"))
                    .selected_index(Some(self.selected3))
                    .on_selection_changed(set(|page, index, _| page.selected3 = index)),
            )
            .child(
                div()
                    .id("ItemsView3")
                    .w_full()
                    .overflow_x_scroll()
                    .restrict_scroll_to_axis()
                    .track_scroll(&self.colors_scroll)
                    .child(div().flex().flex_row().children((0..count).map(|_| {
                        div()
                            .flex_none()
                            .w(px(112.0))
                            .h(px(82.0))
                            .m(px(4.0))
                            .rounded(px(radius.top_left))
                            .bg(rgb(color))
                    }))),
            );

        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "Example1",
                    sample_definition!("SelectorBar/BasicSelectorbar.txt"),
                )
                .example(example1)
                .source(include_str!("selector_bar.rs")),
            )
            .child(
                ControlExample::new(
                    "Example2",
                    sample_definition!("SelectorBar/SelectorbarFrameSlideTransitions.txt"),
                )
                .example(example2),
            )
            .child(
                ControlExample::new(
                    "Example3",
                    sample_definition!("SelectorBar/SelectorbarDisplayingDifferentCollections.txt"),
                )
                .example(example3),
            )
    }
}
