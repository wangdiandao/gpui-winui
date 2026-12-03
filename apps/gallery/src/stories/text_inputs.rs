//! Interactive showcase of WinUI 3 text display and input controls:
//! `TextBlock`, `TextBox`, `PasswordBox`, `AutoSuggestBox`, and `NumberBox`.

use gpui::{
    AnyView, App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render,
    SharedString, Styled, Subscription, Window, div, px,
};
use gpui_base::LogicalStyledExt as _;
use gpui_winui::{
    AutoSuggestBox, AutoSuggestItem, Card, ColorRole, Divider, ElevationLevel, Icon, IconName,
    MultiLineTextBoxState, NumberBox, PasswordBox, PasswordRevealMode, SpinButtonPlacementMode,
    TextBlock, TextBox, TextBoxEvent, TextBoxState, TextTrimming, current_winui_theme,
    resolve_color_role,
};

use crate::{StoryEntry, StoryMeta};

/// Metadata and constructor for the Text & Inputs Gallery story.
pub const ENTRY: StoryEntry = StoryEntry {
    meta: StoryMeta {
        id: "text-inputs",
        title: "Text & Inputs",
        category: "Text & Inputs",
        icon: IconName::Edit,
        description: "Windows Type Ramp TextBlock, single-line and multiline TextBox, PasswordBox reveal modes, AutoSuggestBox, and NumberBox.",
    },
    build: build_view,
};

const CATALOG_ITEMS: &[(&str, &str, IconName)] = &[
    ("button", "Button", IconName::Sparkle),
    ("togglebutton", "ToggleButton", IconName::Pin),
    ("textbox", "TextBox", IconName::Edit),
    ("passwordbox", "PasswordBox", IconName::Lock),
    ("autosuggestbox", "AutoSuggestBox", IconName::Search),
    ("numberbox", "NumberBox", IconName::Sort),
    ("expander", "Expander", IconName::ChevronDown),
    ("splitview", "SplitView", IconName::Navigation),
    ("scrollviewer", "ScrollViewer", IconName::List),
    ("personpicture", "PersonPicture", IconName::Person),
    ("infobar", "InfoBar", IconName::Info),
    ("infobadge", "InfoBadge", IconName::Bell),
    ("progressbar", "ProgressBar", IconName::Sync),
    ("progressring", "ProgressRing", IconName::Refresh),
    ("tooltip", "ToolTip", IconName::QuestionCircle),
];

fn build_view(window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| TextInputsStory::new(window, cx)).into()
}

/// Interactive Gallery page for WinUI 3 typography and text/numeric inputs.
pub struct TextInputsStory {
    single_line: Entity<TextBoxState>,
    validated_email: Entity<TextBoxState>,
    multiline: Entity<MultiLineTextBoxState>,
    disabled_box: Entity<TextBoxState>,
    password_peek: Entity<TextBoxState>,
    password_hidden: Entity<TextBoxState>,
    password_visible: Entity<TextBoxState>,
    auto_suggest: Entity<TextBoxState>,
    number_inline: Entity<TextBoxState>,
    number_compact: Entity<TextBoxState>,
    number_hidden: Entity<TextBoxState>,
    last_chosen: Option<SharedString>,
    last_submitted: Option<SharedString>,
    inline_value: f64,
    compact_value: f64,
    hidden_value: f64,
    _subscriptions: Vec<Subscription>,
}

impl TextInputsStory {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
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
        let disabled_box =
            cx.new(|cx| TextBoxState::new(window, cx).default_value("Read-only disabled value"));
        let password_peek = cx.new(|cx| {
            TextBoxState::new(window, cx)
                .masked(true)
                .placeholder("Enter account password")
                .default_value("WinUI3!Secret")
        });
        let password_hidden = cx.new(|cx| {
            TextBoxState::new(window, cx)
                .masked(true)
                .placeholder("Always masked PIN")
                .default_value("246810")
        });
        let password_visible = cx.new(|cx| {
            TextBoxState::new(window, cx)
                .masked(false)
                .placeholder("Visible passkey")
                .default_value("OPEN-KEY-42")
        });
        let auto_suggest = cx.new(|cx| {
            TextBoxState::new(window, cx).placeholder("Search WinUI controls (e.g. Box, Info)...")
        });
        let number_inline = cx.new(|cx| {
            TextBoxState::new(window, cx)
                .placeholder("0..100")
                .default_value("24")
        });
        let number_compact = cx.new(|cx| {
            TextBoxState::new(window, cx)
                .placeholder("25..400")
                .default_value("100")
        });
        let number_hidden = cx.new(|cx| {
            TextBoxState::new(window, cx)
                .placeholder("Step 0.5")
                .default_value("1.5")
        });

        let mut subscriptions = Vec::new();
        for entity in [
            &single_line,
            &validated_email,
            &password_peek,
            &password_hidden,
            &password_visible,
            &auto_suggest,
            &number_inline,
            &number_compact,
            &number_hidden,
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
            single_line,
            validated_email,
            multiline,
            disabled_box,
            password_peek,
            password_hidden,
            password_visible,
            auto_suggest,
            number_inline,
            number_compact,
            number_hidden,
            last_chosen: None,
            last_submitted: None,
            inline_value: 24.0,
            compact_value: 100.0,
            hidden_value: 1.5,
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
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let readout_bg = resolve_color_role(ColorRole::SubtleFillSecondary, &theme);

        let single_val = self.single_line.read(cx).value();
        let email_val = self.validated_email.read(cx).value();
        let email_error = (!email_val.is_empty() && !email_val.contains('@'))
            .then(|| SharedString::new_static("Enter a valid email address containing '@'."));
        let multi_lines_count = self.multiline.read(cx).value().lines().count().max(1);
        let peek_len = self.password_peek.read(cx).value().chars().count();
        let suggest_query = self.auto_suggest.read(cx).value();
        let suggestions = self.filtered_suggestions(cx);

        let view_for_choose = cx.entity().clone();
        let view_for_submit = cx.entity().clone();
        let view_for_inline = cx.entity().clone();
        let view_for_compact = cx.entity().clone();
        let view_for_hidden = cx.entity().clone();

        let mut email_box = TextBox::new("story-textbox-validation", &self.validated_email)
            .header("Work Email (Validation)")
            .placeholder("name@contoso.com")
            .description("Type an '@' symbol to clear the validation error.")
            .leading(Icon::new(IconName::Mail).size(px(14.0)))
            .accessibility_label("Validated Email TextBox")
            .accessibility_id("gallery.text-inputs.validation");
        if let Some(err) = email_error {
            email_box = email_box.error(err);
        }

        div()
            .flex()
            .flex_col()
            .gap(px(16.0))
            .w_full()
            .child(
                Card::new()
                    .elevation(ElevationLevel::Card)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(6.0))
                            .child(TextBlock::subtitle("Live Input State Readout"))
                            .child(
                                div()
                                    .p(px(10.0))
                                    .rounded(px(4.0))
                                    .bg(readout_bg)
                                    .flex()
                                    .flex_col()
                                    .gap(px(4.0))
                                    .child(TextBlock::caption(format!(
                                        "Single-line: \"{single_val}\" · Multiline lines: {multi_lines_count} · Peek secret length: {peek_len}"
                                    )))
                                    .child(TextBlock::caption(format!(
                                        "AutoSuggest query: \"{suggest_query}\" · Chosen: {} · Submitted: {}",
                                        self.last_chosen.as_deref().unwrap_or("none"),
                                        self.last_submitted.as_deref().unwrap_or("none"),
                                    )))
                                    .child(TextBlock::caption(format!(
                                        "NumberBox values — Inline: {} · Compact: {}% · Hidden: {}",
                                        self.inline_value, self.compact_value, self.hidden_value,
                                    ))),
                            ),
                    ),
            )
            .child(
                Card::new().child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(8.0))
                        .child(TextBlock::subtitle("TextBlock · All 9 Windows Type Roles"))
                        .child(TextBlock::display("Display · 68/92"))
                        .child(TextBlock::title_large("TitleLarge · 40/52"))
                        .child(TextBlock::title("Title · 28/36"))
                        .child(TextBlock::subtitle("Subtitle · 20/28"))
                        .child(TextBlock::body_large_strong("BodyLargeStrong · 18/24 SemiBold"))
                        .child(TextBlock::body_large("BodyLarge · 18/24 Regular"))
                        .child(TextBlock::body_strong("BodyStrong · 14/20 SemiBold"))
                        .child(TextBlock::body("Body · 14/20 Regular — standard UI copy"))
                        .child(TextBlock::caption("Caption · 12/16 Regular — secondary metadata"))
                        .child(Divider::horizontal())
                        .child(
                            div()
                                .w(px(280.0))
                                .child(
                                    TextBlock::body(
                                        "Truncated single-line TextBlock with CharacterEllipsis trimming when constrained.",
                                    )
                                    .trimming(TextTrimming::CharacterEllipsis),
                                ),
                        )
                        .child(
                            TextBlock::body(
                                "Selectable TextBlock backed by gpui-base SelectableText — drag to select text.",
                            )
                            .selectable("story-textblock-selectable"),
                        ),
                ),
            )
            .child(
                Card::new().child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(12.0))
                        .child(TextBlock::subtitle("TextBox · Single-line, Validation & Multiline"))
                        .child(
                            TextBox::new("story-textbox-single", &self.single_line)
                                .header("Display Name")
                                .placeholder("Type your display name...")
                                .description("Focus and type to reveal the inline clear (×) button.")
                                .accessibility_label("Single-line TextBox")
                                .accessibility_id("gallery.text-inputs.single-line"),
                        )
                        .child(email_box)
                        .child(
                            TextBox::multiline("story-textbox-multiline", &self.multiline)
                                .header("Release Notes (Multiline)")
                                .accepts_return(true)
                                .accessibility_label("Multiline Notes TextBox")
                                .accessibility_id("gallery.text-inputs.multiline"),
                        )
                        .child(
                            TextBox::new("story-textbox-disabled", &self.disabled_box)
                                .header("Disabled Field")
                                .disabled(true)
                                .accessibility_label("Disabled TextBox")
                                .accessibility_id("gallery.text-inputs.disabled"),
                        ),
                ),
            )
            .child(
                Card::new().child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(12.0))
                        .child(TextBlock::subtitle("PasswordBox · Peek, Hidden & Visible"))
                        .child(
                            div()
                                .flex_row_dir(cx)
                                .flex_wrap()
                                .gap(px(12.0))
                                .child(
                                    div().flex_1().min_w(px(220.0)).child(
                                        PasswordBox::new("story-password-peek", &self.password_peek)
                                            .header("Peek Mode (Default)")
                                            .reveal_mode(PasswordRevealMode::Peek)
                                            .description("Click eye button to peek; value never exposed to UIA.")
                                            .accessibility_label("Password Peek Input")
                                            .accessibility_id("gallery.text-inputs.password-peek"),
                                    ),
                                )
                                .child(
                                    div().flex_1().min_w(px(220.0)).child(
                                        PasswordBox::new(
                                            "story-password-hidden",
                                            &self.password_hidden,
                                        )
                                        .header("Hidden Mode")
                                        .reveal_mode(PasswordRevealMode::Hidden)
                                        .description("Always obscured with no reveal button.")
                                        .accessibility_label("Password Hidden Input")
                                        .accessibility_id("gallery.text-inputs.password-hidden"),
                                    ),
                                )
                                .child(
                                    div().flex_1().min_w(px(220.0)).child(
                                        PasswordBox::new(
                                            "story-password-visible",
                                            &self.password_visible,
                                        )
                                        .header("Visible Mode")
                                        .reveal_mode(PasswordRevealMode::Visible)
                                        .description("Characters displayed unmasked.")
                                        .accessibility_label("Password Visible Input")
                                        .accessibility_id("gallery.text-inputs.password-visible"),
                                    ),
                                ),
                        ),
                ),
            )
            .child(
                Card::new().child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(12.0))
                        .child(TextBlock::subtitle("AutoSuggestBox · Live Virtualized Filtering"))
                        .child(
                            AutoSuggestBox::new("story-autosuggest", &self.auto_suggest)
                                .header("Find a WinUI 3 Control")
                                .placeholder("Type 'Box', 'Info', 'Progress'...")
                                .suggestions(suggestions)
                                .show_no_results(true)
                                .accessibility_label("Control Search AutoSuggestBox")
                                .accessibility_id("gallery.text-inputs.auto-suggest")
                                .on_suggestion_chosen(move |item, _, cx| {
                                    let label = item.label.clone();
                                    view_for_choose.update(cx, |this, cx| {
                                        this.last_chosen = Some(label);
                                        cx.notify();
                                    });
                                })
                                .on_query_submitted(move |query, _, _, cx| {
                                    view_for_submit.update(cx, |this, cx| {
                                        this.last_submitted = Some(query);
                                        cx.notify();
                                    });
                                }),
                        ),
                ),
            )
            .child(
                Card::new().child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(12.0))
                        .child(TextBlock::subtitle("NumberBox · Inline, Compact & Hidden Spin Buttons"))
                        .child(
                            div()
                                .flex_row_dir(cx)
                                .flex_wrap()
                                .gap(px(12.0))
                                .child(
                                    div().flex_1().min_w(px(200.0)).child(
                                        NumberBox::new("story-number-inline", &self.number_inline)
                                            .header("Inline Quantity (0–100)")
                                            .spin_button_placement(SpinButtonPlacementMode::Inline)
                                            .min(0.0)
                                            .max(100.0)
                                            .small_change(1.0)
                                            .large_change(10.0)
                                            .accessibility_label("Inline Quantity NumberBox")
                                            .accessibility_id("gallery.text-inputs.number-inline")
                                            .on_value_change(move |v, _, cx| {
                                                view_for_inline.update(cx, |this, cx| {
                                                    this.inline_value = v;
                                                    cx.notify();
                                                });
                                            }),
                                    ),
                                )
                                .child(
                                    div().flex_1().min_w(px(200.0)).child(
                                        NumberBox::new(
                                            "story-number-compact",
                                            &self.number_compact,
                                        )
                                        .header("Compact Zoom (25–400, Wrap)")
                                        .spin_button_placement(SpinButtonPlacementMode::Compact)
                                        .min(25.0)
                                        .max(400.0)
                                        .small_change(25.0)
                                        .large_change(50.0)
                                        .wrap(true)
                                        .accessibility_label("Compact Zoom NumberBox")
                                        .accessibility_id("gallery.text-inputs.number-compact")
                                        .on_value_change(move |v, _, cx| {
                                            view_for_compact.update(cx, |this, cx| {
                                                this.compact_value = v;
                                                cx.notify();
                                            });
                                        }),
                                    ),
                                )
                                .child(
                                    div().flex_1().min_w(px(200.0)).child(
                                        NumberBox::new("story-number-hidden", &self.number_hidden)
                                            .header("Hidden Spin Buttons (Step 0.5)")
                                            .spin_button_placement(SpinButtonPlacementMode::Hidden)
                                            .small_change(0.5)
                                            .large_change(2.0)
                                            .description("Use Up/Down, PageUp/PageDown, or scroll wheel.")
                                            .accessibility_label("Keyboard Only NumberBox")
                                            .accessibility_id("gallery.text-inputs.number-hidden")
                                            .on_value_change(move |v, _, cx| {
                                                view_for_hidden.update(cx, |this, cx| {
                                                    this.hidden_value = v;
                                                    cx.notify();
                                                });
                                            }),
                                    ),
                                ),
                        ),
                ),
            )
    }
}
