#![cfg(all(
    feature = "menus-toolbars",
    feature = "media",
    feature = "rich-text",
    feature = "test-support"
))]

use std::{cell::RefCell, rc::Rc, time::Duration};

use gpui::{
    AppContext as _, Context, ElementId, Entity, IntoElement, ParentElement as _, Render, Role,
    SharedString, Styled, TestAppContext, Window, WindowOptions, div, px,
};
use gpui_base::Button as BaseButton;
use gpui_winui_components::{actions::Button, display::TextBlock};
use gpui_winui_extras::{
    media::MediaTransportControls,
    menus_toolbars::{
        AppBarElementContainer, CommandBar, CommandBarButtonItem, CommandBarFlyout, CommandBarItem,
        CommandBarToggleItem, DefaultLabelPosition,
    },
    rich_text::{RichEditBox, RichEditBoxState},
};
use gpui_winui_foundation::{WinUiRoot, WinUiTheme, test::TestWindowExt as _};
use gpui_winui_icons::IconName;

fn child_id(parent: &'static str, child: &'static str) -> ElementId {
    (ElementId::from(parent), child).into()
}

// ---------------------------------------------------------------------------
// Defect A: CommandBarFlyout trigger opens & closes and exposes aria_expanded
// ---------------------------------------------------------------------------

#[gpui::test]
fn command_bar_flyout_trigger_opens_closes_and_exposes_expanded(cx: &mut TestAppContext) {
    cx.update(|cx| WinUiRoot::init(WinUiTheme::light().reduced_motion(true), cx));

    struct FlyoutHarness {
        controlled_open: bool,
        last_action: SharedString,
    }

    impl Render for FlyoutHarness {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .gap(px(16.0))
                .p(px(24.0))
                .child(
                    CommandBarFlyout::new("qa-cbf-ctrl")
                        .open(self.controlled_open)
                        .accessibility_id("qa.cbf.ctrl")
                        .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                            this.controlled_open = *open;
                            cx.notify();
                        }))
                        .trigger(
                            Button::new("qa-cbf-ctrl-btn")
                                .label("Open CommandBarFlyout")
                                .accessibility_id("qa.cbf.ctrl.trigger"),
                        )
                        .primary_command(CommandBarItem::button(
                            CommandBarButtonItem::new("copy", "Copy")
                                .icon(IconName::Copy)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.last_action = SharedString::from("ctrl-copy");
                                    cx.notify();
                                })),
                        ))
                        .secondary_command(CommandBarItem::button(
                            CommandBarButtonItem::new("inspect", "Inspect")
                                .icon(IconName::Info)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.last_action = SharedString::from("ctrl-inspect");
                                    cx.notify();
                                })),
                        )),
                )
                .child(
                    CommandBarFlyout::new("qa-cbf-interactive")
                        .accessibility_id("qa.cbf.interactive")
                        .trigger_interactive(
                            BaseButton::new("qa-cbf-interactive-btn")
                                .accessibility_label("Open interactive flyout")
                                .px(px(10.0))
                                .py(px(6.0))
                                .child("Interactive"),
                        )
                        .primary_command(CommandBarItem::button(
                            CommandBarButtonItem::new("share", "Share")
                                .icon(IconName::Share)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.last_action = SharedString::from("interactive-share");
                                    cx.notify();
                                })),
                        )),
                )
        }
    }

    let slot: Rc<RefCell<Option<Entity<FlyoutHarness>>>> = Rc::new(RefCell::new(None));
    let slot_cap = slot.clone();
    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, move |_, cx| {
                let entity = cx.new(|_| FlyoutHarness {
                    controlled_open: false,
                    last_action: SharedString::from("none"),
                });
                *slot_cap.borrow_mut() = Some(entity.clone());
                entity
            })
        })
        .expect("open window");
    let view = slot.borrow().clone().unwrap();

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);

        // Controlled CommandBarFlyout Button trigger itself inherits `FlyoutTriggerScope` and
        // exposes Role::Button + expanded(false).
        let trigger = window.find(ElementId::Name("qa-cbf-ctrl-btn".into()));
        assert_eq!(trigger.role(), Some(Role::Button));
        assert_eq!(trigger.expanded(), Some(false));
        assert!(
            window
                .try_find(ElementId::Name("qa-cbf-ctrl-cbf-btn-copy".into()))
                .is_none()
        );

        // Clicking the Button trigger opens the flyout and updates aria_expanded to true.
        window.click(ElementId::Name("qa-cbf-ctrl-btn".into()), cx);
        window.render_frame(cx);
        assert!(view.read(cx).controlled_open);
        assert_eq!(
            window
                .find(ElementId::Name("qa-cbf-ctrl-btn".into()))
                .expanded(),
            Some(true)
        );
        assert!(
            window
                .try_find(ElementId::Name("qa-cbf-ctrl-cbf-btn-copy".into()))
                .is_some()
        );

        // Primary action inside the opened flyout works.
        window.click(ElementId::Name("qa-cbf-ctrl-cbf-btn-copy".into()), cx);
        assert_eq!(view.read(cx).last_action, SharedString::from("ctrl-copy"));

        // Expanding secondary menu and invoking an item closes the flyout cleanly.
        window.click(ElementId::Name("qa-cbf-ctrl-cbf-expand".into()), cx);
        window.render_frame(cx);
        window.click(
            ElementId::Name("qa-cbf-ctrl-cbf-sec-sec-inspect".into()),
            cx,
        );
        window.render_frame(cx);
        assert_eq!(
            view.read(cx).last_action,
            SharedString::from("ctrl-inspect")
        );
        assert!(!view.read(cx).controlled_open);
        assert_eq!(
            window
                .find(ElementId::Name("qa-cbf-ctrl-btn".into()))
                .expanded(),
            Some(false)
        );

        // Uncontrolled CommandBarFlyout with `trigger_interactive` also toggles cleanly.
        let interactive_btn = window.find(ElementId::Name("qa-cbf-interactive-btn".into()));
        assert_eq!(interactive_btn.role(), Some(Role::Button));
        assert_eq!(interactive_btn.expanded(), Some(false));

        window.click(ElementId::Name("qa-cbf-interactive-btn".into()), cx);
        window.render_frame(cx);
        assert_eq!(
            window
                .find(ElementId::Name("qa-cbf-interactive-btn".into()))
                .expanded(),
            Some(true)
        );
        assert!(
            window
                .try_find(ElementId::Name("qa-cbf-interactive-cbf-btn-share".into()))
                .is_some()
        );
    })
    .unwrap();
}

// ---------------------------------------------------------------------------
// Defect B: CommandBar DynamicOverflow preserves fitting commands across frames
// ---------------------------------------------------------------------------

#[gpui::test]
fn command_bar_dynamic_overflow_only_overflows_when_constrained(cx: &mut TestAppContext) {
    cx.update(|cx| WinUiRoot::init(WinUiTheme::light().reduced_motion(true), cx));

    struct OverflowHarness {
        bar_width: f32,
        pinned: bool,
    }

    impl Render for OverflowHarness {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div().w(px(self.bar_width)).p(px(8.0)).child(
                CommandBar::new("qa-cb")
                    .default_label_position(DefaultLabelPosition::Bottom)
                    .is_dynamic_overflow_enabled(true)
                    .content(TextBlock::body_strong("Release Draft.md"))
                    .primary_commands([
                        CommandBarItem::button(
                            CommandBarButtonItem::new("save", "Save").icon(IconName::Save),
                        ),
                        CommandBarItem::button(
                            CommandBarButtonItem::new("edit", "Edit").icon(IconName::Edit),
                        ),
                        CommandBarItem::separator(),
                        CommandBarItem::toggle(
                            CommandBarToggleItem::new("pin", "Pin")
                                .icon(IconName::Pin)
                                .checked(self.pinned)
                                .on_change(cx.listener(|this, checked: &bool, _, cx| {
                                    this.pinned = *checked;
                                    cx.notify();
                                })),
                        ),
                        CommandBarItem::element(
                            AppBarElementContainer::new(
                                "qa-cb-status",
                                TextBlock::caption("Draft · Saved"),
                            )
                            .accessibility_id("qa.cb.status"),
                        ),
                    ])
                    .secondary_command(CommandBarItem::button(
                        CommandBarButtonItem::new("props", "Properties").icon(IconName::Settings),
                    )),
            )
        }
    }

    let slot: Rc<RefCell<Option<Entity<OverflowHarness>>>> = Rc::new(RefCell::new(None));
    let slot_cap = slot.clone();
    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, move |_, cx| {
                let entity = cx.new(|_| OverflowHarness {
                    bar_width: 720.0,
                    pinned: false,
                });
                *slot_cap.borrow_mut() = Some(entity.clone());
                entity
            })
        })
        .expect("open window");
    let view = slot.borrow().clone().unwrap();

    cx.update_window(handle.into(), |_, window, cx| {
        // Render several frames to ensure the width observer reaches a fixed point without
        // ratcheting primary commands into overflow.
        for _ in 0..5 {
            window.render_frame(cx);
        }

        // At 720px, Save, Edit, Pin and the AppBarElementContainer all fit in the primary strip.
        assert!(
            window
                .try_find(ElementId::Name("qa-cb-btn-save".into()))
                .is_some(),
            "Save should stay in primary strip"
        );
        assert!(
            window
                .try_find(ElementId::Name("qa-cb-btn-edit".into()))
                .is_some(),
            "Edit should stay in primary strip at 720px"
        );
        assert!(
            window
                .try_find(ElementId::Name("qa-cb-tog-pin".into()))
                .is_some(),
            "Pin should stay in primary strip at 720px"
        );
        assert!(
            window
                .try_find(ElementId::Name("qa-cb-status".into()))
                .is_some(),
            "AppBarElementContainer should stay in primary strip at 720px"
        );

        // Constrain the bar to 280px so trailing primary commands genuinely overflow.
        view.update(cx, |this, cx| {
            this.bar_width = 280.0;
            cx.notify();
        });
        for _ in 0..4 {
            window.render_frame(cx);
        }

        assert!(
            window
                .try_find(ElementId::Name("qa-cb-btn-save".into()))
                .is_some(),
            "Leading primary command should remain visible when narrow"
        );
        assert!(
            window
                .try_find(ElementId::Name("qa-cb-status".into()))
                .is_none(),
            "Container should overflow when bar width is constrained to 280px"
        );

        // Opening the overflow menu exposes the overflowed commands.
        window.click(ElementId::Name("qa-cb-more-btn".into()), cx);
        window.render_frame(cx);
        assert!(
            window
                .try_find(ElementId::Name("qa-cb-ovf-sectog-pin".into()))
                .is_some()
                || window
                    .try_find(ElementId::Name("qa-cb-ovf-sec-edit".into()))
                    .is_some(),
            "Overflowed primary commands should appear in the overflow menu"
        );
    })
    .unwrap();
}

// ---------------------------------------------------------------------------
// Defect C: MediaTransportControls unique controls, playback-rate a11y, compact flex slider
// ---------------------------------------------------------------------------

#[gpui::test]
fn media_transport_controls_playback_rate_expanded_and_compact_slider_flex(
    cx: &mut TestAppContext,
) {
    cx.update(|cx| WinUiRoot::init(WinUiTheme::light().reduced_motion(true), cx));

    struct MtcHarness {
        a_playing: bool,
        b_playing: bool,
        a_rate: f32,
    }

    impl Render for MtcHarness {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let e1 = cx.entity().clone();
            let e2 = cx.entity().clone();
            let e3 = cx.entity().clone();
            div()
                .w(px(760.0))
                .flex()
                .flex_col()
                .gap(px(16.0))
                .p(px(16.0))
                .child(
                    MediaTransportControls::new("mtc-compact")
                        .is_compact(true)
                        .is_playing(self.a_playing)
                        .is_stop_button_visible(true)
                        .position(Duration::from_secs(45))
                        .duration(Duration::from_secs(180))
                        .playback_rate(self.a_rate)
                        .accessibility_id("qa.mtc.compact")
                        .on_play_pause(move |playing, _, cx| {
                            e1.update(cx, |this, cx| {
                                this.a_playing = playing;
                                cx.notify();
                            });
                        })
                        .on_playback_rate_change(move |rate, _, cx| {
                            e2.update(cx, |this, cx| {
                                this.a_rate = rate;
                                cx.notify();
                            });
                        }),
                )
                .child(
                    MediaTransportControls::new("mtc-standard")
                        .is_compact(false)
                        .is_playing(self.b_playing)
                        .position(Duration::from_secs(20))
                        .duration(Duration::from_secs(120))
                        .accessibility_id("qa.mtc.standard")
                        .on_play_pause(move |playing, _, cx| {
                            e3.update(cx, |this, cx| {
                                this.b_playing = playing;
                                cx.notify();
                            });
                        }),
                )
        }
    }

    let slot: Rc<RefCell<Option<Entity<MtcHarness>>>> = Rc::new(RefCell::new(None));
    let slot_cap = slot.clone();
    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, move |_, cx| {
                let entity = cx.new(|_| MtcHarness {
                    a_playing: false,
                    b_playing: false,
                    a_rate: 1.0,
                });
                *slot_cap.borrow_mut() = Some(entity.clone());
                entity
            })
        })
        .expect("open window");
    let view = slot.borrow().clone().unwrap();

    cx.update_window(handle.into(), |_, window, cx| {
        for _ in 0..4 {
            window.render_frame(cx);
        }

        // Compact timeline slider flexes to meet the remaining-time label with no ~60px dead gap.
        let seek_bounds = window.find(child_id("mtc-compact", "seek")).bounds();
        let remaining_bounds = window
            .find(child_id("mtc-compact", "remaining-time"))
            .bounds();
        let gap = f32::from(remaining_bounds.origin.x - seek_bounds.right());
        assert!(
            f32::from(seek_bounds.size.width) > 200.0,
            "compact seek slider should expand beyond 160px fallback, got {:?}",
            seek_bounds.size.width
        );
        assert!(
            gap <= 14.0,
            "compact seek slider should reach remaining-time with only the flex gap (~8px), got {gap}px"
        );

        // Playback rate button exposes Role::Button + aria_expanded and opens its MenuFlyout.
        let rate_btn = window.find(child_id("mtc-compact", "playback-rate"));
        assert_eq!(rate_btn.role(), Some(Role::Button));
        assert_eq!(rate_btn.expanded(), Some(false));

        window.click(child_id("mtc-compact", "playback-rate"), cx);
        window.render_frame(cx);
        assert_eq!(
            window
                .find(child_id("mtc-compact", "playback-rate"))
                .expanded(),
            Some(true)
        );
        window.click(child_id("mtc-compact", "rate-5"), cx);
        window.render_frame(cx);
        assert!((view.read(cx).a_rate - 2.0).abs() < 1e-4);
        assert_eq!(
            window
                .find(child_id("mtc-compact", "playback-rate"))
                .expanded(),
            Some(false)
        );

        // Clicking Play on the first MTC does not affect the second MTC.
        window.click(child_id("mtc-compact", "play-pause"), cx);
        assert!(view.read(cx).a_playing);
        assert!(!view.read(cx).b_playing);
    })
    .unwrap();
}

// ---------------------------------------------------------------------------
// Defect D: RichEditBox formatting toolbar buttons are focusable + tab stops
// ---------------------------------------------------------------------------

#[gpui::test]
fn rich_edit_box_toolbar_buttons_are_focusable_and_keyboard_activatable(cx: &mut TestAppContext) {
    cx.update(|cx| WinUiRoot::init(WinUiTheme::light().reduced_motion(true), cx));

    struct RichEditHarness {
        state: Entity<RichEditBoxState>,
    }

    impl Render for RichEditHarness {
        fn render(&mut self, _: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            div().w(px(540.0)).p(px(16.0)).child(
                RichEditBox::new("qa-reb", &self.state)
                    .show_toolbar(true)
                    .accessibility_id("qa.editor"),
            )
        }
    }

    let state_slot: Rc<RefCell<Option<Entity<RichEditBoxState>>>> = Rc::new(RefCell::new(None));
    let state_cap = state_slot.clone();
    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, move |_, cx| {
                let state = cx.new(|cx| {
                    let mut s = RichEditBoxState::with_text("Hello world", cx);
                    s.insert_text("!", cx);
                    s.select_all(cx);
                    s
                });
                *state_cap.borrow_mut() = Some(state.clone());
                cx.new(|_| RichEditHarness { state })
            })
        })
        .expect("open window");
    let state = state_slot.borrow().clone().unwrap();

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);

        // Every enabled formatting button tracks a focus handle (focused() is Some(false), not None).
        for suffix in [
            "toolbar-bold",
            "toolbar-italic",
            "toolbar-underline",
            "toolbar-strikethrough",
            "toolbar-align-start",
            "toolbar-align-center",
            "toolbar-align-end",
            "toolbar-undo",
        ] {
            let snap = window.find(child_id("qa-reb", suffix));
            assert_eq!(
                snap.role(),
                Some(Role::Button),
                "{suffix} should be a button"
            );
            assert_eq!(
                snap.focused(),
                Some(false),
                "{suffix} should track a focus handle so UIA SetFocus and Tab work"
            );
        }

        // Tab from the focused editor moves focus into the formatting toolbar.
        state.update(cx, |s, cx| s.focus(window, cx));
        window.render_frame(cx);
        assert!(state.read(cx).is_focused(window));

        window.press("tab", cx);
        let bold_snap = window.find(child_id("qa-reb", "toolbar-bold"));
        assert_eq!(
            bold_snap.focused(),
            Some(true),
            "Tab from RichEditBox should move focus to the first toolbar button"
        );

        // Clicking a toolbar button toggles formatting and returns focus to the editor.
        window.click(child_id("qa-reb", "toolbar-bold"), cx);
        assert!(state.read(cx).document().selection_format().bold);
        assert!(state.read(cx).is_focused(window));
    })
    .unwrap();
}
