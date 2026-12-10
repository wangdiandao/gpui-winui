//! Gallery-wide pieces: the control tile (`Styles/ItemTemplates.xaml`
//! `ControlItemTemplate`) and the tile grid used by the All controls, Section, and
//! Search results pages.

use gpui::{
    AnyElement, App, IntoElement, ParentElement, SharedString, Styled, Window, canvas, div, img,
    px,
};
use gpui_winui::{
    GridView, SelectionMode,
    active_theme,
    paint::{BackgroundSizing, Chrome, hsla},
    text::{TextSpec, TypeRamp},
    theme::{CornerRadius, Thickness, keys},
};

use crate::catalog::Item;

/// Paints `chrome` behind the element's content.
pub fn chrome_layer(chrome: Chrome) -> impl IntoElement {
    canvas(|bounds, _, _| bounds, move |bounds, _, window, _| chrome.paint(bounds, window))
        .absolute()
        .inset_0()
        .size_full()
}

/// `ControlItemTemplate`: a 300 x 96 card with the control image, title, and subtitle.
pub fn control_tile(item: &Item, window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = active_theme(cx).clone();
    let strong = TextSpec::ramp(&theme, TypeRamp::BodyStrong);
    let caption = TextSpec::ramp(&theme, TypeRamp::Caption);
    let overlay = theme.corner_radius(keys::OVERLAY_CORNER_RADIUS);
    // Grid: Width="300" Height="96" Padding="8" ColumnSpacing="16", ControlFillColorDefaultBrush,
    // CardStrokeColorDefaultBrush BorderThickness="1", OverlayCornerRadius.
    div()
        .relative()
        .w(px(300.0))
        .h(px(96.0))
        .p(px(8.0 + 1.0))
        .flex()
        .flex_row()
        .items_start()
        .child(chrome_layer(Chrome {
            background: theme.brush(keys::CONTROL_FILL_COLOR_DEFAULT_BRUSH),
            background_sizing: BackgroundSizing::InnerBorderEdge,
            border_brush: theme.brush(keys::CARD_STROKE_COLOR_DEFAULT_BRUSH),
            border_thickness: Thickness::uniform(1.0),
            corner_radius: overlay,
        }))
        // Image: Width="32" Margin="8,12,16,0" VerticalAlignment="Top" Stretch="Uniform".
        .child(
            div()
                .flex_none()
                .ml(px(8.0))
                .mt(px(12.0))
                .mr(px(16.0))
                .w(px(32.0))
                .children(item.image_file().map(|path| img(path).w(px(32.0)).h(px(32.0)))),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                // titleText: Margin="0,12,0,0", BodyStrongTextBlockStyle, NoWrap.
                .child(
                    div()
                        .mt(px(12.0))
                        .font(strong.font())
                        .text_size(strong.size)
                        .line_height(strong.line_height(window))
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .child(SharedString::from(item.title.clone())),
                )
                // subtitleText: CaptionTextBlockStyle, TextFillColorSecondaryBrush, WordEllipsis.
                .child(
                    div()
                        .font(caption.font())
                        .text_size(caption.size)
                        .line_height(caption.line_height(window))
                        .text_color(hsla(theme.color(keys::TEXT_FILL_COLOR_SECONDARY_BRUSH)))
                        .overflow_hidden()
                        .max_h(caption.line_height(window) * 2.0)
                        .text_ellipsis()
                        .child(SharedString::from(item.subtitle.clone())),
                ),
        )
        .into_any_element()
}

/// The tile `GridView` of `ItemsPageBase` pages, with the given padding and
/// `GridViewItem` margin (`GridViewItemStyle` / `IndentedGridViewItemStyle`).
pub fn tile_grid(
    id: &'static str,
    items: Vec<&'static Item>,
    padding: Thickness,
    item_margin: Thickness,
    on_click: impl Fn(&'static Item, &mut Window, &mut App) + 'static,
) -> gpui_winui::ListViewBase {
    let template_items = items.clone();
    GridView::new(id, items.len(), move |index, window, cx| {
        control_tile(template_items[index], window, cx)
    })
    .selection_mode(SelectionMode::None)
    .item_click_enabled(true)
    .on_item_click(move |index, window, cx| on_click(items[index], window, cx))
    .item_margin(item_margin)
    .padding(padding)
    .accessibility_label("Items In Group")
}

/// `GridViewItemCornerRadius` overridden to 8 in the tile grids.
pub const TILE_ITEM_CORNER_RADIUS: CornerRadius = CornerRadius::new(8.0, 8.0, 8.0, 8.0);
