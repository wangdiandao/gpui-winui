//! Port of WinUI-Gallery `Samples/Iconography/IconographyPage.xaml`: the icon
//! catalog as 96×96 tiles (`IconTemplate`) in a `UniformGridLayout` with 8 px
//! spacing, inside a `GalleryTileGridStyle` card.

use gpui::{
    AnyView, App, AppContext, Context, InteractiveElement, IntoElement, ParentElement, Render,
    Styled, Window, div, px,
};
use gpui_winui::{
    FontIcon, ItemsRepeater, Layout, UniformGridLayout, active_theme,
    common::presenter::chrome_layer,
    icons::catalog,
    paint::{BackgroundSizing, Chrome, hsla},
    text::{TextSpec, TypeRamp},
    theme::{CornerRadius, Thickness, keys},
};

use crate::resources;

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| IconographyPage).into()
}

struct IconographyPage;

impl Render for IconographyPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = active_theme(cx).clone();
        let caption = TextSpec::ramp(&theme, TypeRamp::Caption);
        let caption_height = caption.line_height(window);
        let secondary = hsla(theme.color(keys::TEXT_FILL_COLOR_SECONDARY_BRUSH));
        let radius = theme.corner_radius(keys::CONTROL_CORNER_RADIUS);
        let overlay = theme.corner_radius(keys::OVERLAY_CORNER_RADIUS).top_left;
        let tile = Chrome {
            background: theme.brush(keys::CARD_BACKGROUND_FILL_COLOR_DEFAULT_BRUSH),
            background_sizing: BackgroundSizing::InnerBorderEdge,
            border_brush: theme.brush(keys::CARD_STROKE_COLOR_DEFAULT_BRUSH),
            border_thickness: Thickness::uniform(1.0),
            corner_radius: radius,
        };
        // `IconsItemsView`; an ItemsRepeater with its layout builds only the tiles in view.
        let icons = catalog();
        let tiles = ItemsRepeater::new("IconsItemsView", icons.len(), move |index, _, _| {
            let icon = &icons[index];
            div()
                .id(icon.name)
                .relative()
                .w(px(96.0))
                .h(px(96.0))
                .flex()
                .flex_col()
                .items_center()
                .child(chrome_layer(tile.clone()))
                // Viewbox 28×28 with Margin="0,0,0,16", centered in the tile.
                .child(
                    div()
                        .flex_1()
                        .flex()
                        .items_center()
                        .justify_center()
                        .pb(px(16.0))
                        .child(FontIcon::new(icon.glyph).font_size(28.0)),
                )
                // CaptionTextBlockStyle name, Margin="8,0,8,8", bottom-aligned, trimmed.
                .child(
                    div()
                        .absolute()
                        .left(px(8.0))
                        .right(px(8.0))
                        .bottom(px(8.0))
                        .h(caption_height)
                        .overflow_hidden()
                        .text_center()
                        .font(caption.font())
                        .text_size(caption.size)
                        .line_height(caption_height)
                        .text_color(secondary)
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .child(icon.name),
                )
                .into_any_element()
        })
        .layout(Layout::UniformGrid(UniformGridLayout {
            min_item_width: 96.0,
            min_item_height: 96.0,
            min_column_spacing: 8.0,
            min_row_spacing: 8.0,
            ..Default::default()
        }));
        div().pt(px(16.0 + 8.0)).child(
            div()
                .relative()
                .text_color(hsla(theme.color(keys::TEXT_FILL_COLOR_PRIMARY_BRUSH)))
                .p(px(1.0))
                .child(chrome_layer(Chrome {
                    background: resources::gallery_background(&theme),
                    background_sizing: BackgroundSizing::InnerBorderEdge,
                    border_brush: resources::gallery_border(&theme),
                    border_thickness: Thickness::uniform(1.0),
                    corner_radius: CornerRadius::uniform(overlay),
                }))
                .child(div().p(px(16.0)).child(tiles)),
        )
    }
}
