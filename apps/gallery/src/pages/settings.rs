//! Port of WinUI-Gallery `Pages/SettingsPage.xaml`: appearance and sample settings,
//! and the About section, built from Community Toolkit `SettingsCard`s.

use gpui::{
    AnyElement, App, ClipboardItem, Context, IntoElement, ParentElement, Render, SharedString,
    Styled, Window, div, img, px,
};
use gpui_winui::{
    Button, ComboBox, ContentDialog, ContentDialogButton, ContentDialogResult, Expander, FontIcon,
    HyperlinkButton, RequestedTheme, ScrollViewHandle, ScrollViewer, active_theme,
    icons::Glyph,
    paint::hsla,
    set_requested_theme,
    text::TypeRamp,
    theme::{Thickness, keys},
};

use crate::{
    catalog::GALLERY_ROOT,
    pages::home::{APP_TITLE_NAME, WIN_APP_SDK_DETAILS},
    settings,
    ui::{SettingsCard, ramp_text},
};

/// A confirmation dialog of the Manage samples card.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Confirm {
    ClearRecent,
    RemoveFavorites,
}

pub struct SettingsPage {
    scroll: ScrollViewHandle,
    confirm: Option<Confirm>,
}

impl SettingsPage {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            scroll: ScrollViewHandle::new(),
            confirm: None,
        }
    }
}

fn icon(glyph: char) -> AnyElement {
    FontIcon::new(Glyph::new(glyph))
        .font_size(20.0)
        .into_any_element()
}

fn caption(text: impl Into<SharedString>) -> AnyElement {
    div().child(text.into()).into_any_element()
}

/// `SettingsSectionHeaderTextBlockStyle`: BodyStrong at `Margin="1,30,0,6"`.
fn section_header(text: &'static str, window: &mut Window, cx: &App) -> impl IntoElement {
    ramp_text(TypeRamp::BodyStrong, text, window, cx)
        .ml(px(1.0))
        .mt(px(30.0))
        .mb(px(6.0))
}

/// The version shown in the About expander (`ProcessInfoHelper.GetVersion`).
fn version() -> String {
    let mut parts: Vec<&str> = env!("CARGO_PKG_VERSION").split('.').collect();
    parts.resize(4, "0");
    parts.join(".")
}

/// A `SettingsExpander` item: `SettingsExpanderItemPadding` (`58,8,44,8`) or, for
/// clickable cards, `ClickableSettingsExpanderItemPadding` (`58,8,16,8`), with a top
/// border (`SettingsExpanderItemBorderThickness="0,1,0,0"`).
fn expander_item(card: SettingsCard, window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = active_theme(cx).clone();
    let clickable = card.on_click.is_some();
    let card = SettingsCard {
        padding: if clickable {
            Thickness::new(58.0, 8.0, 16.0, 8.0)
        } else {
            Thickness::new(58.0, 8.0, 44.0, 8.0)
        },
        chrome: false,
        ..card
    };
    div()
        .w_full()
        .border_t_1()
        .border_color(hsla(theme.color(keys::CARD_STROKE_COLOR_DEFAULT_BRUSH)))
        .child(card.render(window, cx))
        .into_any_element()
}

impl Render for SettingsPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = active_theme(cx).clone();
        let secondary = hsla(theme.color(keys::TEXT_FILL_COLOR_SECONDARY_BRUSH));
        let entity = cx.entity();
        let stored = settings::get(cx).clone();

        // App theme.
        let theme_index = match stored.requested_theme() {
            RequestedTheme::Light => 0,
            RequestedTheme::Dark => 1,
            RequestedTheme::Default => 2,
        };
        let mut theme_card = SettingsCard::new("appTheme", "App theme");
        theme_card.description = Some(caption("Select which app theme to display"));
        theme_card.header_icon = Some(icon('\u{E790}'));
        theme_card.content = Some(
            ComboBox::new("themeMode")
                .items(["Light", "Dark", "Use system setting"])
                .selected_index(Some(theme_index))
                .min_width(120.0)
                .accessibility_label("App theme")
                .on_selection_change(|index, _, cx| {
                    let (name, theme) = match index.unwrap_or(2) {
                        0 => ("Light", RequestedTheme::Light),
                        1 => ("Dark", RequestedTheme::Dark),
                        _ => ("Default", RequestedTheme::Default),
                    };
                    settings::update(cx, |settings| settings.theme = name.to_owned());
                    set_requested_theme(theme, cx);
                })
                .into_any_element(),
        );

        // Navigation style.
        let mut navigation_card = SettingsCard::new("navigationStyle", "Navigation style");
        navigation_card.header_icon = Some(icon('\u{F594}'));
        navigation_card.content = Some(
            ComboBox::new("navigationLocation")
                .items(["Left", "Top"])
                .selected_index(Some(usize::from(stored.navigation_top)))
                .min_width(120.0)
                .accessibility_label("Navigation style")
                .on_selection_change(|index, window, cx| {
                    settings::update(cx, |settings| settings.navigation_top = index == Some(1));
                    window.refresh();
                })
                .into_any_element(),
        );

        // Manage samples.
        let clear = entity.clone();
        let unfavorite = entity.clone();
        let mut samples_card = SettingsCard::new("manageSamples", "Manage samples");
        samples_card.description = Some(caption("Clear your recent or favorite samples"));
        samples_card.header_icon = Some(icon('\u{E8A9}'));
        samples_card.content = Some(
            div()
                .flex()
                .flex_row()
                .gap(px(8.0))
                .child(
                    Button::new("ClearRecentBtn")
                        .content("Clear recents")
                        .min_w(px(120.0))
                        .disabled(stored.recently_visited.is_empty())
                        .on_click(move |_, _, cx| {
                            clear.update(cx, |page, cx| {
                                page.confirm = Some(Confirm::ClearRecent);
                                cx.notify();
                            })
                        }),
                )
                .child(
                    Button::new("UnfavoriteBtn")
                        .content("Remove favorites")
                        .min_w(px(120.0))
                        .disabled(stored.favorites.is_empty())
                        .on_click(move |_, _, cx| {
                            unfavorite.update(cx, |page, cx| {
                                page.confirm = Some(Confirm::RemoveFavorites);
                                cx.notify();
                            })
                        }),
                )
                .into_any_element(),
        );

        // About: the SettingsExpander header.
        let badge = if window.scale_factor() > 1.0 {
            "Assets/Tiles/BadgeLogo.scale-200.png"
        } else {
            "Assets/Tiles/BadgeLogo.scale-100.png"
        };
        let mut about_header = SettingsCard::new("aboutHeader", APP_TITLE_NAME);
        about_header.description = Some(caption("© 2026 Microsoft. All rights reserved."));
        about_header.header_icon = Some(
            img(std::path::Path::new(GALLERY_ROOT).join(badge))
                .size(px(20.0))
                .into_any_element(),
        );
        about_header.content = Some(
            div()
                .text_color(secondary)
                .child(version())
                .into_any_element(),
        );
        // SettingsExpanderHeaderPadding="16,16,4,16"; the Expander adds the left padding.
        about_header.padding = Thickness::new(0.0, 16.0, 4.0, 16.0);
        about_header.chrome = false;

        let mut clone_card = SettingsCard::new("toCloneRepoCard", "To clone this repository");
        clone_card.content = Some(
            div()
                .font_family("Consolas")
                .text_color(secondary)
                .child("git clone https://github.com/microsoft/WinUI-Gallery")
                .into_any_element(),
        );
        clone_card.action_icon = Some(Glyph::new('\u{E8C8}'));
        clone_card.on_click = Some(Box::new(|_, cx| {
            cx.write_to_clipboard(ClipboardItem::new_string(
                "git clone https://github.com/microsoft/WinUI-Gallery".to_owned(),
            ))
        }));

        let mut bug_card = SettingsCard::new("bugRequestCard", "File a bug or request new sample");
        bug_card.action_icon = Some(Glyph::new('\u{E8A7}'));
        bug_card.on_click = Some(Box::new(|_, cx| {
            cx.open_url("https://github.com/microsoft/WinUI-Gallery/issues/new/choose")
        }));

        let links = |id: &'static str, links: &[(&str, &'static str)]| {
            let mut column = div().ml(px(-12.0)).flex().flex_col().items_start();
            for (index, (text, uri)) in links.iter().enumerate() {
                column = column.child(
                    HyperlinkButton::new((id, index))
                        .content(SharedString::from(text.to_string()))
                        .navigate_uri(*uri),
                );
            }
            column.into_any_element()
        };
        let mut dependencies = SettingsCard::new("dependencies", "Dependencies & references");
        dependencies.vertical = true;
        dependencies.content = Some(links(
            "dependencyLinks",
            &[
                (WIN_APP_SDK_DETAILS, "https://aka.ms/windowsappsdk"),
                ("WinUI 3", "https://aka.ms/winui"),
                (
                    "Windows Community Toolkit",
                    "https://aka.ms/toolkit/windows",
                ),
                (
                    "ColorCode-Universal",
                    "https://github.com/WilliamABradley/ColorCode-Universal",
                ),
                ("Win2D", "https://github.com/Microsoft/Win2D"),
                ("CsWin32", "https://github.com/Microsoft/CsWin32"),
            ],
        ));
        let mut disclaimer = SettingsCard::new(
            "disclaimer",
            "THIS CODE AND INFORMATION IS PROVIDED \u{2018}AS IS\u{2019} WITHOUT WARRANTY OF ANY KIND, EITHER EXPRESSED OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE IMPLIED WARRANTIES OF MERCHANTABILITY AND/OR FITNESS FOR A PARTICULAR PURPOSE.",
        );
        disclaimer.vertical = true;
        disclaimer.content = Some(links(
            "legalLinks",
            &[
                (
                    "Microsoft Services Agreement",
                    "https://go.microsoft.com/fwlink/?LinkId=822631",
                ),
                (
                    "Microsoft Privacy Statement",
                    "https://go.microsoft.com/fwlink/?LinkId=521839",
                ),
            ],
        ));
        let about_items = div()
            .w_full()
            .flex()
            .flex_col()
            .child(expander_item(clone_card, window, cx))
            .child(expander_item(bug_card, window, cx))
            .child(expander_item(dependencies, window, cx))
            .child(expander_item(disclaimer, window, cx));
        let about = Expander::new("aboutExpander")
            .header(about_header.render(window, cx))
            .content(about_items.into_any_element())
            .padding(Thickness::default())
            .accessibility_label(APP_TITLE_NAME);

        let cards = div()
            .w_full()
            .max_w(px(1064.0))
            .flex()
            .flex_col()
            // SettingsCardSpacing.
            .gap(px(4.0))
            .child(section_header("Appearance & behavior", window, cx))
            .child(theme_card.render(window, cx))
            .child(navigation_card.render(window, cx))
            .child(samples_card.render(window, cx))
            .child(section_header("About", window, cx))
            .child(div().w_full().mb(px(36.0)).child(about));

        let dialog = self.confirm.map(|confirm| {
            let (title, primary, content) = match confirm {
                Confirm::ClearRecent => (
                    "Clear recently visited samples?",
                    "Clear",
                    "This will remove all samples from your recent history.",
                ),
                Confirm::RemoveFavorites => (
                    "Remove all favorites?",
                    "Remove",
                    "This will unfavorite all your samples.",
                ),
            };
            let entity = entity.clone();
            ContentDialog::new("confirmDialog")
                .open(true)
                .title(title)
                .content(div().child(content))
                .primary_button_text(primary)
                .close_button_text("Cancel")
                .default_button(ContentDialogButton::Primary)
                .on_result(move |result, _, cx| {
                    if result == ContentDialogResult::Primary {
                        settings::update(cx, |settings| match confirm {
                            Confirm::ClearRecent => settings.recently_visited.clear(),
                            Confirm::RemoveFavorites => settings.favorites.clear(),
                        });
                    }
                    entity.update(cx, |page, cx| {
                        page.confirm = None;
                        cx.notify();
                    });
                })
        });

        div()
            .size_full()
            .flex()
            .flex_col()
            // PageHeader: MaxWidth="1064" Margin="36,24,36,0", TitleTextBlockStyle, centered
            // like the cards when the page is wider.
            .child(
                div()
                    .mx(px(36.0))
                    .mt(px(24.0))
                    .flex()
                    .justify_center()
                    .child(
                        ramp_text(TypeRamp::Title, "Settings", window, cx)
                            .w_full()
                            .max_w(px(1064.0)),
                    ),
            )
            // ScrollView Padding="36,0,36,0".
            .child(
                div().flex_1().min_h_0().child(
                    ScrollViewer::new("settingsScroller")
                        .track_scroll(&self.scroll)
                        .size_full()
                        .child(
                            div()
                                .w_full()
                                .px(px(36.0))
                                .flex()
                                .justify_center()
                                .child(cards),
                        ),
                ),
            )
            .children(dialog)
    }
}
