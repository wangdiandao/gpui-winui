//! Interactive **Icons** Design Guidance page browsing every built-in [`IconName`] Fluent SVG,
//! Regular vs Filled variants, size & RTL mirroring controls, [`gpui_winui::SegoeGlyph`] codepoints,
//! and WinUI 3 [`Symbol`] mappings.

use gpui::{
    AnyView, App, AppContext as _, ClipboardItem, Context, Entity, InteractiveElement as _,
    IntoElement, ParentElement as _, Render, RenderOnce, SharedString,
    StatefulInteractiveElement as _, Styled, Subscription, Window, div, px,
};
use gpui_base::{LogicalStyledExt as _, TestSupportExt as _};
use gpui_winui::{
    Button, Card, ColorRole, Direction, Divider, FontIcon, Icon, IconCategory, IconName,
    SegoeGlyph, SelectorBar, SelectorBarItem, StackPanel, Surface, Symbol, SymbolIcon, TextBlock,
    TextBox, TextBoxEvent, TextBoxState, ThemeScope, ToggleButton, ToggleSwitch, TypeRole,
    WrapPanel, current_winui_theme, foundation::mono_text_style, resolve_color_role,
};

use crate::{
    catalog::DesignTopic,
    control_example::ControlExample,
    pages::{
        PageContext,
        design::{control_radius, navigate_related, related_topics},
    },
};

/// Constructs the interactive **Icons** Design Guidance page view.
pub fn build_page(page_ctx: PageContext, window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| IconsGuidancePage::new(page_ctx, window, cx))
        .into()
}

/// Finds the first WinUI 3 [`Symbol`] variant that maps to `icon`, if any.
pub fn symbol_for_icon(icon: IconName) -> Option<Symbol> {
    Symbol::ALL
        .iter()
        .copied()
        .find(|sym| sym.icon_name() == icon)
}

fn category_label(category: IconCategory) -> &'static str {
    match category {
        IconCategory::Navigation => "Navigation",
        IconCategory::Actions => "Actions",
        IconCategory::MediaAndStatus => "Media & Status",
        IconCategory::WindowChrome => "Window Chrome",
    }
}

/// Filters `IconName::ALL` by case-insensitive `query` and optional [`IconCategory`].
pub fn filter_icons(query: &str, category: Option<IconCategory>) -> Vec<IconName> {
    let needle = query.trim().to_ascii_lowercase();
    IconName::ALL
        .iter()
        .copied()
        .filter(|icon| {
            if let Some(cat) = category
                && icon.category() != cat
            {
                return false;
            }
            if needle.is_empty() {
                return true;
            }
            let variant_lower = format!("{icon:?}").to_ascii_lowercase();
            let sym_matches = symbol_for_icon(*icon)
                .is_some_and(|sym| sym.name().to_ascii_lowercase().contains(&needle));
            let glyph_matches = icon
                .segoe_glyph()
                .is_some_and(|g| format!("{:04x}", g as u32).contains(&needle));
            icon.name().contains(&needle)
                || variant_lower.contains(&needle)
                || category_label(icon.category())
                    .to_ascii_lowercase()
                    .contains(&needle)
                || sym_matches
                || glyph_matches
        })
        .collect()
}

/// Renders the `SegoeGlyph` preview inside the active [`ThemeScope`] so both the visual
/// [`FontIcon`] and its headless test-support label reflect the live scoped [`Direction`].
#[derive(IntoElement)]
struct ScopedFontIconPreview {
    glyph: char,
    mirror_in_rtl: bool,
}

impl RenderOnce for ScopedFontIconPreview {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let dir = current_winui_theme(window, cx).layout.direction;
        let icon = FontIcon::new(self.glyph)
            .size(px(20.0))
            .mirror_in_rtl(self.mirror_in_rtl);
        let resolved = icon.resolved_glyph(dir);
        let resolved_hex = resolved
            .chars()
            .next()
            .map(|ch| format!("U+{:04X}", ch as u32))
            .unwrap_or_default();
        let mirrored = icon.should_mirror_in(dir);

        div()
            .id("design-icons-preview-segoe")
            .test_support()
            .aria_label(format!(
                "FontIcon {resolved_hex} · dir={dir:?} · mirrored={mirrored}"
            ))
            .flex()
            .items_center()
            .justify_center()
            .child(icon)
    }
}

/// Renders the WinUI [`SymbolIcon`] preview inside the active [`ThemeScope`] so both the visual
/// [`SymbolIcon`] and its headless test-support label reflect the live scoped [`Direction`].
#[derive(IntoElement)]
struct ScopedSymbolIconPreview {
    symbol: Symbol,
    filled: bool,
}

impl RenderOnce for ScopedSymbolIconPreview {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let dir = current_winui_theme(window, cx).layout.direction;
        let icon = SymbolIcon::new(self.symbol)
            .filled(self.filled)
            .size(px(20.0));
        let mirrored = icon.should_mirror_in(dir);

        div()
            .id("design-icons-preview-symbol")
            .test_support()
            .aria_label(format!(
                "SymbolIcon {:?} · dir={dir:?} · mirrored={mirrored}",
                self.symbol
            ))
            .flex()
            .items_center()
            .justify_center()
            .child(icon)
    }
}

struct IconsGuidancePage {
    page_ctx: PageContext,
    search_state: Entity<TextBoxState>,
    category: Option<IconCategory>,
    filled: bool,
    icon_size: f32,
    rtl_preview: bool,
    selected: IconName,
    copied_snippet: bool,
    _subscriptions: Vec<Subscription>,
}

impl IconsGuidancePage {
    fn new(page_ctx: PageContext, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search_state = cx.new(|cx| {
            TextBoxState::new(window, cx).placeholder(format!(
                "Search {} Fluent icons by name, Symbol, or hex codepoint...",
                IconName::ALL.len()
            ))
        });
        let sub = cx.subscribe(&search_state, |_, _, event: &TextBoxEvent, cx| {
            if matches!(event, TextBoxEvent::Change) {
                cx.notify();
            }
        });
        Self {
            page_ctx,
            search_state,
            category: None,
            filled: false,
            icon_size: 20.0,
            rtl_preview: false,
            selected: IconName::Back,
            copied_snippet: false,
            _subscriptions: vec![sub],
        }
    }

    fn build_snippet(&self) -> String {
        let icon = self.selected;
        let filled_chain = if self.filled { ".filled(true)" } else { "" };
        let size_px = self.icon_size as u32;
        let mut lines = vec![format!(
            "Icon::new(IconName::{icon:?}){filled_chain}.size(px({size_px}.0))"
        )];
        if let Some(sym) = symbol_for_icon(icon) {
            lines.push(format!(
                "SymbolIcon::new(Symbol::{sym:?}){filled_chain}.size(px({size_px}.0))"
            ));
        }
        if let Some(glyph) = icon.segoe_glyph() {
            lines.push(format!(
                "FontIcon::new('\\u{{{:04X}}}').size(px({size_px}.0)) // Segoe Fluent Icons",
                glyph as u32
            ));
        }
        lines.join("\n")
    }
}

impl Render for IconsGuidancePage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let query = self.search_state.read(cx).value();
        let filtered = filter_icons(query.as_ref(), self.category);
        let preview_dir = if self.rtl_preview {
            Direction::Rtl
        } else {
            theme.layout.direction
        };

        let selected = self.selected;
        let selected_symbol = symbol_for_icon(selected);
        let selected_glyph = selected.segoe_glyph();
        let snippet = self.build_snippet();
        let snippet_for_copy = snippet.clone();
        let code_bg = resolve_color_role(ColorRole::LayerFillAlt, &theme);
        let code_border = resolve_color_role(ColorRole::DividerStrokeDefault, &theme);
        let code_fg = resolve_color_role(ColorRole::TextFillPrimary, &theme);

        // Inspector card for the currently selected icon.
        let inspector = Surface::card_solid().padding(px(16.0)).child(
            StackPanel::vertical()
                .spacing(px(12.0))
                .w_full()
                .child(
                    div()
                        .w_full()
                        .flex_row_dir(cx)
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .gap(px(12.0))
                        .child(
                            div()
                                .flex_row_dir(cx)
                                .items_center()
                                .gap(px(14.0))
                                .child(
                                    ThemeScope::new(
                                        Surface::layer().padding(px(14.0)).child(
                                            Icon::new(selected)
                                                .filled(self.filled)
                                                .size(px(36.0))
                                                .color_spec(ColorRole::AccentTextFillPrimary),
                                        ),
                                    )
                                    .direction(preview_dir),
                                )
                                .child(
                                    StackPanel::vertical()
                                        .spacing(px(2.0))
                                        .child(TextBlock::subtitle(format!(
                                            "IconName::{selected:?}"
                                        )))
                                        .child(TextBlock::caption(format!(
                                            "name: \"{}\" · category: {} · RTL auto-mirror: {}",
                                            selected.name(),
                                            category_label(selected.category()),
                                            if selected.default_mirror_in_rtl() {
                                                "Yes"
                                            } else {
                                                "No"
                                            }
                                        ))),
                                ),
                        )
                        .child(
                            WrapPanel::new()
                                .horizontal_spacing(px(10.0))
                                .vertical_spacing(px(8.0))
                                .child(
                                    Surface::layer().padding(px(10.0)).child(
                                        StackPanel::vertical()
                                            .spacing(px(4.0))
                                            .child(TextBlock::caption("Regular vs Filled"))
                                            .child(
                                                ThemeScope::new(
                                                    div()
                                                        .flex_row_dir(cx)
                                                        .items_center()
                                                        .gap(px(10.0))
                                                        .child(Icon::new(selected).size(px(22.0)))
                                                        .child(
                                                            Icon::new(selected)
                                                                .filled(true)
                                                                .size(px(22.0)),
                                                        ),
                                                )
                                                .direction(preview_dir),
                                            ),
                                    ),
                                )
                                .child(
                                    Surface::layer().padding(px(10.0)).child(
                                        StackPanel::vertical()
                                            .spacing(px(4.0))
                                            .child(TextBlock::caption("SegoeGlyph"))
                                            .child(if let Some(glyph) = selected_glyph {
                                                let mirrored_glyph = (preview_dir
                                                    == Direction::Rtl
                                                    && selected.default_mirror_in_rtl())
                                                .then(|| SegoeGlyph::mirrored_rtl(glyph))
                                                .flatten();
                                                let codepoint_text =
                                                    if let Some(mirrored) = mirrored_glyph {
                                                        format!(
                                                            "U+{:04X} → U+{:04X}",
                                                            glyph as u32, mirrored as u32
                                                        )
                                                    } else {
                                                        format!("U+{:04X}", glyph as u32)
                                                    };
                                                div()
                                                    .flex_row_dir(cx)
                                                    .items_center()
                                                    .gap(px(8.0))
                                                    .child(
                                                        ThemeScope::new(ScopedFontIconPreview {
                                                            glyph,
                                                            mirror_in_rtl: selected
                                                                .default_mirror_in_rtl(),
                                                        })
                                                        .direction(preview_dir),
                                                    )
                                                    .child(TextBlock::body_strong(codepoint_text))
                                                    .into_any_element()
                                            } else {
                                                TextBlock::caption("SVG only").into_any_element()
                                            }),
                                    ),
                                )
                                .child(
                                    Surface::layer().padding(px(10.0)).child(
                                        StackPanel::vertical()
                                            .spacing(px(4.0))
                                            .child(TextBlock::caption("WinUI Symbol"))
                                            .child(if let Some(sym) = selected_symbol {
                                                div()
                                                    .flex_row_dir(cx)
                                                    .items_center()
                                                    .gap(px(8.0))
                                                    .child(
                                                        ThemeScope::new(ScopedSymbolIconPreview {
                                                            symbol: sym,
                                                            filled: self.filled,
                                                        })
                                                        .direction(preview_dir),
                                                    )
                                                    .child(TextBlock::body_strong(format!(
                                                        "Symbol::{sym:?}"
                                                    )))
                                                    .into_any_element()
                                            } else {
                                                TextBlock::caption("No Symbol alias")
                                                    .into_any_element()
                                            }),
                                    ),
                                ),
                        ),
                )
                .child(Divider::horizontal())
                .child(
                    div()
                        .w_full()
                        .flex_row_dir(cx)
                        .items_start()
                        .justify_between()
                        .gap(px(10.0))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .p(px(10.0))
                                .rounded(control_radius())
                                .bg(code_bg)
                                .border_1()
                                .border_color(code_border)
                                .child(
                                    mono_text_style(div().w_full(), TypeRole::Caption, window, cx)
                                        .text_color(code_fg)
                                        .whitespace_normal()
                                        .child(snippet.clone()),
                                ),
                        )
                        .child(
                            Button::new("design-icons-copy-snippet")
                                .accent()
                                .leading_icon(if self.copied_snippet {
                                    IconName::Checkmark
                                } else {
                                    IconName::Copy
                                })
                                .label(if self.copied_snippet {
                                    "Copied"
                                } else {
                                    "Copy Rust"
                                })
                                .accessibility_label(format!(
                                    "Copy Rust snippet for IconName::{selected:?}"
                                ))
                                .accessibility_id("gallery.design.icons.copy")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    cx.write_to_clipboard(ClipboardItem::new_string(
                                        snippet_for_copy.clone(),
                                    ));
                                    this.copied_snippet = true;
                                    cx.notify();
                                })),
                        ),
                ),
        );

        let category_key = match self.category {
            None => "all",
            Some(IconCategory::Navigation) => "navigation",
            Some(IconCategory::Actions) => "actions",
            Some(IconCategory::MediaAndStatus) => "media-status",
            Some(IconCategory::WindowChrome) => "window-chrome",
        };

        let category_bar = SelectorBar::new("design-icons-category")
            .selected_key(category_key)
            .accessibility_label("Filter icons by category")
            .accessibility_id("gallery.design.icons.category")
            .item(
                SelectorBarItem::new("all", format!("All ({})", IconName::ALL.len()))
                    .accessibility_id("gallery.design.icons.category.all"),
            )
            .item(
                SelectorBarItem::new("navigation", "Navigation")
                    .accessibility_id("gallery.design.icons.category.navigation"),
            )
            .item(
                SelectorBarItem::new("actions", "Actions")
                    .accessibility_id("gallery.design.icons.category.actions"),
            )
            .item(
                SelectorBarItem::new("media-status", "Media & Status")
                    .accessibility_id("gallery.design.icons.category.media-status"),
            )
            .item(
                SelectorBarItem::new("window-chrome", "Window Chrome")
                    .accessibility_id("gallery.design.icons.category.window-chrome"),
            )
            .on_select(cx.listener(|this, key: &SharedString, _, cx| {
                this.category = match key.as_ref() {
                    "navigation" => Some(IconCategory::Navigation),
                    "actions" => Some(IconCategory::Actions),
                    "media-status" => Some(IconCategory::MediaAndStatus),
                    "window-chrome" => Some(IconCategory::WindowChrome),
                    _ => None,
                };
                cx.notify();
            }));

        let size_buttons = {
            let mut row = WrapPanel::new()
                .horizontal_spacing(px(6.0))
                .vertical_spacing(px(6.0));
            for size_epx in [16.0_f32, 20.0, 24.0, 32.0] {
                let s = size_epx as u32;
                let this_entity = cx.entity().clone();
                let btn = ToggleButton::new(SharedString::from(format!("design-icons-size-{s}")))
                    .label(format!("{s} epx"))
                    .checked((self.icon_size - size_epx).abs() < 0.5)
                    .accessibility_label(format!("Set icon size to {s} epx"))
                    .accessibility_id(format!("gallery.design.icons.size.{s}"))
                    .on_change(move |_, _, _, cx| {
                        this_entity.update(cx, |this, cx| {
                            this.icon_size = size_epx;
                            this.copied_snippet = false;
                            cx.notify();
                        });
                    });
                row = row.child(btn);
            }
            row
        };

        let this_entity = cx.entity().clone();
        let tiles = filtered.iter().copied().map(|icon| {
            let is_selected = icon == self.selected;
            let slug = icon.name();
            let filled = self.filled;
            let icon_px = px(self.icon_size);
            let entity = this_entity.clone();

            Card::interactive(SharedString::from(format!("design-icon-tile-{slug}")))
                .w(px(116.0))
                .padding(px(10.0))
                .selected(is_selected)
                .accessibility_label(format!("Inspect IconName::{icon:?}"))
                .accessibility_id(format!("gallery.design.icons.tile.{slug}"))
                .on_click(move |_, cx| {
                    entity.update(cx, |this, cx| {
                        this.selected = icon;
                        this.copied_snippet = false;
                        cx.notify();
                    });
                })
                .child(
                    div()
                        .w_full()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            div()
                                .h(px(34.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(Icon::new(icon).filled(filled).size(icon_px)),
                        )
                        .child(TextBlock::caption(slug).truncate(true)),
                )
        });

        let grid = if filtered.is_empty() {
            Surface::card_solid()
                .padding(px(16.0))
                .child(TextBlock::body("No icons match the current search filter."))
                .into_any_element()
        } else {
            ThemeScope::new(
                WrapPanel::new()
                    .horizontal_spacing(px(8.0))
                    .vertical_spacing(px(8.0))
                    .children(tiles),
            )
            .direction(preview_dir)
            .into_any_element()
        };

        let browser_preview = StackPanel::vertical()
            .spacing(px(12.0))
            .w_full()
            .child(
                div()
                    .w_full()
                    .flex_row_dir(cx)
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(px(10.0))
                    .child(
                        div().flex_1().min_w(px(440.0)).child(
                            TextBox::new("design-icons-search", &self.search_state)
                                .leading(
                                    Icon::new(IconName::Search)
                                        .size(px(14.0))
                                        .color_spec(ColorRole::TextFillSecondary),
                                )
                                .accessibility_label("Search Fluent icons")
                                .accessibility_id("gallery.design.icons.search"),
                        ),
                    )
                    .child(TextBlock::caption(format!(
                        "Showing {} of {} IconName SVGs",
                        filtered.len(),
                        IconName::ALL.len()
                    ))),
            )
            .child(category_bar)
            .child(inspector)
            .child(grid);

        let this_filled = cx.entity().clone();
        let this_rtl = cx.entity().clone();
        let browser_example = ControlExample::new(
            "design-icons-browser",
            format!("Fluent UI System Icons catalog ({} icons)", IconName::ALL.len()),
        )
        .description(
            "Every IconName bundles crisp 20×20 Regular & Filled SVGs using fill=\"currentColor\", automatic RTL mirroring for directional glyphs, plus SegoeGlyph & WinUI Symbol metadata.",
        )
        .doc_url(DesignTopic::Icons.doc_url())
        .accessibility_id("gallery.design.icons.browser")
        .source_code(snippet)
        .related_controls(related_topics(&[
            DesignTopic::Typography,
            DesignTopic::Geometry,
            DesignTopic::Accessibility,
        ]))
        .on_related_click(navigate_related(&self.page_ctx))
        .preview(browser_preview)
        .option(
            ToggleSwitch::new("design-icons-filled-toggle")
                .header("Icon variant")
                .on_content("Filled")
                .off_content("Regular")
                .checked(self.filled)
                .accessibility_label("Toggle Filled icon variant")
                .accessibility_id("gallery.design.icons.filled")
                .on_change(move |checked, _, _, cx| {
                    this_filled.update(cx, |this, cx| {
                        this.filled = checked;
                        this.copied_snippet = false;
                        cx.notify();
                    });
                }),
        )
        .option(TextBlock::caption("Preview size:"))
        .option(size_buttons)
        .option(
            ToggleSwitch::new("design-icons-rtl-toggle")
                .header("RTL mirroring preview")
                .on_content("RTL mirrored")
                .off_content("LTR")
                .checked(self.rtl_preview)
                .accessibility_label("Toggle RTL icon mirroring preview")
                .accessibility_id("gallery.design.icons.rtl")
                .on_change(move |rtl, _, _, cx| {
                    this_rtl.update(cx, |this, cx| {
                        this.rtl_preview = rtl;
                        cx.notify();
                    });
                }),
        );

        StackPanel::vertical()
            .spacing(px(20.0))
            .w_full()
            .child(browser_example)
    }
}
