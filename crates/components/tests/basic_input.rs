//! Headless GPUI UI tests covering all 14 WinUI 3 Basic Input & Selection controls.

use std::{cell::RefCell, rc::Rc, time::Duration};

use gpui::{
    AppContext as _, Context, ElementId, Entity, FocusHandle, InputEvent as _, IntoElement,
    KeyDownEvent, Keystroke, Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    ParentElement as _, Render, Role, SharedString, Styled, TestAppContext, Window, WindowOptions,
    div, px,
};
use gpui_winui_components::{
    Button, CheckBox, ComboBox, ComboBoxItem, DropDownButton, HyperlinkButton, RadioButton,
    RadioButtonOption, RadioButtons, RatingControl, RepeatButton, Slider, SliderState, SplitButton,
    TickPlacement, ToggleButton, ToggleSplitButton, ToggleSwitch,
};
use gpui_winui_foundation::{
    CheckboxState, Density, Direction, InteractionSource, ReduceMotionPreference, ThemeScope,
    WinUiRoot, WinUiTheme, set_reduce_motion_preference,
    test::{TestQueryExt as _, TestWindowExt as _},
};
use gpui_winui_icons::IconName;

fn init_winui(cx: &mut TestAppContext) {
    cx.update(|cx| {
        WinUiRoot::init(WinUiTheme::light(), cx);
        set_reduce_motion_preference(ReduceMotionPreference::Reduce, cx);
    });
}

// ---------------------------------------------------------------------------
// 1. Button (Standard, Accent, Subtle, loading width preservation, disabled)
// ---------------------------------------------------------------------------

struct ButtonTestView {
    clicks: usize,
    loading: bool,
    source: Entity<InteractionSource>,
    focus: FocusHandle,
}

impl Render for ButtonTestView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .items_start()
            .gap(px(8.0))
            .p(px(12.0))
            .child(
                Button::new("btn-std")
                    .label("Standard Action")
                    .standard()
                    .loading(self.loading)
                    .track_focus(&self.focus)
                    .interaction_source(&self.source)
                    .accessibility_label("Standard Action")
                    .accessibility_id("test.btn.std")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.clicks += 1;
                        cx.notify();
                    })),
            )
            .child(
                Button::new("btn-acc")
                    .label("Accent Action")
                    .accent()
                    .leading_icon(IconName::Save)
                    .accessibility_label("Accent Action")
                    .accessibility_id("test.btn.acc")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.clicks += 10;
                        cx.notify();
                    })),
            )
            .child(
                Button::new("btn-sub")
                    .label("Subtle Action")
                    .subtle()
                    .trailing_icon(IconName::ChevronRight)
                    .accessibility_label("Subtle Action")
                    .accessibility_id("test.btn.sub")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.clicks += 100;
                        cx.notify();
                    })),
            )
            .child(
                Button::new("btn-dis")
                    .label("Disabled Action")
                    .disabled(true)
                    .accessibility_label("Disabled Action")
                    .accessibility_id("test.btn.dis")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.clicks += 1000;
                        cx.notify();
                    })),
            )
    }
}

#[gpui::test]
fn button_variants_loading_width_and_disabled(cx: &mut TestAppContext) {
    init_winui(cx);
    let source = cx.update(|cx| cx.new(|_| InteractionSource::new()));
    let view_slot: Rc<RefCell<Option<Entity<ButtonTestView>>>> = Rc::new(RefCell::new(None));
    let view_slot_clone = view_slot.clone();
    let source_clone = source.clone();

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, move |_, cx| {
                let entity = cx.new(|cx| ButtonTestView {
                    clicks: 0,
                    loading: false,
                    source: source_clone,
                    focus: cx.focus_handle(),
                });
                *view_slot_clone.borrow_mut() = Some(entity.clone());
                entity
            })
        })
        .expect("open window");

    let view = view_slot.borrow().clone().unwrap();

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        let resting_width = window.find("btn-std").bounds().size.width;
        assert_eq!(window.find("btn-std").role(), Some(Role::Button));
        assert_eq!(window.find("btn-dis").disabled(), Some(true));

        window.click("btn-std", cx);
        window.click("btn-acc", cx);
        window.click("btn-sub", cx);
        window.click("btn-dis", cx);
        assert_eq!(view.read(cx).clicks, 111);

        // Enable loading: width must be preserved and clicks ignored.
        view.update(cx, |v, cx| {
            v.loading = true;
            cx.notify();
        });
        window.render_frame(cx);
        let loading_snap = window.find("btn-std");
        assert_eq!(loading_snap.disabled(), Some(true));
        assert_eq!(loading_snap.bounds().size.width, resting_width);

        window.click("btn-std", cx);
        assert_eq!(view.read(cx).clicks, 111);

        // Hover over accent button to verify non-loading interaction.
        view.update(cx, |v, cx| {
            v.loading = false;
            cx.notify();
        });
        window.render_frame(cx);
        window.hover("btn-std", cx);
    })
    .unwrap();
    cx.run_until_parked();

    let window_id = handle.window_id();
    cx.update(|cx| {
        let recorded = source
            .read(cx)
            .state(window_id, &ElementId::from("btn-std"))
            .expect("interaction source recorded hover");
        assert!(recorded.is_hovered());
    });
}

// ---------------------------------------------------------------------------
// 2. HyperlinkButton
// ---------------------------------------------------------------------------

struct HyperlinkView {
    opened: Vec<String>,
    clicks: usize,
}

impl Render for HyperlinkView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity().clone();
        div()
            .size_full()
            .flex()
            .items_start()
            .gap(px(8.0))
            .p(px(12.0))
            .child(
                HyperlinkButton::new("link-active", "Fluent Guidelines")
                    .href("https://learn.microsoft.com/windows/apps/design/")
                    .accessibility_id("test.link.active")
                    .open_with({
                        let view = view.clone();
                        move |href, _, _, cx| {
                            let href = href.to_owned();
                            view.update(cx, |this, cx| {
                                this.opened.push(href);
                                cx.notify();
                            });
                        }
                    })
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.clicks += 1;
                        cx.notify();
                    })),
            )
            .child(
                HyperlinkButton::new("link-disabled", "Disabled Link")
                    .href("https://example.invalid")
                    .disabled(true)
                    .accessibility_id("test.link.disabled")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.clicks += 100;
                        cx.notify();
                    })),
            )
    }
}

#[gpui::test]
fn hyperlink_button_opens_href_and_respects_disabled(cx: &mut TestAppContext) {
    init_winui(cx);
    let view_slot: Rc<RefCell<Option<Entity<HyperlinkView>>>> = Rc::new(RefCell::new(None));
    let slot_clone = view_slot.clone();

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, move |_, cx| {
                let entity = cx.new(|_| HyperlinkView {
                    opened: Vec::new(),
                    clicks: 0,
                });
                *slot_clone.borrow_mut() = Some(entity.clone());
                entity
            })
        })
        .expect("open window");

    let view = view_slot.borrow().clone().unwrap();
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find("link-active").role(), Some(Role::Link));
        assert_eq!(window.find("link-disabled").disabled(), Some(true));

        window.click("link-active", cx);
        window.click("link-disabled", cx);
        assert_eq!(view.read(cx).clicks, 1);
        assert_eq!(
            view.read(cx).opened,
            vec!["https://learn.microsoft.com/windows/apps/design/".to_owned()]
        );
    })
    .unwrap();
}

// ---------------------------------------------------------------------------
// 3. RepeatButton
// ---------------------------------------------------------------------------

struct RepeatView {
    count: usize,
}

impl Render for RepeatView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity().clone();
        div().size_full().p(px(12.0)).child(
            RepeatButton::new("repeat-btn")
                .label("Hold Me")
                .delay(Duration::from_millis(100))
                .interval(Duration::from_millis(30))
                .accessibility_label("Hold Me Repeat")
                .accessibility_id("test.repeat")
                .on_click(move |_, cx| {
                    view.update(cx, |this, cx| {
                        this.count += 1;
                        cx.notify();
                    });
                }),
        )
    }
}

#[gpui::test]
fn repeat_button_fires_on_press_repeats_and_cancels(cx: &mut TestAppContext) {
    init_winui(cx);
    let view_slot: Rc<RefCell<Option<Entity<RepeatView>>>> = Rc::new(RefCell::new(None));
    let slot_clone = view_slot.clone();

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, move |_, cx| {
                let entity = cx.new(|_| RepeatView { count: 0 });
                *slot_clone.borrow_mut() = Some(entity.clone());
                entity
            })
        })
        .expect("open window");

    let view = view_slot.borrow().clone().unwrap();
    let center = cx
        .update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
            let snap = window.find("repeat-btn");
            assert_eq!(snap.role(), Some(Role::Button));
            let pos = snap.bounds().center();
            window.dispatch_event(
                MouseDownEvent {
                    button: MouseButton::Left,
                    position: pos,
                    modifiers: Modifiers::default(),
                    click_count: 1,
                    first_mouse: false,
                }
                .to_platform_input(),
                cx,
            );
            window.render_frame(cx);
            assert_eq!(view.read(cx).count, 1);
            pos
        })
        .unwrap();

    // Advance background timer past delay (100ms) + 2 intervals (30ms each).
    cx.background_executor
        .advance_clock(Duration::from_millis(110));
    cx.run_until_parked();
    cx.background_executor
        .advance_clock(Duration::from_millis(35));
    cx.run_until_parked();
    cx.background_executor
        .advance_clock(Duration::from_millis(35));
    cx.run_until_parked();

    let after_hold = cx.read_entity(&view, |v, _| v.count);
    assert!(
        after_hold >= 3,
        "expected repeat button to fire multiple times while held, got {after_hold}"
    );

    // Release mouse button and verify repeating stops.
    cx.update_window(handle.into(), |_, window, cx| {
        window.dispatch_event(
            MouseUpEvent {
                button: MouseButton::Left,
                position: center,
                modifiers: Modifiers::default(),
                click_count: 1,
            }
            .to_platform_input(),
            cx,
        );
        window.render_frame(cx);
    })
    .unwrap();
    let after_release = cx.read_entity(&view, |v, _| v.count);

    cx.background_executor
        .advance_clock(Duration::from_millis(200));
    cx.run_until_parked();
    assert_eq!(cx.read_entity(&view, |v, _| v.count), after_release);
}

// ---------------------------------------------------------------------------
// 4. ToggleButton, DropDownButton, SplitButton, ToggleSplitButton
// ---------------------------------------------------------------------------

struct ActionFlyoutsView {
    toggle_checked: bool,
    dropdown_picked: Option<&'static str>,
    split_primary_clicks: usize,
    split_picked: Option<&'static str>,
    toggle_split_checked: bool,
    toggle_split_picked: Option<&'static str>,
}

impl Render for ActionFlyoutsView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity().clone();
        div()
            .size_full()
            .flex()
            .items_start()
            .gap(px(12.0))
            .p(px(16.0))
            .child(
                ToggleButton::new("toggle-btn")
                    .label("Bold")
                    .checked(self.toggle_checked)
                    .accessibility_id("test.toggle")
                    .on_change({
                        let view = view.clone();
                        move |next, _, _, cx| {
                            view.update(cx, |this, cx| {
                                this.toggle_checked = next;
                                cx.notify();
                            });
                        }
                    }),
            )
            .child(
                DropDownButton::new("dd-btn")
                    .label("Mail")
                    .accessibility_id("test.dropdown")
                    .flyout({
                        let view = view.clone();
                        move |_state, _window, cx| {
                            let pop = cx.entity().clone();
                            Button::new("dd-item-reply")
                                .label("Reply")
                                .subtle()
                                .on_click(move |_, window, cx| {
                                    view.update(cx, |this, cx| {
                                        this.dropdown_picked = Some("Reply");
                                        cx.notify();
                                    });
                                    pop.update(cx, |p, cx| p.dismiss(window, cx));
                                })
                        }
                    }),
            )
            .child(
                SplitButton::new("split-btn")
                    .label("Color")
                    .accessibility_label("Apply Color")
                    .accessibility_id("test.split")
                    .flyout_accessibility_label("Color Options")
                    .flyout_accessibility_id("test.split.flyout")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.split_primary_clicks += 1;
                        cx.notify();
                    }))
                    .flyout({
                        let view = view.clone();
                        move |_state, _window, cx| {
                            let pop = cx.entity().clone();
                            Button::new("split-item-red")
                                .label("Red")
                                .subtle()
                                .on_click(move |_, window, cx| {
                                    view.update(cx, |this, cx| {
                                        this.split_picked = Some("Red");
                                        cx.notify();
                                    });
                                    pop.update(cx, |p, cx| p.dismiss(window, cx));
                                })
                        }
                    }),
            )
            .child(
                ToggleSplitButton::new("tsplit-btn")
                    .label("Bullets")
                    .checked(self.toggle_split_checked)
                    .accessibility_label("Toggle Bullets")
                    .accessibility_id("test.tsplit")
                    .flyout_accessibility_label("Bullet Styles")
                    .flyout_accessibility_id("test.tsplit.flyout")
                    .on_change({
                        let view = view.clone();
                        move |next, _, _, cx| {
                            view.update(cx, |this, cx| {
                                this.toggle_split_checked = next;
                                cx.notify();
                            });
                        }
                    })
                    .flyout(move |_state, _window, cx| {
                        let pop = cx.entity().clone();
                        Button::new("tsplit-item-square")
                            .label("Square")
                            .subtle()
                            .on_click(move |_, window, cx| {
                                view.update(cx, |this, cx| {
                                    this.toggle_split_picked = Some("Square");
                                    cx.notify();
                                });
                                pop.update(cx, |p, cx| p.dismiss(window, cx));
                            })
                    }),
            )
    }
}

#[gpui::test]
fn toggle_dropdown_and_split_buttons_work_independently(cx: &mut TestAppContext) {
    init_winui(cx);
    let view_slot: Rc<RefCell<Option<Entity<ActionFlyoutsView>>>> = Rc::new(RefCell::new(None));
    let slot_clone = view_slot.clone();

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, move |_, cx| {
                let entity = cx.new(|_| ActionFlyoutsView {
                    toggle_checked: false,
                    dropdown_picked: None,
                    split_primary_clicks: 0,
                    split_picked: None,
                    toggle_split_checked: false,
                    toggle_split_picked: None,
                });
                *slot_clone.borrow_mut() = Some(entity.clone());
                entity
            })
        })
        .expect("open window");

    let view = view_slot.borrow().clone().unwrap();
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);

        // ToggleButton
        assert_eq!(window.find("toggle-btn").checked(), Some(false));
        window.click("toggle-btn", cx);
        assert!(view.read(cx).toggle_checked);
        assert_eq!(window.find("toggle-btn").checked(), Some(true));

        // DropDownButton opens flyout, selects item, dismisses
        assert_eq!(window.find("dd-btn").expanded(), Some(false));
        window.click("dd-btn", cx);
        window.render_frame(cx);
        assert_eq!(window.find("dd-btn").expanded(), Some(true));
        window.click("dd-item-reply", cx);
        window.render_frame(cx);
        assert_eq!(view.read(cx).dropdown_picked, Some("Reply"));
        assert_eq!(window.find("dd-btn").expanded(), Some(false));

        // SplitButton: primary click vs flyout click
        window.click("split-btn", cx);
        assert_eq!(view.read(cx).split_primary_clicks, 1);
        let split_flyout_trigger = window.find_by_label("Color Options");
        assert_eq!(split_flyout_trigger.expanded(), Some(false));
        let trigger_pos = split_flyout_trigger.bounds().center();
        window.dispatch_event(
            MouseDownEvent {
                button: MouseButton::Left,
                position: trigger_pos,
                modifiers: Modifiers::default(),
                click_count: 1,
                first_mouse: false,
            }
            .to_platform_input(),
            cx,
        );
        window.dispatch_event(
            MouseUpEvent {
                button: MouseButton::Left,
                position: trigger_pos,
                modifiers: Modifiers::default(),
                click_count: 1,
            }
            .to_platform_input(),
            cx,
        );
        window.render_frame(cx);
        window.render_frame(cx);
        assert_eq!(window.find_by_label("Color Options").expanded(), Some(true));
        window.click("split-item-red", cx);
        window.render_frame(cx);
        assert_eq!(view.read(cx).split_picked, Some("Red"));
        assert_eq!(view.read(cx).split_primary_clicks, 1);

        // ToggleSplitButton: primary toggle vs flyout
        assert_eq!(window.find("tsplit-btn").checked(), Some(false));
        window.click("tsplit-btn", cx);
        assert!(view.read(cx).toggle_split_checked);
        assert_eq!(window.find("tsplit-btn").checked(), Some(true));

        let ts_trigger = window.find_by_label("Bullet Styles");
        let ts_pos = ts_trigger.bounds().center();
        window.dispatch_event(
            MouseDownEvent {
                button: MouseButton::Left,
                position: ts_pos,
                modifiers: Modifiers::default(),
                click_count: 1,
                first_mouse: false,
            }
            .to_platform_input(),
            cx,
        );
        window.dispatch_event(
            MouseUpEvent {
                button: MouseButton::Left,
                position: ts_pos,
                modifiers: Modifiers::default(),
                click_count: 1,
            }
            .to_platform_input(),
            cx,
        );
        window.render_frame(cx);
        window.render_frame(cx);
        window.click("tsplit-item-square", cx);
        window.render_frame(cx);
        assert_eq!(view.read(cx).toggle_split_picked, Some("Square"));
    })
    .unwrap();
}

// ---------------------------------------------------------------------------
// 5. CheckBox (2-state & 3-state), RadioButton, RadioButtons, ToggleSwitch
// ---------------------------------------------------------------------------

struct BinarySelectionView {
    cb_two: bool,
    cb_three: CheckboxState,
    standalone_radio: bool,
    radio_group: Option<usize>,
    switch_on: bool,
}

impl Render for BinarySelectionView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity().clone();
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .p(px(12.0))
            .child(
                CheckBox::new("cb-2")
                    .label("Two State")
                    .checked(self.cb_two)
                    .accessibility_id("test.cb.2")
                    .on_change({
                        let view = view.clone();
                        move |next, _, _, cx| {
                            view.update(cx, |this, cx| {
                                this.cb_two = next == CheckboxState::Checked;
                                cx.notify();
                            });
                        }
                    }),
            )
            .child(
                CheckBox::new("cb-3")
                    .label("Three State")
                    .state(self.cb_three)
                    .three_state(true)
                    .accessibility_id("test.cb.3")
                    .on_change({
                        let view = view.clone();
                        move |next, _, _, cx| {
                            view.update(cx, |this, cx| {
                                this.cb_three = next;
                                cx.notify();
                            });
                        }
                    }),
            )
            .child(
                RadioButton::new("radio-solo")
                    .label("Solo Option")
                    .checked(self.standalone_radio)
                    .accessibility_id("test.radio.solo")
                    .on_change({
                        let view = view.clone();
                        move |selected, _, _, cx| {
                            view.update(cx, |this, cx| {
                                this.standalone_radio = selected;
                                cx.notify();
                            });
                        }
                    }),
            )
            .child(
                RadioButtons::new("radio-grp")
                    .header("Group Header")
                    .max_columns(2)
                    .selected_index(self.radio_group)
                    .accessibility_id("test.radio.grp")
                    .items([
                        RadioButtonOption::new("First"),
                        RadioButtonOption::new("Second Disabled").disabled(true),
                        RadioButtonOption::new("Third"),
                    ])
                    .on_select({
                        let view = view.clone();
                        move |ix, _, cx| {
                            view.update(cx, |this, cx| {
                                this.radio_group = Some(ix);
                                cx.notify();
                            });
                        }
                    }),
            )
            .child(
                ToggleSwitch::new("sw-sync")
                    .header("Sync")
                    .checked(self.switch_on)
                    .on_content("Enabled")
                    .off_content("Disabled")
                    .accessibility_label("Sync Switch")
                    .accessibility_id("test.switch")
                    .on_change(move |next, _, _, cx| {
                        view.update(cx, |this, cx| {
                            this.switch_on = next;
                            cx.notify();
                        });
                    }),
            )
    }
}

#[gpui::test]
fn checkbox_radios_and_toggle_switch_behave_per_winui3(cx: &mut TestAppContext) {
    init_winui(cx);
    let view_slot: Rc<RefCell<Option<Entity<BinarySelectionView>>>> = Rc::new(RefCell::new(None));
    let slot_clone = view_slot.clone();

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, move |_, cx| {
                let entity = cx.new(|_| BinarySelectionView {
                    cb_two: false,
                    cb_three: CheckboxState::Unchecked,
                    standalone_radio: false,
                    radio_group: Some(0),
                    switch_on: false,
                });
                *slot_clone.borrow_mut() = Some(entity.clone());
                entity
            })
        })
        .expect("open window");

    let view = view_slot.borrow().clone().unwrap();
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);

        // 2-state CheckBox
        assert_eq!(window.find("cb-2").checked(), Some(false));
        window.click("cb-2", cx);
        assert!(view.read(cx).cb_two);
        assert_eq!(window.find("cb-2").checked(), Some(true));

        // 3-state CheckBox cycles Unchecked -> Checked -> Indeterminate -> Unchecked
        assert_eq!(window.find("cb-3").checked(), Some(false));
        window.click("cb-3", cx);
        assert_eq!(view.read(cx).cb_three, CheckboxState::Checked);
        assert_eq!(window.find("cb-3").checked(), Some(true));
        window.click("cb-3", cx);
        assert_eq!(view.read(cx).cb_three, CheckboxState::Indeterminate);
        assert_eq!(window.find("cb-3").indeterminate(), Some(true));
        window.click("cb-3", cx);
        assert_eq!(view.read(cx).cb_three, CheckboxState::Unchecked);
        assert_eq!(window.find("cb-3").checked(), Some(false));

        // Standalone RadioButton
        window.click("radio-solo", cx);
        assert!(view.read(cx).standalone_radio);
        assert_eq!(window.find("radio-solo").checked(), Some(true));

        // RadioButtons roving focus skips disabled middle item (index 1 -> jumps to index 2)
        let first_pos = window.find_by_label("First").bounds().center();
        window.dispatch_event(
            MouseDownEvent {
                button: MouseButton::Left,
                position: first_pos,
                modifiers: Modifiers::default(),
                click_count: 1,
                first_mouse: false,
            }
            .to_platform_input(),
            cx,
        );
        window.dispatch_event(
            MouseUpEvent {
                button: MouseButton::Left,
                position: first_pos,
                modifiers: Modifiers::default(),
                click_count: 1,
            }
            .to_platform_input(),
            cx,
        );
        window.render_frame(cx);
        window.press("right", cx);
        assert_eq!(view.read(cx).radio_group, Some(2));
        window.press("home", cx);
        assert_eq!(view.read(cx).radio_group, Some(0));
        window.press("end", cx);
        assert_eq!(view.read(cx).radio_group, Some(2));

        // ToggleSwitch
        assert_eq!(window.find("sw-sync").role(), Some(Role::Switch));
        assert_eq!(window.find("sw-sync").checked(), Some(false));
        window.click("sw-sync", cx);
        assert!(view.read(cx).switch_on);
        assert_eq!(window.find("sw-sync").checked(), Some(true));
    })
    .unwrap();
}

// ---------------------------------------------------------------------------
// 6. Slider (horizontal & vertical, keyboard, Escape drag cancel, range_semantics)
// ---------------------------------------------------------------------------

struct SliderTestView {
    h_state: Entity<SliderState>,
    v_state: Entity<SliderState>,
    h_focus: FocusHandle,
}

impl Render for SliderTestView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .items_start()
            .gap(px(24.0))
            .p(px(20.0))
            .child(
                Slider::new("slider-h", &self.h_state)
                    .header("Volume")
                    .tick_frequency(25.0)
                    .tick_placement(TickPlacement::BottomRight)
                    .track_focus(&self.h_focus)
                    .accessibility_label("Volume Slider")
                    .accessibility_id("test.slider.h"),
            )
            .child(
                Slider::new("slider-v", &self.v_state)
                    .vertical()
                    .header("Gain")
                    .accessibility_label("Gain Slider")
                    .accessibility_id("test.slider.v"),
            )
    }
}

#[gpui::test]
fn slider_keyboard_stepping_range_semantics_and_escape_drag_cancel(cx: &mut TestAppContext) {
    init_winui(cx);
    let h_state = cx.update(|cx| {
        cx.new(|_| {
            SliderState::new()
                .min(0.0)
                .max(100.0)
                .step(5.0)
                .default_value(50.0)
        })
    });
    let v_state = cx.update(|cx| {
        cx.new(|_| {
            SliderState::new()
                .min(0.0)
                .max(10.0)
                .step(1.0)
                .default_value(3.0)
        })
    });
    let h_clone = h_state.clone();
    let v_clone = v_state.clone();
    let focus_slot: Rc<RefCell<Option<FocusHandle>>> = Rc::new(RefCell::new(None));
    let focus_clone = focus_slot.clone();

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, move |_, cx| {
                cx.new(|cx| {
                    let h_focus = cx.focus_handle();
                    *focus_clone.borrow_mut() = Some(h_focus.clone());
                    SliderTestView {
                        h_state: h_clone,
                        v_state: v_clone,
                        h_focus,
                    }
                })
            })
        })
        .expect("open window");

    let h_focus = focus_slot.borrow().clone().unwrap();
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        let snap = window.find("slider-h");
        assert_eq!(snap.role(), Some(Role::Slider));
        assert_eq!(snap.value(), Some("50"));
        assert_eq!(window.find("slider-v").role(), Some(Role::Slider));
        assert_eq!(window.find("slider-v").value(), Some("3"));

        // Keyboard stepping: right, pageup, home, end.
        h_focus.focus(window, cx);
        window.render_frame(cx);
        window.press("right", cx);
        assert_eq!(h_state.read(cx).value().end(), 55.0);
        window.press("pageup", cx);
        assert_eq!(h_state.read(cx).value().end(), 65.0);
        window.press("home", cx);
        assert_eq!(h_state.read(cx).value().end(), 0.0);
        window.press("end", cx);
        assert_eq!(h_state.read(cx).value().end(), 100.0);

        // Reset to 50, begin drag via mouse down + move, then press Escape to cancel and revert!
        h_state.update(cx, |s, cx| s.set_value(50.0, window, cx));
        window.render_frame(cx);
        let bounds = window.find("slider-h").bounds();
        let start_pt = bounds.center();
        let right_pt = gpui::point(bounds.right() - px(4.0), bounds.center().y);
        window.dispatch_event(
            MouseDownEvent {
                button: MouseButton::Left,
                position: start_pt,
                modifiers: Modifiers::default(),
                click_count: 1,
                first_mouse: false,
            }
            .to_platform_input(),
            cx,
        );
        window.dispatch_event(
            MouseMoveEvent {
                position: right_pt,
                pressed_button: Some(MouseButton::Left),
                modifiers: Modifiers::default(),
            }
            .to_platform_input(),
            cx,
        );
        window.render_frame(cx);

        // Escape cancels drag and reverts back to pre-drag value (50.0).
        let esc = Keystroke::parse_with_os("escape", cx.platform_info().os).unwrap();
        window.dispatch_event(
            KeyDownEvent {
                keystroke: esc,
                is_held: false,
                prefer_character_input: false,
            }
            .to_platform_input(),
            cx,
        );
        window.render_frame(cx);
        assert_eq!(h_state.read(cx).value().end(), 50.0);
    })
    .unwrap();
}

// ---------------------------------------------------------------------------
// 7. RatingControl
// ---------------------------------------------------------------------------

struct RatingView {
    value: Option<f32>,
    focus: FocusHandle,
}

impl Render for RatingView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity().clone();
        div().size_full().p(px(16.0)).child(
            RatingControl::new("rating-ctrl")
                .max_rating(5)
                .value(self.value)
                .placeholder_value(Some(3.0))
                .allow_half(true)
                .clearable(true)
                .caption("Score")
                .track_focus(&self.focus)
                .accessibility_label("Movie Rating")
                .accessibility_id("test.rating")
                .on_change(move |next, _, cx| {
                    view.update(cx, |this, cx| {
                        this.value = next;
                        cx.notify();
                    });
                }),
        )
    }
}

#[gpui::test]
fn rating_control_click_clear_and_keyboard_stepping(cx: &mut TestAppContext) {
    init_winui(cx);
    let view_slot: Rc<RefCell<Option<Entity<RatingView>>>> = Rc::new(RefCell::new(None));
    let slot_clone = view_slot.clone();

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, move |_, cx| {
                let entity = cx.new(|cx| RatingView {
                    value: None,
                    focus: cx.focus_handle(),
                });
                *slot_clone.borrow_mut() = Some(entity.clone());
                entity
            })
        })
        .expect("open window");

    let view = view_slot.borrow().clone().unwrap();
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find("rating-ctrl").role(), Some(Role::Slider));

        // Click 4th star (index 3 -> rating 4.0)
        let star_id = ElementId::NamedChild(ElementId::from("rating-ctrl").into(), "star-3".into());
        window.click(star_id.clone(), cx);
        assert_eq!(view.read(cx).value, Some(4.0));

        // Clicking same star again clears when clearable(true)
        window.click(star_id, cx);
        assert_eq!(view.read(cx).value, None);

        // Keyboard stepping with allow_half(true)
        let focus = view.read(cx).focus.clone();
        focus.focus(window, cx);
        window.render_frame(cx);
        window.press("right", cx);
        assert_eq!(view.read(cx).value, Some(0.5));
        window.press("right", cx);
        assert_eq!(view.read(cx).value, Some(1.0));
        window.press("end", cx);
        assert_eq!(view.read(cx).value, Some(5.0));
        window.press("delete", cx);
        assert_eq!(view.read(cx).value, None);
    })
    .unwrap();
}

// ---------------------------------------------------------------------------
// 8. ComboBox (non-editable & editable)
// ---------------------------------------------------------------------------

struct ComboTestView {
    selected: Option<usize>,
    editable_selected: Option<usize>,
    editable_text: SharedString,
    focus: FocusHandle,
}

impl Render for ComboTestView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity().clone();
        div()
            .size_full()
            .flex()
            .items_start()
            .gap(px(20.0))
            .p(px(16.0))
            .child(
                ComboBox::new("combo-std")
                    .header("Fruit")
                    .placeholder("Choose fruit")
                    .selected_index(self.selected)
                    .track_focus(&self.focus)
                    .accessibility_label("Fruit Selector")
                    .accessibility_id("test.combo.std")
                    .items([
                        ComboBoxItem::new("Apple"),
                        ComboBoxItem::new("Banana"),
                        ComboBoxItem::new("Cherry"),
                    ])
                    .on_select({
                        let view = view.clone();
                        move |ix, _, _, cx| {
                            view.update(cx, |this, cx| {
                                this.selected = Some(ix);
                                cx.notify();
                            });
                        }
                    }),
            )
            .child(
                ComboBox::new("combo-edit")
                    .header("City")
                    .placeholder("Type city")
                    .editable(true)
                    .selected_index(self.editable_selected)
                    .accessibility_label("City Selector")
                    .accessibility_id("test.combo.edit")
                    .items([
                        ComboBoxItem::new("Seattle"),
                        ComboBoxItem::new("Redmond"),
                        ComboBoxItem::new("Tokyo"),
                    ])
                    .on_select({
                        let view = view.clone();
                        move |ix, item, _, cx| {
                            let label = item.label.clone();
                            view.update(cx, |this, cx| {
                                this.editable_selected = Some(ix);
                                this.editable_text = label;
                                cx.notify();
                            });
                        }
                    })
                    .on_text_change(move |text, _, cx| {
                        view.update(cx, |this, cx| {
                            this.editable_text = text;
                            cx.notify();
                        });
                    }),
            )
    }
}

#[gpui::test]
fn combo_box_non_editable_and_editable_selection_and_focus_restore(cx: &mut TestAppContext) {
    init_winui(cx);
    let view_slot: Rc<RefCell<Option<Entity<ComboTestView>>>> = Rc::new(RefCell::new(None));
    let slot_clone = view_slot.clone();

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, move |_, cx| {
                let entity = cx.new(|cx| ComboTestView {
                    selected: None,
                    editable_selected: None,
                    editable_text: SharedString::default(),
                    focus: cx.focus_handle(),
                });
                *slot_clone.borrow_mut() = Some(entity.clone());
                entity
            })
        })
        .expect("open window");

    let view = view_slot.borrow().clone().unwrap();
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        let snap = window.find("combo-std");
        assert_eq!(snap.role(), Some(Role::ComboBox));
        assert_eq!(snap.expanded(), Some(false));

        // Open non-editable ComboBox and pick Banana (option-1)
        window.click("combo-std", cx);
        window.render_frame(cx);
        assert_eq!(window.find("combo-std").expanded(), Some(true));
        let opt1 = ElementId::NamedChild(ElementId::from("combo-std").into(), "option-1".into());
        window.click(opt1, cx);
        window.render_frame(cx);

        assert_eq!(view.read(cx).selected, Some(1));
        assert_eq!(window.find("combo-std").expanded(), Some(false));
        assert_eq!(window.find("combo-std").value(), Some("Banana"));
        // Focus restored to trigger after closing
        assert!(view.read(cx).focus.is_focused(window));

        // Editable ComboBox opens via Down key and commits with Enter
        window.click("combo-edit", cx);
        window.render_frame(cx);
        window.press("down", cx);
        window.render_frame(cx);
        assert_eq!(window.find("combo-edit").expanded(), Some(true));
        window.press("down", cx);
        window.press("enter", cx);
        window.render_frame(cx);
        assert_eq!(view.read(cx).editable_selected, Some(0));
        assert_eq!(view.read(cx).editable_text.as_ref(), "Seattle");
    })
    .unwrap();
}

// ---------------------------------------------------------------------------
// 9. ThemeScope: Dark, HighContrast, Compact Density & RTL smoke test
// ---------------------------------------------------------------------------

struct ThemeMatrixView {
    slider: Entity<SliderState>,
}

impl Render for ThemeMatrixView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .p(px(12.0))
            .child(
                ThemeScope::new(
                    Button::new("compact-rtl-btn")
                        .label("Compact RTL")
                        .accent()
                        .accessibility_id("test.compact.btn"),
                )
                .theme(WinUiTheme::dark())
                .density(Density::Compact)
                .direction(Direction::Rtl),
            )
            .child(
                ThemeScope::new(
                    div()
                        .flex()
                        .gap(px(8.0))
                        .child(CheckBox::new("hc-cb").label("HC Check").checked(true))
                        .child(ToggleSwitch::new("hc-sw").checked(true))
                        .child(Slider::new("hc-slider", &self.slider)),
                )
                .theme(WinUiTheme::high_contrast()),
            )
    }
}

#[gpui::test]
fn theme_modes_compact_density_and_rtl_render_cleanly(cx: &mut TestAppContext) {
    init_winui(cx);
    let slider = cx.update(|cx| cx.new(|_| SliderState::new().default_value(25.0)));
    let slider_clone = slider.clone();

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, move |_, cx| {
                cx.new(|_| ThemeMatrixView {
                    slider: slider_clone,
                })
            })
        })
        .expect("open window");

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        let compact_btn = window.find("compact-rtl-btn");
        assert!(
            compact_btn.bounds().size.height <= px(28.0),
            "expected Compact density button height <= 28px, got {:?}",
            compact_btn.bounds().size.height
        );
        assert_eq!(window.find("hc-cb").checked(), Some(true));
        assert_eq!(window.find("hc-sw").checked(), Some(true));
        assert_eq!(window.find("hc-slider").role(), Some(Role::Slider));
    })
    .unwrap();
}
