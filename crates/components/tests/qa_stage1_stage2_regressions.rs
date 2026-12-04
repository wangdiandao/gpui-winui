use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use gpui::{
    AppContext as _, Context, ElementId, Entity, FocusHandle, Focusable as _,
    InteractiveElement as _, IntoElement, ParentElement as _, Render, Role, ScrollHandle,
    SharedString, Styled, TestAppContext, TextAlign, Window, div, px,
};
use gpui_winui_components::{
    actions::{Button, DropDownButton},
    inputs::{
        AutoSuggestBox, AutoSuggestItem, NumberBox, PasswordBox, PasswordRevealMode, TextBox,
        TextBoxState,
    },
    layout::{GridSplitter, Orientation},
    navigation::{
        NavigationView, NavigationViewEntry, NavigationViewItem, NavigationViewPaneDisplayMode,
    },
    overlays::{Flyout, MenuFlyout, MenuFlyoutEntry, MenuFlyoutItem},
    selection::{ComboBox, ComboBoxItem, RadioButton, RadioButtonOption, RadioButtons},
    surfaces::{
        AnnotatedScrollBar, AnnotatedScrollBarLabel, Card, ScrollView, ScrollingContentOrientation,
        ZoomMode,
    },
};
use gpui_winui_foundation::{
    ColorRole, Direction, ThemeScope, WinUiRoot, WinUiTheme, resolve_color_role,
    test::{TestSupportExt as _, TestWindowExt as _, painted_quads},
};
use gpui_winui_icons::IconName;

fn init_test_env(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_base::init(cx);
        WinUiRoot::init(WinUiTheme::light().reduced_motion(true), cx);
    });
}

fn child_id(parent: &'static str, suffix: &'static str) -> ElementId {
    ElementId::NamedChild(ElementId::Name(parent.into()).into(), suffix.into())
}

fn hsla_close(a: gpui::Hsla, b: gpui::Hsla, tol: f32) -> bool {
    let ra: gpui::Rgba = a.into();
    let rb: gpui::Rgba = b.into();
    (ra.r - rb.r).abs() <= tol
        && (ra.g - rb.g).abs() <= tol
        && (ra.b - rb.b).abs() <= tol
        && (ra.a - rb.a).abs() <= tol
}

#[gpui::test]
fn radio_button_unselected_ring_uses_control_strong_stroke_and_selects(cx: &mut TestAppContext) {
    init_test_env(cx);

    struct RadioHarness {
        selected: Option<usize>,
        dark: bool,
    }

    impl Render for RadioHarness {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let view = cx.entity().clone();
            let theme = if self.dark {
                WinUiTheme::dark().reduced_motion(true)
            } else {
                WinUiTheme::light().reduced_motion(true)
            };
            let standalone_view = view.clone();
            ThemeScope::new(
                div()
                    .w(px(360.0))
                    .p(px(16.0))
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .child(
                        RadioButton::new("rb-unchecked")
                            .label("Unchecked Radio")
                            .checked(false)
                            .on_change(move |_, _, _, cx| {
                                standalone_view.update(cx, |this, cx| {
                                    this.selected = Some(99);
                                    cx.notify();
                                });
                            }),
                    )
                    .child(
                        RadioButtons::new("rb-group")
                            .header("Output")
                            .selected_index(self.selected)
                            .item(RadioButtonOption::new("Stereo"))
                            .item(RadioButtonOption::new("Surround"))
                            .on_select(move |ix, _, cx| {
                                view.update(cx, |this, cx| {
                                    this.selected = Some(ix);
                                    cx.notify();
                                });
                            }),
                    ),
            )
            .theme(theme)
        }
    }

    let mut view_ref = None;
    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(Default::default(), cx, |_, cx| {
                let entity = cx.new(|_| RadioHarness {
                    selected: Some(0),
                    dark: true,
                });
                view_ref = Some(entity.clone());
                entity
            })
        })
        .unwrap();
    let harness = view_ref.unwrap();

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);

        // Dark mode: unselected radio ring border uses ControlStrongStrokeDefault (high contrast).
        let dark_theme = WinUiTheme::dark().reduced_motion(true);
        let expected_dark_stroke =
            resolve_color_role(ColorRole::ControlStrongStrokeDefault, &dark_theme);
        let ring_bounds = window
            .find(child_id("rb-unchecked", "ring"))
            .bounds()
            .scale(window.scale_factor());
        let has_dark_strong_stroke = painted_quads(window).into_iter().any(|q| {
            q.bounds == ring_bounds && hsla_close(q.border_color, expected_dark_stroke, 0.02)
        });
        assert!(
            has_dark_strong_stroke,
            "Unselected RadioButton outer ring in Dark mode must use ControlStrongStrokeDefault"
        );

        // Selecting the second option updates group state cleanly and exposes non-zero bounds.
        let standalone = window.find("rb-unchecked");
        assert_eq!(standalone.role(), Some(Role::RadioButton));
        assert_eq!(standalone.label(), Some("Unchecked Radio"));
        assert!(standalone.bounds().size.width > px(0.0));
        assert!(standalone.bounds().size.height >= px(20.0));

        let item1 = child_id("rb-group", "item-1");
        assert_eq!(window.find(item1.clone()).role(), Some(Role::RadioButton));
        assert_eq!(window.find(item1.clone()).checked(), Some(false));
        assert_eq!(window.find(item1.clone()).selected(), Some(false));
        assert!(window.find(item1.clone()).bounds().size.width > px(0.0));
        assert!(window.find(item1.clone()).bounds().size.height >= px(20.0));
        window.click(item1.clone(), cx);
        window.render_frame(cx);
        assert_eq!(harness.read(cx).selected, Some(1));
        assert_eq!(window.find(item1.clone()).checked(), Some(true));
        assert_eq!(window.find(item1).selected(), Some(true));

        // Light mode: unselected radio ring border also uses ControlStrongStrokeDefault.
        harness.update(cx, |this, cx| {
            this.dark = false;
            cx.notify();
        });
        window.render_frame(cx);
        let light_theme = WinUiTheme::light().reduced_motion(true);
        let expected_light_stroke =
            resolve_color_role(ColorRole::ControlStrongStrokeDefault, &light_theme);
        let ring_bounds_light = window
            .find(child_id("rb-unchecked", "ring"))
            .bounds()
            .scale(window.scale_factor());
        let has_light_strong_stroke = painted_quads(window).into_iter().any(|q| {
            q.bounds == ring_bounds_light && hsla_close(q.border_color, expected_light_stroke, 0.02)
        });
        assert!(
            has_light_strong_stroke,
            "Unselected RadioButton outer ring in Light mode must use ControlStrongStrokeDefault"
        );
    })
    .unwrap();
}

#[gpui::test]
fn interactive_card_exposes_button_without_toggle_unless_selectable(cx: &mut TestAppContext) {
    init_test_env(cx);
    let action_clicks = Rc::new(Cell::new(0usize));

    struct CardHarness {
        action_clicks: Rc<Cell<usize>>,
        selected: bool,
    }

    impl Render for CardHarness {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let clicks = self.action_clicks.clone();
            let view = cx.entity().clone();
            div()
                .w(px(360.0))
                .p(px(16.0))
                .flex()
                .flex_col()
                .gap(px(12.0))
                .child(
                    Card::interactive("nav-card")
                        .accessibility_label("Open Button Page")
                        .on_click(move |_, _| clicks.set(clicks.get() + 1))
                        .child("Navigate"),
                )
                .child(
                    Card::interactive("selectable-card")
                        .selected(self.selected)
                        .accessibility_label("Selectable Card")
                        .on_click(move |_, cx| {
                            view.update(cx, |this, cx| {
                                this.selected = !this.selected;
                                cx.notify();
                            });
                        })
                        .child("Toggle"),
                )
        }
    }

    let clicks_for_view = action_clicks.clone();
    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(Default::default(), cx, |_, cx| {
                cx.new(|_| CardHarness {
                    action_clicks: clicks_for_view,
                    selected: false,
                })
            })
        })
        .unwrap();

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);

        // Non-selectable action Card exposes pure Role::Button with NO checked/selected toggle state.
        let nav = window.find("nav-card");
        assert_eq!(nav.role(), Some(Role::Button));
        assert_eq!(nav.selected(), None);
        assert_eq!(nav.checked(), None);
        window.click("nav-card", cx);
        window.render_frame(cx);
        assert_eq!(action_clicks.get(), 1);

        // Selectable Card (`.selected(bool)`) retains selected/toggle state.
        let sel = window.find("selectable-card");
        assert_eq!(sel.role(), Some(Role::Button));
        assert_eq!(sel.selected(), Some(false));
        assert_eq!(sel.checked(), Some(false));
        window.click("selectable-card", cx);
        window.render_frame(cx);
        assert_eq!(window.find("selectable-card").selected(), Some(true));
        assert_eq!(window.find("selectable-card").checked(), Some(true));
    })
    .unwrap();
}

#[gpui::test]
fn flyout_and_menu_flyout_button_triggers_expose_expanded_and_toggle(cx: &mut TestAppContext) {
    init_test_env(cx);

    struct TriggerHarness;

    impl Render for TriggerHarness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .w(px(480.0))
                .h(px(320.0))
                .p(px(16.0))
                .flex()
                .gap(px(16.0))
                .child(
                    Flyout::new("qa-flyout")
                        .trigger(Button::new("qa-flyout-trigger").label("Open Flyout"))
                        .child(
                            div()
                                .id("qa-flyout-body")
                                .test_support()
                                .child("Flyout Body"),
                        ),
                )
                .child(
                    MenuFlyout::new("qa-menu-flyout")
                        .trigger(Button::new("qa-menu-trigger").label("Open Menu"))
                        .entries([MenuFlyoutEntry::Item(MenuFlyoutItem::new(
                            "qa-menu-item",
                            "Rename",
                        ))]),
                )
        }
    }

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(Default::default(), cx, |_, cx| cx.new(|_| TriggerHarness))
        })
        .unwrap();

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);

        // Standard Button inside Flyout::trigger inherits aria_expanded via FlyoutTriggerScope.
        let flyout_btn = window.find("qa-flyout-trigger");
        assert_eq!(flyout_btn.role(), Some(Role::Button));
        assert_eq!(flyout_btn.expanded(), Some(false));

        let menu_btn = window.find("qa-menu-trigger");
        assert_eq!(menu_btn.role(), Some(Role::Button));
        assert_eq!(menu_btn.expanded(), Some(false));

        // Opening Flyout sets aria_expanded=true and opens body.
        window.click("qa-flyout-trigger", cx);
        window.render_frame(cx);
        assert_eq!(window.find("qa-flyout-trigger").expanded(), Some(true));
        assert!(window.try_find("qa-flyout-body").is_some());

        // Opening MenuFlyout light-dismisses the previously open Flyout via TransientPopupRegistry!
        window.click("qa-menu-trigger", cx);
        window.render_frame(cx);
        assert_eq!(window.find("qa-menu-trigger").expanded(), Some(true));
        assert!(window.try_find("qa-menu-item").is_some());
        assert_eq!(window.find("qa-flyout-trigger").expanded(), Some(false));
        assert!(window.try_find("qa-flyout-body").is_none());
    })
    .unwrap();
}

#[gpui::test]
fn dropdown_button_item_click_dismisses_and_combo_box_light_dismisses(cx: &mut TestAppContext) {
    init_test_env(cx);
    let item_clicks = Rc::new(Cell::new(0usize));

    struct PopupHarness {
        item_clicks: Rc<Cell<usize>>,
        combo_selected: Option<usize>,
    }

    impl Render for PopupHarness {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let clicks = self.item_clicks.clone();
            let view = cx.entity().clone();
            div()
                .w(px(520.0))
                .h(px(360.0))
                .p(px(16.0))
                .flex()
                .gap(px(20.0))
                .child(
                    DropDownButton::new("qa-dd")
                        .label("Email")
                        .flyout(move |_, _, _| {
                            let clicks = clicks.clone();
                            div().flex().flex_col().child(
                                Button::new("qa-dd-item")
                                    .label("Send")
                                    .on_click(move |_, _, _| clicks.set(clicks.get() + 1)),
                            )
                        }),
                )
                .child(
                    ComboBox::new("qa-combo")
                        .accessibility_label("Color")
                        .items([ComboBoxItem::new("Blue"), ComboBoxItem::new("Green")])
                        .selected_index(self.combo_selected)
                        .on_select(move |ix, _, _, cx| {
                            view.update(cx, |this, cx| {
                                this.combo_selected = Some(ix);
                                cx.notify();
                            });
                        }),
                )
        }
    }

    let clicks_for_view = item_clicks.clone();
    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(Default::default(), cx, |_, cx| {
                cx.new(|_| PopupHarness {
                    item_clicks: clicks_for_view,
                    combo_selected: Some(0),
                })
            })
        })
        .unwrap();

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);

        // Open DropDownButton and click an item -> action runs AND flyout auto-dismisses.
        window.click("qa-dd", cx);
        window.render_frame(cx);
        assert_eq!(window.find("qa-dd").expanded(), Some(true));
        assert!(window.try_find("qa-dd-item").is_some());

        window.click("qa-dd-item", cx);
        window.render_frame(cx);
        assert_eq!(item_clicks.get(), 1);
        assert_eq!(window.find("qa-dd").expanded(), Some(false));
        assert!(window.try_find("qa-dd-item").is_none());

        // Re-open DropDownButton, then open ComboBox -> DropDownButton light-dismisses!
        window.click("qa-dd", cx);
        window.render_frame(cx);
        assert_eq!(window.find("qa-dd").expanded(), Some(true));

        window.click("qa-combo", cx);
        window.render_frame(cx);
        assert_eq!(window.find("qa-combo").expanded(), Some(true));
        assert_eq!(window.find("qa-dd").expanded(), Some(false));

        // ComboBox options expose Role::ListBoxOption and aria_selected on the active option.
        let opt0 = window.find(child_id("qa-combo", "option-0"));
        let opt1 = window.find(child_id("qa-combo", "option-1"));
        assert_eq!(opt0.role(), Some(Role::ListBoxOption));
        assert_eq!(opt0.selected(), Some(true));
        assert_eq!(opt1.role(), Some(Role::ListBoxOption));
        assert_eq!(opt1.selected(), Some(false));

        window.click(child_id("qa-combo", "option-1"), cx);
        window.render_frame(cx);
        assert_eq!(window.find("qa-combo").expanded(), Some(false));
        assert_eq!(window.find("qa-combo").value(), Some("Green"));
    })
    .unwrap();
}

#[gpui::test]
fn auto_suggest_box_dedup_label_expanded_listbox_clear_and_rtl(cx: &mut TestAppContext) {
    init_test_env(cx);

    struct AsbHarness {
        ltr_state: Entity<TextBoxState>,
        rtl_state: Entity<TextBoxState>,
        rtl_tb: Entity<TextBoxState>,
    }

    impl Render for AsbHarness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .w(px(400.0))
                .h(px(360.0))
                .p(px(16.0))
                .flex()
                .flex_col()
                .gap(px(12.0))
                .child(
                    AutoSuggestBox::new("qa-asb", &self.ltr_state)
                        .accessibility_label("Search WinUI Controls")
                        .suggestions([
                            AutoSuggestItem::new("btn", "Button"),
                            AutoSuggestItem::new("chk", "CheckBox"),
                        ]),
                )
                .child(
                    ThemeScope::new(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .child(
                                AutoSuggestBox::new("qa-asb-rtl", &self.rtl_state)
                                    .placeholder("RTL placeholder"),
                            )
                            .child(
                                TextBox::new("qa-tb-rtl", &self.rtl_tb).placeholder("RTL textbox"),
                            ),
                    )
                    .theme(WinUiTheme::light().direction(Direction::Rtl)),
                )
        }
    }

    let mut ltr_ref = None;
    let mut rtl_ref = None;
    let mut tb_ref = None;
    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(Default::default(), cx, |window, cx| {
                let ltr_state = cx.new(|cx| TextBoxState::new(window, cx));
                let rtl_state = cx.new(|cx| TextBoxState::new(window, cx));
                let rtl_tb = cx.new(|cx| TextBoxState::new(window, cx));
                ltr_ref = Some(ltr_state.clone());
                rtl_ref = Some(rtl_state.clone());
                tb_ref = Some(rtl_tb.clone());
                cx.new(|_| AsbHarness {
                    ltr_state,
                    rtl_state,
                    rtl_tb,
                })
            })
        })
        .unwrap();

    let ltr_state = ltr_ref.unwrap();
    let rtl_state = rtl_ref.unwrap();
    let rtl_tb = tb_ref.unwrap();

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);

        // Deduplicated submit button label: no "Search Search WinUI Controls".
        assert_eq!(
            window.find(child_id("qa-asb", "query")).label(),
            Some("Search WinUI Controls")
        );
        // Collapsed state exposed on ComboBox frame.
        assert_eq!(window.find("qa-asb").role(), Some(Role::ComboBox));
        assert_eq!(window.find("qa-asb").expanded(), Some(false));

        // RTL inputs set TextAlign::Right on their single-line editor state.
        assert_eq!(
            rtl_state.read(cx).presentation().text_align(),
            TextAlign::Right
        );
        assert_eq!(
            rtl_tb.read(cx).presentation().text_align(),
            TextAlign::Right
        );
        assert_eq!(
            ltr_state.read(cx).presentation().text_align(),
            TextAlign::Left
        );

        // Focusing & setting text opens popup, updates aria_expanded=true, and renders Role::ListBox.
        ltr_state.update(cx, |s, cx| {
            s.focus(window, cx);
            s.set_value("B", window, cx);
        });
        window.render_frame(cx);
        assert_eq!(window.find("qa-asb").expanded(), Some(true));
        let listbox = window.find("winui-autosuggest-listbox");
        assert_eq!(listbox.role(), Some(Role::ListBox));
        assert!(window.try_find("suggest-item-btn").is_some());

        // Clicking Clear button clears text AND closes the suggestions popup.
        window.click(child_id("qa-asb", "clear"), cx);
        window.render_frame(cx);
        assert_eq!(ltr_state.read(cx).value().as_ref(), "");
        assert_eq!(window.find("qa-asb").expanded(), Some(false));
        assert!(window.try_find("winui-autosuggest-listbox").is_none());
    })
    .unwrap();
}

#[gpui::test]
fn password_box_name_and_number_box_focus_semantics(cx: &mut TestAppContext) {
    init_test_env(cx);

    struct InputA11yHarness {
        pw_default: Entity<TextBoxState>,
        pw_empty_label: Entity<TextBoxState>,
        pw_explicit: Entity<TextBoxState>,
        nb_state: Entity<TextBoxState>,
    }

    impl Render for InputA11yHarness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .w(px(360.0))
                .p(px(16.0))
                .flex()
                .flex_col()
                .gap(px(12.0))
                .child(
                    PasswordBox::new("qa-pw-default", &self.pw_default)
                        .reveal_mode(PasswordRevealMode::Peek),
                )
                .child(
                    PasswordBox::new("qa-pw-header", &self.pw_empty_label)
                        .accessibility_label("   ")
                        .header("Vault Passphrase"),
                )
                .child(
                    PasswordBox::new("qa-pw-explicit", &self.pw_explicit)
                        .header("Account Password")
                        .accessibility_label("Account Password Box")
                        .accessibility_id("gallery.text-inputs.password-peek"),
                )
                .child(
                    NumberBox::new("qa-nb", &self.nb_state)
                        .header("Quantity")
                        .accessibility_label("Quantity Spin"),
                )
        }
    }

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(Default::default(), cx, |window, cx| {
                let pw_default = cx.new(|cx| {
                    TextBoxState::new(window, cx)
                        .masked(true)
                        .default_value("secret")
                });
                let pw_empty_label = cx.new(|cx| TextBoxState::new(window, cx).masked(true));
                let pw_explicit = cx.new(|cx| {
                    TextBoxState::new(window, cx)
                        .masked(true)
                        .default_value("hunter2")
                });
                let nb_state = cx.new(|cx| TextBoxState::new(window, cx).default_value("12"));
                cx.new(|_| InputA11yHarness {
                    pw_default,
                    pw_empty_label,
                    pw_explicit,
                    nb_state,
                })
            })
        })
        .unwrap();

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);

        let pw_def = window.find("qa-pw-default");
        assert_eq!(pw_def.role(), Some(Role::PasswordInput));
        assert_eq!(pw_def.label(), Some("Password"));
        assert_eq!(pw_def.value(), None);

        let pw_hdr = window.find("qa-pw-header");
        assert_eq!(pw_hdr.role(), Some(Role::PasswordInput));
        assert_eq!(pw_hdr.label(), Some("Vault Passphrase"));
        assert_eq!(pw_hdr.value(), None);

        let pw_exp = window.find("qa-pw-explicit");
        assert_eq!(pw_exp.role(), Some(Role::PasswordInput));
        assert_eq!(pw_exp.label(), Some("Account Password Box"));
        assert_eq!(pw_exp.value(), None);

        let nb = window.find("qa-nb");
        assert_eq!(nb.role(), Some(Role::SpinButton));
        assert_eq!(nb.label(), Some("Quantity Spin"));
    })
    .unwrap();
}

#[gpui::test]
fn navigation_view_compact_search_button_expands_and_focuses_search(cx: &mut TestAppContext) {
    init_test_env(cx);

    struct NavSearchHarness {
        search_state: Entity<TextBoxState>,
        pane_open_events: Rc<RefCell<Vec<bool>>>,
    }

    impl Render for NavSearchHarness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let events = self.pane_open_events.clone();
            div().w(px(800.0)).h(px(480.0)).child(
                NavigationView::new("qa-nav")
                    .pane_display_mode(NavigationViewPaneDisplayMode::LeftCompact)
                    .accessibility_id("qa.nav")
                    .search_box(
                        AutoSuggestBox::new("qa-nav-search", &self.search_state)
                            .placeholder("Search"),
                    )
                    .items([NavigationViewEntry::Item(
                        NavigationViewItem::new("home", "Home").icon(IconName::Home),
                    )])
                    .on_pane_open_change(move |open, _, _| events.borrow_mut().push(open))
                    .content(div().child("Body")),
            )
        }
    }

    let events = Rc::new(RefCell::new(Vec::new()));
    let mut search_ref = None;
    let events_for_view = events.clone();
    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(Default::default(), cx, |window, cx| {
                let search_state = cx.new(|cx| TextBoxState::new(window, cx));
                search_ref = Some(search_state.clone());
                cx.new(|_| NavSearchHarness {
                    search_state,
                    pane_open_events: events_for_view,
                })
            })
        })
        .unwrap();
    let search_state = search_ref.unwrap();

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);

        // In collapsed LeftCompact mode, compact magnifying-glass search button is visible and
        // the full AutoSuggestBox is hidden.
        let compact_btn_id: ElementId = (ElementId::from("qa-nav"), "search-button").into();
        let search_btn = window.find(compact_btn_id.clone());
        assert_eq!(search_btn.role(), Some(Role::Button));
        assert_eq!(search_btn.label(), Some("Search"));
        assert!(window.try_find("qa-nav-search").is_none());

        // Clicking the compact search button expands the pane and focuses the search input.
        window.click(compact_btn_id, cx);
        window.render_frame(cx);
        window.render_frame(cx);
        assert_eq!(*events.borrow(), vec![true]);
        assert!(window.try_find("qa-nav-search").is_some());
        assert!(
            search_state.read(cx).focus_handle(cx).is_focused(window),
            "Clicking compact NavigationView search button must focus the expanded search box"
        );
    })
    .unwrap();
}

#[gpui::test]
fn scroll_view_clips_zoomed_children_and_splitter_annotated_bar_uia(cx: &mut TestAppContext) {
    init_test_env(cx);
    let jumped_offset = Rc::new(Cell::new(-1.0_f32));

    struct Stage2Harness {
        scroll_handle: ScrollHandle,
        splitter_val: f32,
        splitter_focus: FocusHandle,
        jumped_offset: Rc<Cell<f32>>,
    }

    impl Render for Stage2Harness {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let view = cx.entity().clone();
            let jumped = self.jumped_offset.clone();
            div()
                .w(px(640.0))
                .h(px(460.0))
                .p(px(12.0))
                .flex()
                .flex_col()
                .gap(px(16.0))
                .child(
                    // ScrollView inside a fixed-height container (just like ScrollingStory).
                    div().w(px(300.0)).h(px(140.0)).child(
                        ScrollView::new("qa-sv")
                            .content_orientation(ScrollingContentOrientation::Vertical)
                            .zoom_mode(ZoomMode::Enabled)
                            .zoom_factor(1.5)
                            .content_builder(|zoom, _, _| {
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(8.0 * zoom))
                                    .children((1..=6).map(|n| {
                                        div()
                                            .id(SharedString::from(format!("qa-sv-card-{n}")))
                                            .test_support()
                                            .w(px(260.0 * zoom))
                                            .h(px(60.0 * zoom))
                                            .child(format!("Card #{n}"))
                                    }))
                                    .into_any_element()
                            }),
                    ),
                )
                .child(
                    div()
                        .id("qa-sv-sibling-caption")
                        .test_support()
                        .h(px(24.0))
                        .child("Sibling caption below ScrollView"),
                )
                .child(
                    div().w(px(300.0)).h(px(60.0)).flex().flex_row().child(
                        GridSplitter::new("qa-splitter")
                            .orientation(Orientation::Vertical)
                            .value(self.splitter_val)
                            .min(100.0)
                            .max(300.0)
                            .track_focus(&self.splitter_focus)
                            .accessibility_label("Pane Splitter")
                            .accessibility_id("qa.splitter")
                            .on_value_change(move |next, _, cx| {
                                view.update(cx, |this, cx| {
                                    this.splitter_val = next;
                                    cx.notify();
                                });
                            }),
                    ),
                )
                .child(
                    div().h(px(140.0)).child(
                        AnnotatedScrollBar::new("qa-annotated")
                            .scroll_handle(&self.scroll_handle)
                            .scrollable_height(600.0)
                            .accessibility_label("Sections")
                            .accessibility_id("qa.annotated")
                            .labels([
                                AnnotatedScrollBarLabel::new("A", 0.0),
                                AnnotatedScrollBarLabel::new("M", 300.0),
                                AnnotatedScrollBarLabel::new("Z", 600.0),
                            ])
                            .on_scroll_requested(move |off, _, _| jumped.set(off)),
                    ),
                )
        }
    }

    let jumped_for_view = jumped_offset.clone();
    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(Default::default(), cx, |_, cx| {
                cx.new(|cx| Stage2Harness {
                    scroll_handle: ScrollHandle::new(),
                    splitter_val: 180.0,
                    splitter_focus: cx.focus_handle(),
                    jumped_offset: jumped_for_view,
                })
            })
        })
        .unwrap();

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);

        // 1. ScrollView viewport respects parent 140px height and never overlaps sibling caption.
        let sv_bounds = window.find("qa-sv").bounds();
        let sibling_bounds = window.find("qa-sv-sibling-caption").bounds();
        assert!(
            f32::from(sv_bounds.size.height) <= 141.0,
            "ScrollView viewport must stay constrained to parent height (got {:?})",
            sv_bounds.size.height
        );
        assert!(
            sv_bounds.bottom() <= sibling_bounds.top() + px(1.0),
            "ScrollView viewport ({sv_bounds:?}) must not overlap sibling caption ({sibling_bounds:?})"
        );

        // 2. GridSplitter exposes interactive Role::Slider in UIA.
        let splitter = window.find("qa-splitter");
        assert_eq!(splitter.role(), Some(Role::Slider));
        assert_eq!(splitter.label(), Some("Pane Splitter"));

        // 3. AnnotatedScrollBar section jump button is a focusable Role::Button that triggers on_scroll_requested.
        let label_m_id: ElementId = (ElementId::from("qa-annotated"), "label-1".to_string()).into();
        let label_m = window.find(label_m_id.clone());
        assert_eq!(label_m.role(), Some(Role::Button));
        assert_eq!(label_m.label(), Some("M"));
        window.click(label_m_id, cx);
        window.render_frame(cx);
        assert!(
            (jumped_offset.get() - 300.0).abs() <= 0.5,
            "Clicking AnnotatedScrollBar section M must jump to offset 300.0 (got {})",
            jumped_offset.get()
        );
    })
    .unwrap();
}

#[gpui::test]
fn button_without_on_click_stays_enabled_and_focusable_and_slider_exposes_formatted_value(
    cx: &mut TestAppContext,
) {
    init_test_env(cx);

    struct Stage3Harness {
        slider_state: Entity<gpui_winui_components::selection::SliderState>,
    }

    impl Render for Stage3Harness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .w(px(360.0))
                .p(px(16.0))
                .flex()
                .flex_col()
                .gap(px(12.0))
                .child(Button::new("qa-noop-btn").label("Passive Button"))
                .child(
                    gpui_winui_components::selection::Slider::new(
                        "qa-pct-slider",
                        &self.slider_state,
                    )
                    .accessibility_label("Text Scale")
                    .value_formatter(|v| {
                        SharedString::from(format!("{}%", (v * 100.0).round() as i64))
                    }),
                )
        }
    }

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(Default::default(), cx, |_, cx| {
                let slider_state = cx.new(|_| {
                    gpui_winui_components::selection::SliderState::new()
                        .min(1.0)
                        .max(2.0)
                        .step(0.05)
                        .default_value(1.25)
                });
                cx.new(|_| Stage3Harness { slider_state })
            })
        })
        .unwrap();

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);

        let btn = window.find("qa-noop-btn");
        assert_eq!(btn.role(), Some(Role::Button));
        assert_ne!(btn.disabled(), Some(true));
        window.click("qa-noop-btn", cx);
        window.render_frame(cx);

        let slider = window.find("qa-pct-slider");
        assert_eq!(slider.role(), Some(Role::Slider));
        assert_eq!(slider.label(), Some("Text Scale"));
        assert_eq!(slider.value(), Some("125%"));
    })
    .unwrap();
}
