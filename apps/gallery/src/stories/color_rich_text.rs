//! Interactive Gallery story showcasing WinUI 3 `ColorPicker` (with Box vs Ring spectrum
//! shape & `is_more_button_visible`), `RichEditBox`, `RichTextBlock`, and `MarkdownView`
//! wrapped in [`ControlExample`] cards.

use gpui::{
    AnyView, App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render,
    SharedString, Styled, Window, div, px,
};
use gpui_winui::{
    Argb, Border, Button, ColorPicker, ColorRole, ColorSpectrumShape, CornerRadiusRole, IconName,
    MarkdownView, RichEditBox, RichEditBoxState, RichEditDocument, RichEditSpan, RichParagraph,
    RichSpan, RichTextBlock, RichTextFormat, StackPanel, TextBlock, TypeRole, WrapPanel,
    argb_to_hsla,
};

use crate::{
    ControlExample, StoryEntry, StoryMeta,
    stories::helpers::{
        option_checkbox, option_choice_button, option_choice_group, story_examples,
    },
};

/// Metadata and constructor for the Color & Rich Text story.
pub const ENTRY: StoryEntry = StoryEntry {
    meta: StoryMeta {
        id: "color-rich-text",
        title: "Color & Rich Text",
        category: "Color & Rich Text",
        icon: IconName::Color,
        description: "WinUI 3 ColorPicker (Box/Ring spectrum, alpha slider, More details toggle), RichEditBox, RichTextBlock, and MarkdownView.",
    },
    build: build_view,
};

const SAMPLE_MARKDOWN: &str = "\
## WinUI 3 MarkdownView

Fluent typography and semantic color roles power **bold**, *italic*, and `inline code` blocks.

- Adapts automatically to Light, Dark, and High Contrast themes
- Clickable links: [WinUI 3 Docs](https://learn.microsoft.com/en-us/windows/apps/winui/winui3/)
- Styled blockquotes and fenced Rust snippets
";

fn build_view(window: &mut Window, cx: &mut App) -> AnyView {
    build_for_control(None, window, cx)
}

pub(crate) fn build_for_control(
    focus_control: Option<&'static str>,
    _window: &mut Window,
    cx: &mut App,
) -> AnyView {
    cx.new(|cx| ColorRichTextStory::new(focus_control, cx))
        .into()
}

/// Interactive showcase for `ColorPicker`, `RichEditBox`, `RichTextBlock`, and `MarkdownView`.
pub struct ColorRichTextStory {
    focus_control: Option<&'static str>,
    selected_color: Argb,
    spectrum_shape: ColorSpectrumShape,
    alpha_enabled: bool,
    more_button_visible: bool,
    more_expanded: bool,
    hex_visible: bool,
    rich_edit_state: Entity<RichEditBoxState>,
    rich_show_toolbar: bool,
    last_clicked_link: Option<SharedString>,
}

impl ColorRichTextStory {
    fn new(focus_control: Option<&'static str>, cx: &mut Context<Self>) -> Self {
        let doc = RichEditDocument::from_spans([
            RichEditSpan::new("Style text with "),
            RichEditSpan::formatted("Bold", RichTextFormat::new().with_bold(true)),
            RichEditSpan::new(", "),
            RichEditSpan::formatted("Italic", RichTextFormat::new().with_italic(true)),
            RichEditSpan::new(", "),
            RichEditSpan::formatted("Underline", RichTextFormat::new().with_underline(true)),
            RichEditSpan::new(", or "),
            RichEditSpan::formatted(
                "Accent Foreground",
                RichTextFormat::new().with_foreground(ColorRole::AccentTextFillPrimary),
            ),
            RichEditSpan::new("."),
        ]);
        let rich_edit_state = cx.new(|cx| RichEditBoxState::with_document(doc, cx));

        Self {
            focus_control,
            selected_color: Argb::from_rgb(0x00, 0x78, 0xD4),
            spectrum_shape: ColorSpectrumShape::Box,
            alpha_enabled: true,
            more_button_visible: true,
            more_expanded: true,
            hex_visible: true,
            rich_edit_state,
            rich_show_toolbar: true,
            last_clicked_link: None,
        }
    }
}

impl Render for ColorRichTextStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity().clone();
        let c = self.selected_color;
        let hex_readout = if self.alpha_enabled {
            format!(
                "#{:02X}{:02X}{:02X}{:02X} · RGBA({}, {}, {}, {})",
                c.alpha(),
                c.red(),
                c.green(),
                c.blue(),
                c.red(),
                c.green(),
                c.blue(),
                c.alpha()
            )
        } else {
            format!(
                "#{:02X}{:02X}{:02X} · RGB({}, {}, {})",
                c.red(),
                c.green(),
                c.blue(),
                c.red(),
                c.green(),
                c.blue()
            )
        };

        let presets = [
            ("Fluent Blue", "blue", Argb::from_rgb(0x00, 0x78, 0xD4)),
            ("Emerald", "green", Argb::from_rgb(0x10, 0x7C, 0x10)),
            ("Crimson", "red", Argb::from_rgb(0xD1, 0x34, 0x38)),
            ("Amber", "amber", Argb::from_rgb(0xCA, 0x50, 0x10)),
            ("Plum", "plum", Argb::from_rgb(0x88, 0x17, 0x98)),
        ];

        // 1. ColorPicker (Box vs Ring + is_more_button_visible)
        let color_picker_example =
            ControlExample::new("ex-color-picker", "ColorPicker (Box vs Ring & More Details)")
                .description(
                    "Interactive 2D HSV ColorPicker supporting rectangular Box and circular Ring spectra, Hue/Value & Alpha sliders, and collapsible RGB/HSV/Hex inputs.",
                )
                .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/color-picker")
                .source_code(
                    "ColorPicker::new(\"accent\")\n\
                     \x20   .color(selected)\n\
                     \x20   .color_spectrum_shape(ColorSpectrumShape::Ring)\n\
                     \x20   .is_alpha_enabled(true)\n\
                     \x20   .is_more_button_visible(true)\n\
                     \x20   .on_change(|argb, _, _| { /* update color */ });",
                )
                .preview(
                    StackPanel::vertical()
                        .spacing(px(14.0))
                        .child(
                            ColorPicker::new("crt-color-picker")
                                .color(self.selected_color)
                                .color_spectrum_shape(self.spectrum_shape)
                                .is_alpha_enabled(self.alpha_enabled)
                                .is_hex_input_visible(self.hex_visible)
                                .is_more_button_visible(self.more_button_visible)
                                .is_more_expanded(self.more_expanded)
                                .accessibility_label("Showcase ColorPicker")
                                .accessibility_id("gallery.color-rich-text.color-picker")
                                .on_change(cx.listener(|this, color: &Argb, _, cx| {
                                    this.selected_color = *color;
                                    cx.notify();
                                })),
                        )
                        .child(
                            StackPanel::horizontal()
                                .spacing(px(10.0))
                                .child(
                                    Border::new()
                                        .background_hsla(argb_to_hsla(self.selected_color))
                                        .border_color_spec(ColorRole::ControlStrokeDefault)
                                        .border_thickness(px(1.0))
                                        .corner_radius(CornerRadiusRole::Control)
                                        .child(div().size(px(24.0))),
                                )
                                .child(TextBlock::body_strong(hex_readout)),
                        )
                        .child(
                            WrapPanel::new()
                                .horizontal_spacing(px(8.0))
                                .vertical_spacing(px(6.0))
                                .children(presets.into_iter().map(|(label, slug, argb)| {
                                    Button::new(SharedString::from(format!("crt-preset-{slug}")))
                                        .label(label)
                                        .accessibility_id(format!(
                                            "gallery.color-rich-text.preset.{slug}"
                                        ))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.selected_color = argb;
                                            cx.notify();
                                        }))
                                })),
                        ),
                )
                .option(option_choice_group(
                    "ColorSpectrumShape",
                    [
                        ("Box", ColorSpectrumShape::Box, "box"),
                        ("Ring", ColorSpectrumShape::Ring, "ring"),
                    ]
                    .into_iter()
                    .map(|(label, shape, slug)| {
                        let entity = entity.clone();
                        option_choice_button(
                            SharedString::from(format!("opt-cp-shape-{slug}")),
                            format!("gallery.color-rich-text.opt.shape-{slug}"),
                            label,
                            self.spectrum_shape == shape,
                            move |_, cx| {
                                entity.update(cx, |this, cx| {
                                    this.spectrum_shape = shape;
                                    cx.notify();
                                });
                            },
                        )
                    }),
                ))
                .option(option_checkbox(
                    "opt-cp-alpha",
                    "gallery.color-rich-text.opt.alpha",
                    "IsAlphaEnabled",
                    self.alpha_enabled,
                    {
                        let entity = entity.clone();
                        move |checked, _, cx| {
                            entity.update(cx, |this, cx| {
                                this.alpha_enabled = checked;
                                cx.notify();
                            });
                        }
                    },
                ))
                .option(option_checkbox(
                    "opt-cp-more-btn",
                    "gallery.color-rich-text.opt.more-btn",
                    "IsMoreButtonVisible",
                    self.more_button_visible,
                    {
                        let entity = entity.clone();
                        move |checked, _, cx| {
                            entity.update(cx, |this, cx| {
                                this.more_button_visible = checked;
                                cx.notify();
                            });
                        }
                    },
                ))
                .option(option_checkbox(
                    "opt-cp-more-exp",
                    "gallery.color-rich-text.opt.more-exp",
                    "More details expanded",
                    self.more_expanded,
                    {
                        let entity = entity.clone();
                        move |checked, _, cx| {
                            entity.update(cx, |this, cx| {
                                this.more_expanded = checked;
                                cx.notify();
                            });
                        }
                    },
                ))
                .option(option_checkbox(
                    "opt-cp-hex",
                    "gallery.color-rich-text.opt.hex",
                    "IsHexInputVisible",
                    self.hex_visible,
                    {
                        let entity = entity.clone();
                        move |checked, _, cx| {
                            entity.update(cx, |this, cx| {
                                this.hex_visible = checked;
                                cx.notify();
                            });
                        }
                    },
                ));

        // 2. RichEditBox
        let rich_edit_example = ControlExample::new("ex-crt-rich-edit", "RichEditBox")
            .description("Attributed rich-text editor with live formatting toolbar and Undo/Redo.")
            .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/rich-edit-box")
            .source_code(
                "RichEditBox::new(\"notes\", &rich_state)\n\
                 \x20   .header(\"Rich Notes\")\n\
                 \x20   .show_toolbar(true)\n\
                 \x20   .min_height(px(110.0));",
            )
            .preview(
                RichEditBox::new("crt-rich-edit-box", &self.rich_edit_state)
                    .header("Rich Text Editor")
                    .show_toolbar(self.rich_show_toolbar)
                    .min_height(px(110.0))
                    .accessibility_label("Color Story RichEditBox")
                    .accessibility_id("gallery.color-rich-text.rich-edit-box"),
            )
            .option(option_checkbox(
                "opt-crt-rich-toolbar",
                "gallery.color-rich-text.opt.rich-toolbar",
                "Show toolbar",
                self.rich_show_toolbar,
                {
                    let entity = entity.clone();
                    move |checked, _, cx| {
                        entity.update(cx, |this, cx| {
                            this.rich_show_toolbar = checked;
                            cx.notify();
                        });
                    }
                },
            ));

        // 3. RichTextBlock & MarkdownView
        let rich_text_example = ControlExample::new("ex-crt-rich-markdown", "RichTextBlock & MarkdownView")
            .description("Selectable multi-paragraph RichTextBlock and CommonMark MarkdownView.")
            .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/rich-text-block")
            .source_code(
                "RichTextBlock::new(\"rtb\").paragraph(RichParagraph::new().span(RichSpan::accent(\"Fluent\")));\n\
                 MarkdownView::new(\"md\", SAMPLE_MARKDOWN);",
            )
            .preview(
                StackPanel::vertical()
                    .spacing(px(14.0))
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
                                    .span(RichSpan::new(", and "))
                                    .span(RichSpan::code("inline code tokens"))
                                    .span(RichSpan::new(".")),
                            ),
                    )
                    .child(
                        MarkdownView::new("crt-markdown-view", SAMPLE_MARKDOWN)
                            .accessibility_label("Showcase MarkdownView")
                            .accessibility_id("gallery.color-rich-text.markdown-view")
                            .on_link_click({
                                let entity = entity.clone();
                                move |url, _, _, cx| {
                                    let url = url.clone();
                                    entity.update(cx, |this, cx| {
                                        this.last_clicked_link = Some(url);
                                        cx.notify();
                                    });
                                }
                            }),
                    )
                    .child(TextBlock::caption(format!(
                        "Last clicked link: {}",
                        self.last_clicked_link.as_deref().unwrap_or("none")
                    ))),
            );

        story_examples(
            self.focus_control,
            vec![
                (&["color-picker"], color_picker_example),
                (&["rich-edit-box"], rich_edit_example),
                (&["rich-text-block", "markdown-view"], rich_text_example),
            ],
        )
    }
}
