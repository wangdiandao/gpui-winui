#![cfg(feature = "test-support")]

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

use gpui::{
    AppContext as _, Context, ElementId, Entity, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, Role, SharedString, Styled, TestAppContext, Window, div, px,
};
use gpui_winui_components::{
    display::{FontIcon, Icon, PathIcon, Surface, TextBlock, TextTrimming},
    feedback::{
        InfoBadge, InfoBadgeSeverity, InfoBar, InfoBarSeverity, PersonPicture, ProgressBar,
        ProgressRing, ProgressState, ToolTip,
    },
    inputs::{
        AutoSuggestBox, AutoSuggestItem, MultiLineTextBoxState, NumberBox, PasswordBox,
        PasswordRevealMode, SpinButtonPlacementMode, TextBox, TextBoxState,
    },
    surfaces::{
        Border, Card, Divider, ExpandDirection, Expander, ScrollViewer, ScrollbarMode, SplitView,
        SplitViewDisplayMode, SplitViewPanePlacement,
    },
};
use gpui_winui_foundation::{
    ColorRole, Direction, LogicalEdges, TooltipPlacement, WinUiRoot, WinUiTheme,
    test::{TestQueryExt as _, TestSupportExt as _, TestWindowExt as _},
};
use gpui_winui_icons::{IconName, SegoeGlyph};

fn child_id(parent: &'static str, child: &'static str) -> ElementId {
    (ElementId::from(parent), child).into()
}

fn init_test_env(cx: &mut TestAppContext) {
    cx.update(|cx| {
        WinUiRoot::init(WinUiTheme::light().reduced_motion(true), cx);
    });
}

#[gpui::test]
fn display_icons_textblock_and_surfaces_render(cx: &mut TestAppContext) {
    init_test_env(cx);

    struct DisplayHarness;

    impl Render for DisplayHarness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            Surface::layer().padding(px(16.0)).child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(TextBlock::display("Display Text"))
                    .child(TextBlock::title_large("TitleLarge Text"))
                    .child(TextBlock::title("Title Text"))
                    .child(TextBlock::subtitle("Subtitle Text"))
                    .child(TextBlock::body_large_strong("BodyLargeStrong Text"))
                    .child(TextBlock::body_large("BodyLarge Text"))
                    .child(TextBlock::body_strong("BodyStrong Text"))
                    .child(TextBlock::body("Body Text").trimming(TextTrimming::CharacterEllipsis))
                    .child(TextBlock::caption("Caption Text"))
                    .child(TextBlock::body("Selectable Copy").selectable("selectable-copy"))
                    .child(
                        Icon::new(IconName::Home)
                            .filled(true)
                            .label("svg-icon", "Home SVG Icon")
                            .accessibility_id("test.icon.svg"),
                    )
                    .child(
                        FontIcon::new(SegoeGlyph::SETTING)
                            .label("font-icon", "Settings Font Icon")
                            .accessibility_id("test.icon.font"),
                    )
                    .child(
                        PathIcon::polygon([(0.5, 0.0), (1.0, 0.5), (0.5, 1.0), (0.0, 0.5)])
                            .label("path-icon", "Diamond Path Icon")
                            .accessibility_id("test.icon.path"),
                    ),
            )
        }
    }

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(Default::default(), cx, |_, cx| cx.new(|_| DisplayHarness))
        })
        .unwrap();

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);

        let svg_icon = window.find_by_label("Home SVG Icon");
        assert_eq!(svg_icon.role(), Some(Role::Image));
        assert!(svg_icon.bounds().size.width > px(0.0));

        let font_icon = window.find_by_label("Settings Font Icon");
        assert_eq!(font_icon.role(), Some(Role::Image));
        assert!(font_icon.bounds().size.width > px(0.0));

        let path_icon = window.find_by_label("Diamond Path Icon");
        assert_eq!(path_icon.role(), Some(Role::Image));
        assert!(path_icon.bounds().size.width > px(0.0));
    })
    .unwrap();
}

#[gpui::test]
fn textbox_typing_clear_button_multiline_and_disabled(cx: &mut TestAppContext) {
    init_test_env(cx);

    struct TextBoxHarness {
        single: Entity<TextBoxState>,
        multi: Entity<MultiLineTextBoxState>,
        disabled: Entity<TextBoxState>,
    }

    impl Render for TextBoxHarness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .w(px(360.0))
                .p(px(16.0))
                .flex()
                .flex_col()
                .gap(px(12.0))
                .child(
                    TextBox::new("tb-single", &self.single)
                        .header("Username")
                        .placeholder("Enter name")
                        .accessibility_label("Username Input")
                        .accessibility_id("test.tb.single"),
                )
                .child(
                    TextBox::multiline("tb-multi", &self.multi)
                        .header("Bio")
                        .accessibility_label("Bio Multiline Input")
                        .accessibility_id("test.tb.multi"),
                )
                .child(
                    TextBox::new("tb-disabled", &self.disabled)
                        .disabled(true)
                        .accessibility_label("Disabled Input")
                        .accessibility_id("test.tb.disabled"),
                )
        }
    }

    let mut single_ref = None;
    let mut disabled_ref = None;
    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(Default::default(), cx, |window, cx| {
                let single = cx.new(|cx| TextBoxState::new(window, cx).default_value("Hello"));
                let multi = cx.new(|cx| MultiLineTextBoxState::new(window, cx).rows(3));
                let disabled = cx.new(|cx| TextBoxState::new(window, cx).default_value("Locked"));
                single_ref = Some(single.clone());
                disabled_ref = Some(disabled.clone());
                cx.new(|_| TextBoxHarness {
                    single,
                    multi,
                    disabled,
                })
            })
        })
        .unwrap();
    let single = single_ref.unwrap();
    let disabled = disabled_ref.unwrap();

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);

        let single_snap = window.find("tb-single");
        assert_eq!(single_snap.role(), Some(Role::TextInput));
        assert_eq!(single_snap.label(), Some("Username Input"));
        assert_eq!(single_snap.value(), Some("Hello"));

        let multi_snap = window.find("tb-multi");
        assert_eq!(multi_snap.role(), Some(Role::MultilineTextInput));

        // Disabled TextBox exposes UIA disabled state, marks InputState disabled, and rejects edits.
        let disabled_snap = window.find("tb-disabled");
        assert_eq!(disabled_snap.role(), Some(Role::TextInput));
        assert_eq!(disabled_snap.label(), Some("Disabled Input"));
        assert_eq!(disabled_snap.disabled(), Some(true));
        assert!(disabled.read(cx).presentation().is_disabled());
        window.click("tb-disabled", cx);
        window.input("X", cx);
        assert_eq!(disabled.read(cx).value().as_ref(), "Locked");

        // Focus single-line textbox -> clear button appears.
        single.update(cx, |s, cx| s.focus(window, cx));
        window.render_frame(cx);
        window.press("end", cx);
        window.input("!", cx);
        assert_eq!(single.read(cx).value().as_ref(), "Hello!");

        let clear_btn = window.find(child_id("tb-single", "clear"));
        assert_eq!(clear_btn.role(), Some(Role::Button));
        window.click(child_id("tb-single", "clear"), cx);
        assert_eq!(single.read(cx).value().as_ref(), "");
    })
    .unwrap();
}

#[gpui::test]
fn passwordbox_masks_and_never_exposes_secret_to_a11y(cx: &mut TestAppContext) {
    init_test_env(cx);

    struct PasswordHarness {
        peek: Entity<TextBoxState>,
        hidden: Entity<TextBoxState>,
        visible: Entity<TextBoxState>,
    }

    impl Render for PasswordHarness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .w(px(360.0))
                .p(px(16.0))
                .flex()
                .flex_col()
                .gap(px(12.0))
                .child(
                    PasswordBox::new("pw-peek", &self.peek)
                        .header("Account Password")
                        .reveal_mode(PasswordRevealMode::Peek)
                        .accessibility_label("Account Password")
                        .accessibility_id("test.pw.peek"),
                )
                .child(
                    PasswordBox::new("pw-hidden", &self.hidden)
                        .reveal_mode(PasswordRevealMode::Hidden)
                        .accessibility_label("Hidden PIN")
                        .accessibility_id("test.pw.hidden"),
                )
                .child(
                    PasswordBox::new("pw-visible", &self.visible)
                        .reveal_mode(PasswordRevealMode::Visible)
                        .accessibility_label("Visible Token")
                        .accessibility_id("test.pw.visible"),
                )
        }
    }

    let mut peek_ref = None;
    let mut hidden_ref = None;
    let mut visible_ref = None;
    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(Default::default(), cx, |window, cx| {
                let peek = cx.new(|cx| {
                    TextBoxState::new(window, cx)
                        .masked(true)
                        .default_value("SuperSecret99")
                });
                let hidden = cx.new(|cx| {
                    TextBoxState::new(window, cx)
                        .masked(true)
                        .default_value("123456")
                });
                let visible = cx.new(|cx| {
                    TextBoxState::new(window, cx)
                        .masked(false)
                        .default_value("VISIBLE")
                });
                peek_ref = Some(peek.clone());
                hidden_ref = Some(hidden.clone());
                visible_ref = Some(visible.clone());
                cx.new(|_| PasswordHarness {
                    peek,
                    hidden,
                    visible,
                })
            })
        })
        .unwrap();
    let peek = peek_ref.unwrap();
    let hidden = hidden_ref.unwrap();
    let visible = visible_ref.unwrap();

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);

        let snap = window.find("pw-peek");
        assert_eq!(snap.role(), Some(Role::PasswordInput));
        assert_eq!(snap.label(), Some("Account Password"));
        assert_eq!(
            snap.value(),
            None,
            "PasswordBox must never expose secret text to accessibility"
        );
        assert_eq!(window.find("pw-hidden").label(), Some("Hidden PIN"));
        assert_eq!(window.find("pw-visible").label(), Some("Visible Token"));
        assert!(peek.read(cx).presentation().is_masked());
        assert!(hidden.read(cx).presentation().is_masked());
        assert!(!visible.read(cx).presentation().is_masked());
        assert!(window.try_find(child_id("pw-hidden", "reveal")).is_none());

        // WinUI 3 PasswordRevealMode::Peek uses press-and-hold: pointer-down reveals, pointer-up re-masks.
        let reveal_btn = window.find(child_id("pw-peek", "reveal"));
        assert_eq!(reveal_btn.checked(), Some(false));
        let reveal_center = reveal_btn.bounds().center();

        peek.update(cx, |s, cx| s.focus(window, cx));
        window.render_frame(cx);
        {
            use gpui::InputEvent as _;
            window.dispatch_event(
                gpui::MouseDownEvent {
                    button: gpui::MouseButton::Left,
                    position: reveal_center,
                    modifiers: gpui::Modifiers::default(),
                    click_count: 1,
                    first_mouse: false,
                }
                .to_platform_input(),
                cx,
            );
            window.render_frame(cx);
        }
        assert!(!peek.read(cx).presentation().is_masked());
        assert_eq!(
            window.find(child_id("pw-peek", "reveal")).checked(),
            Some(true)
        );

        // Even while revealed visually, UIA value remains unexposed.
        let snap_revealed = window.find("pw-peek");
        assert_eq!(snap_revealed.value(), None);

        // Releasing pointer immediately re-masks the password.
        {
            use gpui::InputEvent as _;
            window.dispatch_event(
                gpui::MouseUpEvent {
                    button: gpui::MouseButton::Left,
                    position: reveal_center,
                    modifiers: gpui::Modifiers::default(),
                    click_count: 1,
                }
                .to_platform_input(),
                cx,
            );
            window.render_frame(cx);
        }
        assert!(peek.read(cx).presentation().is_masked());
        assert_eq!(
            window.find(child_id("pw-peek", "reveal")).checked(),
            Some(false)
        );
    })
    .unwrap();
}

#[gpui::test]
fn autosuggestbox_selects_suggestion_and_submits_query(cx: &mut TestAppContext) {
    init_test_env(cx);

    struct SuggestHarness {
        state: Entity<TextBoxState>,
        chosen: Rc<RefCell<Option<SharedString>>>,
        submitted: Rc<RefCell<Option<SharedString>>>,
    }

    impl Render for SuggestHarness {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let query = self.state.read(cx).value().to_ascii_lowercase();
            let all = [
                AutoSuggestItem::new("alpha", "Alpha Component"),
                AutoSuggestItem::new("beta", "Beta Component"),
                AutoSuggestItem::new("gamma", "Gamma Component"),
            ];
            let filtered: Vec<_> = all
                .into_iter()
                .filter(|item| query.is_empty() || item.label.to_ascii_lowercase().contains(&query))
                .collect();

            let chosen = self.chosen.clone();
            let submitted = self.submitted.clone();

            div().w(px(360.0)).p(px(16.0)).child(
                AutoSuggestBox::new("asb", &self.state)
                    .header("Search")
                    .suggestions(filtered)
                    .accessibility_label("Component Search")
                    .accessibility_id("test.asb")
                    .on_suggestion_chosen(move |item, _, _| {
                        *chosen.borrow_mut() = Some(item.label.clone());
                    })
                    .on_query_submitted(move |q, _, _, _| {
                        *submitted.borrow_mut() = Some(q);
                    }),
            )
        }
    }

    let chosen = Rc::new(RefCell::new(None));
    let submitted = Rc::new(RefCell::new(None));
    let mut state_ref = None;

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(Default::default(), cx, |window, cx| {
                let state = cx.new(|cx| TextBoxState::new(window, cx));
                state_ref = Some(state.clone());
                cx.new(|_| SuggestHarness {
                    state,
                    chosen: chosen.clone(),
                    submitted: submitted.clone(),
                })
            })
        })
        .unwrap();
    let state = state_ref.unwrap();

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find("asb").role(), Some(Role::ComboBox));

        // Programmatic/UIA set-value while unfocused opens matching suggestion options.
        state.update(cx, |s, cx| s.set_value("Alpha", window, cx));
        window.render_frame(cx);
        assert_eq!(
            window.find("suggest-item-alpha").role(),
            Some(Role::ListBoxOption)
        );
        window.click("suggest-item-alpha", cx);
        assert_eq!(state.read(cx).value().as_ref(), "Alpha Component");
        assert_eq!(chosen.borrow().as_deref(), Some("Alpha Component"));

        // Clear and test interactive typing + keyboard Down/Enter selection.
        state.update(cx, |s, cx| {
            s.clean(window, cx);
            s.focus(window, cx);
        });
        window.render_frame(cx);
        window.input("Beta", cx);
        assert_eq!(state.read(cx).value().as_ref(), "Beta");

        // Arrow down highlights first filtered match ("Beta Component"), Enter chooses it.
        window.press("down", cx);
        window.press("enter", cx);

        assert_eq!(state.read(cx).value().as_ref(), "Beta Component");
        assert_eq!(
            chosen.borrow().as_deref(),
            Some("Beta Component"),
            "on_suggestion_chosen should fire"
        );
        assert_eq!(
            submitted.borrow().as_deref(),
            Some("Beta Component"),
            "on_query_submitted should fire"
        );
    })
    .unwrap();
}

#[gpui::test]
fn numberbox_steps_clamps_wraps_and_supports_keyboard(cx: &mut TestAppContext) {
    init_test_env(cx);

    struct NumberHarness {
        clamped: Entity<TextBoxState>,
        wrapped: Entity<TextBoxState>,
        last_clamped: Rc<Cell<f64>>,
        last_wrapped: Rc<Cell<f64>>,
    }

    impl Render for NumberHarness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let last_clamped = self.last_clamped.clone();
            let last_wrapped = self.last_wrapped.clone();
            div()
                .w(px(320.0))
                .p(px(16.0))
                .flex()
                .flex_col()
                .gap(px(12.0))
                .child(
                    NumberBox::new("nb-clamped", &self.clamped)
                        .spin_button_placement(SpinButtonPlacementMode::Inline)
                        .min(0.0)
                        .max(10.0)
                        .small_change(1.0)
                        .large_change(5.0)
                        .accessibility_label("Clamped Count")
                        .accessibility_id("test.nb.clamped")
                        .on_value_change(move |v, _, _| last_clamped.set(v)),
                )
                .child(
                    NumberBox::new("nb-wrapped", &self.wrapped)
                        .spin_button_placement(SpinButtonPlacementMode::Compact)
                        .min(1.0)
                        .max(3.0)
                        .small_change(1.0)
                        .wrap(true)
                        .accessibility_label("Wrapped Index")
                        .accessibility_id("test.nb.wrapped")
                        .on_value_change(move |v, _, _| last_wrapped.set(v)),
                )
        }
    }

    let last_clamped = Rc::new(Cell::new(0.0));
    let last_wrapped = Rc::new(Cell::new(0.0));
    let mut clamped_ref = None;
    let mut wrapped_ref = None;

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(Default::default(), cx, |window, cx| {
                let clamped = cx.new(|cx| TextBoxState::new(window, cx).default_value("9"));
                let wrapped = cx.new(|cx| TextBoxState::new(window, cx).default_value("3"));
                clamped_ref = Some(clamped.clone());
                wrapped_ref = Some(wrapped.clone());
                cx.new(|_| NumberHarness {
                    clamped,
                    wrapped,
                    last_clamped: last_clamped.clone(),
                    last_wrapped: last_wrapped.clone(),
                })
            })
        })
        .unwrap();
    let clamped = clamped_ref.unwrap();
    let wrapped = wrapped_ref.unwrap();

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find("nb-clamped").role(), Some(Role::SpinButton));

        // Click increment on clamped (9 -> 10, then clamped at 10).
        window.click(child_id("nb-clamped", "inc"), cx);
        assert_eq!(clamped.read(cx).value().as_ref(), "10");
        assert_eq!(last_clamped.get(), 10.0);

        window.click(child_id("nb-clamped", "inc"), cx);
        assert_eq!(clamped.read(cx).value().as_ref(), "10");

        // PageDown steps by large_change (10 -> 5).
        clamped.update(cx, |s, cx| s.focus(window, cx));
        window.render_frame(cx);
        window.press("pagedown", cx);
        assert_eq!(clamped.read(cx).value().as_ref(), "5");

        // Wrapped NumberBox wraps 3 -> 1 on Up key and 1 -> 3 on Down key.
        wrapped.update(cx, |s, cx| s.focus(window, cx));
        window.render_frame(cx);
        window.press("up", cx);
        assert_eq!(wrapped.read(cx).value().as_ref(), "1");
        assert_eq!(last_wrapped.get(), 1.0);

        window.press("down", cx);
        assert_eq!(wrapped.read(cx).value().as_ref(), "3");
    })
    .unwrap();
}

#[gpui::test]
fn surfaces_card_expander_splitview_and_scrollviewer(cx: &mut TestAppContext) {
    init_test_env(cx);

    struct SurfacesHarness {
        card_selected: bool,
        expanded_down: bool,
        expanded_up: bool,
        split_open: bool,
    }

    impl Render for SurfacesHarness {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let view_card = cx.entity().clone();
            let view_down = cx.entity().clone();
            let view_up = cx.entity().clone();
            let view_split = cx.entity().clone();

            div()
                .w(px(500.0))
                .p(px(16.0))
                .flex()
                .flex_col()
                .gap(px(12.0))
                .child(
                    Card::interactive("test-card")
                        .selected(self.card_selected)
                        .accessibility_label("Action Card")
                        .accessibility_id("test.card")
                        .on_click(move |_, cx| {
                            view_card.update(cx, |this, cx| {
                                this.card_selected = !this.card_selected;
                                cx.notify();
                            });
                        })
                        .child(TextBlock::body("Card Body")),
                )
                .child(
                    Border::new()
                        .background(ColorRole::LayerFillAlt)
                        .padding_edges(LogicalEdges::all(8.0))
                        .child(Divider::horizontal().inset(px(4.0))),
                )
                .child(
                    Expander::new("exp-down")
                        .expand_direction(ExpandDirection::Down)
                        .expanded(self.expanded_down)
                        .title("Down Expander")
                        .accessibility_label("Down Expander")
                        .accessibility_id("test.exp.down")
                        .on_change(move |next, _, cx| {
                            view_down.update(cx, |this, cx| {
                                this.expanded_down = next;
                                cx.notify();
                            });
                        })
                        .child(
                            div()
                                .id("exp-down-body")
                                .test_support()
                                .child(TextBlock::body("Down Body Visible")),
                        ),
                )
                .child(
                    Expander::new("exp-up")
                        .expand_direction(ExpandDirection::Up)
                        .expanded(self.expanded_up)
                        .title("Up Expander")
                        .accessibility_label("Up Expander")
                        .accessibility_id("test.exp.up")
                        .on_change(move |next, _, cx| {
                            view_up.update(cx, |this, cx| {
                                this.expanded_up = next;
                                cx.notify();
                            });
                        })
                        .child(TextBlock::body("Up Body Visible")),
                )
                .child(
                    SplitView::new("test-split")
                        .h(px(100.0))
                        .display_mode(SplitViewDisplayMode::Overlay)
                        .pane_placement(SplitViewPanePlacement::Start)
                        .open(self.split_open)
                        .open_pane_length(px(140.0))
                        .on_dismiss(move |_, cx| {
                            view_split.update(cx, |this, cx| {
                                this.split_open = false;
                                cx.notify();
                            });
                        })
                        .pane(TextBlock::body("Overlay Pane"))
                        .content(TextBlock::body("Overlay Content")),
                )
                .child(
                    ScrollViewer::new("test-scroll")
                        .h(px(80.0))
                        .mode(ScrollbarMode::Always)
                        .child(
                            div()
                                .h(px(200.0))
                                .child(TextBlock::body("Scrollable Content")),
                        ),
                )
        }
    }

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(Default::default(), cx, |_, cx| {
                cx.new(|_| SurfacesHarness {
                    card_selected: false,
                    expanded_down: false,
                    expanded_up: false,
                    split_open: true,
                })
            })
        })
        .unwrap();

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);

        // Clickable Card toggles both selected and checked/toggled states for UIA TogglePattern.
        assert_eq!(window.find("test-card").selected(), Some(false));
        assert_eq!(window.find("test-card").checked(), Some(false));
        window.click("test-card", cx);
        assert_eq!(window.find("test-card").selected(), Some(true));
        assert_eq!(window.find("test-card").checked(), Some(true));

        // Expander starts collapsed; body is unmounted until clicked.
        assert_eq!(window.find("exp-down").expanded(), Some(false));
        assert!(window.try_find("exp-down-body").is_none());
        window.click("exp-down", cx);
        assert_eq!(window.find("exp-down").expanded(), Some(true));
        assert!(window.try_find("exp-down-body").is_some());

        // Upward Expander toggles aria_expanded cleanly.
        assert_eq!(window.find("exp-up").expanded(), Some(false));
        window.click("exp-up", cx);
        assert_eq!(window.find("exp-up").expanded(), Some(true));

        // Overlay SplitView scrim dismisses the open pane on click.
        assert!(window.try_find(child_id("test-split", "scrim")).is_some());
        window.click(child_id("test-split", "scrim"), cx);
        assert!(window.try_find(child_id("test-split", "scrim")).is_none());
    })
    .unwrap();
}

#[gpui::test]
fn feedback_person_badge_infobar_progress_and_tooltip(cx: &mut TestAppContext) {
    cx.update(|cx| {
        WinUiRoot::init(
            WinUiTheme::dark()
                .direction(Direction::Rtl)
                .reduced_motion(true),
            cx,
        );
    });

    struct FeedbackHarness {
        info_open: bool,
        tooltip_open: bool,
    }

    impl Render for FeedbackHarness {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let view_info = cx.entity().clone();
            div()
                .w(px(460.0))
                .p(px(16.0))
                .flex()
                .flex_col()
                .gap(px(12.0))
                .child(
                    PersonPicture::new("person-ada")
                        .size(px(48.0))
                        .display_name("Ada Lovelace")
                        .badge(
                            InfoBadge::value(150)
                                .id("person-badge")
                                .severity(InfoBadgeSeverity::Critical)
                                .accessibility_label("Critical Notifications"),
                        )
                        .accessibility_id("test.person.ada"),
                )
                .child(
                    InfoBar::new("ib-info")
                        .severity(InfoBarSeverity::Informational)
                        .open(self.info_open)
                        .title("Status Notice")
                        .message("Informational banner body")
                        .accessibility_label("Status Notice")
                        .accessibility_id("test.ib.info")
                        .on_close(move |_, cx| {
                            view_info.update(cx, |this, cx| {
                                this.info_open = false;
                                cx.notify();
                            });
                        }),
                )
                .child(
                    InfoBar::new("ib-error")
                        .severity(InfoBarSeverity::Error)
                        .closable(false)
                        .title("Fatal Error")
                        .accessibility_label("Fatal Error")
                        .accessibility_id("test.ib.error"),
                )
                .child(
                    ProgressBar::new("pb-det")
                        .state(ProgressState::Determinate(0.42))
                        .accessibility_label("Determinate Bar")
                        .accessibility_id("test.pb.det"),
                )
                .child(
                    ProgressBar::new("pb-indet")
                        .state(ProgressState::Indeterminate)
                        .accessibility_label("Indeterminate Bar")
                        .accessibility_id("test.pb.indet"),
                )
                .child(
                    ProgressRing::new("pr-det")
                        .size(px(36.0))
                        .state(ProgressState::Determinate(0.75))
                        .accessibility_label("Determinate Ring")
                        .accessibility_id("test.pr.det"),
                )
                .child(
                    ProgressRing::new("pr-err")
                        .state(ProgressState::Error)
                        .accessibility_label("Error Ring")
                        .accessibility_id("test.pr.err"),
                )
                .child(
                    ToolTip::new(
                        "tt-demo",
                        div()
                            .id("tt-trigger")
                            .test_support()
                            .px(px(8.0))
                            .py(px(4.0))
                            .child(TextBlock::body("Hover Target")),
                    )
                    .text("Helpful Fluent Tip")
                    .placement(TooltipPlacement::Bottom)
                    .show_delay(Duration::ZERO)
                    .open(self.tooltip_open)
                    .accessibility_id("test.tt.popup"),
                )
        }
    }

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(Default::default(), cx, |_, cx| {
                cx.new(|_| FeedbackHarness {
                    info_open: true,
                    tooltip_open: true,
                })
            })
        })
        .unwrap();

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        // Second frame picks up measured ToolTip trigger bounds.
        window.render_frame(cx);

        // PersonPicture exposes Role::Image and attaches InfoBadge with Role::Status.
        let person = window.find("person-ada");
        assert_eq!(person.role(), Some(Role::Image));
        assert_eq!(person.label(), Some("Ada Lovelace"));
        assert!(person.bounds().size.width >= px(48.0));

        let badge = window.find("person-badge");
        assert_eq!(badge.role(), Some(Role::Status));
        assert_eq!(badge.label(), Some("Critical Notifications"));

        // InfoBar roles & closable behavior.
        assert_eq!(window.find("ib-info").role(), Some(Role::Status));
        assert_eq!(window.find("ib-error").role(), Some(Role::Alert));
        window.click(child_id("ib-info", "close"), cx);
        assert!(window.try_find("ib-info").is_none());

        // ProgressBar & ProgressRing accessibility numeric semantics.
        let pb_det = window.find("pb-det");
        assert_eq!(pb_det.role(), Some(Role::ProgressIndicator));
        let pb_indet = window.find("pb-indet");
        assert_eq!(pb_indet.role(), Some(Role::ProgressIndicator));
        let pr_det = window.find("pr-det");
        assert_eq!(pr_det.role(), Some(Role::ProgressIndicator));
        let pr_err = window.find("pr-err");
        assert_eq!(pr_err.role(), Some(Role::ProgressIndicator));

        // ToolTip popup renders with Role::Tooltip.
        let tooltip = window.find(child_id("tt-demo", "popup"));
        assert_eq!(tooltip.role(), Some(Role::Tooltip));
        assert_eq!(tooltip.label(), Some("Helpful Fluent Tip"));
    })
    .unwrap();
}
