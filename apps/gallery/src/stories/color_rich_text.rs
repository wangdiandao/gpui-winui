//! Gallery story showcasing WinUI 3 `ColorPicker`, `RichTextBlock`, and `MarkdownView`.

use gpui::{
    AccessibleAction, AnyView, App, AppContext as _, Context, InteractiveElement, IntoElement,
    ParentElement as _, Render, Role, SharedString, StatefulInteractiveElement, Styled, Toggled,
    Window, div, px,
};
use gpui_base::LogicalStyledExt as _;
use gpui_winui::{
    Argb, ColorPicker, ColorRole, ControlColors, IconName, MarkdownView, RichParagraph, RichSpan,
    RichTextBlock, Surface, TextBlock, TypeRole, argb_to_hsla, current_winui_theme,
    resolve_color_role,
};

use crate::{StoryEntry, StoryMeta};

/// Metadata and constructor for the Color & Rich Text story.
pub const ENTRY: StoryEntry = StoryEntry {
    meta: StoryMeta {
        id: "color-rich-text",
        title: "Color & Rich Text",
        category: "Color & Text",
        icon: IconName::Color,
        description: "WinUI 3 ColorPicker (2D spectrum, Hue/Alpha sliders, RGB/HSV/Hex), RichTextBlock, and MarkdownView.",
    },
    build: build_view,
};

fn build_view(_window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| ColorRichTextStory::new()).into()
}

const SAMPLE_MARKDOWN: &str = r#"# Fluent Markdown Document

WinUI 3 **MarkdownView** maps Markdown headings onto the official *Windows Type Ramp* and renders links in `AccentTextFillPrimary`, such as [WinUI 3 Documentation](https://learn.microsoft.com/en-us/windows/apps/winui/winui3/).

> Fluent Design layers calm typography, clear borders, and purposeful accent signals so desktop content remains scannable in Light, Dark, and High Contrast themes.

## Key Features

- Full Windows Type Ramp (`Title`, `Subtitle`, `BodyStrong`, `Body`, `Caption`)
- Styled fenced code blocks and inline `ColorRole` spans
- Responsive bordered tables with hover row feedback

```rust
let picker = ColorPicker::new("accent-picker")
    .color(Argb::from_rgb(0x00, 0x78, 0xD4))
    .is_alpha_enabled(true);
```

| Token | Role | Value |
| --- | --- | --- |
| `ControlCornerRadius` | Controls | `4 epx` |
| `OverlayCornerRadius` | Flyouts & Cards | `8 epx` |
| `AccentFillDefault` | Primary Actions | `#0078D4` |
"#;

/// Interactive showcase of `ColorPicker`, `RichTextBlock`, and `MarkdownView`.
pub struct ColorRichTextStory {
    selected_color: Argb,
    alpha_enabled: bool,
    last_clicked_link: Option<SharedString>,
}

impl ColorRichTextStory {
    fn new() -> Self {
        Self {
            selected_color: Argb::from_rgba(0x00, 0x78, 0xD4, 0xFF),
            alpha_enabled: true,
            last_clicked_link: None,
        }
    }
}

impl Render for ColorRichTextStory {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = (*current_winui_theme(window, cx)).clone();
        let border = resolve_color_role(ColorRole::ControlStrokeDefault, &theme);
        let alpha_enabled = self.alpha_enabled;

        let alpha_colors = if alpha_enabled {
            ControlColors::accent(&theme, false, false, false)
        } else {
            ControlColors::standard(&theme, false, false, false)
        };
        let alpha_hover = if alpha_enabled {
            ControlColors::accent(&theme, true, false, false)
        } else {
            ControlColors::standard(&theme, true, false, false)
        };

        let c = self.selected_color;
        let hex_readout = format!(
            "Hex: #{:02X}{:02X}{:02X}{:02X} · RGBA({}, {}, {}, {})",
            c.alpha(),
            c.red(),
            c.green(),
            c.blue(),
            c.red(),
            c.green(),
            c.blue(),
            c.alpha()
        );

        let presets = [
            (
                "Preset Windows Blue",
                "preset-blue",
                "Windows Blue",
                Argb::from_rgb(0x00, 0x78, 0xD4),
            ),
            (
                "Preset Fluent Teal",
                "preset-teal",
                "Fluent Teal",
                Argb::from_rgb(0x00, 0x82, 0x72),
            ),
            (
                "Preset Orchid Plum",
                "preset-plum",
                "Orchid Plum",
                Argb::from_rgb(0x88, 0x17, 0x98),
            ),
            (
                "Preset Crimson Alert",
                "preset-crimson",
                "Crimson",
                Argb::from_rgba(0xC4, 0x2B, 0x1C, 0xCC),
            ),
        ];

        let link_status = self.last_clicked_link.as_ref().map_or_else(
            || SharedString::new_static("Click a link in MarkdownView to capture its URL."),
            |url| SharedString::from(format!("Last clicked link: {url}")),
        );

        let entity = cx.entity().downgrade();

        div()
            .flex()
            .flex_col()
            .gap(px(16.0))
            .w_full()
            .child(
                Surface::card()
                    .padding(px(16.0))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(12.0))
                            .child(
                                div()
                                    .flex_row_dir(cx)
                                    .items_center()
                                    .justify_between()
                                    .child(TextBlock::subtitle("ColorPicker"))
                                    .child(
                                        div()
                                            .id("crt-alpha-toggle")
                                            .role(Role::Button)
                                            .aria_label("Toggle ColorPicker Alpha Channel")
                                            .accessibility_id(
                                                "gallery.color-rich-text.alpha-toggle",
                                            )
                                            .aria_toggled(if alpha_enabled {
                                                Toggled::True
                                            } else {
                                                Toggled::False
                                            })
                                            .focusable()
                                            .cursor_pointer()
                                            .h(px(theme.layout.metrics().control_height))
                                            .px(px(12.0))
                                            .rounded(px(4.0))
                                            .bg(alpha_colors.background)
                                            .text_color(alpha_colors.foreground)
                                            .border(alpha_colors.border.stroke_width)
                                            .border_color(alpha_colors.border.top)
                                            .hover(move |s| s.bg(alpha_hover.background))
                                            .flex()
                                            .items_center()
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.alpha_enabled = !this.alpha_enabled;
                                                cx.notify();
                                                window.refresh();
                                            }))
                                            .on_a11y_action(AccessibleAction::Click, {
                                                let entity = cx.entity().downgrade();
                                                move |_, window, cx| {
                                                    let _ = entity.update(cx, |this, cx| {
                                                        this.alpha_enabled = !this.alpha_enabled;
                                                        cx.notify();
                                                    });
                                                    window.refresh();
                                                }
                                            })
                                            .child(if alpha_enabled {
                                                "Alpha: Enabled"
                                            } else {
                                                "Alpha: Disabled"
                                            }),
                                    ),
                            )
                            .child(
                                div()
                                    .flex_row_dir(cx)
                                    .flex_wrap()
                                    .items_start()
                                    .gap(px(20.0))
                                    .child(
                                        ColorPicker::new("crt-color-picker")
                                            .color(self.selected_color)
                                            .is_alpha_enabled(alpha_enabled)
                                            .accessibility_label("Showcase ColorPicker")
                                            .accessibility_id(
                                                "gallery.color-rich-text.color-picker",
                                            )
                                            .on_change(cx.listener(|this, color: &Argb, _, cx| {
                                                this.selected_color = *color;
                                                cx.notify();
                                            })),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap(px(10.0))
                                            .child(TextBlock::body_strong("Live Readout & Presets"))
                                            .child(
                                                div()
                                                    .flex_row_dir(cx)
                                                    .items_center()
                                                    .gap(px(8.0))
                                                    .child(
                                                        div()
                                                            .size(px(28.0))
                                                            .rounded(px(4.0))
                                                            .bg(argb_to_hsla(self.selected_color))
                                                            .border_1()
                                                            .border_color(border),
                                                    )
                                                    .child(TextBlock::body(hex_readout)),
                                            )
                                            .child(
                                                div()
                                                    .flex_row_dir(cx)
                                                    .flex_wrap()
                                                    .gap(px(8.0))
                                                    .children(presets.into_iter().map(
                                                        |(a11y_label, slug, title, argb)| {
                                                            let btn_colors =
                                                                ControlColors::standard(
                                                                    &theme, false, false, false,
                                                                );
                                                            let btn_hover =
                                                                ControlColors::standard(
                                                                    &theme, true, false, false,
                                                                );
                                                            div()
                                                                .id(slug)
                                                                .role(Role::Button)
                                                                .aria_label(a11y_label)
                                                                .accessibility_id(SharedString::from(
                                                                    format!(
                                                                        "gallery.color-rich-text.{slug}"
                                                                    ),
                                                                ))
                                                                .focusable()
                                                                .cursor_pointer()
                                                                .h(px(theme
                                                                    .layout
                                                                    .metrics()
                                                                    .control_height))
                                                                .px(px(10.0))
                                                                .rounded(px(4.0))
                                                                .bg(btn_colors.background)
                                                                .text_color(btn_colors.foreground)
                                                                .border(
                                                                    btn_colors.border.stroke_width,
                                                                )
                                                                .border_color(btn_colors.border.top)
                                                                .hover(move |s| {
                                                                    s.bg(btn_hover.background)
                                                                })
                                                                .flex_row_dir(cx)
                                                                .items_center()
                                                                .gap(px(6.0))
                                                                .on_click(cx.listener(
                                                                    move |this, _, window, cx| {
                                                                        this.selected_color = argb;
                                                                        cx.notify();
                                                                        window.refresh();
                                                                    },
                                                                ))
                                                                .on_a11y_action(
                                                                    AccessibleAction::Click,
                                                                    {
                                                                        let entity =
                                                                            cx.entity().downgrade();
                                                                        move |_, window, cx| {
                                                                            let _ = entity.update(
                                                                                cx,
                                                                                |this, cx| {
                                                                                    this.selected_color =
                                                                                        argb;
                                                                                    cx.notify();
                                                                                },
                                                                            );
                                                                            window.refresh();
                                                                        }
                                                                    },
                                                                )
                                                                .child(
                                                                    div()
                                                                        .size(px(14.0))
                                                                        .rounded(px(3.0))
                                                                        .bg(argb_to_hsla(argb))
                                                                        .border_1()
                                                                        .border_color(border),
                                                                )
                                                                .child(title)
                                                        },
                                                    )),
                                            ),
                                    ),
                            ),
                    ),
            )
            .child(
                Surface::card()
                    .padding(px(16.0))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(10.0))
                            .child(TextBlock::subtitle("RichTextBlock"))
                            .child(
                                RichTextBlock::new("crt-rich-text-block")
                                    .accessibility_label("Showcase RichTextBlock")
                                    .accessibility_id("gallery.color-rich-text.rich-text-block")
                                    .paragraph(RichParagraph::heading(
                                        TypeRole::BodyLargeStrong,
                                        "Selectable Multi-Paragraph Rich Text",
                                    ))
                                    .paragraph(
                                        RichParagraph::new()
                                            .span(RichSpan::new("WinUI 3 "))
                                            .span(RichSpan::bold("RichTextBlock"))
                                            .span(RichSpan::new(" supports "))
                                            .span(RichSpan::italic("italic emphasis"))
                                            .span(RichSpan::new(", "))
                                            .span(RichSpan::accent("accented references"))
                                            .span(RichSpan::new(", "))
                                            .span(RichSpan::code("inline code tokens"))
                                            .span(RichSpan::new(", and "))
                                            .span(
                                                RichSpan::new("strikethrough")
                                                    .with_strikethrough(true)
                                                    .with_color(ColorRole::TextFillSecondary),
                                            )
                                            .span(RichSpan::new(" across selectable runs.")),
                                    )
                                    .paragraph(
                                        RichParagraph::new()
                                            .type_role(TypeRole::Caption)
                                            .span(
                                                RichSpan::new(
                                                    "Tip: Drag across paragraphs and press Ctrl+C to copy formatted plain text.",
                                                )
                                                .with_color(ColorRole::TextFillSecondary),
                                            ),
                                    ),
                            ),
                    ),
            )
            .child(
                Surface::card()
                    .padding(px(16.0))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(10.0))
                            .child(TextBlock::subtitle("MarkdownView"))
                            .child(TextBlock::caption(link_status))
                            .child(
                                MarkdownView::new("crt-markdown-view", SAMPLE_MARKDOWN)
                                    .accessibility_label("Showcase MarkdownView")
                                    .accessibility_id("gallery.color-rich-text.markdown-view")
                                    .on_link_click(move |url, _event, _window, cx| {
                                        let url = url.clone();
                                        let _ = entity.update(cx, |this, cx| {
                                            this.last_clicked_link = Some(url);
                                            cx.notify();
                                        });
                                    }),
                            ),
                    ),
            )
    }
}
