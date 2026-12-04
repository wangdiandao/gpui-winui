//! Interactive Gallery story showcasing all 14 WinUI 3 Basic Input & Selection controls
//! wrapped in WinUI-Gallery [`ControlExample`] cards with live Options knobs, Rust source
//! snippets, per-card `ThemeScope` toggles, and official Microsoft Learn links.

use gpui::{
    AnyView, App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render,
    SharedString, Styled, Window, div, px,
};
use gpui_winui::{
    Button, CheckBox, CheckboxState, ComboBox, ComboBoxItem, DropDownButton, HyperlinkButton,
    IconName, RadioButton, RadioButtonOption, RadioButtons, RatingControl, RepeatButton, Slider,
    SliderEvent, SliderState, SplitButton, StackPanel, TextBlock, TickPlacement, ToggleButton,
    ToggleSplitButton, ToggleSwitch, WrapPanel,
};

use crate::{
    ControlExample, StoryEntry, StoryMeta,
    stories::helpers::{
        density_scope, option_checkbox, option_choice_button, option_choice_group, story_examples,
    },
};

/// Metadata and constructor for the Basic Input & Selection story.
pub const ENTRY: StoryEntry = StoryEntry {
    meta: StoryMeta {
        id: "basic-input",
        title: "Basic Input & Selection",
        category: "Controls",
        icon: IconName::CheckmarkCircle,
        description: "All 14 WinUI 3 basic input and selection controls with Fluent elevation borders, keyboard focus visuals, RTL mirroring, and UIA semantics.",
    },
    build: build_view,
};

fn build_view(window: &mut Window, cx: &mut App) -> AnyView {
    build_for_control(None, window, cx)
}

pub(crate) fn build_for_control(
    focus_control: Option<&'static str>,
    _window: &mut Window,
    cx: &mut App,
) -> AnyView {
    cx.new(|cx| BasicInputStory::new(focus_control, cx)).into()
}

/// Interactive state container for all 14 Basic Input & Selection controls.
pub struct BasicInputStory {
    focus_control: Option<&'static str>,
    // Button & HyperlinkButton
    button_clicks: usize,
    button_last_variant: SharedString,
    button_loading: bool,
    button_disabled: bool,
    button_compact: bool,
    hyperlink_clicks: usize,
    hyperlink_last_href: SharedString,
    hyperlink_disabled: bool,
    // RepeatButton & ToggleButton
    repeat_count: usize,
    repeat_disabled: bool,
    toggle_checked: bool,
    toggle_disabled: bool,
    toggle_compact: bool,
    // DropDownButton, SplitButton, ToggleSplitButton
    dropdown_action: SharedString,
    split_color: SharedString,
    split_apply_count: usize,
    toggle_split_checked: bool,
    toggle_split_style: SharedString,
    flyout_buttons_disabled: bool,
    // CheckBox
    checkbox_two_state: bool,
    checkbox_three_state: CheckboxState,
    checkbox_disabled: bool,
    checkbox_compact: bool,
    // RadioButton & RadioButtons
    standalone_radio: usize,
    radio_group_index: Option<usize>,
    radio_max_columns: usize,
    radio_disabled: bool,
    // ToggleSwitch
    toggle_switch_checked: bool,
    toggle_switch_disabled: bool,
    toggle_switch_compact: bool,
    // Slider
    horizontal_slider: Entity<SliderState>,
    vertical_slider: Entity<SliderState>,
    slider_ticks: TickPlacement,
    slider_disabled: bool,
    // RatingControl
    standard_rating: Option<f32>,
    half_rating: Option<f32>,
    rating_clear_enabled: bool,
    rating_read_only: bool,
    // ComboBox
    font_index: Option<usize>,
    editable_size_index: Option<usize>,
    editable_size_text: SharedString,
    combo_disabled: bool,
    combo_compact: bool,
}

impl BasicInputStory {
    fn new(focus_control: Option<&'static str>, cx: &mut Context<Self>) -> Self {
        let horizontal_slider = cx.new(|_| {
            SliderState::new()
                .min(0.0)
                .max(100.0)
                .step(5.0)
                .default_value(40.0)
        });
        let vertical_slider = cx.new(|_| {
            SliderState::new()
                .min(0.0)
                .max(10.0)
                .step(1.0)
                .default_value(6.0)
        });
        cx.subscribe(&horizontal_slider, |_, _, _: &SliderEvent, cx| cx.notify())
            .detach();
        cx.subscribe(&vertical_slider, |_, _, _: &SliderEvent, cx| cx.notify())
            .detach();

        Self {
            focus_control,
            button_clicks: 0,
            button_last_variant: SharedString::from("None"),
            button_loading: false,
            button_disabled: false,
            button_compact: false,
            hyperlink_clicks: 0,
            hyperlink_last_href: SharedString::from("None"),
            hyperlink_disabled: false,
            repeat_count: 0,
            repeat_disabled: false,
            toggle_checked: false,
            toggle_disabled: false,
            toggle_compact: false,
            dropdown_action: SharedString::from("None"),
            split_color: SharedString::from("Ocean Blue"),
            split_apply_count: 0,
            toggle_split_checked: false,
            toggle_split_style: SharedString::from("Disc Bullets"),
            flyout_buttons_disabled: false,
            checkbox_two_state: false,
            checkbox_three_state: CheckboxState::Indeterminate,
            checkbox_disabled: false,
            checkbox_compact: false,
            standalone_radio: 0,
            radio_group_index: Some(0),
            radio_max_columns: 2,
            radio_disabled: false,
            toggle_switch_checked: true,
            toggle_switch_disabled: false,
            toggle_switch_compact: false,
            horizontal_slider,
            vertical_slider,
            slider_ticks: TickPlacement::BottomRight,
            slider_disabled: false,
            standard_rating: Some(3.0),
            half_rating: Some(3.5),
            rating_clear_enabled: true,
            rating_read_only: false,
            font_index: Some(0),
            editable_size_index: Some(1),
            editable_size_text: SharedString::from("14 pt"),
            combo_disabled: false,
            combo_compact: false,
        }
    }
}

fn flyout_menu_item(
    id: &'static str,
    a11y_id: &'static str,
    label: &'static str,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> Button {
    Button::new(id)
        .label(label)
        .subtle()
        .accessibility_label(label)
        .accessibility_id(a11y_id)
        .on_click(move |_, window, cx| on_click(window, cx))
}

impl Render for BasicInputStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity().clone();
        let h_val = self.horizontal_slider.read(cx).value().end();
        let v_val = self.vertical_slider.read(cx).value().end();

        let radio_channels = [
            "Channel Stereo",
            "Channel Surround",
            "Channel Mono",
            "Channel Spatial (Disabled)",
        ];
        let selected_channel = self
            .radio_group_index
            .and_then(|ix| radio_channels.get(ix))
            .copied()
            .unwrap_or("None");

        let font_items = [
            "Segoe UI Variable",
            "Cascadia Code",
            "Consolas",
            "Microsoft YaHei UI",
        ];
        let selected_font = self
            .font_index
            .and_then(|ix| font_items.get(ix))
            .copied()
            .unwrap_or("None");
        let size_items = ["12 pt", "14 pt", "18 pt", "24 pt"];

        // 1. Button & HyperlinkButton
        let button_example = ControlExample::new("ex-button", "Button & HyperlinkButton")
            .description("Standard, Accent, Subtle, and Loading push buttons paired with an accent HyperlinkButton.")
            .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/buttons")
            .source_code(
                "Button::new(\"save\")\n\
                 \x20   .accent()\n\
                 \x20   .leading_icon(IconName::Save)\n\
                 \x20   .label(\"Accent Button\")\n\
                 \x20   .on_click(|_, _, _| { /* handle click */ });\n\n\
                 HyperlinkButton::new(\"docs\", \"Open WinUI 3 Documentation\")\n\
                 \x20   .href(\"https://learn.microsoft.com/windows/apps/winui/winui3/\")\n\
                 \x20   .trailing_icon(IconName::OpenInNew);",
            )
            .preview(density_scope(
                self.button_compact,
                StackPanel::vertical()
                    .spacing(px(12.0))
                    .child(
                        WrapPanel::new()
                            .horizontal_spacing(px(8.0))
                            .vertical_spacing(px(8.0))
                            .child(
                                Button::new("btn-standard")
                                    .label("Standard Button")
                                    .standard()
                                    .disabled(self.button_disabled)
                                    .accessibility_label("Standard Button")
                                    .accessibility_id("gallery.basic-input.button.standard")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.button_clicks += 1;
                                        this.button_last_variant = SharedString::from("Standard");
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("btn-accent")
                                    .label("Accent Button")
                                    .accent()
                                    .leading_icon(IconName::Save)
                                    .disabled(self.button_disabled)
                                    .accessibility_label("Accent Button")
                                    .accessibility_id("gallery.basic-input.button.accent")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.button_clicks += 1;
                                        this.button_last_variant = SharedString::from("Accent");
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("btn-subtle")
                                    .label("Subtle Button")
                                    .subtle()
                                    .trailing_icon(IconName::ChevronRight)
                                    .disabled(self.button_disabled)
                                    .accessibility_label("Subtle Button")
                                    .accessibility_id("gallery.basic-input.button.subtle")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.button_clicks += 1;
                                        this.button_last_variant = SharedString::from("Subtle");
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("btn-loading")
                                    .label("Save Changes")
                                    .accent()
                                    .loading(self.button_loading)
                                    .disabled(self.button_disabled)
                                    .accessibility_label("Loading Demo Button")
                                    .accessibility_id("gallery.basic-input.button.loading")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.button_clicks += 1;
                                        this.button_last_variant = SharedString::from("LoadingDemo");
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(
                        WrapPanel::new()
                            .horizontal_spacing(px(12.0))
                            .vertical_spacing(px(8.0))
                            .child(
                                HyperlinkButton::new("hyperlink-docs", "Open WinUI 3 Documentation")
                                    .href("https://learn.microsoft.com/windows/apps/winui/winui3/")
                                    .trailing_icon(IconName::OpenInNew)
                                    .disabled(self.hyperlink_disabled)
                                    .accessibility_label("Open WinUI 3 Documentation")
                                    .accessibility_id("gallery.basic-input.hyperlink.active")
                                    .open_with({
                                        let view = view.clone();
                                        move |href, _, _, cx| {
                                            let href = SharedString::from(href.to_owned());
                                            view.update(cx, |this, cx| {
                                                this.hyperlink_clicks += 1;
                                                this.hyperlink_last_href = href;
                                                cx.notify();
                                            });
                                        }
                                    }),
                            ),
                    )
                    .child(TextBlock::caption(format!(
                        "Button clicks: {} (last: {}) · Hyperlink clicks: {} (href: {})",
                        self.button_clicks,
                        self.button_last_variant,
                        self.hyperlink_clicks,
                        self.hyperlink_last_href,
                    ))),
            ))
            .option(option_checkbox(
                "opt-button-disabled",
                "gallery.basic-input.opt.button-disabled",
                "Disable buttons",
                self.button_disabled,
                {
                    let view = view.clone();
                    move |checked, _, cx| {
                        view.update(cx, |this, cx| {
                            this.button_disabled = checked;
                            cx.notify();
                        });
                    }
                },
            ))
            .option(option_checkbox(
                "opt-button-loading",
                "gallery.basic-input.opt.button-loading",
                "Loading state",
                self.button_loading,
                {
                    let view = view.clone();
                    move |checked, _, cx| {
                        view.update(cx, |this, cx| {
                            this.button_loading = checked;
                            cx.notify();
                        });
                    }
                },
            ))
            .option(option_checkbox(
                "opt-button-compact",
                "gallery.basic-input.opt.button-compact",
                "Compact density",
                self.button_compact,
                {
                    let view = view.clone();
                    move |checked, _, cx| {
                        view.update(cx, |this, cx| {
                            this.button_compact = checked;
                            cx.notify();
                        });
                    }
                },
            ))
            .option(option_checkbox(
                "opt-hyperlink-disabled",
                "gallery.basic-input.opt.hyperlink-disabled",
                "Disable hyperlink",
                self.hyperlink_disabled,
                {
                    let view = view.clone();
                    move |checked, _, cx| {
                        view.update(cx, |this, cx| {
                            this.hyperlink_disabled = checked;
                            cx.notify();
                        });
                    }
                },
            ));

        // 2. RepeatButton & ToggleButton
        let repeat_toggle_example =
            ControlExample::new("ex-repeat-toggle", "RepeatButton & ToggleButton")
                .description(
                    "RepeatButton fires continuously while pressed; ToggleButton switches between Standard and Accent checked styling.",
                )
                .doc_url(
                    "https://learn.microsoft.com/en-us/windows/apps/design/controls/buttons#create-a-repeat-button",
                )
                .source_code(
                    "RepeatButton::new(\"inc\")\n\
                     \x20   .label(\"Hold to Increment\")\n\
                     \x20   .on_click(|_, _, _| { /* repeats while held */ });\n\n\
                     ToggleButton::new(\"pin\")\n\
                     \x20   .label(\"Pin Sidebar\")\n\
                     \x20   .checked(pinned)\n\
                     \x20   .on_change(|next, _, _, _| { /* update */ });",
                )
                .preview(density_scope(
                    self.toggle_compact,
                    StackPanel::vertical()
                        .spacing(px(12.0))
                        .child(
                            WrapPanel::new()
                                .horizontal_spacing(px(8.0))
                                .vertical_spacing(px(8.0))
                                .child(
                                    RepeatButton::new("repeat-increment")
                                        .label("Hold to Increment")
                                        .leading_icon(IconName::Add)
                                        .disabled(self.repeat_disabled)
                                        .accessibility_label("Hold to Increment Repeat Button")
                                        .accessibility_id("gallery.basic-input.repeat.increment")
                                        .on_click({
                                            let view = view.clone();
                                            move |_, cx| {
                                                view.update(cx, |this, cx| {
                                                    this.repeat_count += 1;
                                                    cx.notify();
                                                });
                                            }
                                        }),
                                )
                                .child(
                                    Button::new("repeat-reset")
                                        .label("Reset Counter")
                                        .subtle()
                                        .accessibility_label("Reset Repeat Counter")
                                        .accessibility_id("gallery.basic-input.repeat.reset")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.repeat_count = 0;
                                            cx.notify();
                                        })),
                                )
                                .child(
                                    ToggleButton::new("toggle-pin")
                                        .label(if self.toggle_checked {
                                            "Pinned"
                                        } else {
                                            "Pin Sidebar"
                                        })
                                        .leading_icon(IconName::Pin)
                                        .checked(self.toggle_checked)
                                        .disabled(self.toggle_disabled)
                                        .accessibility_label("Pin Sidebar Toggle")
                                        .accessibility_id("gallery.basic-input.toggle-button.pin")
                                        .on_change({
                                            let view = view.clone();
                                            move |checked, _, _, cx| {
                                                view.update(cx, |this, cx| {
                                                    this.toggle_checked = checked;
                                                    cx.notify();
                                                });
                                            }
                                        }),
                                ),
                        )
                        .child(TextBlock::caption(format!(
                            "Repeat count: {} · ToggleButton checked: {}",
                            self.repeat_count, self.toggle_checked
                        ))),
                ))
                .option(option_checkbox(
                    "opt-repeat-disabled",
                    "gallery.basic-input.opt.repeat-disabled",
                    "Disable RepeatButton",
                    self.repeat_disabled,
                    {
                        let view = view.clone();
                        move |checked, _, cx| {
                            view.update(cx, |this, cx| {
                                this.repeat_disabled = checked;
                                cx.notify();
                            });
                        }
                    },
                ))
                .option(option_checkbox(
                    "opt-toggle-disabled",
                    "gallery.basic-input.opt.toggle-disabled",
                    "Disable ToggleButton",
                    self.toggle_disabled,
                    {
                        let view = view.clone();
                        move |checked, _, cx| {
                            view.update(cx, |this, cx| {
                                this.toggle_disabled = checked;
                                cx.notify();
                            });
                        }
                    },
                ))
                .option(option_checkbox(
                    "opt-toggle-compact",
                    "gallery.basic-input.opt.toggle-compact",
                    "Compact density",
                    self.toggle_compact,
                    {
                        let view = view.clone();
                        move |checked, _, cx| {
                            view.update(cx, |this, cx| {
                                this.toggle_compact = checked;
                                cx.notify();
                            });
                        }
                    },
                ));

        // 3. DropDownButton, SplitButton, ToggleSplitButton
        let flyout_buttons_example = ControlExample::new(
            "ex-flyout-buttons",
            "DropDownButton, SplitButton & ToggleSplitButton",
        )
        .description(
            "Buttons pairing an action or toggle primary segment with an animated Acrylic MenuFlyout.",
        )
        .doc_url(
            "https://learn.microsoft.com/en-us/windows/apps/design/controls/buttons#create-a-split-button",
        )
        .source_code(
            "DropDownButton::new(\"email\")\n\
             \x20   .label(\"Email\")\n\
             \x20   .leading_icon(IconName::Mail)\n\
             \x20   .flyout(|_, _| Button::new(\"send\").subtle().label(\"Send\"));\n\n\
             SplitButton::new(\"color\")\n\
             \x20   .label(\"Ocean Blue\")\n\
             \x20   .on_click(|_, _, _| { /* apply */ })\n\
             \x20   .flyout(|_, _| Button::new(\"emerald\").subtle().label(\"Emerald Green\"));",
        )
        .preview(
            StackPanel::vertical()
                .spacing(px(12.0))
                .child(
                    WrapPanel::new()
                        .horizontal_spacing(px(10.0))
                        .vertical_spacing(px(8.0))
                        .child(
                            DropDownButton::new("dropdown-email")
                                .label("Email")
                                .leading_icon(IconName::Mail)
                                .disabled(self.flyout_buttons_disabled)
                                .accessibility_label("Email Actions Menu")
                                .accessibility_id("gallery.basic-input.dropdown.email")
                                .flyout({
                                    let view = view.clone();
                                    move |_, _, _| {
                                        let v1 = view.clone();
                                        let v2 = view.clone();
                                        let v3 = view.clone();
                                        StackPanel::vertical()
                                            .spacing(px(2.0))
                                            .child(flyout_menu_item(
                                                "dd-send",
                                                "gallery.basic-input.dropdown.send",
                                                "Send Message",
                                                move |_, cx| {
                                                    v1.update(cx, |this, cx| {
                                                        this.dropdown_action =
                                                            SharedString::from("Send Message");
                                                        cx.notify();
                                                    });
                                                },
                                            ))
                                            .child(flyout_menu_item(
                                                "dd-reply",
                                                "gallery.basic-input.dropdown.reply",
                                                "Reply All",
                                                move |_, cx| {
                                                    v2.update(cx, |this, cx| {
                                                        this.dropdown_action =
                                                            SharedString::from("Reply All");
                                                        cx.notify();
                                                    });
                                                },
                                            ))
                                            .child(flyout_menu_item(
                                                "dd-forward",
                                                "gallery.basic-input.dropdown.forward",
                                                "Forward Thread",
                                                move |_, cx| {
                                                    v3.update(cx, |this, cx| {
                                                        this.dropdown_action =
                                                            SharedString::from("Forward Thread");
                                                        cx.notify();
                                                    });
                                                },
                                            ))
                                    }
                                }),
                        )
                        .child(
                            SplitButton::new("split-color")
                                .label(self.split_color.clone())
                                .leading_icon(IconName::Color)
                                .disabled(self.flyout_buttons_disabled)
                                .accessibility_label("Apply Accent Color")
                                .accessibility_id("gallery.basic-input.split.color")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.split_apply_count += 1;
                                    cx.notify();
                                }))
                                .flyout({
                                    let view = view.clone();
                                    move |_, _, _| {
                                        let v1 = view.clone();
                                        let v2 = view.clone();
                                        let v3 = view.clone();
                                        StackPanel::vertical()
                                            .spacing(px(2.0))
                                            .child(flyout_menu_item(
                                                "sp-blue",
                                                "gallery.basic-input.split.blue",
                                                "Ocean Blue",
                                                move |_, cx| {
                                                    v1.update(cx, |this, cx| {
                                                        this.split_color =
                                                            SharedString::from("Ocean Blue");
                                                        cx.notify();
                                                    });
                                                },
                                            ))
                                            .child(flyout_menu_item(
                                                "sp-emerald",
                                                "gallery.basic-input.split.emerald",
                                                "Emerald Green",
                                                move |_, cx| {
                                                    v2.update(cx, |this, cx| {
                                                        this.split_color =
                                                            SharedString::from("Emerald Green");
                                                        cx.notify();
                                                    });
                                                },
                                            ))
                                            .child(flyout_menu_item(
                                                "sp-crimson",
                                                "gallery.basic-input.split.crimson",
                                                "Crimson Red",
                                                move |_, cx| {
                                                    v3.update(cx, |this, cx| {
                                                        this.split_color =
                                                            SharedString::from("Crimson Red");
                                                        cx.notify();
                                                    });
                                                },
                                            ))
                                    }
                                }),
                        )
                        .child(
                            ToggleSplitButton::new("toggle-split-bullets")
                                .label(self.toggle_split_style.clone())
                                .leading_icon(IconName::List)
                                .checked(self.toggle_split_checked)
                                .disabled(self.flyout_buttons_disabled)
                                .accessibility_label("Bullet List Style Toggle")
                                .accessibility_id("gallery.basic-input.toggle-split.bullets")
                                .on_change({
                                    let view = view.clone();
                                    move |checked, _, _, cx| {
                                        view.update(cx, |this, cx| {
                                            this.toggle_split_checked = checked;
                                            cx.notify();
                                        });
                                    }
                                })
                                .flyout({
                                    let view = view.clone();
                                    move |_, _, _| {
                                        let v1 = view.clone();
                                        let v2 = view.clone();
                                        StackPanel::vertical()
                                            .spacing(px(2.0))
                                            .child(flyout_menu_item(
                                                "ts-disc",
                                                "gallery.basic-input.toggle-split.disc",
                                                "Disc Bullets",
                                                move |_, cx| {
                                                    v1.update(cx, |this, cx| {
                                                        this.toggle_split_style =
                                                            SharedString::from("Disc Bullets");
                                                        this.toggle_split_checked = true;
                                                        cx.notify();
                                                    });
                                                },
                                            ))
                                            .child(flyout_menu_item(
                                                "ts-num",
                                                "gallery.basic-input.toggle-split.numbered",
                                                "Numbered List",
                                                move |_, cx| {
                                                    v2.update(cx, |this, cx| {
                                                        this.toggle_split_style =
                                                            SharedString::from("Numbered List");
                                                        this.toggle_split_checked = true;
                                                        cx.notify();
                                                    });
                                                },
                                            ))
                                    }
                                }),
                        ),
                )
                .child(TextBlock::caption(format!(
                    "DropDown: {} · Split applied: {}x ({}) · ToggleSplit: {} ({})",
                    self.dropdown_action,
                    self.split_apply_count,
                    self.split_color,
                    self.toggle_split_checked,
                    self.toggle_split_style
                ))),
        )
        .option(option_checkbox(
            "opt-flyout-btns-disabled",
            "gallery.basic-input.opt.flyout-btns-disabled",
            "Disable all",
            self.flyout_buttons_disabled,
            {
                let view = view.clone();
                move |checked, _, cx| {
                    view.update(cx, |this, cx| {
                        this.flyout_buttons_disabled = checked;
                        cx.notify();
                    });
                }
            },
        ));

        // 4. CheckBox
        let checkbox_example =
            ControlExample::new("ex-checkbox", "CheckBox (Two-State & Tri-State)")
                .description(
                    "Binary and indeterminate checkboxes with animated Fluent checkmark reveal.",
                )
                .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/checkbox")
                .source_code(
                    "CheckBox::new(\"auto-save\")\n\
                 \x20   .label(\"Enable Auto-Save\")\n\
                 \x20   .checked(enabled)\n\
                 \x20   .on_change(|state, _, _, _| { /* handle */ });\n\n\
                 CheckBox::new(\"select-all\")\n\
                 \x20   .label(\"Select All Packages\")\n\
                 \x20   .three_state(true)\n\
                 \x20   .state(CheckboxState::Indeterminate);",
                )
                .preview(density_scope(
                    self.checkbox_compact,
                    StackPanel::vertical()
                        .spacing(px(10.0))
                        .child(
                            CheckBox::new("cb-two-state")
                                .label("Enable Auto-Save")
                                .checked(self.checkbox_two_state)
                                .disabled(self.checkbox_disabled)
                                .accessibility_label("Enable Auto-Save")
                                .accessibility_id("gallery.basic-input.checkbox.two-state")
                                .on_change({
                                    let view = view.clone();
                                    move |state, _, _, cx| {
                                        view.update(cx, |this, cx| {
                                            this.checkbox_two_state =
                                                state == CheckboxState::Checked;
                                            cx.notify();
                                        });
                                    }
                                }),
                        )
                        .child(
                            CheckBox::new("cb-three-state")
                                .label("Select All Packages (Tri-State)")
                                .three_state(true)
                                .state(self.checkbox_three_state)
                                .disabled(self.checkbox_disabled)
                                .accessibility_label("Select All Packages")
                                .accessibility_id("gallery.basic-input.checkbox.three-state")
                                .on_change({
                                    let view = view.clone();
                                    move |state, _, _, cx| {
                                        view.update(cx, |this, cx| {
                                            this.checkbox_three_state = state;
                                            cx.notify();
                                        });
                                    }
                                }),
                        )
                        .child(TextBlock::caption(format!(
                            "Two-state: {} · Tri-state: {:?}",
                            self.checkbox_two_state, self.checkbox_three_state
                        ))),
                ))
                .option(option_checkbox(
                    "opt-cb-disabled",
                    "gallery.basic-input.opt.cb-disabled",
                    "Disable checkboxes",
                    self.checkbox_disabled,
                    {
                        let view = view.clone();
                        move |checked, _, cx| {
                            view.update(cx, |this, cx| {
                                this.checkbox_disabled = checked;
                                cx.notify();
                            });
                        }
                    },
                ))
                .option(option_checkbox(
                    "opt-cb-compact",
                    "gallery.basic-input.opt.cb-compact",
                    "Compact density",
                    self.checkbox_compact,
                    {
                        let view = view.clone();
                        move |checked, _, cx| {
                            view.update(cx, |this, cx| {
                                this.checkbox_compact = checked;
                                cx.notify();
                            });
                        }
                    },
                ));

        // 5. RadioButton & RadioButtons
        let radio_example = ControlExample::new("ex-radio", "RadioButton & RadioButtons")
            .description("Standalone mutually exclusive radio options and multi-column RadioButtons with roving arrow-key navigation.")
            .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/radio-button")
            .source_code(
                "RadioButtons::new(\"audio-channel\")\n\
                 \x20   .header(\"Audio Output Channel\")\n\
                 \x20   .max_columns(2)\n\
                 \x20   .selected_index(selected)\n\
                 \x20   .option(RadioButtonOption::new(\"Stereo\"))\n\
                 \x20   .option(RadioButtonOption::new(\"Surround\"));",
            )
            .preview(
                StackPanel::vertical()
                    .spacing(px(12.0))
                    .child(
                        WrapPanel::new()
                            .horizontal_spacing(px(16.0))
                            .vertical_spacing(px(8.0))
                            .child(
                                RadioButton::new("radio-light")
                                    .label("Option Alpha")
                                    .checked(self.standalone_radio == 0)
                                    .disabled(self.radio_disabled)
                                    .accessibility_label("Option Alpha Radio")
                                    .accessibility_id("gallery.basic-input.radio.alpha")
                                    .on_change({
                                        let view = view.clone();
                                        move |_, _, _, cx| {
                                            view.update(cx, |this, cx| {
                                                this.standalone_radio = 0;
                                                cx.notify();
                                            });
                                        }
                                    }),
                            )
                            .child(
                                RadioButton::new("radio-dark")
                                    .label("Option Beta")
                                    .checked(self.standalone_radio == 1)
                                    .disabled(self.radio_disabled)
                                    .accessibility_label("Option Beta Radio")
                                    .accessibility_id("gallery.basic-input.radio.beta")
                                    .on_change({
                                        let view = view.clone();
                                        move |_, _, _, cx| {
                                            view.update(cx, |this, cx| {
                                                this.standalone_radio = 1;
                                                cx.notify();
                                            });
                                        }
                                    }),
                            ),
                    )
                    .child(
                        RadioButtons::new("radio-group-channels")
                            .header("Audio Output Channel")
                            .max_columns(self.radio_max_columns)
                            .selected_index(self.radio_group_index)
                            .disabled(self.radio_disabled)
                            .accessibility_label("Audio Output Channel")
                            .accessibility_id("gallery.basic-input.radiobuttons.channels")
                            .item(
                                RadioButtonOption::new("Channel Stereo")
                                    .accessibility_id("gallery.basic-input.radiobuttons.stereo"),
                            )
                            .item(
                                RadioButtonOption::new("Channel Surround")
                                    .accessibility_id("gallery.basic-input.radiobuttons.surround"),
                            )
                            .item(
                                RadioButtonOption::new("Channel Mono")
                                    .accessibility_id("gallery.basic-input.radiobuttons.mono"),
                            )
                            .item(
                                RadioButtonOption::new("Channel Spatial (Disabled)")
                                    .disabled(true)
                                    .accessibility_id("gallery.basic-input.radiobuttons.spatial"),
                            )
                            .on_select({
                                let view = view.clone();
                                move |index, _, cx| {
                                    view.update(cx, |this, cx| {
                                        this.radio_group_index = Some(index);
                                        cx.notify();
                                    });
                                }
                            }),
                    )
                    .child(TextBlock::caption(format!(
                        "Standalone: {} · RadioButtons: {selected_channel}",
                        if self.standalone_radio == 0 {
                            "Option Alpha"
                        } else {
                            "Option Beta"
                        }
                    ))),
            )
            .option(option_choice_group(
                "MaxColumns",
                [1usize, 2, 3].into_iter().map(|cols| {
                    let view = view.clone();
                    option_choice_button(
                        SharedString::from(format!("opt-radio-cols-{cols}")),
                        format!("gallery.basic-input.opt.radio-cols-{cols}"),
                        format!("{cols} col"),
                        self.radio_max_columns == cols,
                        move |_, cx| {
                            view.update(cx, |this, cx| {
                                this.radio_max_columns = cols;
                                cx.notify();
                            });
                        },
                    )
                }),
            ))
            .option(option_checkbox(
                "opt-radio-disabled",
                "gallery.basic-input.opt.radio-disabled",
                "Disable group",
                self.radio_disabled,
                {
                    let view = view.clone();
                    move |checked, _, cx| {
                        view.update(cx, |this, cx| {
                            this.radio_disabled = checked;
                            cx.notify();
                        });
                    }
                },
            ));

        // 6. ToggleSwitch
        let toggle_switch_example = ControlExample::new("ex-toggle-switch", "ToggleSwitch")
            .description("Physical switch with 167ms thumb slide and press-morph animation.")
            .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/toggles")
            .source_code(
                "ToggleSwitch::new(\"notifications\")\n\
                 \x20   .header(\"Desktop Notifications\")\n\
                 \x20   .checked(enabled)\n\
                 \x20   .on_content(\"On\")\n\
                 \x20   .off_content(\"Off\")\n\
                 \x20   .on_change(|next, _, _, _| { /* handle */ });",
            )
            .preview(density_scope(
                self.toggle_switch_compact,
                StackPanel::vertical()
                    .spacing(px(10.0))
                    .child(
                        ToggleSwitch::new("switch-notifications")
                            .header("Desktop Notifications")
                            .checked(self.toggle_switch_checked)
                            .disabled(self.toggle_switch_disabled)
                            .on_content("Enabled")
                            .off_content("Muted")
                            .accessibility_label("Desktop Notifications")
                            .accessibility_id("gallery.basic-input.toggle-switch.notifications")
                            .on_change({
                                let view = view.clone();
                                move |checked, _, _, cx| {
                                    view.update(cx, |this, cx| {
                                        this.toggle_switch_checked = checked;
                                        cx.notify();
                                    });
                                }
                            }),
                    )
                    .child(TextBlock::caption(format!(
                        "State: {}",
                        if self.toggle_switch_checked {
                            "Enabled"
                        } else {
                            "Muted"
                        }
                    ))),
            ))
            .option(option_checkbox(
                "opt-switch-disabled",
                "gallery.basic-input.opt.switch-disabled",
                "Disable switch",
                self.toggle_switch_disabled,
                {
                    let view = view.clone();
                    move |checked, _, cx| {
                        view.update(cx, |this, cx| {
                            this.toggle_switch_disabled = checked;
                            cx.notify();
                        });
                    }
                },
            ))
            .option(option_checkbox(
                "opt-switch-compact",
                "gallery.basic-input.opt.switch-compact",
                "Compact density",
                self.toggle_switch_compact,
                {
                    let view = view.clone();
                    move |checked, _, cx| {
                        view.update(cx, |this, cx| {
                            this.toggle_switch_compact = checked;
                            cx.notify();
                        });
                    }
                },
            ));

        // 7. Slider
        let slider_example = ControlExample::new("ex-slider", "Slider (Horizontal & Vertical)")
            .description(
                "Range slider with configurable tick placement, live drag tooltip, and inner-dot hover/press morphing.",
            )
            .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/slider")
            .source_code(
                "Slider::new(&slider_state)\n\
                 \x20   .header(\"Playback Volume\")\n\
                 \x20   .tick_frequency(20.0)\n\
                 \x20   .tick_placement(TickPlacement::BottomRight)\n\
                 \x20   .show_value_tooltip(true);",
            )
            .preview(
                StackPanel::vertical()
                    .spacing(px(14.0))
                    .child(
                        div().w(px(320.0)).child(
                            Slider::new("slider-volume", &self.horizontal_slider)
                                .header("Playback Volume")
                                .tick_frequency(20.0)
                                .tick_placement(self.slider_ticks)
                                .show_value_tooltip(true)
                                .disabled(self.slider_disabled)
                                .accessibility_label("Playback Volume Slider")
                                .accessibility_id("gallery.basic-input.slider.volume"),
                        ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(20.0))
                            .child(
                                div().h(px(120.0)).child(
                                    Slider::new("slider-gain", &self.vertical_slider)
                                        .vertical()
                                        .header("Gain")
                                        .tick_frequency(2.0)
                                        .tick_placement(self.slider_ticks)
                                        .disabled(self.slider_disabled)
                                        .accessibility_label("Vertical Gain Slider")
                                        .accessibility_id("gallery.basic-input.slider.gain"),
                                ),
                            )
                            .child(TextBlock::caption(format!(
                                "Volume: {h_val:.0}% · Gain: {v_val:.0} dB"
                            ))),
                    ),
            )
            .option(option_choice_group(
                "TickPlacement",
                [
                    ("None", TickPlacement::None, "none"),
                    ("BottomRight", TickPlacement::BottomRight, "bottom"),
                    ("TopLeft", TickPlacement::TopLeft, "top"),
                    ("Outside", TickPlacement::Outside, "outside"),
                ]
                .into_iter()
                .map(|(label, placement, slug)| {
                    let view = view.clone();
                    option_choice_button(
                        SharedString::from(format!("opt-slider-tick-{slug}")),
                        format!("gallery.basic-input.opt.slider-tick-{slug}"),
                        label,
                        self.slider_ticks == placement,
                        move |_, cx| {
                            view.update(cx, |this, cx| {
                                this.slider_ticks = placement;
                                cx.notify();
                            });
                        },
                    )
                }),
            ))
            .option(option_checkbox(
                "opt-slider-disabled",
                "gallery.basic-input.opt.slider-disabled",
                "Disable sliders",
                self.slider_disabled,
                {
                    let view = view.clone();
                    move |checked, _, cx| {
                        view.update(cx, |this, cx| {
                            this.slider_disabled = checked;
                            cx.notify();
                        });
                    }
                },
            ));

        // 8. RatingControl
        let rating_example = ControlExample::new("ex-rating", "RatingControl")
            .description("Star rating with hover preview, half-star precision, placeholder value, and clear toggle.")
            .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/rating")
            .source_code(
                "RatingControl::new(\"product-rating\")\n\
                 \x20   .value(rating)\n\
                 \x20   .placeholder_value(3.5)\n\
                 \x20   .is_clear_enabled(true)\n\
                 \x20   .caption(\"Product Rating\");",
            )
            .preview(
                StackPanel::vertical()
                    .spacing(px(12.0))
                    .child(
                        RatingControl::new("rating-standard")
                            .value(self.standard_rating)
                            .placeholder_value(Some(3.0))
                            .clearable(self.rating_clear_enabled)
                            .readonly(self.rating_read_only)
                            .caption("Standard Rating (1..5)")
                            .accessibility_label("Standard Product Rating")
                            .accessibility_id("gallery.basic-input.rating.standard")
                            .on_change({
                                let view = view.clone();
                                move |value, _, cx| {
                                    view.update(cx, |this, cx| {
                                        this.standard_rating = value;
                                        cx.notify();
                                    });
                                }
                            }),
                    )
                    .child(
                        RatingControl::new("rating-half")
                            .value(self.half_rating)
                            .allow_half(true)
                            .clearable(self.rating_clear_enabled)
                            .readonly(self.rating_read_only)
                            .caption("Half-Star Rating (0.5 step)")
                            .accessibility_label("Half Star Rating")
                            .accessibility_id("gallery.basic-input.rating.half")
                            .on_change({
                                let view = view.clone();
                                move |value, _, cx| {
                                    view.update(cx, |this, cx| {
                                        this.half_rating = value;
                                        cx.notify();
                                    });
                                }
                            }),
                    )
                    .child(TextBlock::caption(format!(
                        "Standard: {:?} · Half-star: {:?}",
                        self.standard_rating, self.half_rating
                    ))),
            )
            .option(option_checkbox(
                "opt-rating-clear",
                "gallery.basic-input.opt.rating-clear",
                "IsClearEnabled",
                self.rating_clear_enabled,
                {
                    let view = view.clone();
                    move |checked, _, cx| {
                        view.update(cx, |this, cx| {
                            this.rating_clear_enabled = checked;
                            cx.notify();
                        });
                    }
                },
            ))
            .option(option_checkbox(
                "opt-rating-readonly",
                "gallery.basic-input.opt.rating-readonly",
                "IsReadOnly",
                self.rating_read_only,
                {
                    let view = view.clone();
                    move |checked, _, cx| {
                        view.update(cx, |this, cx| {
                            this.rating_read_only = checked;
                            cx.notify();
                        });
                    }
                },
            ));

        // 9. ComboBox
        let combo_example = ControlExample::new("ex-combobox", "ComboBox (Standard & Editable)")
            .description(
                "Drop-down selector with Acrylic PopupThemeTransition, Alt+Down / F4 keyboard opening, and editable text entry.",
            )
            .doc_url("https://learn.microsoft.com/en-us/windows/apps/design/controls/combo-box")
            .source_code(
                "ComboBox::new(\"font-family\")\n\
                 \x20   .header(\"Font Family\")\n\
                 \x20   .items([ComboBoxItem::new(\"Segoe UI Variable\"), ComboBoxItem::new(\"Cascadia Code\")])\n\
                 \x20   .selected_index(selected);",
            )
            .preview(density_scope(
                self.combo_compact,
                StackPanel::vertical()
                    .spacing(px(12.0))
                    .child(
                        WrapPanel::new()
                            .horizontal_spacing(px(16.0))
                            .vertical_spacing(px(12.0))
                            .child(
                                ComboBox::new("combo-font")
                                    .header("Font Family")
                                    .placeholder("Choose a font")
                                    .width(px(220.0))
                                    .selected_index(self.font_index)
                                    .disabled(self.combo_disabled)
                                    .accessibility_label("Font Family ComboBox")
                                    .accessibility_id("gallery.basic-input.combobox.font")
                                    .items(font_items.into_iter().map(ComboBoxItem::new))
                                    .on_select({
                                        let view = view.clone();
                                        move |index, _, _, cx| {
                                            view.update(cx, |this, cx| {
                                                this.font_index = Some(index);
                                                cx.notify();
                                            });
                                        }
                                    }),
                            )
                            .child(
                                ComboBox::new("combo-size")
                                    .header("Font Size (Editable)")
                                    .placeholder("Enter or select size")
                                    .editable(true)
                                    .width(px(220.0))
                                    .selected_index(self.editable_size_index)
                                    .disabled(self.combo_disabled)
                                    .accessibility_label("Editable Font Size ComboBox")
                                    .accessibility_id("gallery.basic-input.combobox.size")
                                    .items(size_items.into_iter().map(ComboBoxItem::new))
                                    .on_select({
                                        let view = view.clone();
                                        move |index, item, _, cx| {
                                            let label = item.label.clone();
                                            view.update(cx, |this, cx| {
                                                this.editable_size_index = Some(index);
                                                this.editable_size_text = label;
                                                cx.notify();
                                            });
                                        }
                                    })
                                    .on_text_change({
                                        let view = view.clone();
                                        move |text, _, cx| {
                                            let text = text.clone();
                                            view.update(cx, |this, cx| {
                                                this.editable_size_text = text;
                                                cx.notify();
                                            });
                                        }
                                    }),
                            ),
                    )
                    .child(TextBlock::caption(format!(
                        "Selected font: {selected_font} · Editable size: {}",
                        self.editable_size_text
                    ))),
            ))
            .option(option_checkbox(
                "opt-combo-disabled",
                "gallery.basic-input.opt.combo-disabled",
                "Disable ComboBoxes",
                self.combo_disabled,
                {
                    let view = view.clone();
                    move |checked, _, cx| {
                        view.update(cx, |this, cx| {
                            this.combo_disabled = checked;
                            cx.notify();
                        });
                    }
                },
            ))
            .option(option_checkbox(
                "opt-combo-compact",
                "gallery.basic-input.opt.combo-compact",
                "Compact density",
                self.combo_compact,
                {
                    let view = view.clone();
                    move |checked, _, cx| {
                        view.update(cx, |this, cx| {
                            this.combo_compact = checked;
                            cx.notify();
                        });
                    }
                },
            ));

        story_examples(
            self.focus_control,
            vec![
                (&["button", "hyperlink-button"], button_example),
                (&["repeat-button", "toggle-button"], repeat_toggle_example),
                (
                    &["drop-down-button", "split-button", "toggle-split-button"],
                    flyout_buttons_example,
                ),
                (&["check-box"], checkbox_example),
                (&["radio-button", "radio-buttons"], radio_example),
                (&["toggle-switch"], toggle_switch_example),
                (&["slider"], slider_example),
                (&["rating-control"], rating_example),
                (&["combo-box"], combo_example),
            ],
        )
    }
}
