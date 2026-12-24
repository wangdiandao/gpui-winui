//! Gallery-wide pieces: the control tile (`Styles/ItemTemplates.xaml`
//! `ControlItemTemplate`), the tile grid used by the All controls, Section, Search
//! results, and Home pages, `Controls/HorizontalScrollContainer`, the Home page
//! `Tile`, the token `SelectorBar` style (`Styles/SelectorBar.xaml`), and the
//! Community Toolkit `SettingsCard` used by the Settings page.

use gpui::{
    AnyElement, App, ClickEvent, ElementId, FocusHandle, InteractiveElement, IntoElement,
    KeyDownEvent, ParentElement, Role, SharedString, StatefulInteractiveElement, Styled, Window,
    canvas, div, img, point, prelude::FluentBuilder as _, px,
};
use gpui_base::TestSupportExt as _;
pub use gpui_winui::common::presenter::chrome_layer;
use gpui_winui::{
    FontIcon, Geometry, GeometryPaint, GridView, ScrollBarVisibility, ScrollMode, ScrollViewHandle,
    ScrollViewer, SelectionMode, active_theme,
    common::{
        pointer::{keyboard_focused, pointer_state, retained_focus, track_pointer},
        presenter::chrome_layer_with_focus,
    },
    icons::Glyph,
    paint::{BackgroundSizing, Chrome, hsla},
    text::{TextSpec, TypeRamp},
    theme::{Brush, Color, CornerRadius, Theme, Thickness, keys},
    visual_state::CommonState,
};

use crate::catalog::Item;

/// A text element in a type ramp style.
pub fn ramp_text(
    ramp: TypeRamp,
    text: impl Into<SharedString>,
    window: &mut Window,
    cx: &App,
) -> gpui::Div {
    let spec = TextSpec::ramp(active_theme(cx), ramp);
    div()
        .font(spec.font())
        .text_size(spec.size)
        .line_height(spec.line_height(window))
        .child(text.into())
}

/// `FocusVisualMargin` of the `Button` and `HyperlinkButton` styles.
const FOCUS_VISUAL_MARGIN: Thickness = Thickness::uniform(-3.0);

/// Gives a clickable element what its XAML control has besides the template: a tab stop
/// that Enter and Space click, a focus visual, and an accessible role and name.
pub fn focusable<E: StatefulInteractiveElement + ParentElement + IntoElement>(
    element: E,
    focus: &FocusHandle,
    role: Role,
    label: impl Into<SharedString>,
    corner_radius: CornerRadius,
    window: &Window,
    cx: &App,
) -> E {
    element
        .track_focus(&focus.clone().tab_index(0).tab_stop(true))
        .role(role)
        .aria_label(label)
        .when(keyboard_focused(focus, window), |element| {
            element.child(chrome_layer_with_focus(
                Chrome {
                    background: Brush::Solid(Color::TRANSPARENT),
                    background_sizing: BackgroundSizing::InnerBorderEdge,
                    border_brush: Brush::Solid(Color::TRANSPARENT),
                    border_thickness: Thickness::default(),
                    corner_radius,
                },
                Some(FOCUS_VISUAL_MARGIN),
                active_theme(cx),
            ))
        })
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
                .children(
                    item.image_file()
                        .map(|path| img(path).w(px(32.0)).h(px(32.0))),
                ),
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
    id: impl Into<ElementId>,
    items: Vec<&'static Item>,
    padding: Thickness,
    item_margin: Thickness,
    on_click: impl Fn(&'static Item, &mut Window, &mut App) + 'static,
) -> gpui_winui::ListViewBase {
    let template_items = items.clone();
    let labels = items.clone();
    GridView::new(id, items.len(), move |index, window, cx| {
        control_tile(template_items[index], window, cx)
    })
    .item_label(move |index| SharedString::from(labels[index].title.clone()))
    .selection_mode(SelectionMode::None)
    .item_click_enabled(true)
    .on_item_click(move |index, window, cx| on_click(items[index], window, cx))
    .item_margin(item_margin)
    .padding(padding)
    .accessibility_label("Items In Group")
}

/// `GridViewItemCornerRadius` overridden to 8 in the tile grids.
pub const TILE_ITEM_CORNER_RADIUS: CornerRadius = CornerRadius::new(8.0, 8.0, 8.0, 8.0);

/// Resource keys of one state group: normal, pointer over, pressed, disabled.
struct States([gpui_winui::theme::ResourceKey; 4]);

impl States {
    fn get(&self, state: CommonState) -> gpui_winui::theme::ResourceKey {
        match state {
            CommonState::Normal => self.0[0],
            CommonState::PointerOver => self.0[1],
            CommonState::Pressed => self.0[2],
            CommonState::Disabled => self.0[3],
        }
    }
}

/// `ScrollButtonStyle` of `HorizontalScrollContainer`: a 16 x 38 button with a
/// `FlipView` arrow glyph.
fn scroll_button(
    id: ElementId,
    glyph: Glyph,
    label: &'static str,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let theme = active_theme(cx).clone();
    let pointer = pointer_state(named(&id, "pointer"), window, cx);
    let state = pointer.read(cx).common_state(false);
    let background = States([
        keys::FLIP_VIEW_NEXT_PREVIOUS_BUTTON_BACKGROUND,
        keys::FLIP_VIEW_NEXT_PREVIOUS_BUTTON_BACKGROUND_POINTER_OVER,
        keys::FLIP_VIEW_NEXT_PREVIOUS_BUTTON_BACKGROUND_PRESSED,
        keys::BUTTON_BACKGROUND_DISABLED,
    ]);
    let border = States([
        keys::FLIP_VIEW_NEXT_PREVIOUS_BUTTON_BORDER_BRUSH,
        keys::FLIP_VIEW_NEXT_PREVIOUS_BUTTON_BORDER_BRUSH_POINTER_OVER,
        keys::FLIP_VIEW_NEXT_PREVIOUS_BUTTON_BORDER_BRUSH_PRESSED,
        keys::BUTTON_BORDER_BRUSH_DISABLED,
    ]);
    let foreground = States([
        keys::BUTTON_FOREGROUND,
        keys::FLIP_VIEW_NEXT_PREVIOUS_ARROW_FOREGROUND_POINTER_OVER,
        keys::FLIP_VIEW_NEXT_PREVIOUS_ARROW_FOREGROUND_PRESSED,
        keys::BUTTON_FOREGROUND_DISABLED,
    ]);
    let tooltip_id = named(&id, "tooltip");
    let focus = retained_focus(named(&id, "focus"), window, cx);
    let radius = theme.corner_radius(keys::CONTROL_CORNER_RADIUS);
    let button = div()
        .id(id)
        .test_support()
        .relative()
        .w(px(16.0))
        .h(px(38.0))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .child(chrome_layer(Chrome {
            background: theme.brush(background.get(state)),
            background_sizing: BackgroundSizing::InnerBorderEdge,
            border_brush: theme.brush(border.get(state)),
            border_thickness: Thickness::uniform(1.0),
            corner_radius: radius,
        }))
        .child(
            FontIcon::new(glyph)
                .font_size(theme.double(keys::FLIP_VIEW_BUTTON_FONT_SIZE) as f32)
                .foreground(theme.color(foreground.get(state))),
        )
        .on_click(on_click);
    let button = focusable(button, &focus, Role::Button, label, radius, window, cx);
    gpui_winui::ToolTipService::new(
        tooltip_id,
        gpui_winui::ToolTip::new(label),
        track_pointer(button, &pointer),
    )
    .into_any_element()
}

/// `Controls/HorizontalScrollContainer`: a horizontally scrolling row with
/// "Scroll left" and "Scroll right" buttons, its content at `Margin="36,0,36,0"`.
pub fn horizontal_scroll_container(
    id: impl Into<ElementId>,
    handle: &ScrollViewHandle,
    content: impl IntoElement,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let id = id.into();
    let offset = handle.horizontal_offset();
    let scrollable = handle.scrollable_width();
    // `Scroller_ViewChanging` and `UpdateScrollButtonsVisibility`.
    let back_visible = offset > 1.0;
    let forward_visible = scrollable > 0.0 && offset < scrollable - 1.0;
    let back = {
        let handle = handle.clone();
        move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
            let target = handle.horizontal_offset() - handle.viewport_size().width;
            handle.change_view(Some(target.max(0.0)), None, None, false, window, cx);
        }
    };
    let forward = {
        let handle = handle.clone();
        move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
            let target = handle.horizontal_offset() + handle.viewport_size().width;
            let target = target.min(handle.scrollable_width());
            handle.change_view(Some(target), None, None, false, window, cx);
        }
    };
    let back_button = if back_visible {
        Some(scroll_button(
            named(&id, "back"),
            Glyph::new('\u{EDD9}'),
            "Scroll left",
            back,
            window,
            cx,
        ))
    } else {
        None
    };
    let forward_button = if forward_visible {
        Some(scroll_button(
            named(&id, "forward"),
            Glyph::new('\u{EDDA}'),
            "Scroll right",
            forward,
            window,
            cx,
        ))
    } else {
        None
    };
    div()
        .relative()
        .w_full()
        .child(
            ScrollViewer::new(named(&id, "scroller"))
                .track_scroll(handle)
                .horizontal_scroll_bar_visibility(ScrollBarVisibility::Hidden)
                .horizontal_scroll_mode(ScrollMode::Enabled)
                .vertical_scroll_bar_visibility(ScrollBarVisibility::Hidden)
                .vertical_scroll_mode(ScrollMode::Disabled)
                .w_full()
                .child(div().flex().flex_row().px(px(36.0)).child(content)),
        )
        // Margin="8,-16,0,0" / "0,-16,8,0", VerticalAlignment="Center".
        .children(back_button.map(|button| {
            div()
                .absolute()
                .left(px(8.0))
                .top_0()
                .bottom_0()
                .flex()
                .items_center()
                .child(div().mt(px(-16.0)).child(button))
        }))
        .children(forward_button.map(|button| {
            div()
                .absolute()
                .right(px(8.0))
                .top_0()
                .bottom_0()
                .flex()
                .items_center()
                .child(div().mt(px(-16.0)).child(button))
        }))
        .into_any_element()
}

/// A child element id: `<id>-<suffix>`.
pub fn named(id: &ElementId, suffix: &str) -> ElementId {
    ElementId::Name(format!("{id}-{suffix}").into())
}

/// Paints `geometry` scaled uniformly into a `size` x `size` box, as a `PathIcon`
/// in a `Viewbox`.
pub fn viewbox_path(geometry: Geometry, size: f32, color: Color) -> AnyElement {
    let (_, max) = geometry.bounds().unwrap_or(([0.0; 2], [1.0; 2]));
    let natural = (max[0].max(max[1])).max(1.0);
    let scale = size / natural;
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let x = f32::from(bounds.origin.x);
            let y = f32::from(bounds.origin.y);
            let transform = move |p: [f32; 2]| point(px(x + p[0] * scale), px(y + p[1] * scale));
            if let Some(path) = geometry.build(GeometryPaint::Fill, transform, scale) {
                window.paint_path(path, hsla(color));
            }
        },
    )
    .w(px(size))
    .h(px(size))
    .into_any_element()
}

/// `Controls/HomePage/Tile`: a 232 x 172 acrylic card holding a `HyperlinkButton`
/// that opens `link`.
pub fn home_tile(
    id: &'static str,
    title: &'static str,
    description: &'static str,
    link: &'static str,
    source: AnyElement,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let theme = active_theme(cx).clone();
    let pointer = pointer_state(named(&id.into(), "pointer"), window, cx);
    let state = pointer.read(cx).common_state(false);
    let overlay = theme.corner_radius(keys::OVERLAY_CORNER_RADIUS);
    // The HyperlinkButton states, with the border brushes the tile overrides.
    let background = States([
        keys::HYPERLINK_BUTTON_BACKGROUND,
        keys::HYPERLINK_BUTTON_BACKGROUND_POINTER_OVER,
        keys::HYPERLINK_BUTTON_BACKGROUND_PRESSED,
        keys::HYPERLINK_BUTTON_BACKGROUND_DISABLED,
    ]);
    let border = States([
        keys::CONTROL_STROKE_COLOR_DEFAULT_BRUSH,
        keys::CONTROL_STROKE_COLOR_SECONDARY_BRUSH,
        keys::CONTROL_STROKE_COLOR_DEFAULT_BRUSH,
        keys::CONTROL_STROKE_COLOR_DEFAULT_BRUSH,
    ]);
    let secondary = hsla(theme.color(keys::TEXT_FILL_COLOR_SECONDARY_BRUSH));
    let primary = hsla(theme.color(keys::TEXT_FILL_COLOR_PRIMARY_BRUSH));
    let focus = retained_focus(named(&id.into(), "focus"), window, cx);
    let button = div()
        .id(id)
        .test_support()
        .relative()
        .size_full()
        .cursor_pointer()
        .child(chrome_layer(Chrome {
            background: theme.brush(background.get(state)),
            background_sizing: BackgroundSizing::InnerBorderEdge,
            border_brush: theme.brush(border.get(state)),
            border_thickness: theme.thickness(keys::HYPERLINK_BUTTON_BORDER_THEME_THICKNESS),
            corner_radius: overlay,
        }))
        // Grid Padding="24" RowSpacing="16": a 36 px row for the source and the text.
        .child(
            div()
                .size_full()
                .p(px(24.0))
                .flex()
                .flex_col()
                .gap(px(16.0))
                .child(div().h(px(36.0)).flex().items_start().child(source))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .child(
                            ramp_text(TypeRamp::BodyStrong, title, window, cx).text_color(primary),
                        )
                        .child(
                            ramp_text(TypeRamp::Caption, description, window, cx)
                                .text_color(secondary),
                        ),
                ),
        )
        // FontIcon Margin="-12" HorizontalAlignment="Right" VerticalAlignment="Bottom" FontSize="14".
        .child(
            div().absolute().right(px(12.0)).bottom(px(12.0)).child(
                FontIcon::new(Glyph::new('\u{E8A7}'))
                    .font_size(14.0)
                    .foreground(theme.color(keys::TEXT_FILL_COLOR_SECONDARY_BRUSH)),
            ),
        )
        .on_click(move |_, _, cx| cx.open_url(link));
    let button = focusable(button, &focus, Role::Link, title, overlay, window, cx);
    // Width="232" Height="172", AcrylicBackgroundFillColorDefaultBrush, CornerRadius="8".
    div()
        .relative()
        .flex_none()
        .w(px(232.0))
        .h(px(172.0))
        .child(chrome_layer(Chrome {
            background: theme.brush(keys::ACRYLIC_BACKGROUND_FILL_COLOR_DEFAULT_BRUSH),
            background_sizing: BackgroundSizing::InnerBorderEdge,
            border_brush: theme.brush(keys::SURFACE_STROKE_COLOR_FLYOUT_BRUSH),
            border_thickness: Thickness::default(),
            corner_radius: CornerRadius::new(8.0, 8.0, 8.0, 8.0),
        }))
        .child(track_pointer(button, &pointer))
        .into_any_element()
}

/// `TokenViewSelectorBarStyle` with `TokenViewSelectorBarItemStyle` items: pill
/// tokens with an icon and a text, 8 px apart.
pub fn token_selector_bar(
    id: &'static str,
    items: &[(Glyph, &'static str)],
    selected: usize,
    on_select: impl Fn(usize, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let theme = active_theme(cx).clone();
    let padding = theme.thickness(keys::SELECTOR_BAR_PADDING);
    let spacing = theme.double(keys::SELECTOR_BAR_ITEM_SPACING) as f32;
    let icon_margin = theme.thickness(keys::SELECTOR_BAR_ITEM_ICON_VISUAL_MARGIN);
    let icon_scale = theme.double(keys::SELECTOR_BAR_ITEM_ICON_SCALE) as f32;
    let text_margin = theme.thickness(keys::SELECTOR_BAR_ITEM_TEXT_VISUAL_MARGIN);
    let text = TextSpec::control(&theme);
    let on_select = std::rc::Rc::new(on_select);
    let item_ids: Vec<ElementId> = (0..items.len())
        .map(|index| named(&id.into(), &format!("item-{index}")))
        .collect();
    let handles: Vec<FocusHandle> = item_ids
        .iter()
        .map(|id| retained_focus(named(id, "focus"), window, cx))
        .collect();
    // As in `SelectorBar`: Left and Right move the focus, and the selection follows it
    // unless Ctrl is held.
    let arrows = {
        let handles = handles.clone();
        let on_select = on_select.clone();
        move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
            let Some(current) = handles.iter().position(|focus| focus.is_focused(window)) else {
                return;
            };
            let next = match event.keystroke.key.as_str() {
                "left" => current.checked_sub(1),
                "right" => Some(current + 1).filter(|next| *next < handles.len()),
                _ => return,
            };
            let Some(next) = next else {
                return;
            };
            cx.stop_propagation();
            handles[next].focus(window, cx);
            if !event.keystroke.modifiers.control {
                on_select(next, window, cx);
            }
        }
    };
    let mut bar = div()
        .id(id)
        .role(Role::List)
        .on_key_down(arrows)
        .flex()
        .flex_row()
        .gap(px(8.0))
        .pl(px(padding.left))
        .pt(px(padding.top))
        .pr(px(padding.right))
        .pb(px(padding.bottom));
    for (index, (glyph, label)) in items.iter().enumerate() {
        let item_id = item_ids[index].clone();
        let pointer = pointer_state(named(&item_id, "pointer"), window, cx);
        let state = pointer.read(cx).common_state(false);
        let is_selected = index == selected;
        let (background, border, foreground) = token_keys(is_selected, state);
        let foreground = theme.color(foreground);
        let on_select = on_select.clone();
        let radius = CornerRadius::uniform(16.0);
        let item = div()
            .id(item_id)
            .test_support()
            .relative()
            .flex_none()
            .cursor_pointer()
            .child(chrome_layer(Chrome {
                background: theme.brush(background),
                background_sizing: BackgroundSizing::OuterBorderEdge,
                border_brush: theme.brush(border),
                border_thickness: Thickness::uniform(1.0),
                corner_radius: radius,
            }))
            // Padding="23,5,23,6" on the StackPanel, inside the 1 px border.
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(spacing))
                    .pl(px(23.0 + 1.0))
                    .pt(px(5.0 + 1.0))
                    .pr(px(23.0 + 1.0))
                    .pb(px(6.0 + 1.0))
                    .child(
                        div()
                            .ml(px(icon_margin.left))
                            .mt(px(icon_margin.top))
                            .mr(px(icon_margin.right))
                            .mb(px(icon_margin.bottom))
                            .child(
                                FontIcon::new(*glyph)
                                    .font_size(20.0 * icon_scale)
                                    .foreground(foreground),
                            ),
                    )
                    .child(
                        div()
                            .ml(px(text_margin.left))
                            .mt(px(text_margin.top))
                            .mr(px(text_margin.right))
                            .mb(px(text_margin.bottom))
                            .font(text.font())
                            .text_size(text.size)
                            .line_height(text.line_height(window))
                            .text_color(hsla(foreground))
                            .child(*label),
                    ),
            )
            .aria_selected(is_selected)
            .on_click(move |_, window, cx| on_select(index, window, cx));
        let focus = &handles[index];
        // `TabNavigation="Once"`: only the selected item is a tab stop.
        let item = focusable(item, focus, Role::ListItem, *label, radius, window, cx)
            .track_focus(&focus.clone().tab_index(0).tab_stop(is_selected));
        bar = bar.child(track_pointer(item, &pointer));
    }
    bar.into_any_element()
}

fn token_keys(
    selected: bool,
    state: CommonState,
) -> (
    gpui_winui::theme::ResourceKey,
    gpui_winui::theme::ResourceKey,
    gpui_winui::theme::ResourceKey,
) {
    // `Styles/SelectorBar.xaml` TokenItem* resources.
    match (selected, state) {
        (false, CommonState::PointerOver) => (
            keys::CONTROL_FILL_COLOR_SECONDARY_BRUSH,
            keys::CONTROL_STROKE_COLOR_DEFAULT_BRUSH,
            keys::TEXT_FILL_COLOR_PRIMARY_BRUSH,
        ),
        (false, CommonState::Pressed) => (
            keys::CONTROL_FILL_COLOR_SECONDARY_BRUSH,
            keys::CONTROL_STROKE_COLOR_DEFAULT_BRUSH,
            keys::TEXT_FILL_COLOR_SECONDARY_BRUSH,
        ),
        (false, _) => (
            keys::CONTROL_FILL_COLOR_DEFAULT_BRUSH,
            keys::CONTROL_STROKE_COLOR_DEFAULT_BRUSH,
            keys::TEXT_FILL_COLOR_PRIMARY_BRUSH,
        ),
        (true, CommonState::PointerOver) => (
            keys::ACCENT_FILL_COLOR_SECONDARY_BRUSH,
            keys::ACCENT_FILL_COLOR_SECONDARY_BRUSH,
            keys::TEXT_ON_ACCENT_FILL_COLOR_PRIMARY_BRUSH,
        ),
        (true, CommonState::Pressed) => (
            keys::ACCENT_FILL_COLOR_TERTIARY_BRUSH,
            keys::ACCENT_FILL_COLOR_TERTIARY_BRUSH,
            keys::TEXT_ON_ACCENT_FILL_COLOR_SECONDARY_BRUSH,
        ),
        (true, _) => (
            keys::ACCENT_FILL_COLOR_DEFAULT_BRUSH,
            keys::ACCENT_FILL_COLOR_DEFAULT_BRUSH,
            keys::TEXT_ON_ACCENT_FILL_COLOR_PRIMARY_BRUSH,
        ),
    }
}

/// A `SettingsCard.Click` handler.
pub type CardClick = Box<dyn Fn(&mut Window, &mut App)>;

/// The parts of a Community Toolkit `SettingsCard` (`SettingsCard.xaml`).
pub struct SettingsCard {
    pub id: ElementId,
    pub header: SharedString,
    pub description: Option<AnyElement>,
    pub header_icon: Option<AnyElement>,
    pub content: Option<AnyElement>,
    /// `IsClickEnabled` with the `ActionIcon` glyph.
    pub action_icon: Option<Glyph>,
    pub on_click: Option<CardClick>,
    pub disabled: bool,
    /// `ContentAlignment="Vertical"`: the content below the header.
    pub vertical: bool,
    /// Padding: `SettingsCardPadding`, or the `SettingsExpander` item padding.
    pub padding: Thickness,
    /// Whether the card draws its own background and border (`false` in expanders).
    pub chrome: bool,
}

impl SettingsCard {
    /// A card with the default `SettingsCardPadding` of 16.
    pub fn new(id: impl Into<ElementId>, header: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            header: header.into(),
            description: None,
            header_icon: None,
            content: None,
            action_icon: None,
            on_click: None,
            disabled: false,
            vertical: false,
            padding: Thickness::uniform(16.0),
            chrome: true,
        }
    }

    /// Renders the card.
    pub fn render(self, window: &mut Window, cx: &mut App) -> AnyElement {
        let theme = active_theme(cx).clone();
        let clickable = self.on_click.is_some();
        let pointer = pointer_state(named(&self.id, "pointer"), window, cx);
        let state = if clickable {
            pointer.read(cx).common_state(self.disabled)
        } else if self.disabled {
            CommonState::Disabled
        } else {
            CommonState::Normal
        };
        let (background, border, foreground) = settings_card_keys(state);
        let body = TextSpec::control(&theme);
        let caption = TextSpec::ramp(&theme, TypeRamp::Caption);
        let foreground = hsla(theme.color(foreground));
        let secondary = hsla(theme.color(keys::TEXT_FILL_COLOR_SECONDARY_BRUSH));
        let (inline_content, vertical_content) = if self.vertical {
            (None, self.content)
        } else {
            (self.content, None)
        };
        let header_panel = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .when(!self.vertical, |panel| panel.mr(px(24.0)))
            .child(
                div()
                    .font(body.font())
                    .text_size(body.size)
                    .line_height(body.line_height(window))
                    .text_color(foreground)
                    .child(self.header.clone()),
            )
            .children(self.description.map(|description| {
                div()
                    .font(caption.font())
                    .text_size(px(12.0))
                    .line_height(caption.line_height(window))
                    .text_color(secondary)
                    .child(description)
            }));
        let row = div()
            .flex()
            .flex_row()
            .items_center()
            .min_h(px(68.0 - self.padding.top - self.padding.bottom - 2.0))
            // HeaderIcon: at most 20 x 20, Margin="2,0,20,0".
            .children(self.header_icon.map(|icon| {
                div()
                    .flex_none()
                    .ml(px(2.0))
                    .mr(px(20.0))
                    .size(px(20.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(foreground)
                    .child(icon)
            }))
            .child(header_panel)
            .children(inline_content)
            .children(self.action_icon.map(|glyph| {
                div().flex_none().ml(px(14.0)).child(
                    FontIcon::new(glyph)
                        .font_size(13.0)
                        .foreground(theme.color(keys::TEXT_FILL_COLOR_PRIMARY_BRUSH)),
                )
            }));
        let mut card = div()
            .id(self.id.clone())
            .test_support()
            .relative()
            .w_full()
            .min_w(px(148.0))
            .pl(px(self.padding.left + 1.0))
            .pt(px(self.padding.top + 1.0))
            .pr(px(self.padding.right + 1.0))
            .pb(px(self.padding.bottom + 1.0))
            .flex()
            .flex_col()
            .gap(px(8.0))
            .when(self.chrome || clickable, |card| {
                card.child(chrome_layer(Chrome {
                    background: if self.chrome || state != CommonState::Normal {
                        theme.brush(background)
                    } else {
                        theme.brush(keys::SUBTLE_FILL_COLOR_TRANSPARENT_BRUSH)
                    },
                    background_sizing: BackgroundSizing::InnerBorderEdge,
                    border_brush: if self.chrome {
                        theme.brush(border)
                    } else {
                        theme.brush(keys::SUBTLE_FILL_COLOR_TRANSPARENT_BRUSH)
                    },
                    border_thickness: Thickness::uniform(1.0),
                    corner_radius: if self.chrome {
                        theme.corner_radius(keys::CONTROL_CORNER_RADIUS)
                    } else {
                        CornerRadius::default()
                    },
                }))
            })
            .child(row);
        card = card.children(vertical_content);
        if let Some(on_click) = self.on_click {
            card = card
                .cursor_pointer()
                .on_click(move |_, window, cx| on_click(window, cx));
            card = track_pointer(card, &pointer);
            let focus = retained_focus(named(&self.id, "focus"), window, cx);
            let radius = theme.corner_radius(keys::CONTROL_CORNER_RADIUS);
            card = focusable(card, &focus, Role::Button, self.header, radius, window, cx);
        }
        card.into_any_element()
    }
}

fn settings_card_keys(
    state: CommonState,
) -> (
    gpui_winui::theme::ResourceKey,
    gpui_winui::theme::ResourceKey,
    gpui_winui::theme::ResourceKey,
) {
    // `SettingsCard.xaml` SettingsCard* resources.
    match state {
        CommonState::Normal => (
            keys::CARD_BACKGROUND_FILL_COLOR_DEFAULT_BRUSH,
            keys::CARD_STROKE_COLOR_DEFAULT_BRUSH,
            keys::TEXT_FILL_COLOR_PRIMARY_BRUSH,
        ),
        CommonState::PointerOver => (
            keys::CONTROL_FILL_COLOR_SECONDARY_BRUSH,
            keys::CONTROL_ELEVATION_BORDER_BRUSH,
            keys::TEXT_FILL_COLOR_PRIMARY_BRUSH,
        ),
        CommonState::Pressed => (
            keys::CONTROL_FILL_COLOR_TERTIARY_BRUSH,
            keys::CONTROL_STROKE_COLOR_DEFAULT_BRUSH,
            keys::TEXT_FILL_COLOR_SECONDARY_BRUSH,
        ),
        CommonState::Disabled => (
            keys::CONTROL_FILL_COLOR_DISABLED_BRUSH,
            keys::CONTROL_STROKE_COLOR_DEFAULT_BRUSH,
            keys::TEXT_FILL_COLOR_DISABLED_BRUSH,
        ),
    }
}

/// Whether the theme is a light theme, for theme-dictionary assets.
pub fn is_light(theme: &Theme) -> bool {
    theme.variant() == gpui_winui::theme::ThemeVariant::Light
}
