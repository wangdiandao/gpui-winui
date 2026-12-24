//! Port of WinUI-Gallery `Controls/PageHeader.xaml`: the item title with the API
//! details button, the Documentation and Source drop-down buttons, and the theme,
//! copy link, and favorite buttons.

use gpui::{
    AnyElement, App, Context, IntoElement, ParentElement, Render, SharedString, Styled, Window,
    div, px,
};
use gpui_winui::{
    AppBarSeparator, BreadcrumbBar, Button, ButtonStyle, DropDownButton, Flyout,
    FlyoutPlacementMode, FontIcon, Geometry, HyperlinkButton, RequestedTheme, ToggleButton,
    ToolTip, ToolTipService, active_theme,
    icons::Glyph,
    paint::hsla,
    text::TypeRamp,
    theme::{ThemeVariant, Thickness, keys},
};

use crate::{
    catalog::Item,
    copy_button::CopyButton,
    pages::home::GITHUB_ICON_PATH,
    settings,
    ui::{ramp_text, viewbox_path},
};

/// `ItemPage.WinUIBaseUrl`.
const WINUI_BASE_URL: &str =
    "https://github.com/microsoft/microsoft-ui-xaml/tree/main/controls/dev";
/// `ItemPage.GalleryBaseUrl`.
const GALLERY_BASE_URL: &str =
    "https://github.com/microsoft/WinUI-Gallery/tree/main/WinUIGallery/Samples/";
/// `ProtocolActivationClipboardHelper.GetAppName` in a release build.
const APP_PROTOCOL: &str = "winui3gallery";

/// `&#xE946;`, the info glyph of `APIDetailsBtn` and the source info buttons.
const INFO_GLYPH: Glyph = Glyph::new('\u{E946}');
/// `&#xE8A5;`, the Documentation button glyph.
const DOCUMENT_GLYPH: Glyph = Glyph::new('\u{E8A5}');
/// `&#xE793;`, the `ThemeButton` glyph.
const THEME_GLYPH: Glyph = Glyph::new('\u{E793}');
/// `&#xE71B;`, the `CopyLinkButton` content.
const LINK_GLYPH: &str = "\u{E71B}";

pub struct PageHeader {
    item: &'static Item,
    /// `{UniqueId}/{PageType.Name}`, for the sample page source links.
    page_name: String,
    /// `ItemPage._currentElementTheme` after the theme button was used.
    sample_theme: Option<RequestedTheme>,
}

impl PageHeader {
    pub fn new(item: &'static Item, page_name: String) -> Self {
        Self {
            item,
            page_name,
            sample_theme: None,
        }
    }

    /// The theme the theme button set for the control examples, if any.
    pub fn sample_theme(&self) -> Option<RequestedTheme> {
        self.sample_theme
    }

    /// `ItemPage.OnToggleTheme`: the opposite of the theme the examples show now.
    fn toggle_theme(&mut self, cx: &App) {
        let current = match self.sample_theme {
            Some(RequestedTheme::Light) => ThemeVariant::Light,
            Some(RequestedTheme::Dark) => ThemeVariant::Dark,
            _ => active_theme(cx).variant(),
        };
        self.sample_theme = Some(if current == ThemeVariant::Dark {
            RequestedTheme::Light
        } else {
            RequestedTheme::Dark
        });
    }
}

/// A caption heading in the flyouts (`CaptionTextBlockStyle`, secondary text).
fn caption(text: impl Into<SharedString>, window: &mut Window, cx: &App) -> gpui::Div {
    ramp_text(TypeRamp::Caption, text, window, cx).text_color(hsla(
        active_theme(cx).color(keys::TEXT_FILL_COLOR_SECONDARY_BRUSH),
    ))
}

/// A `HyperlinkButton` row of the flyouts: `HorizontalAlignment="Stretch"`,
/// left-aligned content, the URI as the tooltip.
fn link_row(
    id: impl Into<gpui::ElementId>,
    text: impl Into<SharedString>,
    uri: String,
    margin: Thickness,
) -> AnyElement {
    let id = id.into();
    div()
        .ml(px(margin.left))
        .mt(px(margin.top))
        .mr(px(margin.right))
        .mb(px(margin.bottom))
        .child(ToolTipService::new(
            gpui::ElementId::Name(format!("{id}-tip").into()),
            ToolTip::new(uri.clone()),
            HyperlinkButton::new(id)
                .content(text.into())
                .navigate_uri(uri)
                .w_full(),
        ))
        .into_any_element()
}

/// The info button next to the source flyout headings.
fn info_button(id: &'static str, tooltip: String, cx: &App) -> AnyElement {
    let accent = active_theme(cx).color(keys::ACCENT_TEXT_FILL_COLOR_PRIMARY_BRUSH);
    ToolTipService::new(
        gpui::ElementId::Name(format!("{id}-tip").into()),
        ToolTip::new(tooltip.clone()),
        Button::new(id)
            .style(ButtonStyle::Subtle)
            .padding(Thickness::new(6.0, 5.0, 6.0, 6.0))
            .accessibility_label("Info")
            .content(
                FontIcon::new(INFO_GLYPH)
                    .font_size(14.0)
                    .foreground(accent)
                    .into_any_element(),
            ),
    )
    .into_any_element()
}

/// A flyout separator (`MenuFlyoutSeparator Margin="-12"`).
fn separator(cx: &App) -> AnyElement {
    div()
        .mx(px(-12.0))
        .my(px(2.0))
        .h(px(1.0))
        .bg(hsla(
            active_theme(cx).color(keys::DIVIDER_STROKE_COLOR_DEFAULT_BRUSH),
        ))
        .into_any_element()
}

impl Render for PageHeader {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = active_theme(cx).clone();
        let item = self.item;
        let accent = theme.color(keys::ACCENT_TEXT_FILL_COLOR_PRIMARY_BRUSH);
        let entity = cx.entity();

        // Title row: TitleTextBlockStyle, CharacterEllipsis, with `APIDetailsBtn`
        // (collapsed when the item has neither a namespace nor base classes).
        let has_api = !item.api_namespace.is_empty() || !item.base_classes.is_empty();
        let mut title_row = div().flex().flex_row().items_end().gap(px(4.0)).child(
            ramp_text(TypeRamp::Title, item.title.clone(), window, cx)
                .whitespace_nowrap()
                .overflow_hidden()
                .text_ellipsis(),
        );
        if has_api {
            let api_button = Button::new("APIDetailsBtn")
                .style(ButtonStyle::Subtle)
                .padding(Thickness::uniform(4.0))
                .accessibility_label("API details")
                .content(
                    FontIcon::new(INFO_GLYPH)
                        .font_size(14.0)
                        .foreground(accent)
                        .into_any_element(),
                );
            let flyout = Flyout::new("APIDetailsFlyout")
                .placement(FlyoutPlacementMode::Bottom)
                .target(move |handle, _, _| {
                    let handle = handle.clone();
                    ToolTipService::new(
                        "APIDetailsTip",
                        ToolTip::new("API namespace and inheritance"),
                        api_button.on_click(move |_, window, cx| handle.show(window, cx)),
                    )
                })
                .content(move |_, window, cx| {
                    // CustomFlyoutPresenterStyle: MinWidth="420" MaxWidth="800";
                    // APIPanel Spacing="16".
                    let mut panel = div()
                        .min_w(px(420.0 - 32.0))
                        .max_w(px(800.0 - 32.0))
                        .flex()
                        .flex_col()
                        .gap(px(16.0));
                    if !item.api_namespace.is_empty() {
                        panel = panel.child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(8.0))
                                .child(caption("Namespace", window, cx))
                                .child(
                                    ramp_text(
                                        TypeRamp::Caption,
                                        item.api_namespace.clone(),
                                        window,
                                        cx,
                                    )
                                    .font_family("Consolas"),
                                ),
                        );
                    }
                    panel = panel.child(separator(cx));
                    if !item.base_classes.is_empty() {
                        panel = panel.child(
                            div()
                                .flex()
                                .flex_col()
                                .child(caption("Inheritance", window, cx))
                                .child(
                                    BreadcrumbBar::new("InheritanceBar").items(
                                        item.base_classes
                                            .iter()
                                            .map(|class| SharedString::from(class.clone())),
                                    ),
                                ),
                        );
                    }
                    panel
                });
            // Margin="0,0,0,3" VerticalAlignment="Bottom".
            title_row = title_row.child(div().mb(px(3.0)).child(flyout));
        }

        // Documentation: collapsed when the item has no docs.
        let documentation = (!item.docs.is_empty()).then(|| {
            ToolTipService::new(
                "DocumentationTip",
                ToolTip::new("Documentation"),
                DropDownButton::new("Documentation")
                    .accessibility_label("Documentation")
                    .content(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.0))
                            .child(FontIcon::new(DOCUMENT_GLYPH).font_size(16.0))
                            .child("Documentation")
                            .into_any_element(),
                    )
                    .flyout(
                        Flyout::new("DocsFlyout")
                            .placement(FlyoutPlacementMode::Bottom)
                            .content(move |_, _, _| {
                                // DocsList Margin="-12", a vertical StackPanel of links.
                                let mut list = div().m(px(-12.0)).flex().flex_col();
                                for (index, doc) in item.docs.iter().enumerate() {
                                    list = list.child(link_row(
                                        ("DocsList", index),
                                        doc.title.clone(),
                                        doc.uri.clone(),
                                        Thickness::default(),
                                    ));
                                }
                                list
                            }),
                    ),
            )
        });

        // Source: the control source (when `SourcePath` is set) and the sample page.
        let page_name = self.page_name.clone();
        let title = item.title.clone();
        let source_path = item.source_path.clone();
        let github = Geometry::parse(GITHUB_ICON_PATH);
        let source = ToolTipService::new(
            "SourceTip",
            ToolTip::new("Source code of this sample page"),
            DropDownButton::new("Source")
                .accessibility_label("Source code")
                .content(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .children(github.map(|geometry| {
                            viewbox_path(geometry, 18.0, theme.color(keys::TEXT_FILL_COLOR_PRIMARY_BRUSH))
                        }))
                        .child("Source")
                        .into_any_element(),
                )
                .flyout(
                    Flyout::new("SourceFlyout")
                        .placement(FlyoutPlacementMode::Bottom)
                        .content(move |_, window, cx| {
                            let link_margin = Thickness::new(-12.0, 4.0, -12.0, 0.0);
                            let heading = |text: &'static str, id: &'static str, tip: String, window: &mut Window, cx: &App| {
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(8.0))
                                    .child(caption(text, window, cx))
                                    .child(info_button(id, tip, cx))
                            };
                            // SourcePanel Margin="0,-8,0,-12".
                            let mut panel = div().mt(px(-8.0)).mb(px(-12.0)).flex().flex_col();
                            if !source_path.is_empty() {
                                panel = panel
                                    .child(
                                        div()
                                            .mb(px(4.0))
                                            .flex()
                                            .flex_col()
                                            .child(heading(
                                                "Control source code",
                                                "ControlSourceInfo",
                                                format!(
                                                    "Source code of {title} in the WinUI repository. For some controls only the XAML file is available"
                                                ),
                                                window,
                                                cx,
                                            ))
                                            .child(link_row(
                                                "ControlSourceLink",
                                                title.clone(),
                                                format!("{WINUI_BASE_URL}{source_path}"),
                                                link_margin,
                                            )),
                                    )
                                    .child(separator(cx));
                            }
                            let page = format!("{GALLERY_BASE_URL}{page_name}.xaml");
                            panel
                                .child(div().mt(px(8.0)).child(heading(
                                    "Sample page source code",
                                    "SamplePageSourceInfo",
                                    format!(
                                        "Source code of the {title} sample page in the WinUI Gallery repository"
                                    ),
                                    window,
                                    cx,
                                )))
                                .child(link_row("PageMarkupGitHubLink", "XAML", page.clone(), link_margin))
                                .child(link_row(
                                    "PageCodeGitHubLink",
                                    "C#",
                                    format!("{page}.cs"),
                                    link_margin,
                                ))
                        }),
                ),
        );

        // Right side: theme toggle, separator, copy link, favorite.
        let toggle = entity.clone();
        let theme_button = ToolTipService::new(
            "ThemeButtonTip",
            ToolTip::new("Toggle theme"),
            Button::new("ThemeButton")
                .accessibility_label("Toggle theme")
                .h(px(32.0))
                .content(
                    FontIcon::new(THEME_GLYPH)
                        .font_size(16.0)
                        .into_any_element(),
                )
                .on_click(move |_, _, cx| {
                    toggle.update(cx, |header, cx| {
                        header.toggle_theme(cx);
                        cx.notify();
                    })
                }),
        );
        let favorite = settings::is_favorite(&item.unique_id, cx);
        let unique_id = item.unique_id.clone();
        let favorite_button = ToolTipService::new(
            "FavoriteButtonTip",
            // GetFavoriteToolTip.
            ToolTip::new(if favorite {
                "Remove from favorites"
            } else {
                "Add to favorites"
            }),
            ToggleButton::new("FavoriteButton")
                .accessibility_label("Favorite sample")
                .checked(favorite)
                .h(px(32.0))
                // GetFavoriteGlyph: a filled star when checked.
                .content(
                    FontIcon::new(Glyph::new(if favorite { '\u{E735}' } else { '\u{E734}' }))
                        .font_size(16.0)
                        .into_any_element(),
                )
                .on_change(move |state, window, cx| {
                    settings::set_favorite(&unique_id, state.is_checked(), cx);
                    window.refresh();
                }),
        );
        // OnCopyLink: `winui3gallery://item/<UniqueId>`.
        let copy_link = CopyButton::new(
            "CopyLinkButton",
            format!("{APP_PROTOCOL}://item/{}", item.unique_id),
        )
        .content(LINK_GLYPH)
        .padding(Thickness::new(11.0, 2.0, 11.0, 0.0))
        .height(32.0)
        .accessibility_label("Copy link")
        .tooltip("Copy link");

        let buttons = div()
            .flex()
            .flex_row()
            .items_center()
            .child(div().mr(px(4.0)).child(theme_button))
            .child(AppBarSeparator::new("ThemeSeparator"))
            .child(div().mx(px(4.0)).child(copy_link))
            .child(div().ml(px(4.0)).child(favorite_button));

        div()
            .flex()
            .flex_col()
            .child(title_row)
            // Grid.Row="1" Margin="0,12,0,12".
            .child(
                div()
                    .mt(px(12.0))
                    .mb(px(12.0))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(4.0))
                            .children(documentation)
                            .child(source),
                    )
                    .child(buttons),
            )
    }
}
