//! Port of WinUI-Gallery `Samples/Color/ColorPage.xaml`: the brush reference with a
//! `SelectorBar` that navigates a frame between the color sections
//! (`Controls/DesignGuidance/ColorSections/*Section.xaml`), built from
//! `ColorPageExample` cards and `ColorTile` grids (`Controls/DesignGuidance`).
//!
//! The sections are read from the vendored XAML, so every tile shows the names,
//! explanations, and brushes of the upstream page; only the example inside each
//! `ColorPageExample` is ported by hand.

use std::{path::Path, sync::OnceLock};

use gpui::{
    AnyElement, AnyView, App, AppContext, Context, ElementId, InteractiveElement, IntoElement,
    ParentElement, Render, Role, StatefulInteractiveElement, Styled, Window, div, px, relative,
};
use gpui_winui::{
    Button, Image, InfoBar, InfoBarSeverity, ScrollBar, ScrollViewHandle, SelectorBar,
    SelectorBarItem, Slider, SystemBackdrop, SystemBackdropElement, ToggleSwitch, active_theme,
    common::{pointer::retained_focus, presenter::chrome_layer},
    paint::{BackgroundSizing, Chrome, hsla},
    text::{TextSpec, TypeRamp},
    theme::{Brush, Color, CornerRadius, ResourceKey, Theme, Thickness, keys},
};

use crate::{
    catalog::GALLERY_ROOT,
    copy_button::CopyButton,
    page_frame::{NavigationTransition, PageFrame, SlideEffect},
    resources,
    sample_theme::app_themed,
    ui::focusable,
};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| ColorPage {
        selected: 0,
        frame: PageFrame::entering(NavigationTransition::Slide(SlideEffect::FromLeft)),
        scroll: ScrollViewHandle::new(),
    })
    .into()
}

struct ColorPage {
    /// `PageSelector.SelectedItem` (selected in `PageSelector_Loaded`).
    selected: usize,
    /// `NavigationFrame`.
    frame: PageFrame<usize>,
    /// Handle of the stand-alone `ScrollBar` in "Neutral Strong".
    scroll: ScrollViewHandle,
}

/// `ColorSectionSpacing` (`App.xaml`).
const COLOR_SECTION_SPACING: f32 = 4.0;

macro_rules! section {
    ($file:literal) => {
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../third_party/WinUI-Gallery/WinUIGallery/Controls/DesignGuidance/ColorSections/",
            $file
        ))
    };
}

/// The `SelectorBarItem`s and the section page each one navigates to.
const SECTIONS: [(&str, &str); 6] = [
    ("Text", section!("TextSection.xaml")),
    ("Fill", section!("FillSection.xaml")),
    ("Stroke", section!("StrokeSection.xaml")),
    ("Background", section!("BackgroundSection.xaml")),
    ("Signal", section!("SignalSection.xaml")),
    ("High Contrast", section!("HighContrastSection.xaml")),
];

/// A brush or color written in the section XAML.
#[derive(Clone, Debug, PartialEq)]
enum Value {
    /// `{ThemeResource Key}`.
    Resource(ResourceKey),
    /// `{ThemeResource GalleryBackgroundBrush}`.
    GalleryBackground,
    /// `#RRGGBB` or a named color.
    Literal(Brush),
}

impl Value {
    fn parse(text: &str) -> Option<Self> {
        let text = text.trim();
        if let Some(name) = text
            .strip_prefix("{ThemeResource ")
            .and_then(|rest| rest.strip_suffix('}'))
        {
            return match name.trim() {
                "GalleryBackgroundBrush" => Some(Self::GalleryBackground),
                name => ResourceKey::from_name(name).map(Self::Resource),
            };
        }
        if let Some(hex) = text.strip_prefix('#') {
            let rgb = u32::from_str_radix(hex, 16).ok()?;
            return Some(Self::Literal(Brush::Solid(Color {
                a: 0xFF,
                r: (rgb >> 16) as u8,
                g: (rgb >> 8) as u8,
                b: rgb as u8,
            })));
        }
        // A bare resource name such as `TextFillColorPrimary` (XAML converts it).
        if let Some(key) = ResourceKey::from_name(text) {
            return Some(Self::Resource(key));
        }
        Some(Self::Literal(resources::named(text)))
    }

    fn brush(&self, theme: &Theme) -> Brush {
        match self {
            Self::Resource(key) => theme.brush(*key),
            Self::GalleryBackground => resources::gallery_background(theme),
            Self::Literal(brush) => brush.clone(),
        }
    }

    fn color(&self, theme: &Theme) -> Color {
        self.brush(theme).representative_color()
    }
}

/// A `ColorTile`.
#[derive(Debug)]
struct Tile {
    name: String,
    explanation: String,
    brush_name: String,
    background: Option<Value>,
    foreground: Option<Value>,
    row: usize,
    column: usize,
    show_separator: bool,
    backdrop: Option<SystemBackdrop>,
    /// The `See SystemBackdrop and SystemBackdropElement` comment.
    comment: bool,
}

/// One child of a section's `StackPanel`.
#[derive(Debug)]
enum Block {
    /// A `ColorPageExample`.
    Example {
        title: String,
        description: String,
        background: Option<Value>,
        foreground: Option<Value>,
    },
    /// A `GalleryTileGridStyle` grid of tiles.
    Tiles {
        columns: usize,
        rows: usize,
        tiles: Vec<Tile>,
    },
    /// A `TextBlock` (High Contrast section).
    Text {
        text: String,
        subtitle: bool,
        margin_top: f32,
    },
}

struct Section {
    /// `StackPanel.Margin` top.
    margin_top: f32,
    blocks: Vec<Block>,
}

fn attribute(node: roxmltree::Node, name: &str) -> Option<String> {
    node.attributes()
        .find(|attribute| attribute.name() == name)
        .map(|attribute| attribute.value().to_owned())
}

fn margin_top(node: roxmltree::Node) -> f32 {
    attribute(node, "Margin")
        .and_then(|margin| Thickness::parse(&margin))
        .map_or(0.0, |margin| margin.top)
}

fn tile(node: roxmltree::Node) -> Tile {
    let number = |name: &str| {
        attribute(node, name)
            .and_then(|value| value.parse().ok())
            .unwrap_or(0)
    };
    Tile {
        name: attribute(node, "ColorName").unwrap_or_default(),
        explanation: attribute(node, "ColorExplanation").unwrap_or_default(),
        brush_name: attribute(node, "ColorBrushName").unwrap_or_default(),
        background: attribute(node, "Background").and_then(|value| Value::parse(&value)),
        foreground: attribute(node, "Foreground").and_then(|value| Value::parse(&value)),
        row: number("Grid.Row"),
        column: number("Grid.Column"),
        // `ShowSeparatorProperty` defaults to true.
        show_separator: attribute(node, "ShowSeparator").is_none_or(|value| value == "True"),
        backdrop: attribute(node, "Backdrop").and_then(|kind| match kind.as_str() {
            "Acrylic" => Some(SystemBackdrop::DesktopAcrylic),
            "Mica" => Some(SystemBackdrop::Mica),
            "MicaAlt" => Some(SystemBackdrop::MicaAlt),
            _ => None,
        }),
        comment: node
            .children()
            .any(|child| child.tag_name().name() == "ColorTile.Comment"),
    }
}

fn blocks(parent: roxmltree::Node, blocks: &mut Vec<Block>) {
    for node in parent.children().filter(roxmltree::Node::is_element) {
        match node.tag_name().name() {
            "SampleThemeListener" => self::blocks(node, blocks),
            "ColorPageExample" => blocks.push(Block::Example {
                title: attribute(node, "Title").unwrap_or_default(),
                description: attribute(node, "Description").unwrap_or_default(),
                background: attribute(node, "Background").and_then(|value| Value::parse(&value)),
                foreground: attribute(node, "Foreground").and_then(|value| Value::parse(&value)),
            }),
            "TextBlock" => blocks.push(Block::Text {
                text: attribute(node, "Text").unwrap_or_default(),
                subtitle: attribute(node, "Style").is_some_and(|style| style.contains("Subtitle")),
                margin_top: margin_top(node),
            }),
            "Grid" => {
                let count = |definitions: &str| {
                    node.descendants()
                        .filter(|child| child.tag_name().name() == definitions)
                        .count()
                };
                blocks.push(Block::Tiles {
                    columns: count("ColumnDefinition").max(1),
                    rows: count("RowDefinition").max(1),
                    tiles: node
                        .children()
                        .filter(|child| child.tag_name().name() == "ColorTile")
                        .map(tile)
                        .collect(),
                });
            }
            _ => {}
        }
    }
}

fn parse_section(xaml: &str) -> Section {
    let Ok(document) = roxmltree::Document::parse(xaml) else {
        return Section {
            margin_top: 0.0,
            blocks: Vec::new(),
        };
    };
    let panel = document
        .descendants()
        .find(|node| node.tag_name().name() == "StackPanel");
    let mut parsed = Vec::new();
    if let Some(panel) = panel {
        blocks(panel, &mut parsed);
    }
    Section {
        margin_top: panel.map_or(0.0, margin_top),
        blocks: parsed,
    }
}

fn sections() -> &'static [Section] {
    static SECTIONS_PARSED: OnceLock<Vec<Section>> = OnceLock::new();
    SECTIONS_PARSED.get_or_init(|| {
        SECTIONS
            .iter()
            .map(|(_, xaml)| parse_section(xaml))
            .collect()
    })
}

fn text(spec: &TextSpec, window: &Window) -> gpui::Div {
    div()
        .font(spec.font())
        .text_size(spec.size)
        .line_height(spec.line_height(window))
}

fn chrome(background: Brush, border: Brush, thickness: f32, radius: CornerRadius) -> Chrome {
    Chrome {
        background,
        background_sizing: BackgroundSizing::InnerBorderEdge,
        border_brush: border,
        border_thickness: Thickness::uniform(thickness),
        corner_radius: radius,
    }
}

fn clear() -> Brush {
    Brush::Solid(Color::TRANSPARENT)
}

/// A `Width`×`Height` grid with a background, `CardStrokeColorDefaultBrush` border,
/// and corner radius, as most examples use.
fn surface(
    theme: &Theme,
    width: f32,
    height: f32,
    background: Brush,
    radius: ResourceKey,
) -> gpui::Div {
    div()
        .relative()
        .w(px(width))
        .h(px(height))
        .child(chrome_layer(chrome(
            background,
            theme.brush(keys::CARD_STROKE_COLOR_DEFAULT_BRUSH),
            1.0,
            theme.corner_radius(radius),
        )))
}

/// The 90 px layer on the right of the "Layer" examples (`BorderThickness="1,0,0,0"`).
fn layer(theme: &Theme, key: ResourceKey) -> gpui::Div {
    div()
        .absolute()
        .top_0()
        .bottom_0()
        .right_0()
        .w(px(90.0))
        .child(chrome_layer(Chrome {
            background: theme.brush(key),
            background_sizing: BackgroundSizing::InnerBorderEdge,
            border_brush: theme.brush(keys::CARD_STROKE_COLOR_DEFAULT_BRUSH),
            border_thickness: Thickness::new(1.0, 0.0, 0.0, 0.0),
            corner_radius: CornerRadius::default(),
        }))
}

/// `SystemBackdropElement CornerRadius="8"` filling its parent.
fn backdrop(kind: SystemBackdrop) -> impl IntoElement {
    SystemBackdropElement::new(kind)
        .corner_radius(CornerRadius::uniform(8.0))
        .absolute()
        .inset_0()
}

/// A stand-alone `TabViewItem` (`Width="150" Height="30" Margin="8"`, `Header="Text"`,
/// a `ControlStrokeColorSecondaryBrush` border), unselected, with its close button.
fn tab_view_item(theme: &Theme, window: &Window) -> impl IntoElement {
    let padding = theme.thickness(keys::TAB_VIEW_ITEM_HEADER_PADDING_WITH_CLOSE_BUTTON);
    let font = TextSpec::control(theme)
        .with_size(theme.double(keys::TAB_VIEW_ITEM_HEADER_FONT_SIZE) as f32);
    let close_size = theme.double(keys::TAB_VIEW_ITEM_HEADER_CLOSE_BUTTON_SIZE) as f32;
    let close_font = TextSpec::symbol(
        theme,
        theme.double(keys::TAB_VIEW_ITEM_HEADER_CLOSE_FONT_SIZE) as f32,
    );
    let radius = theme.corner_radius(keys::OVERLAY_CORNER_RADIUS);
    div()
        .relative()
        .m(px(8.0))
        .w(px(150.0))
        .h(px(30.0))
        .flex()
        .items_center()
        .pl(px(padding.left))
        .pr(px(padding.right))
        .child(chrome_layer(chrome(
            theme.brush(keys::TAB_VIEW_ITEM_HEADER_BACKGROUND),
            theme.brush(keys::CONTROL_STROKE_COLOR_SECONDARY_BRUSH),
            1.0,
            CornerRadius::new(radius.top_left, radius.top_right, 0.0, 0.0),
        )))
        .child(
            text(&font, window)
                .flex_1()
                .text_color(hsla(theme.color(keys::TAB_VIEW_ITEM_HEADER_FOREGROUND)))
                .child("Text"),
        )
        .child(
            text(&close_font, window)
                .flex_none()
                .size(px(close_size))
                .flex()
                .items_center()
                .justify_center()
                .text_color(hsla(
                    theme.color(keys::TAB_VIEW_ITEM_HEADER_CLOSE_BUTTON_FOREGROUND),
                ))
                .child("\u{E711}"),
        )
}

impl ColorPage {
    /// The `ExampleContent` of the `ColorPageExample` titled `title`.
    fn example(&self, title: &str, theme: &Theme, window: &Window) -> Option<AnyElement> {
        let big = |color: Option<ResourceKey>| {
            // `FontSize="42" FontWeight="SemiBold"`.
            let spec = TextSpec::ramp(theme, TypeRamp::Body)
                .with_size(42.0)
                .with_weight(600.0);
            let mut aa = text(&spec, window).line_height(relative(1.33)).child("Aa");
            if let Some(key) = color {
                aa = aa.text_color(hsla(theme.color(key)));
            }
            aa.into_any_element()
        };
        let element = match title {
            "Text" => big(None),
            "Accent Text" => big(Some(keys::ACCENT_TEXT_FILL_COLOR_PRIMARY_BRUSH)),
            "Text On Accent" => big(Some(keys::TEXT_ON_ACCENT_FILL_COLOR_PRIMARY_BRUSH)),
            "Control Fill" | "Control Elevation (gradient strokes)" | "Control Stroke" => {
                Button::new(gpui::SharedString::from(format!("color-button-{title}")))
                    .content("Text")
                    .into_any_element()
            }
            "Accent Fill" => Button::new("color-accent-button")
                .accent()
                .content("Text")
                .into_any_element(),
            "Control Alt Fill" => ToggleSwitch::new("color-toggle-fill")
                .on_content("")
                .off_content("")
                .into_any_element(),
            "Control Strong Stroke" => div()
                .min_w(px(40.0))
                .max_w(px(40.0))
                .child(
                    ToggleSwitch::new("color-toggle-stroke")
                        .on_content("")
                        .off_content(""),
                )
                .into_any_element(),
            "Neutral Solid" => div()
                .min_w(px(240.0))
                .child(Slider::new("color-slider").range(0.0, 100.0).value(40.0))
                .into_any_element(),
            "Neutral Strong" => div()
                .w(px(200.0))
                .h(px(20.0))
                .child(ScrollBar::horizontal("color-scroll-bar", &self.scroll))
                .into_any_element(),
            "Subtle Fill" => div()
                .flex()
                .flex_col()
                .child(div().p(px(8.0)).child("Rest"))
                .child(
                    div()
                        .relative()
                        .min_w(px(120.0))
                        .p(px(12.0))
                        .child(chrome_layer(chrome(
                            theme.brush(keys::SUBTLE_FILL_COLOR_SECONDARY_BRUSH),
                            clear(),
                            0.0,
                            theme.corner_radius(keys::CONTROL_CORNER_RADIUS),
                        )))
                        .child("Hover"),
                )
                .into_any_element(),
            "Control On Image Fill" => div()
                .relative()
                .rounded(px(theme
                    .corner_radius(keys::CONTROL_CORNER_RADIUS)
                    .top_left))
                .overflow_hidden()
                .child(
                    Image::new(Path::new(GALLERY_ROOT).join("Assets/SampleMedia/valley.jpg"))
                        .max_h(px(150.0)),
                )
                .child(
                    div()
                        .absolute()
                        .top(px(8.0))
                        .right(px(8.0))
                        .size(px(20.0))
                        .child(chrome_layer(chrome(
                            theme.brush(keys::CONTROL_ON_IMAGE_FILL_COLOR_DEFAULT_BRUSH),
                            theme.brush(keys::CONTROL_STRONG_STROKE_COLOR_DEFAULT_BRUSH),
                            1.0,
                            theme.corner_radius(keys::CONTROL_CORNER_RADIUS),
                        ))),
                )
                .into_any_element(),
            "Card Stroke" => div()
                .relative()
                .w(px(60.0))
                .h(px(48.0))
                // `BorderBrush` without a `BorderThickness`: no border.
                .child(chrome_layer(chrome(
                    theme.brush(keys::CARD_BACKGROUND_FILL_COLOR_DEFAULT_BRUSH),
                    clear(),
                    0.0,
                    theme.corner_radius(keys::CONTROL_CORNER_RADIUS),
                )))
                .into_any_element(),
            "Surface Stroke" | "Divider Stroke" => {
                let mut grid = div()
                    .relative()
                    .w(px(120.0))
                    .h(px(40.0))
                    .flex()
                    .justify_center()
                    .child(chrome_layer(chrome(
                        theme.brush(keys::ACRYLIC_BACKGROUND_FILL_COLOR_BASE_BRUSH),
                        theme.brush(keys::SURFACE_STROKE_COLOR_DEFAULT_BRUSH),
                        1.0,
                        theme.corner_radius(keys::OVERLAY_CORNER_RADIUS),
                    )));
                if title == "Divider Stroke" {
                    grid = grid.child(
                        div()
                            .w(px(1.0))
                            .h_full()
                            .bg(hsla(theme.color(keys::DIVIDER_STROKE_COLOR_DEFAULT_BRUSH))),
                    );
                }
                grid.into_any_element()
            }
            "Focus Stroke" => div()
                .relative()
                .p(px(2.0))
                .child(chrome_layer(chrome(
                    clear(),
                    theme.brush(keys::FOCUS_STROKE_COLOR_OUTER_BRUSH),
                    2.0,
                    CornerRadius::uniform(10.0),
                )))
                .child(
                    div()
                        .relative()
                        .p(px(2.0))
                        .child(chrome_layer(chrome(
                            clear(),
                            theme.brush(keys::FOCUS_STROKE_COLOR_INNER_BRUSH),
                            2.0,
                            CornerRadius::uniform(9.0),
                        )))
                        .child(
                            div()
                                .relative()
                                .w(px(120.0))
                                .h(px(40.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(chrome_layer(chrome(
                                    clear(),
                                    theme.brush(keys::SURFACE_STROKE_COLOR_DEFAULT_BRUSH),
                                    1.0,
                                    theme.corner_radius(keys::OVERLAY_CORNER_RADIUS),
                                )))
                                .child("Text"),
                        ),
                )
                .into_any_element(),
            "Card Background" => surface(
                theme,
                60.0,
                30.0,
                theme.brush(keys::CARD_BACKGROUND_FILL_COLOR_DEFAULT_BRUSH),
                keys::CONTROL_CORNER_RADIUS,
            )
            .into_any_element(),
            "Smoke Background" => surface(
                theme,
                120.0,
                40.0,
                theme.brush(keys::CARD_BACKGROUND_FILL_COLOR_DEFAULT_BRUSH),
                keys::OVERLAY_CORNER_RADIUS,
            )
            .into_any_element(),
            "Layer" => surface(
                theme,
                120.0,
                40.0,
                theme.brush(keys::ACRYLIC_BACKGROUND_FILL_COLOR_BASE_BRUSH),
                keys::OVERLAY_CORNER_RADIUS,
            )
            .child(layer(theme, keys::LAYER_FILL_COLOR_DEFAULT_BRUSH))
            .into_any_element(),
            "Layer on Acrylic" => surface(theme, 120.0, 40.0, clear(), keys::OVERLAY_CORNER_RADIUS)
                .child(backdrop(SystemBackdrop::DesktopAcrylic))
                .child(layer(
                    theme,
                    keys::LAYER_ON_ACRYLIC_FILL_COLOR_DEFAULT_BRUSH,
                ))
                .into_any_element(),
            "Layer on Mica Base Alt" => div()
                .relative()
                .child(backdrop(SystemBackdrop::MicaAlt))
                .child(tab_view_item(theme, window))
                .into_any_element(),
            "Solid Background" => surface(
                theme,
                120.0,
                40.0,
                resources::gallery_background(theme),
                keys::CONTROL_CORNER_RADIUS,
            )
            .into_any_element(),
            "Mica Background" => surface(
                theme,
                120.0,
                40.0,
                theme.brush(keys::ACRYLIC_BACKGROUND_FILL_COLOR_BASE_BRUSH),
                keys::OVERLAY_CORNER_RADIUS,
            )
            .child(backdrop(SystemBackdrop::Mica))
            .into_any_element(),
            "Acrylic Background" => surface(
                theme,
                120.0,
                40.0,
                theme.brush(keys::ACRYLIC_BACKGROUND_FILL_COLOR_BASE_BRUSH),
                keys::OVERLAY_CORNER_RADIUS,
            )
            .into_any_element(),
            "Accent Acrylic Background" => surface(
                theme,
                120.0,
                40.0,
                theme.brush(keys::ACCENT_ACRYLIC_BACKGROUND_FILL_COLOR_BASE_BRUSH),
                keys::OVERLAY_CORNER_RADIUS,
            )
            .into_any_element(),
            "System" => InfoBar::new("color-info-bar")
                .title("Title")
                .message("This is body text. Windows 11 is faster and more intuitive.")
                .severity(InfoBarSeverity::Error)
                .closable(false)
                .open(true)
                .into_any_element(),
            _ => return None,
        };
        Some(element)
    }

    /// A `ColorPageExample`.
    fn color_page_example(
        &self,
        title: &str,
        description: &str,
        background: Option<&Value>,
        foreground: Option<&Value>,
        theme: &Theme,
        window: &Window,
    ) -> impl IntoElement {
        let subtitle = TextSpec::ramp(theme, TypeRamp::Subtitle);
        let caption = TextSpec::ramp(theme, TypeRamp::Caption);
        let foreground = foreground.map_or_else(
            || theme.color(keys::TEXT_FILL_COLOR_PRIMARY_BRUSH),
            |value| value.color(theme),
        );
        // The UserControl's Background defaults to `GalleryBackgroundBrush`.
        let background = background.map_or_else(
            || resources::gallery_background(theme),
            |value| value.brush(theme),
        );
        div()
            .relative()
            .mt(px(36.0))
            .mb(px(8.0))
            .p(px(12.0 + 1.0))
            .flex()
            .flex_col()
            .gap(px(4.0))
            .child(chrome_layer(chrome(
                background,
                resources::gallery_border(theme),
                1.0,
                theme.corner_radius(keys::OVERLAY_CORNER_RADIUS),
            )))
            .child(
                text(&subtitle, window)
                    .text_color(hsla(foreground))
                    .child(title.to_owned()),
            )
            .child(
                text(&caption, window)
                    .text_color(hsla(foreground))
                    .opacity(0.8)
                    .child(description.to_owned()),
            )
            .child(
                div()
                    .mt(px(8.0))
                    .text_color(hsla(theme.color(keys::TEXT_FILL_COLOR_PRIMARY_BRUSH)))
                    .flex()
                    .justify_center()
                    .children(self.example(title, theme, window)),
            )
    }
}

/// A `ColorTile`, clipped at the corners of its `GalleryTileGridStyle` grid.
fn color_tile(
    tile: &Tile,
    radius: CornerRadius,
    id: (usize, usize),
    theme: &Theme,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let strong = TextSpec::ramp(theme, TypeRamp::BodyStrong);
    let caption = TextSpec::ramp(theme, TypeRamp::Caption);
    let foreground = tile.foreground.as_ref().map_or_else(
        || theme.color(keys::TEXT_FILL_COLOR_PRIMARY_BRUSH),
        |value| value.color(theme),
    );
    let background = tile
        .background
        .as_ref()
        .map_or_else(clear, |value| value.brush(theme));
    let hyperlink = theme.color(keys::HYPERLINK_FOREGROUND);
    let comment = tile.comment.then(|| {
        // `TextBlock Style="{StaticResource CaptionTextBlockStyle}"` with two
        // `Hyperlink`s that navigate to the backdrop pages.
        let mut link = |label: &'static str, target: &'static str| {
            let id =
                ElementId::from(("color-tile-link", id.0 * 100 + id.1 + target.len() * 10_000));
            let focus = retained_focus((id.clone(), "focus"), window, cx);
            let link = div()
                .id(id)
                .relative()
                .cursor_pointer()
                .text_color(hsla(hyperlink))
                .child(label)
                .on_click(move |_, window, cx| crate::shell::navigate(target, window, cx));
            let radius = CornerRadius::default();
            focusable(link, &focus, Role::Link, label, radius, window, cx)
        };
        let backdrop = link("SystemBackdrop", "SystemBackdrops");
        let backdrop_element = link("SystemBackdropElement", "SystemBackdropElement");
        text(&caption, window)
            .flex()
            .flex_wrap()
            .child("See\u{a0}")
            .child(backdrop)
            .child("\u{a0}and\u{a0}")
            .child(backdrop_element)
    });
    let content = div()
        .relative()
        .flex_1()
        .min_w_0()
        .p(px(12.0))
        .flex()
        .flex_col()
        .gap(px(6.0))
        .text_color(hsla(foreground))
        .child(chrome_layer(chrome(background, clear(), 0.0, radius)))
        .child(
            div()
                .flex()
                .items_start()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(6.0 - 4.0))
                        .child(text(&strong, window).child(tile.name.clone()))
                        .child(
                            text(&caption, window)
                                .opacity(0.8)
                                .child(tile.explanation.clone()),
                        ),
                )
                .child(
                    CopyButton::new(
                        ("color-tile-copy", id.0 * 100 + id.1),
                        tile.brush_name.clone(),
                    )
                    .accessibility_label("Copy brush name")
                    .tooltip("Copy brush name")
                    .transparent()
                    .foreground(foreground),
                ),
        )
        // `RowDefinition Height="*" MinHeight="30"`.
        .child(div().flex_1().min_h(px(30.0)))
        .child(text(&caption, window).child(tile.brush_name.clone()))
        .children(comment);
    let mut root = div().relative().flex_1().min_w_0().flex();
    if let Some(kind) = tile.backdrop {
        root = root.child(
            SystemBackdropElement::new(kind)
                .corner_radius(radius)
                .absolute()
                .inset_0(),
        );
    }
    root = root.child(content);
    if tile.show_separator {
        root = root.child(
            div()
                .flex_none()
                .w(px(1.0))
                .bg(hsla(theme.color(keys::CARD_STROKE_COLOR_DEFAULT_BRUSH))),
        );
    }
    root
}

fn tile_grid(
    columns: usize,
    rows: usize,
    tiles: &[Tile],
    block: usize,
    theme: &Theme,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let overlay = theme.corner_radius(keys::OVERLAY_CORNER_RADIUS).top_left;
    // The grid clips its children to its rounded inner border edge.
    let inner = (overlay - 1.0).max(0.0);
    let mut grid = div()
        .relative()
        .p(px(1.0))
        .flex()
        .flex_col()
        .child(chrome_layer(chrome(
            resources::gallery_background(theme),
            resources::gallery_border(theme),
            1.0,
            CornerRadius::uniform(overlay),
        )));
    for row in 0..rows {
        let mut cells: Vec<Option<&Tile>> = vec![None; columns];
        for tile in tiles.iter().filter(|tile| tile.row.min(rows - 1) == row) {
            cells[tile.column.min(columns - 1)] = Some(tile);
        }
        let mut line = div().flex().flex_row().items_stretch();
        for (column, cell) in cells.into_iter().enumerate() {
            let radius = CornerRadius::new(
                if row == 0 && column == 0 { inner } else { 0.0 },
                if row == 0 && column == columns - 1 {
                    inner
                } else {
                    0.0
                },
                if row == rows - 1 && column == columns - 1 {
                    inner
                } else {
                    0.0
                },
                if row == rows - 1 && column == 0 {
                    inner
                } else {
                    0.0
                },
            );
            line = line.child(match cell {
                Some(tile) => color_tile(
                    tile,
                    radius,
                    (block, row * columns + column),
                    theme,
                    window,
                    cx,
                )
                .into_any_element(),
                None => div().flex_1().min_w_0().into_any_element(),
            });
        }
        grid = grid.child(line);
    }
    grid
}

impl Render for ColorPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = active_theme(cx).clone();
        let body = TextSpec::ramp(&theme, TypeRamp::Body);
        let subtitle = TextSpec::ramp(&theme, TypeRamp::Subtitle);
        let frame = self
            .frame
            .render(&self.selected, div(), window, cx, |selected, window, cx| {
                let section = &sections()[*selected];

                let mut frame = div()
                    .mt(px(section.margin_top))
                    .flex()
                    .flex_col()
                    .gap(px(COLOR_SECTION_SPACING));
                for (index, block) in section.blocks.iter().enumerate() {
                    frame = match block {
                        Block::Example {
                            title,
                            description,
                            background,
                            foreground,
                        } => frame.child(self.color_page_example(
                            title,
                            description,
                            background.as_ref(),
                            foreground.as_ref(),
                            &theme,
                            window,
                        )),
                        Block::Tiles {
                            columns,
                            rows,
                            tiles,
                        } => frame
                            .child(tile_grid(*columns, *rows, tiles, index, &theme, window, cx)),
                        Block::Text {
                            text: content,
                            subtitle: is_subtitle,
                            margin_top,
                        } => frame.child(
                            text(if *is_subtitle { &subtitle } else { &body }, window)
                                .mt(px(*margin_top))
                                .child(content.clone()),
                        ),
                    };
                }
                frame.into_any_element()
            });

        let entity = cx.entity();
        let mono = TextSpec::new("Consolas", f32::from(body.size), 400.0);
        div()
            .flex()
            .flex_col()
            .child(text(&body, window).child(
                "The brushes below are part of WinUI 3 and you can reference them in your app. For example:",
            ))
            // `SampleCodePresenter`, `VerticalContentAlignment="Center"`, `MinHeight="30"`.
            .child(
                text(&mono, window)
                    .mt(px(16.0))
                    .min_h(px(30.0))
                    .flex()
                    .items_center()
                    .child("<TextBlock Text=\"...\" Foreground=\"{ThemeResource TextFillColorPrimaryBrush}\" />"),
            )
            .child(
                div().ml(px(-12.0)).child(app_themed(
                    SelectorBar::new("PageSelector")
                        .items(SECTIONS.iter().map(|(name, _)| SelectorBarItem::new(*name)))
                        .selected_index(Some(self.selected))
                        .on_selection_changed(move |index, _, cx| {
                            entity.update(cx, |page, cx| {
                                let transition = NavigationTransition::slide(page.selected, index);
                                page.frame.navigate(page.selected, transition, false, cx);
                                page.selected = index;
                                cx.notify();
                            })
                        }),
                    window,
                    cx,
                )),
            )
            .child(div().pb(px(36.0)).child(frame))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sections_read_every_tile_from_the_xaml() {
        let tiles: usize = sections()
            .iter()
            .flat_map(|section| &section.blocks)
            .map(|block| match block {
                Block::Tiles { tiles, .. } => tiles.len(),
                _ => 0,
            })
            .sum();
        // Text 12, Fill 28, Stroke 21, Background 24, Signal 13, High Contrast 32.
        assert_eq!(tiles, 130);
        for section in sections() {
            for block in &section.blocks {
                if let Block::Tiles { tiles, .. } = block {
                    for tile in tiles {
                        assert!(
                            tile.background.is_some() || tile.backdrop.is_some(),
                            "{}",
                            tile.name
                        );
                        assert!(
                            !matches!(
                                tile.foreground,
                                Some(Value::Literal(Brush::Solid(Color { a: 0, .. })))
                            ),
                            "{}",
                            tile.name
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn every_example_has_content() {
        let titles: Vec<&str> = sections()
            .iter()
            .flat_map(|section| &section.blocks)
            .filter_map(|block| match block {
                Block::Example { title, .. } => Some(title.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(titles.len(), 27);
        let known = [
            "Text",
            "Accent Text",
            "Text On Accent",
            "Control Fill",
            "Control Alt Fill",
            "Neutral Solid",
            "Neutral Strong",
            "Subtle Fill",
            "Control On Image Fill",
            "Accent Fill",
            "Card Stroke",
            "Control Elevation (gradient strokes)",
            "Control Stroke",
            "Control Strong Stroke",
            "Surface Stroke",
            "Divider Stroke",
            "Focus Stroke",
            "Card Background",
            "Smoke Background",
            "Layer",
            "Layer on Acrylic",
            "Layer on Mica Base Alt",
            "Solid Background",
            "Mica Background",
            "Acrylic Background",
            "Accent Acrylic Background",
            "System",
        ];
        for title in titles {
            assert!(known.contains(&title), "{title}");
        }
    }
}
