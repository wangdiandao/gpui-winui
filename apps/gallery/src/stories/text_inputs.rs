//! Interactive showcase of WinUI 3 text display, text input, and rich-text controls
//! wrapped in [`ControlExample`] cards: `TextBlock`, `TextBox`, `PasswordBox`,
//! `AutoSuggestBox`, `NumberBox`, `RichEditBox`, `RichTextBlock`, and `MarkdownView`.

use gpui::{
    AnyView, App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render,
    SharedString, Styled, Subscription, Window, div, px,
};
use gpui_winui::{
    AutoSuggestBox, AutoSuggestItem, ColorRole, Divider, Icon, IconName, MarkdownView,
    MultiLineTextBoxState, NumberBox, PasswordBox, PasswordRevealMode, RichEditBox,
    RichEditBoxState, RichEditDocument, RichEditSpan, RichParagraph, RichSpan, RichTextBlock,
    RichTextFormat, SpinButtonPlacementMode, StackPanel, TextBlock, TextBox, TextBoxEvent,
    TextBoxState, TextTrimming, TypeRole, WrapPanel,
};

use crate::{
    ControlExample, StoryEntry, StoryMeta,
    stories::helpers::{
        density_scope, option_checkbox, option_choice_button, option_choice_group, story_examples,
    },
};

/// Metadata and constructor for the Text & Inputs Gallery story.
pub const ENTRY: StoryEntry = StoryEntry {
    meta: StoryMeta {
        id: "text-inputs",
        title: "Text & Inputs",
        category: "Text & Inputs",
        icon: IconName::Edit,
        description: "Windows Type Ramp TextBlock, TextBox, PasswordBox (hold-to-Peek), AutoSuggestBox, NumberBox, RichEditBox, RichTextBlock, and MarkdownView.",
    },
    build: build_view,
};

const CATALOG_ITEMS: &[(&str, &str, IconName)] = &[
    ("button", "Button", IconName::Sparkle),
    ("togglebutton", "ToggleButton", IconName::Pin),
    ("textbox", "TextBox", IconName::Edit),
    ("passwordbox", "PasswordBox", IconName::Lock),
    ("autosuggestbox", "AutoSuggestBox", IconName::Search),
    ("numberbox", "NumberBox", IconName::Calculator),
    ("richeditbox", "RichEditBox", IconName::Bold),
    ("expander", "Expander", IconName::ChevronDown),
    ("splitview", "SplitView", IconName::Navigation),
    ("scrollview", "ScrollView", IconName::ZoomIn),
    ("personpicture", "PersonPicture", IconName::Person),
    ("infobar", "InfoBar", IconName::Info),
    ("progressbar", "ProgressBar", IconName::Sync),
    ("progressring", "ProgressRing", IconName::Refresh),
    ("tooltip", "ToolTip", IconName::QuestionCircle),
];

const SAMPLE_MARKDOWN: &str = "\
## Fluent Markdown Showcase

WinUI 3 **MarkdownView** renders *headings*, **bold**, *italic*, and `inline code` with semantic Fluent tokens.

- Supports bullet lists, blockquotes, and [Microsoft Learn](https://learn.microsoft.com/en-us/windows/apps/winui/winui3/) links
- Adapts live to Light, Dark, and High Contrast themes

> Tip: Use `TextBlock` for single-style labels and `RichEditBox` for interactive formatted authoring.
";

fn build_view(window: &mut Window, cx: &mut App) -> AnyView {
    build_for_control(None, window, cx)
}

pub(crate) fn build_for_control(
    focus_control: Option<&'static str>,
    window: &mut Window,
    cx: &mut App,
) -> AnyView {
    cx.new(|cx| TextInputsStory::new(focus_control, window, cx))
        .into()
}

/// Interactive Gallery page for WinUI 3 typography, text inputs, and rich text.
pub struct TextInputsStory {
    focus_control: Option<&'static str>,
    // TextBlock options
    text_selectable: bool,
    text_trim_ellipsis: bool,
    // TextBox
    single_line: Entity<TextBoxState>,
    validated_email: Entity<TextBoxState>,
    multiline: Entity<MultiLineTextBoxState>,
    textbox_disabled: bool,
    textbox_compact: bool,
    // PasswordBox
    password_state: Entity<TextBoxState>,
    password_mode: PasswordRevealMode,
    password_disabled: bool,
    // AutoSuggestBox
    auto_suggest: Entity<TextBoxState>,
    auto_suggest_disabled: bool,
    last_chosen: Option<SharedString>,
    last_submitted: Option<SharedString>,
    // NumberBox
    number_state: Entity<TextBoxState>,
    number_spin_mode: SpinButtonPlacementMode,
    number_value: f64,
    number_disabled: bool,
    number_compact: bool,
    // RichEditBox
    rich_edit_state: Entity<RichEditBoxState>,
    rich_show_toolbar: bool,
    rich_read_only: bool,
    rich_disabled: bool,
    // MarkdownView
    last_clicked_link: Option<SharedString>,
    _subscriptions: Vec<Subscription>,
}

impl TextInputsStory {
    fn new(
        focus_control: Option<&'static str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let single_line = cx.new(|cx| {
            TextBoxState::new(window, cx)
                .placeholder("Type your display name...")
                .default_value("Fluent Desktop")
        });
        let validated_email = cx.new(|cx| {
            TextBoxState::new(window, cx)
                .placeholder("name@contoso.com")
                .default_value("invalid-email")
        });
        let multiline = cx.new(|cx| {
            MultiLineTextBoxState::new(window, cx)
                .rows(3)
                .soft_wrap(true)
                .placeholder("Write multi-line release notes...")
                .default_value(
                    "Windows 11 Fluent Design System\nLine 2: Directional elevation borders",
                )
        });
        let password_state = cx.new(|cx| {
            TextBoxState::new(window, cx)
                .masked(true)
                .placeholder("Enter account password")
                .default_value("WinUI3!Secret")
        });
        let auto_suggest = cx.new(|cx| {
            TextBoxState::new(window, cx).placeholder("Search WinUI controls (e.g. Box, Info)...")
        });
        let number_state = cx.new(|cx| {
            TextBoxState::new(window, cx)
                .placeholder("0..100")
                .default_value("24")
        });

        let initial_doc = RichEditDocument::from_spans([
            RichEditSpan::new("WinUI 3 "),
            RichEditSpan::formatted("RichEditBox", RichTextFormat::new().with_bold(true)),
            RichEditSpan::new(" supports "),
            RichEditSpan::formatted("bold", RichTextFormat::new().with_bold(true)),
            RichEditSpan::new(", "),
            RichEditSpan::formatted("italic", RichTextFormat::new().with_italic(true)),
            RichEditSpan::new(", "),
            RichEditSpan::formatted("underline", RichTextFormat::new().with_underline(true)),
            RichEditSpan::new(", alignment, and multi-step Undo/Redo."),
        ]);
        let rich_edit_state = cx.new(|cx| RichEditBoxState::with_document(initial_doc, cx));

        let mut subscriptions = Vec::new();
        for entity in [
            &single_line,
            &validated_email,
            &password_state,
            &auto_suggest,
            &number_state,
        ] {
            subscriptions.push(
                cx.subscribe(entity, |_this, _state, event: &TextBoxEvent, cx| {
                    if matches!(
                        event,
                        TextBoxEvent::Change | TextBoxEvent::Focus | TextBoxEvent::Blur
                    ) {
                        cx.notify();
                    }
                }),
            );
        }
        subscriptions.push(
            cx.subscribe(&multiline, |_this, _state, event: &TextBoxEvent, cx| {
                if matches!(
                    event,
                    TextBoxEvent::Change | TextBoxEvent::Focus | TextBoxEvent::Blur
                ) {
                    cx.notify();
                }
            }),
        );

        Self {
            focus_control,
            text_selectable: true,
            text_trim_ellipsis: true,
            single_line,
            validated_email,
            multiline,
            textbox_disabled: false,
            textbox_compact: false,
            password_state,
            password_mode: PasswordRevealMode::Peek,
            password_disabled: false,
            auto_suggest,
            auto_suggest_disabled: false,
            last_chosen: None,
            last_submitted: None,
            number_state,
            number_spin_mode: SpinButtonPlacementMode::Inline,
            number_value: 24.0,
            number_disabled: false,
            number_compact: false,
            rich_edit_state,
            rich_show_toolbar: true,
            rich_read_only: false,
            rich_disabled: false,
            last_clicked_link: None,
            _subscriptions: subscriptions,
        }
    }

    fn filtered_suggestions(&self, cx: &App) -> Vec<AutoSuggestItem> {
        let query = self.auto_suggest.read(cx).value().to_ascii_lowercase();
        CATALOG_ITEMS
            .iter()
            .filter(|(_, label, _)| query.is_empty() || label.to_ascii_lowercase().contains(&query))
            .map(|(id, label, icon)| {
                AutoSuggestItem::new(*id, *label)
                    .detail("WinUI 3 Control")
                    .icon(*icon)
            })
            .collect()
    }
}

impl Render for TextInputsStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity().clone();
        let single_val = self.single_line.read(cx).value();
        let email_val = self.validated_email.read(cx).value();
        let email_error = (!email_val.is_empty() && !email_val.contains('@'))
            .then(|| SharedString::new_static("Enter a valid email address containing '@'."));
        let multi_lines_count = self.multiline.read(cx).value().lines().count().max(1);
        let password_len = self.password_state.read(cx).value().chars().count();
        let suggest_query = self.auto_suggest.read(cx).value();
        let suggestions = self.filtered_suggestions(cx);
        let rich_chars = self.rich_edit_state.read(cx).document().char_count();

        // 1. TextBlock
        let text_block_example = ControlExample::new("ex-text-block", "TextBlock (Windows Type Ramp)")
            .description("Non-editable text across all 9 Windows 11 Type Ramp roles, ellipsis trimming, and selection.")
            .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/text-block")
            .source_code(
                "TextBlock::title(\"Page Title\");\n\
                 TextBlock::body(\"Selectable body copy\").selectable(true);\n\
                 TextBlock::body(\"Long line...\").trimming(TextTrimming::CharacterEllipsis);",
            )
            .preview(
                StackPanel::vertical()
                    .spacing(px(12.0))
                    .child(TextBlock::title("Title · 28/36 SemiBold"))
                    .child(TextBlock::subtitle("Subtitle · 20/28 SemiBold"))
                    .child(TextBlock::body_large_strong("BodyLargeStrong · 18/24 SemiBold"))
                    .child(TextBlock::body_strong("BodyStrong · 14/20 SemiBold"))
                    .child({
                        let tb = TextBlock::body(
                            "Body · 14/20 Regular — drag across this text when selection is enabled.",
                        );
                        if self.text_selectable {
                            tb.selectable("story-textblock-selectable")
                        } else {
                            tb
                        }
                    })
                    .child(TextBlock::caption("Caption · 12/16 Regular — secondary metadata"))
                    .child(div().py(px(4.0)).child(Divider::horizontal()))
                    .child(
                        div().w(px(280.0)).child(
                            TextBlock::body(
                                "Truncated single-line TextBlock with CharacterEllipsis trimming when constrained.",
                            )
                            .trimming(if self.text_trim_ellipsis {
                                TextTrimming::CharacterEllipsis
                            } else {
                                TextTrimming::None
                            }),
                        ),
                    ),
            )
            .option(option_checkbox(
                "opt-text-selectable",
                "gallery.text-inputs.opt.selectable",
                "IsTextSelectionEnabled",
                self.text_selectable,
                {
                    let view = view.clone();
                    move |checked, _, cx| {
                        view.update(cx, |this, cx| {
                            this.text_selectable = checked;
                            cx.notify();
                        });
                    }
                },
            ))
            .option(option_checkbox(
                "opt-text-trim",
                "gallery.text-inputs.opt.trim",
                "CharacterEllipsis",
                self.text_trim_ellipsis,
                {
                    let view = view.clone();
                    move |checked, _, cx| {
                        view.update(cx, |this, cx| {
                            this.text_trim_ellipsis = checked;
                            cx.notify();
                        });
                    }
                },
            ));

        // 2. TextBox
        let mut email_box = TextBox::new("story-textbox-validation", &self.validated_email)
            .header("Work Email (Validation)")
            .placeholder("name@contoso.com")
            .description("Type an '@' symbol to clear the validation error.")
            .leading(Icon::new(IconName::Mail).size(px(14.0)))
            .disabled(self.textbox_disabled)
            .accessibility_label("Validated Email TextBox")
            .accessibility_id("gallery.text-inputs.validation");
        if let Some(err) = email_error {
            email_box = email_box.error(err);
        }

        let textbox_example = ControlExample::new("ex-text-box", "TextBox (Single-line, Validation & Multiline)")
            .description("WinUI 3 text inputs with animated TextControlElevationBorder accent focus underline, clear button, and validation state.")
            .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/text-box")
            .source_code(
                "TextBox::new(\"name\", &state)\n\
                 \x20   .header(\"Display Name\")\n\
                 \x20   .placeholder(\"Type your display name...\")\n\
                 \x20   .clearable(true);",
            )
            .preview(density_scope(
                self.textbox_compact,
                StackPanel::vertical()
                    .spacing(px(16.0))
                    .child(
                        WrapPanel::new()
                            .horizontal_spacing(px(16.0))
                            .vertical_spacing(px(16.0))
                            .child(
                                div().w(px(260.0)).pb(px(4.0)).child(
                                    TextBox::new("story-textbox-single", &self.single_line)
                                        .header("Display Name")
                                        .placeholder("Type your display name...")
                                        .clear_button(true)
                                        .disabled(self.textbox_disabled)
                                        .accessibility_label("Display Name TextBox")
                                        .accessibility_id("gallery.text-inputs.single-line"),
                                ),
                            )
                            .child(div().w(px(280.0)).pb(px(4.0)).child(email_box)),
                    )
                    .child(
                        div().w_full().max_w(px(532.0)).child(
                            TextBox::multiline("story-textbox-multiline", &self.multiline)
                                .header("Release Notes (Multiline)")
                                .placeholder("Write multi-line notes...")
                                .disabled(self.textbox_disabled)
                                .accessibility_label("Release Notes Multiline TextBox")
                                .accessibility_id("gallery.text-inputs.multiline"),
                        ),
                    )
                    .child(TextBlock::caption(format!(
                        "Value: \"{single_val}\" · Multiline lines: {multi_lines_count}"
                    ))),
            ))
            .option(option_checkbox(
                "opt-textbox-disabled",
                "gallery.text-inputs.opt.textbox-disabled",
                "Disable inputs",
                self.textbox_disabled,
                {
                    let view = view.clone();
                    move |checked, _, cx| {
                        view.update(cx, |this, cx| {
                            this.textbox_disabled = checked;
                            cx.notify();
                        });
                    }
                },
            ))
            .option(option_checkbox(
                "opt-textbox-compact",
                "gallery.text-inputs.opt.textbox-compact",
                "Compact density",
                self.textbox_compact,
                {
                    let view = view.clone();
                    move |checked, _, cx| {
                        view.update(cx, |this, cx| {
                            this.textbox_compact = checked;
                            cx.notify();
                        });
                    }
                },
            ));

        // 3. PasswordBox (Hold-to-Peek)
        let password_example = ControlExample::new("ex-password-box", "PasswordBox (Hold-to-Peek Reveal)")
            .description("Masked secret input supporting WinUI 3 press-and-hold Peek reveal (mouse/Space), Hidden, and Visible modes.")
            .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/password-box")
            .source_code(
                "PasswordBox::new(\"pw\", &state)\n\
                 \x20   .header(\"Account Password\")\n\
                 \x20   .reveal_mode(PasswordRevealMode::Peek);",
            )
            .preview(
                StackPanel::vertical()
                    .spacing(px(10.0))
                    .child(
                        div().w(px(300.0)).child(
                            PasswordBox::new("story-password-peek", &self.password_state)
                                .header("Account Password")
                                .description(
                                    "Press and hold the eye button (or Space while focused) in Peek mode.",
                                )
                                .reveal_mode(self.password_mode)
                                .disabled(self.password_disabled)
                                .accessibility_label("Account Password Box")
                                .accessibility_id("gallery.text-inputs.password-peek"),
                        ),
                    )
                    .child(TextBlock::caption(format!(
                        "Mode: {:?} · Secret length: {password_len} chars",
                        self.password_mode
                    ))),
            )
            .option(option_choice_group(
                "PasswordRevealMode",
                [
                    ("Peek", PasswordRevealMode::Peek, "peek"),
                    ("Hidden", PasswordRevealMode::Hidden, "hidden"),
                    ("Visible", PasswordRevealMode::Visible, "visible"),
                ]
                .into_iter()
                .map(|(label, mode, slug)| {
                    let view = view.clone();
                    option_choice_button(
                        SharedString::from(format!("opt-pw-mode-{slug}")),
                        format!("gallery.text-inputs.opt.pw-mode-{slug}"),
                        label,
                        self.password_mode == mode,
                        move |_, cx| {
                            view.update(cx, |this, cx| {
                                this.password_mode = mode;
                                cx.notify();
                            });
                        },
                    )
                }),
            ))
            .option(option_checkbox(
                "opt-pw-disabled",
                "gallery.text-inputs.opt.pw-disabled",
                "Disable PasswordBox",
                self.password_disabled,
                {
                    let view = view.clone();
                    move |checked, _, cx| {
                        view.update(cx, |this, cx| {
                            this.password_disabled = checked;
                            cx.notify();
                        });
                    }
                },
            ));

        // 4. AutoSuggestBox
        let autosuggest_example = ControlExample::new("ex-auto-suggest", "AutoSuggestBox")
            .description("Type-ahead search box with an animated Acrylic suggestion list and query submission icon.")
            .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/auto-suggest-box")
            .source_code(
                "AutoSuggestBox::new(\"search\", &state)\n\
                 \x20   .header(\"Search Controls\")\n\
                 \x20   .suggestions(items)\n\
                 \x20   .query_icon(IconName::Search)\n\
                 \x20   .on_suggestion_chosen(|item, _, _| { /* navigate */ });",
            )
            .preview(
                StackPanel::vertical()
                    .spacing(px(10.0))
                    .child(
                        div().w(px(340.0)).child(
                            AutoSuggestBox::new("story-autosuggest", &self.auto_suggest)
                                .header("Search WinUI Controls")
                                .placeholder("Type 'Box', 'Info', or 'Rich'...")
                                .suggestions(suggestions)
                                .query_icon(Some(IconName::Search))
                                .disabled(self.auto_suggest_disabled)
                                .accessibility_label("Search WinUI Controls")
                                .accessibility_id("gallery.text-inputs.autosuggest")
                                .on_suggestion_chosen({
                                    let view = view.clone();
                                    move |item, _, cx| {
                                        let label = item.label.clone();
                                        view.update(cx, |this, cx| {
                                            this.last_chosen = Some(label);
                                            cx.notify();
                                        });
                                    }
                                })
                                .on_query_submitted({
                                    let view = view.clone();
                                    move |query, _, _, cx| {
                                        let q = query.clone();
                                        view.update(cx, |this, cx| {
                                            this.last_submitted = Some(q);
                                            cx.notify();
                                        });
                                    }
                                }),
                        ),
                    )
                    .child(TextBlock::caption(format!(
                        "Query: \"{suggest_query}\" · Chosen: {} · Submitted: {}",
                        self.last_chosen.as_deref().unwrap_or("none"),
                        self.last_submitted.as_deref().unwrap_or("none"),
                    ))),
            )
            .option(option_checkbox(
                "opt-autosuggest-disabled",
                "gallery.text-inputs.opt.autosuggest-disabled",
                "Disable AutoSuggestBox",
                self.auto_suggest_disabled,
                {
                    let view = view.clone();
                    move |checked, _, cx| {
                        view.update(cx, |this, cx| {
                            this.auto_suggest_disabled = checked;
                            cx.notify();
                        });
                    }
                },
            ));

        // 5. NumberBox
        let number_example = ControlExample::new("ex-number-box", "NumberBox")
            .description("Numeric input with Inline/Compact/Hidden spin buttons, clamping, and expression evaluation (try typing 10+5).")
            .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/number-box")
            .source_code(
                "NumberBox::new(\"qty\", &state)\n\
                 \x20   .header(\"Quantity\")\n\
                 \x20   .min(0.0).max(100.0).small_change(1.0).large_change(10.0)\n\
                 \x20   .accepts_expression(true)\n\
                 \x20   .spin_button_placement_mode(SpinButtonPlacementMode::Inline);",
            )
            .preview(density_scope(
                self.number_compact,
                StackPanel::vertical()
                    .spacing(px(10.0))
                    .child(
                        div().w(px(260.0)).child(
                            NumberBox::new("story-numberbox", &self.number_state)
                                .header("Quantity (0..100)")
                                .min(0.0)
                                .max(100.0)
                                .small_change(1.0)
                                .large_change(10.0)
                                .spin_button_placement(self.number_spin_mode)
                                .disabled(self.number_disabled)
                                .accessibility_label("Quantity NumberBox")
                                .accessibility_id("gallery.text-inputs.numberbox")
                                .on_value_change({
                                    let view = view.clone();
                                    move |val, _, cx| {
                                        view.update(cx, |this, cx| {
                                            this.number_value = val;
                                            cx.notify();
                                        });
                                    }
                                }),
                        ),
                    )
                    .child(TextBlock::caption(format!(
                        "Committed value: {} · Spin mode: {:?}",
                        self.number_value, self.number_spin_mode
                    ))),
            ))
            .option(option_choice_group(
                "SpinButtonPlacementMode",
                [
                    ("Inline", SpinButtonPlacementMode::Inline, "inline"),
                    ("Compact", SpinButtonPlacementMode::Compact, "compact"),
                    ("Hidden", SpinButtonPlacementMode::Hidden, "hidden"),
                ]
                .into_iter()
                .map(|(label, mode, slug)| {
                    let view = view.clone();
                    option_choice_button(
                        SharedString::from(format!("opt-num-spin-{slug}")),
                        format!("gallery.text-inputs.opt.num-spin-{slug}"),
                        label,
                        self.number_spin_mode == mode,
                        move |_, cx| {
                            view.update(cx, |this, cx| {
                                this.number_spin_mode = mode;
                                cx.notify();
                            });
                        },
                    )
                }),
            ))
            .option(option_checkbox(
                "opt-num-disabled",
                "gallery.text-inputs.opt.num-disabled",
                "Disable NumberBox",
                self.number_disabled,
                {
                    let view = view.clone();
                    move |checked, _, cx| {
                        view.update(cx, |this, cx| {
                            this.number_disabled = checked;
                            cx.notify();
                        });
                    }
                },
            ))
            .option(option_checkbox(
                "opt-num-compact",
                "gallery.text-inputs.opt.num-compact",
                "Compact density",
                self.number_compact,
                {
                    let view = view.clone();
                    move |checked, _, cx| {
                        view.update(cx, |this, cx| {
                            this.number_compact = checked;
                            cx.notify();
                        });
                    }
                },
            ));

        // 6. RichEditBox (NEW!)
        let rich_edit_example = ControlExample::new("ex-rich-edit-box", "RichEditBox")
            .description("Interactive formatted rich text editor with Bold/Italic/Underline/Strikethrough, alignment, formatting toolbar, and Undo/Redo.")
            .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/rich-edit-box")
            .source_code(
                "let state = cx.new(|cx| RichEditBoxState::with_text(\"Hello WinUI 3!\", cx));\n\
                 RichEditBox::new(\"editor\", &state)\n\
                 \x20   .header(\"Formatted Notes\")\n\
                 \x20   .show_toolbar(true)\n\
                 \x20   .min_height(px(120.0));",
            )
            .preview(
                StackPanel::vertical()
                    .spacing(px(10.0))
                    .child(
                        RichEditBox::new("story-rich-edit-box", &self.rich_edit_state)
                            .header("Formatted Document")
                            .placeholder("Type rich text here...")
                            .show_toolbar(self.rich_show_toolbar)
                            .is_read_only(self.rich_read_only)
                            .disabled(self.rich_disabled)
                            .min_height(px(120.0))
                            .accessibility_label("Interactive RichEditBox")
                            .accessibility_id("gallery.text-inputs.rich-edit-box"),
                    )
                    .child(TextBlock::caption(format!(
                        "Characters: {rich_chars} · Alignment: {:?} · CanUndo: {}",
                        self.rich_edit_state.read(cx).current_alignment(),
                        self.rich_edit_state.read(cx).can_undo()
                    ))),
            )
            .option(option_checkbox(
                "opt-rich-toolbar",
                "gallery.text-inputs.opt.rich-toolbar",
                "Show toolbar",
                self.rich_show_toolbar,
                {
                    let view = view.clone();
                    move |checked, _, cx| {
                        view.update(cx, |this, cx| {
                            this.rich_show_toolbar = checked;
                            cx.notify();
                        });
                    }
                },
            ))
            .option(option_checkbox(
                "opt-rich-readonly",
                "gallery.text-inputs.opt.rich-readonly",
                "IsReadOnly",
                self.rich_read_only,
                {
                    let view = view.clone();
                    move |checked, _, cx| {
                        view.update(cx, |this, cx| {
                            this.rich_read_only = checked;
                            cx.notify();
                        });
                    }
                },
            ))
            .option(option_checkbox(
                "opt-rich-disabled",
                "gallery.text-inputs.opt.rich-disabled",
                "Disable editor",
                self.rich_disabled,
                {
                    let view = view.clone();
                    move |checked, _, cx| {
                        view.update(cx, |this, cx| {
                            this.rich_disabled = checked;
                            cx.notify();
                        });
                    }
                },
            ));

        // 7. RichTextBlock & MarkdownView
        let rich_display_example =
            ControlExample::new("ex-rich-text-markdown", "RichTextBlock & MarkdownView")
                .description(
                    "Read-only multi-paragraph styled runs and CommonMark Markdown rendered with WinUI 3 tokens.",
                )
                .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/rich-text-block")
                .source_code(
                    "RichTextBlock::new(\"rtb\")\n\
                     \x20   .paragraph(RichParagraph::new().span(RichSpan::bold(\"Bold\")).span(RichSpan::code(\"code\")));\n\n\
                     MarkdownView::new(\"md\", \"## Heading\\nFluent **Markdown**\")\n\
                     \x20   .on_link_click(|url, _, _, _| { /* handle link */ });",
                )
                .preview(
                    StackPanel::vertical()
                        .spacing(px(14.0))
                        .child(
                            RichTextBlock::new("story-rich-text-block")
                                .accessibility_label("Text Story RichTextBlock")
                                .accessibility_id("gallery.text-inputs.rich-text-block")
                                .paragraph(RichParagraph::heading(
                                    TypeRole::BodyLargeStrong,
                                    "Selectable RichTextBlock",
                                ))
                                .paragraph(
                                    RichParagraph::new()
                                        .span(RichSpan::new("Combines "))
                                        .span(RichSpan::bold("bold"))
                                        .span(RichSpan::new(", "))
                                        .span(RichSpan::italic("italic"))
                                        .span(RichSpan::new(", "))
                                        .span(RichSpan::accent("accent"))
                                        .span(RichSpan::new(", and "))
                                        .span(RichSpan::code("monospace"))
                                        .span(RichSpan::new(" inline spans.")),
                                ),
                        )
                        .child(Divider::horizontal())
                        .child(
                            MarkdownView::new("story-markdown-view", SAMPLE_MARKDOWN)
                                .accessibility_label("Text Story MarkdownView")
                                .accessibility_id("gallery.text-inputs.markdown-view")
                                .on_link_click({
                                    let view = view.clone();
                                    move |url, _, _, cx| {
                                        let url = url.clone();
                                        view.update(cx, |this, cx| {
                                            this.last_clicked_link = Some(url);
                                            cx.notify();
                                        });
                                    }
                                }),
                        )
                        .child(TextBlock::caption(format!(
                            "Last clicked Markdown link: {}",
                            self.last_clicked_link.as_deref().unwrap_or("none")
                        ))),
                )
                .option(
                    TextBlock::caption(
                        "Try toggling the per-card Light/Dark theme switch above to inspect semantic color adaptation.",
                    )
                    .color(ColorRole::TextFillSecondary)
                    .wrap(true),
                );

        story_examples(
            self.focus_control,
            vec![
                (&["text-block"], text_block_example),
                (&["text-box"], textbox_example),
                (&["password-box"], password_example),
                (&["auto-suggest-box"], autosuggest_example),
                (&["number-box"], number_example),
                (&["rich-edit-box"], rich_edit_example),
                (&["rich-text-block", "markdown-view"], rich_display_example),
            ],
        )
    }
}
