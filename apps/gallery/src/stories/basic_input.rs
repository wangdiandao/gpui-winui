//! Interactive Gallery story showcasing all 14 WinUI 3 Basic Input & Selection controls.
//!
//! Every interactive control carries a unique accessible name and unique Windows UIA
//! `AutomationId` (`gallery.basic-input.<control>`) so `agent-desktop` never hits
//! `AMBIGUOUS_TARGET`.

use gpui::{
    AnyView, App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render,
    SharedString, Styled, Window, div, px,
};
use gpui_winui::{
    Button, CheckBox, CheckboxState, ComboBox, ComboBoxItem, DropDownButton, HyperlinkButton,
    IconName, RadioButton, RadioButtonOption, RadioButtons, RatingControl, RepeatButton, Slider,
    SliderEvent, SliderState, SplitButton, Surface, TextBlock, TickPlacement, ToggleButton,
    ToggleSplitButton, ToggleSwitch,
};

use crate::{StoryEntry, StoryMeta};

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

fn build_view(_window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(BasicInputStory::new).into()
}

/// Interactive state container for all 14 Basic Input & Selection controls.
pub struct BasicInputStory {
    button_clicks: usize,
    button_last_variant: SharedString,
    button_loading: bool,
    hyperlink_clicks: usize,
    hyperlink_last_href: SharedString,
    repeat_count: usize,
    toggle_checked: bool,
    dropdown_action: SharedString,
    split_color: SharedString,
    split_apply_count: usize,
    toggle_split_checked: bool,
    toggle_split_style: SharedString,
    checkbox_two_state: bool,
    checkbox_three_state: CheckboxState,
    standalone_radio: usize,
    radio_group_index: Option<usize>,
    toggle_switch_checked: bool,
    horizontal_slider: Entity<SliderState>,
    vertical_slider: Entity<SliderState>,
    standard_rating: Option<f32>,
    half_rating: Option<f32>,
    font_index: Option<usize>,
    editable_size_index: Option<usize>,
    editable_size_text: SharedString,
}

impl BasicInputStory {
    fn new(cx: &mut Context<Self>) -> Self {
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
            button_clicks: 0,
            button_last_variant: SharedString::from("None"),
            button_loading: false,
            hyperlink_clicks: 0,
            hyperlink_last_href: SharedString::from("None"),
            repeat_count: 0,
            toggle_checked: false,
            dropdown_action: SharedString::from("None"),
            split_color: SharedString::from("Ocean Blue"),
            split_apply_count: 0,
            toggle_split_checked: false,
            toggle_split_style: SharedString::from("Disc Bullets"),
            checkbox_two_state: false,
            checkbox_three_state: CheckboxState::Indeterminate,
            standalone_radio: 0,
            radio_group_index: Some(0),
            toggle_switch_checked: true,
            horizontal_slider,
            vertical_slider,
            standard_rating: Some(3.0),
            half_rating: Some(3.5),
            font_index: Some(0),
            editable_size_index: Some(1),
            editable_size_text: SharedString::from("14 pt"),
        }
    }
}

fn flyout_menu_item(
    id: &'static str,
    a11y_id: &'static str,
    label: &'static str,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> impl IntoElement {
    Button::new(id)
        .label(label)
        .subtle()
        .accessibility_label(label)
        .accessibility_id(a11y_id)
        .on_click(move |_, window, cx| on_click(window, cx))
}

impl Render for BasicInputStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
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

        let view = cx.entity().clone();

        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .w_full()
            // 1. Buttons & HyperlinkButton
            .child(
                Surface::card()
                    .padding(px(12.0))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(12.0))
                            .child(TextBlock::subtitle("Buttons & HyperlinkButton"))
                            .child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .gap(px(8.0))
                                    .child(
                                        Button::new("btn-standard")
                                            .label("Standard Button")
                                            .standard()
                                            .accessibility_label("Standard Button")
                                            .accessibility_id("gallery.basic-input.button.standard")
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.button_clicks += 1;
                                                this.button_last_variant =
                                                    SharedString::from("Standard");
                                                cx.notify();
                                            })),
                                    )
                                    .child(
                                        Button::new("btn-accent")
                                            .label("Accent Button")
                                            .accent()
                                            .leading_icon(IconName::Save)
                                            .accessibility_label("Accent Button")
                                            .accessibility_id("gallery.basic-input.button.accent")
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.button_clicks += 1;
                                                this.button_last_variant =
                                                    SharedString::from("Accent");
                                                cx.notify();
                                            })),
                                    )
                                    .child(
                                        Button::new("btn-subtle")
                                            .label("Subtle Button")
                                            .subtle()
                                            .trailing_icon(IconName::ChevronRight)
                                            .accessibility_label("Subtle Button")
                                            .accessibility_id("gallery.basic-input.button.subtle")
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.button_clicks += 1;
                                                this.button_last_variant =
                                                    SharedString::from("Subtle");
                                                cx.notify();
                                            })),
                                    )
                                    .child(
                                        Button::new("btn-loading")
                                            .label("Save Changes")
                                            .accent()
                                            .loading(self.button_loading)
                                            .accessibility_label("Loading Demo Button")
                                            .accessibility_id("gallery.basic-input.button.loading")
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.button_clicks += 1;
                                                this.button_last_variant =
                                                    SharedString::from("LoadingDemo");
                                                cx.notify();
                                            })),
                                    )
                                    .child(
                                        Button::new("btn-loading-toggle")
                                            .label(if self.button_loading {
                                                "Stop Loading"
                                            } else {
                                                "Start Loading"
                                            })
                                            .accessibility_label("Toggle Loading State")
                                            .accessibility_id(
                                                "gallery.basic-input.button.loading-toggle",
                                            )
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.button_loading = !this.button_loading;
                                                cx.notify();
                                            })),
                                    )
                                    .child(
                                        Button::new("btn-disabled")
                                            .label("Disabled Button")
                                            .disabled(true)
                                            .accessibility_label("Disabled Button")
                                            .accessibility_id("gallery.basic-input.button.disabled"),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .gap(px(12.0))
                                    .child(
                                        HyperlinkButton::new(
                                            "hyperlink-docs",
                                            "Open WinUI 3 Documentation",
                                        )
                                        .href("https://learn.microsoft.com/windows/apps/winui/winui3/")
                                        .trailing_icon(IconName::OpenInNew)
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
                                    )
                                    .child(
                                        HyperlinkButton::new(
                                            "hyperlink-disabled",
                                            "Disabled Documentation Link",
                                        )
                                        .disabled(true)
                                        .accessibility_label("Disabled Documentation Link")
                                        .accessibility_id("gallery.basic-input.hyperlink.disabled"),
                                    ),
                            )
                            .child(TextBlock::caption(format!(
                                "Button clicks: {} (last: {}) · Loading: {} · Hyperlink clicks: {} (href: {})",
                                self.button_clicks,
                                self.button_last_variant,
                                self.button_loading,
                                self.hyperlink_clicks,
                                self.hyperlink_last_href
                            ))),
                    ),
            )
            // 2. RepeatButton, ToggleButton, DropDownButton, SplitButton, ToggleSplitButton
            .child(
                Surface::card()
                    .padding(px(12.0))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(12.0))
                            .child(TextBlock::subtitle(
                                "Repeat, Toggle, DropDown & Split Buttons",
                            ))
                            .child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .gap(px(10.0))
                                    .child(
                                        RepeatButton::new("repeat-btn")
                                            .label("Hold to Increment")
                                            .leading_icon(IconName::Add)
                                            .accessibility_label("Hold to Increment Counter")
                                            .accessibility_id("gallery.basic-input.repeat-button")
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
                                        ToggleButton::new("toggle-btn")
                                            .label("Pin Toolbar")
                                            .leading_icon(IconName::Pin)
                                            .checked(self.toggle_checked)
                                            .accessibility_label("Pin Toolbar Toggle")
                                            .accessibility_id("gallery.basic-input.toggle-button")
                                            .on_change({
                                                let view = view.clone();
                                                move |checked, _, _, cx| {
                                                    view.update(cx, |this, cx| {
                                                        this.toggle_checked = checked;
                                                        cx.notify();
                                                    });
                                                }
                                            }),
                                    )
                                    .child(
                                        DropDownButton::new("dropdown-btn")
                                            .label("Email Actions")
                                            .leading_icon(IconName::Mail)
                                            .accessibility_label("Email Actions DropDown")
                                            .accessibility_id("gallery.basic-input.dropdown-button")
                                            .flyout({
                                                let view = view.clone();
                                                move |popover, _window, cx| {
                                                    let pop = cx.entity().clone();
                                                    let _ = popover;
                                                    div()
                                                        .flex()
                                                        .flex_col()
                                                        .gap(px(2.0))
                                                        .child(flyout_menu_item(
                                                            "dd-reply",
                                                            "gallery.basic-input.dropdown-button.reply",
                                                            "Reply to Sender",
                                                            {
                                                                let view = view.clone();
                                                                let pop = pop.clone();
                                                                move |window, cx| {
                                                                    view.update(cx, |this, cx| {
                                                                        this.dropdown_action =
                                                                            SharedString::from("Reply to Sender");
                                                                        cx.notify();
                                                                    });
                                                                    pop.update(cx, |p, cx| p.dismiss(window, cx));
                                                                }
                                                            },
                                                        ))
                                                        .child(flyout_menu_item(
                                                            "dd-forward",
                                                            "gallery.basic-input.dropdown-button.forward",
                                                            "Forward Message",
                                                            {
                                                                let view = view.clone();
                                                                let pop = pop.clone();
                                                                move |window, cx| {
                                                                    view.update(cx, |this, cx| {
                                                                        this.dropdown_action =
                                                                            SharedString::from("Forward Message");
                                                                        cx.notify();
                                                                    });
                                                                    pop.update(cx, |p, cx| p.dismiss(window, cx));
                                                                }
                                                            },
                                                        ))
                                                        .child(flyout_menu_item(
                                                            "dd-archive",
                                                            "gallery.basic-input.dropdown-button.archive",
                                                            "Archive Thread",
                                                            move |window, cx| {
                                                                view.update(cx, |this, cx| {
                                                                    this.dropdown_action =
                                                                        SharedString::from("Archive Thread");
                                                                    cx.notify();
                                                                });
                                                                pop.update(cx, |p, cx| p.dismiss(window, cx));
                                                            },
                                                        ))
                                                }
                                            }),
                                    )
                                    .child(
                                        SplitButton::new("split-btn")
                                            .label(format!("Apply {}", self.split_color))
                                            .leading_icon(IconName::Color)
                                            .accessibility_label("Apply Brush Color")
                                            .accessibility_id("gallery.basic-input.split-button")
                                            .flyout_accessibility_label("Choose Brush Color Options")
                                            .flyout_accessibility_id(
                                                "gallery.basic-input.split-button.flyout",
                                            )
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.split_apply_count += 1;
                                                cx.notify();
                                            }))
                                            .flyout({
                                                let view = view.clone();
                                                move |_popover, _window, cx| {
                                                    let pop = cx.entity().clone();
                                                    div()
                                                        .flex()
                                                        .flex_col()
                                                        .gap(px(2.0))
                                                        .child(flyout_menu_item(
                                                            "split-blue",
                                                            "gallery.basic-input.split-button.blue",
                                                            "Ocean Blue",
                                                            {
                                                                let view = view.clone();
                                                                let pop = pop.clone();
                                                                move |window, cx| {
                                                                    view.update(cx, |this, cx| {
                                                                        this.split_color =
                                                                            SharedString::from("Ocean Blue");
                                                                        cx.notify();
                                                                    });
                                                                    pop.update(cx, |p, cx| p.dismiss(window, cx));
                                                                }
                                                            },
                                                        ))
                                                        .child(flyout_menu_item(
                                                            "split-green",
                                                            "gallery.basic-input.split-button.green",
                                                            "Forest Green",
                                                            {
                                                                let view = view.clone();
                                                                let pop = pop.clone();
                                                                move |window, cx| {
                                                                    view.update(cx, |this, cx| {
                                                                        this.split_color =
                                                                            SharedString::from("Forest Green");
                                                                        cx.notify();
                                                                    });
                                                                    pop.update(cx, |p, cx| p.dismiss(window, cx));
                                                                }
                                                            },
                                                        ))
                                                        .child(flyout_menu_item(
                                                            "split-orange",
                                                            "gallery.basic-input.split-button.orange",
                                                            "Sunset Orange",
                                                            move |window, cx| {
                                                                view.update(cx, |this, cx| {
                                                                    this.split_color =
                                                                        SharedString::from("Sunset Orange");
                                                                    cx.notify();
                                                                });
                                                                pop.update(cx, |p, cx| p.dismiss(window, cx));
                                                            },
                                                        ))
                                                }
                                            }),
                                    )
                                    .child(
                                        ToggleSplitButton::new("toggle-split-btn")
                                            .label(self.toggle_split_style.clone())
                                            .leading_icon(IconName::List)
                                            .checked(self.toggle_split_checked)
                                            .accessibility_label("Toggle Bulleted List")
                                            .accessibility_id(
                                                "gallery.basic-input.toggle-split-button",
                                            )
                                            .flyout_accessibility_label("Choose List Marker Style")
                                            .flyout_accessibility_id(
                                                "gallery.basic-input.toggle-split-button.flyout",
                                            )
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
                                                move |_popover, _window, cx| {
                                                    let pop = cx.entity().clone();
                                                    div()
                                                        .flex()
                                                        .flex_col()
                                                        .gap(px(2.0))
                                                        .child(flyout_menu_item(
                                                            "ts-disc",
                                                            "gallery.basic-input.toggle-split-button.disc",
                                                            "Disc Bullets",
                                                            {
                                                                let view = view.clone();
                                                                let pop = pop.clone();
                                                                move |window, cx| {
                                                                    view.update(cx, |this, cx| {
                                                                        this.toggle_split_style =
                                                                            SharedString::from("Disc Bullets");
                                                                        this.toggle_split_checked = true;
                                                                        cx.notify();
                                                                    });
                                                                    pop.update(cx, |p, cx| p.dismiss(window, cx));
                                                                }
                                                            },
                                                        ))
                                                        .child(flyout_menu_item(
                                                            "ts-numbered",
                                                            "gallery.basic-input.toggle-split-button.numbered",
                                                            "Numbered List",
                                                            move |window, cx| {
                                                                view.update(cx, |this, cx| {
                                                                    this.toggle_split_style =
                                                                        SharedString::from("Numbered List");
                                                                    this.toggle_split_checked = true;
                                                                    cx.notify();
                                                                });
                                                                pop.update(cx, |p, cx| p.dismiss(window, cx));
                                                            },
                                                        ))
                                                }
                                            }),
                                    ),
                            )
                            .child(TextBlock::caption(format!(
                                "Repeat: {} · Toggle: {} · DropDown: {} · Split: {} ({}x) · ToggleSplit: {} ({})",
                                self.repeat_count,
                                if self.toggle_checked { "On" } else { "Off" },
                                self.dropdown_action,
                                self.split_color,
                                self.split_apply_count,
                                if self.toggle_split_checked { "On" } else { "Off" },
                                self.toggle_split_style
                            ))),
                    ),
            )
            // 3. CheckBox, RadioButton, RadioButtons, ToggleSwitch
            .child(
                Surface::card()
                    .padding(px(12.0))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(14.0))
                            .child(TextBlock::subtitle(
                                "CheckBox, RadioButton, RadioButtons & ToggleSwitch",
                            ))
                            .child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .gap(px(16.0))
                                    .child(
                                        CheckBox::new("cb-two-state")
                                            .label("Enable Telemetry Option")
                                            .checked(self.checkbox_two_state)
                                            .accessibility_label("Enable Telemetry Option")
                                            .accessibility_id(
                                                "gallery.basic-input.checkbox.two-state",
                                            )
                                            .on_change({
                                                let view = view.clone();
                                                move |next, _, _, cx| {
                                                    view.update(cx, |this, cx| {
                                                        this.checkbox_two_state =
                                                            next == CheckboxState::Checked;
                                                        cx.notify();
                                                    });
                                                }
                                            }),
                                    )
                                    .child(
                                        CheckBox::new("cb-three-state")
                                            .label("Select All Notifications")
                                            .state(self.checkbox_three_state)
                                            .three_state(true)
                                            .accessibility_label("Select All Notifications")
                                            .accessibility_id(
                                                "gallery.basic-input.checkbox.three-state",
                                            )
                                            .on_change({
                                                let view = view.clone();
                                                move |next, _, _, cx| {
                                                    view.update(cx, |this, cx| {
                                                        this.checkbox_three_state = next;
                                                        cx.notify();
                                                    });
                                                }
                                            }),
                                    )
                                    .child(
                                        CheckBox::new("cb-disabled")
                                            .label("Locked Policy CheckBox")
                                            .checked(true)
                                            .disabled(true)
                                            .accessibility_label("Locked Policy CheckBox")
                                            .accessibility_id(
                                                "gallery.basic-input.checkbox.disabled",
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .items_start()
                                    .gap(px(28.0))
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap(px(4.0))
                                            .child(TextBlock::body_strong("Standalone RadioButton"))
                                            .child(
                                                RadioButton::new("radio-standalone-a")
                                                    .label("Standalone Radio Alpha")
                                                    .checked(self.standalone_radio == 0)
                                                    .accessibility_label("Standalone Radio Alpha")
                                                    .accessibility_id(
                                                        "gallery.basic-input.radio-standalone.alpha",
                                                    )
                                                    .on_change({
                                                        let view = view.clone();
                                                        move |selected, _, _, cx| {
                                                            if selected {
                                                                view.update(cx, |this, cx| {
                                                                    this.standalone_radio = 0;
                                                                    cx.notify();
                                                                });
                                                            }
                                                        }
                                                    }),
                                            )
                                            .child(
                                                RadioButton::new("radio-standalone-b")
                                                    .label("Standalone Radio Beta")
                                                    .checked(self.standalone_radio == 1)
                                                    .accessibility_label("Standalone Radio Beta")
                                                    .accessibility_id(
                                                        "gallery.basic-input.radio-standalone.beta",
                                                    )
                                                    .on_change({
                                                        let view = view.clone();
                                                        move |selected, _, _, cx| {
                                                            if selected {
                                                                view.update(cx, |this, cx| {
                                                                    this.standalone_radio = 1;
                                                                    cx.notify();
                                                                });
                                                            }
                                                        }
                                                    }),
                                            ),
                                    )
                                    .child(
                                        RadioButtons::new("radio-group-channels")
                                            .header("Preferred Output Channel")
                                            .max_columns(2)
                                            .selected_index(self.radio_group_index)
                                            .accessibility_label("Preferred Output Channel")
                                            .accessibility_id("gallery.basic-input.radio-buttons")
                                            .items([
                                                RadioButtonOption::new("Channel Stereo")
                                                    .accessibility_id(
                                                        "gallery.basic-input.radio-buttons.stereo",
                                                    ),
                                                RadioButtonOption::new("Channel Surround")
                                                    .accessibility_id(
                                                        "gallery.basic-input.radio-buttons.surround",
                                                    ),
                                                RadioButtonOption::new("Channel Mono")
                                                    .accessibility_id(
                                                        "gallery.basic-input.radio-buttons.mono",
                                                    ),
                                                RadioButtonOption::new("Channel Spatial (Disabled)")
                                                    .disabled(true)
                                                    .accessibility_id(
                                                        "gallery.basic-input.radio-buttons.spatial",
                                                    ),
                                            ])
                                            .on_select({
                                                let view = view.clone();
                                                move |ix, _, cx| {
                                                    view.update(cx, |this, cx| {
                                                        this.radio_group_index = Some(ix);
                                                        cx.notify();
                                                    });
                                                }
                                            }),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap(px(8.0))
                                            .child(
                                                ToggleSwitch::new("toggle-switch-sync")
                                                    .header("Background Sync")
                                                    .checked(self.toggle_switch_checked)
                                                    .accessibility_label("Background Sync Switch")
                                                    .accessibility_id(
                                                        "gallery.basic-input.toggle-switch",
                                                    )
                                                    .on_change({
                                                        let view = view.clone();
                                                        move |checked, _, _, cx| {
                                                            view.update(cx, |this, cx| {
                                                                this.toggle_switch_checked =
                                                                    checked;
                                                                cx.notify();
                                                            });
                                                        }
                                                    }),
                                            )
                                            .child(
                                                ToggleSwitch::new("toggle-switch-disabled")
                                                    .checked(false)
                                                    .disabled(true)
                                                    .off_content("Managed Off")
                                                    .accessibility_label("Managed Sync Switch")
                                                    .accessibility_id(
                                                        "gallery.basic-input.toggle-switch.disabled",
                                                    ),
                                            ),
                                    ),
                            )
                            .child(TextBlock::caption(format!(
                                "CheckBox: two-state={}, three-state={:?} · Radio: standalone={}, group={} · Switch: {}",
                                self.checkbox_two_state,
                                self.checkbox_three_state,
                                if self.standalone_radio == 0 {
                                    "Alpha"
                                } else {
                                    "Beta"
                                },
                                selected_channel,
                                if self.toggle_switch_checked {
                                    "On"
                                } else {
                                    "Off"
                                }
                            ))),
                    ),
            )
            // 4. Slider, RatingControl, ComboBox
            .child(
                Surface::card()
                    .padding(px(12.0))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(16.0))
                            .child(TextBlock::subtitle("Slider, RatingControl & ComboBox"))
                            .child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .items_start()
                                    .gap(px(28.0))
                                    .child(
                                        Slider::new("slider-horizontal", &self.horizontal_slider)
                                            .header("Audio Volume")
                                            .tick_frequency(20.0)
                                            .tick_placement(TickPlacement::BottomRight)
                                            .length(px(240.0))
                                            .accessibility_label("Audio Volume Slider")
                                            .accessibility_id(
                                                "gallery.basic-input.slider.horizontal",
                                            ),
                                    )
                                    .child(
                                        Slider::new("slider-vertical", &self.vertical_slider)
                                            .header("Equalizer Gain")
                                            .vertical()
                                            .tick_frequency(2.0)
                                            .tick_placement(TickPlacement::Outside)
                                            .length(px(110.0))
                                            .accessibility_label("Equalizer Gain Slider")
                                            .accessibility_id(
                                                "gallery.basic-input.slider.vertical",
                                            ),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap(px(10.0))
                                            .child(
                                                RatingControl::new("rating-standard")
                                                    .value(self.standard_rating)
                                                    .placeholder_value(Some(3.0))
                                                    .caption("Product quality")
                                                    .accessibility_label("Product Quality Rating")
                                                    .accessibility_id(
                                                        "gallery.basic-input.rating.standard",
                                                    )
                                                    .on_change({
                                                        let view = view.clone();
                                                        move |next, _, cx| {
                                                            view.update(cx, |this, cx| {
                                                                this.standard_rating = next;
                                                                cx.notify();
                                                            });
                                                        }
                                                    }),
                                            )
                                            .child(
                                                RatingControl::new("rating-half")
                                                    .value(self.half_rating)
                                                    .allow_half(true)
                                                    .clearable(true)
                                                    .caption("Half-star precision")
                                                    .accessibility_label(
                                                        "Detailed Precision Rating",
                                                    )
                                                    .accessibility_id(
                                                        "gallery.basic-input.rating.half",
                                                    )
                                                    .on_change({
                                                        let view = view.clone();
                                                        move |next, _, cx| {
                                                            view.update(cx, |this, cx| {
                                                                this.half_rating = next;
                                                                cx.notify();
                                                            });
                                                        }
                                                    }),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .items_start()
                                    .gap(px(24.0))
                                    .child(
                                        ComboBox::new("combo-font")
                                            .header("Font Family")
                                            .placeholder("Pick a font")
                                            .selected_index(self.font_index)
                                            .accessibility_label("Font Family ComboBox")
                                            .accessibility_id(
                                                "gallery.basic-input.combobox.standard",
                                            )
                                            .items(
                                                font_items
                                                    .iter()
                                                    .map(|&name| ComboBoxItem::new(name)),
                                            )
                                            .on_select({
                                                let view = view.clone();
                                                move |ix, _, _, cx| {
                                                    view.update(cx, |this, cx| {
                                                        this.font_index = Some(ix);
                                                        cx.notify();
                                                    });
                                                }
                                            }),
                                    )
                                    .child(
                                        ComboBox::new("combo-size-editable")
                                            .header("Font Size (Editable)")
                                            .placeholder("Type or pick a size")
                                            .editable(true)
                                            .selected_index(self.editable_size_index)
                                            .accessibility_label("Font Size Editable ComboBox")
                                            .accessibility_id(
                                                "gallery.basic-input.combobox.editable",
                                            )
                                            .items(
                                                size_items
                                                    .iter()
                                                    .map(|&size| ComboBoxItem::new(size)),
                                            )
                                            .on_select({
                                                let view = view.clone();
                                                move |ix, item, _, cx| {
                                                    let label = item.label.clone();
                                                    view.update(cx, |this, cx| {
                                                        this.editable_size_index = Some(ix);
                                                        this.editable_size_text = label;
                                                        cx.notify();
                                                    });
                                                }
                                            })
                                            .on_text_change({
                                                let view = view.clone();
                                                move |text, _, cx| {
                                                    view.update(cx, |this, cx| {
                                                        this.editable_size_text = text;
                                                        cx.notify();
                                                    });
                                                }
                                            }),
                                    ),
                            )
                            .child(TextBlock::caption(format!(
                                "Sliders: horizontal={:.0}, vertical={:.0} · Ratings: standard={:?}, precision={:?} · ComboBox: font={}, size={}",
                                h_val,
                                v_val,
                                self.standard_rating,
                                self.half_rating,
                                selected_font,
                                self.editable_size_text
                            ))),
                    ),
            )
    }
}
