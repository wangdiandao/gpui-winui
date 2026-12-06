#![cfg(feature = "test-support")]

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

use gpui::{
    AppContext as _, Context, Corners, ElementId, Entity, Hsla, InputEvent as _,
    InteractiveElement as _, IntoElement, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement as _, Pixels, Point,
    Quad, Render, Rgba, SharedString, Styled, TestAppContext, Window, div, point, px,
};
use gpui_winui_components::{
    display::Icon,
    inputs::{
        AutoSuggestBox, AutoSuggestItem, NumberBox, PasswordBox, PasswordRevealMode,
        SpinButtonPlacementMode, TextBox, TextBoxState,
    },
};
use gpui_winui_foundation::{
    ColorRole, CornerRadiusRole, Density, Direction, MaterialSurface, ThemeScope, WinUiRoot,
    WinUiStrings, WinUiTheme, resolve_color_role,
    test::{TestSupportExt as _, TestWindowExt as _, painted_quads},
};
use gpui_winui_icons::IconName;

fn child_id(parent: &'static str, child: &'static str) -> ElementId {
    (ElementId::from(parent), child).into()
}

fn dispatch_mouse_down(window: &mut Window, pos: Point<Pixels>, cx: &mut gpui::App) {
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
}

fn dispatch_mouse_up(window: &mut Window, pos: Point<Pixels>, cx: &mut gpui::App) {
    window.dispatch_event(
        MouseUpEvent {
            button: MouseButton::Left,
            position: pos,
            modifiers: Modifiers::default(),
            click_count: 1,
        }
        .to_platform_input(),
        cx,
    );
    window.render_frame(cx);
}

fn dispatch_mouse_move(
    window: &mut Window,
    pos: Point<Pixels>,
    pressed: Option<MouseButton>,
    cx: &mut gpui::App,
) {
    window.dispatch_event(
        MouseMoveEvent {
            position: pos,
            pressed_button: pressed,
            modifiers: Modifiers::default(),
        }
        .to_platform_input(),
        cx,
    );
    window.render_frame(cx);
}

fn dispatch_key_down(
    window: &mut Window,
    key: &'static str,
    modifiers: Modifiers,
    cx: &mut gpui::App,
) {
    let mut keystroke = Keystroke::parse(key).expect("valid keystroke");
    keystroke.modifiers = modifiers;
    window.dispatch_event(
        KeyDownEvent {
            keystroke,
            is_held: false,
            prefer_character_input: false,
        }
        .to_platform_input(),
        cx,
    );
    window.render_frame(cx);
}

fn dispatch_key_up(
    window: &mut Window,
    key: &'static str,
    modifiers: Modifiers,
    cx: &mut gpui::App,
) {
    let mut keystroke = Keystroke::parse(key).expect("valid keystroke");
    keystroke.modifiers = modifiers;
    window.dispatch_event(KeyUpEvent { keystroke }.to_platform_input(), cx);
    window.render_frame(cx);
}

fn unscale(sp: gpui::ScaledPixels, scale: f32) -> f32 {
    sp.0 / scale
}

fn hsla_close(a: Hsla, b: Hsla, tol: f32) -> bool {
    let ra: Rgba = a.into();
    let rb: Rgba = b.into();
    (ra.r - rb.r).abs() <= tol
        && (ra.g - rb.g).abs() <= tol
        && (ra.b - rb.b).abs() <= tol
        && (ra.a - rb.a).abs() <= tol
}

/// Finds the bottom focus accent underline quad painted on `control_bounds`
/// (bottom-only rounded border aligned with the control bounds, bottom width in `(1.0, 2.2]` epx).
fn find_focus_underline_quad(
    window: &Window,
    control_bounds: gpui::Bounds<Pixels>,
) -> Option<Quad> {
    let scale = window.scale_factor();
    let bottom = f32::from(control_bounds.bottom());
    let min_width = f32::from(control_bounds.size.width) * 0.7;
    painted_quads(window).into_iter().find(|q| {
        let bw = unscale(q.border_widths.bottom, scale);
        let tw = unscale(q.border_widths.top, scale);
        let lw = unscale(q.border_widths.left, scale);
        let rw = unscale(q.border_widths.right, scale);
        let w = unscale(q.bounds.size.width, scale);
        let q_bottom = unscale(q.bounds.bottom(), scale);
        q.border_color.a > 0.05
            && w >= min_width
            && tw <= 0.01
            && lw <= 0.01
            && rw <= 0.01
            && bw > 1.001
            && bw <= 2.2
            && (q_bottom - bottom).abs() <= 1.0
    })
}

#[gpui::test]
fn passwordbox_peek_press_and_hold_leave_blur_and_keyboard(cx: &mut TestAppContext) {
    cx.update(|cx| {
        WinUiRoot::init(WinUiTheme::light().reduced_motion(true), cx);
    });

    struct PeekHarness {
        peek: Entity<TextBoxState>,
        other: Entity<TextBoxState>,
        hidden: Entity<TextBoxState>,
        visible: Entity<TextBoxState>,
        events: Rc<RefCell<Vec<bool>>>,
    }

    impl Render for PeekHarness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let events = self.events.clone();
            div()
                .w(px(360.0))
                .p(px(16.0))
                .flex()
                .flex_col()
                .gap(px(12.0))
                .child(
                    PasswordBox::new("pw-peek", &self.peek)
                        .header("Secret")
                        .reveal_mode(PasswordRevealMode::Peek)
                        .on_reveal_change(move |revealed, _, _| {
                            events.borrow_mut().push(revealed);
                        }),
                )
                .child(TextBox::new("other-input", &self.other).header("Other"))
                .child(
                    PasswordBox::new("pw-hidden", &self.hidden)
                        .reveal_mode(PasswordRevealMode::Hidden),
                )
                .child(
                    PasswordBox::new("pw-visible", &self.visible)
                        .reveal_mode(PasswordRevealMode::Visible),
                )
        }
    }

    let events = Rc::new(RefCell::new(Vec::new()));
    let mut peek_ref = None;
    let mut other_ref = None;
    let mut hidden_ref = None;
    let mut visible_ref = None;

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(Default::default(), cx, |window, cx| {
                let peek = cx.new(|cx| {
                    TextBoxState::new(window, cx)
                        .masked(true)
                        .default_value("TopSecret42")
                });
                let other = cx.new(|cx| TextBoxState::new(window, cx));
                let hidden = cx.new(|cx| {
                    TextBoxState::new(window, cx)
                        .masked(true)
                        .default_value("0000")
                });
                let visible = cx.new(|cx| {
                    TextBoxState::new(window, cx)
                        .masked(false)
                        .default_value("OPEN")
                });
                peek_ref = Some(peek.clone());
                other_ref = Some(other.clone());
                hidden_ref = Some(hidden.clone());
                visible_ref = Some(visible.clone());
                cx.new(|_| PeekHarness {
                    peek,
                    other,
                    hidden,
                    visible,
                    events: events.clone(),
                })
            })
        })
        .unwrap();

    let peek = peek_ref.unwrap();
    let other = other_ref.unwrap();
    let hidden = hidden_ref.unwrap();
    let visible = visible_ref.unwrap();

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);

        // Hidden / Visible modes remain accurate and hide the reveal button.
        assert!(hidden.read(cx).presentation().is_masked());
        assert!(!visible.read(cx).presentation().is_masked());
        assert!(window.try_find(child_id("pw-hidden", "reveal")).is_none());
        assert!(window.try_find(child_id("pw-visible", "reveal")).is_none());

        // 1. Plain click (down + up) must NOT leave password revealed (press-and-hold, not toggle).
        window.click(child_id("pw-peek", "reveal"), cx);
        assert!(
            peek.read(cx).presentation().is_masked(),
            "click release must immediately re-mask PasswordRevealMode::Peek"
        );
        assert_eq!(*events.borrow(), vec![true, false]);
        events.borrow_mut().clear();

        // 2. Pointer-down reveals while held; UIA value remains None; pointer-up re-masks.
        let reveal_bounds = window.find(child_id("pw-peek", "reveal")).bounds();
        let center = reveal_bounds.center();
        dispatch_mouse_move(window, center, None, cx);
        dispatch_mouse_down(window, center, cx);
        assert!(!peek.read(cx).presentation().is_masked());
        assert_eq!(window.find("pw-peek").value(), None);
        assert_eq!(
            window.find(child_id("pw-peek", "reveal")).checked(),
            Some(true)
        );
        assert_eq!(*events.borrow(), vec![true]);

        dispatch_mouse_up(window, center, cx);
        assert!(peek.read(cx).presentation().is_masked());
        assert_eq!(
            window.find(child_id("pw-peek", "reveal")).checked(),
            Some(false)
        );
        assert_eq!(*events.borrow(), vec![true, false]);
        events.borrow_mut().clear();

        // 3. Mouse-leave while pointer held immediately hides password.
        dispatch_mouse_move(window, center, None, cx);
        dispatch_mouse_down(window, center, cx);
        assert!(!peek.read(cx).presentation().is_masked());
        let outside = point(px(2.0), px(2.0));
        dispatch_mouse_move(window, outside, Some(MouseButton::Left), cx);
        assert!(
            peek.read(cx).presentation().is_masked(),
            "pointer leave while held must immediately re-mask"
        );
        dispatch_mouse_up(window, outside, cx);
        assert_eq!(*events.borrow(), vec![true, false]);
        events.borrow_mut().clear();

        // 4. Blur while held immediately hides password.
        dispatch_mouse_move(window, center, None, cx);
        dispatch_mouse_down(window, center, cx);
        assert!(!peek.read(cx).presentation().is_masked());
        other.update(cx, |s, cx| s.focus(window, cx));
        window.render_frame(cx);
        assert!(
            peek.read(cx).presentation().is_masked(),
            "blur must immediately re-mask"
        );
        dispatch_mouse_up(window, center, cx);
        assert_eq!(*events.borrow(), vec![true, false]);
        events.borrow_mut().clear();

        // 5. Alt+F8 key-hold while focused reveals on key-down and hides on key-up.
        peek.update(cx, |s, cx| s.focus(window, cx));
        window.render_frame(cx);
        dispatch_key_down(window, "f8", Modifiers::alt(), cx);
        assert!(
            !peek.read(cx).presentation().is_masked(),
            "Alt+F8 key-down should reveal in Peek mode"
        );
        dispatch_key_up(window, "f8", Modifiers::alt(), cx);
        assert!(
            peek.read(cx).presentation().is_masked(),
            "Alt+F8 key-up should immediately re-mask"
        );
        assert_eq!(*events.borrow(), vec![true, false]);
        events.borrow_mut().clear();

        // 6. Keyboard Space key-hold on focused reveal button reveals on key-down and hides on key-up.
        window.press("tab", cx);
        dispatch_key_down(window, "space", Modifiers::default(), cx);
        assert!(
            !peek.read(cx).presentation().is_masked(),
            "Space key-down on focused reveal button should reveal in Peek mode"
        );
        dispatch_key_up(window, "space", Modifiers::default(), cx);
        assert!(
            peek.read(cx).presentation().is_masked(),
            "Space key-up on focused reveal button should immediately re-mask"
        );
        assert_eq!(*events.borrow(), vec![true, false]);
    })
    .unwrap();
}

#[gpui::test]
fn focus_underline_animates_and_respects_reduced_motion(cx: &mut TestAppContext) {
    cx.update(|cx| {
        WinUiRoot::init(WinUiTheme::light().reduced_motion(false), cx);
    });

    struct FocusHarness {
        animated: Entity<TextBoxState>,
        reduced: Entity<TextBoxState>,
        errored: Entity<TextBoxState>,
    }

    impl Render for FocusHarness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .w(px(360.0))
                .p(px(16.0))
                .flex()
                .flex_col()
                .gap(px(12.0))
                .child(TextBox::new("tb-anim", &self.animated).header("Animated"))
                .child(
                    ThemeScope::new(TextBox::new("tb-reduced", &self.reduced).header("Reduced"))
                        .theme(WinUiTheme::light().reduced_motion(true)),
                )
                .child(
                    TextBox::new("tb-error", &self.errored)
                        .header("Errored")
                        .error("Invalid input"),
                )
        }
    }

    let mut anim_ref = None;
    let mut reduced_ref = None;
    let mut errored_ref = None;

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(Default::default(), cx, |window, cx| {
                let animated = cx.new(|cx| TextBoxState::new(window, cx));
                let reduced = cx.new(|cx| TextBoxState::new(window, cx));
                let errored = cx.new(|cx| TextBoxState::new(window, cx));
                anim_ref = Some(animated.clone());
                reduced_ref = Some(reduced.clone());
                errored_ref = Some(errored.clone());
                cx.new(|_| FocusHarness {
                    animated,
                    reduced,
                    errored,
                })
            })
        })
        .unwrap();

    let animated = anim_ref.unwrap();
    let reduced = reduced_ref.unwrap();
    let errored = errored_ref.unwrap();
    let theme_light = WinUiTheme::light();
    let accent = resolve_color_role(ColorRole::AccentFillDefault, &theme_light);
    let critical = resolve_color_role(ColorRole::SystemFillCritical, &theme_light);
    let expected_control_radius = MaterialSurface::corner_radius_pixels(CornerRadiusRole::Control);

    // Initial unfocused frame: no 2 epx accent focus bar on `tb-anim`.
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        let anim_bounds = window.find("tb-anim").bounds();
        assert!(
            find_focus_underline_quad(window, anim_bounds).is_none(),
            "unfocused TextBox should paint 1 epx resting border, not thick focus underline"
        );
        // Verify theme CornerRadiusRole::Control (4 epx) is applied to input shell quad.
        let scale = window.scale_factor();
        let expected_bounds = anim_bounds.scale(scale);
        let expected_radii = Corners::all(expected_control_radius.scale(scale));
        let shell_quad = painted_quads(window)
            .into_iter()
            .find(|q| q.bounds == expected_bounds && q.corner_radii == expected_radii);
        assert!(
            shell_quad.is_some(),
            "TextBox shell quad must resolve corner radius from CornerRadiusRole::Control"
        );

        // Focus `tb-anim`: starts 167ms tween.
        animated.update(cx, |s, cx| s.focus(window, cx));
        window.render_frame(cx);
    })
    .unwrap();

    // Advance 40ms (< 167ms): underline should be mid-transition (1.0 < height < 2.0, blended color).
    cx.executor().advance_clock(Duration::from_millis(40));
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        let scale = window.scale_factor();
        let anim_bounds = window.find("tb-anim").bounds();
        let bar = find_focus_underline_quad(window, anim_bounds)
            .expect("animated focus underline quad should be visible mid-tween");
        let h = unscale(bar.border_widths.bottom, scale);
        assert!(
            h > 1.05 && h < 1.98,
            "expected intermediate underline thickness at 40ms/167ms, got {h}"
        );
        let bg = bar.border_color;
        assert!(
            !hsla_close(bg, accent, 0.01),
            "expected blended focus underline color mid-transition"
        );
    })
    .unwrap();

    // Advance past 167ms: underline settles at 2.0 epx and AccentFillDefault.
    cx.executor().advance_clock(Duration::from_millis(180));
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        let scale = window.scale_factor();
        let anim_bounds = window.find("tb-anim").bounds();
        let bar = find_focus_underline_quad(window, anim_bounds)
            .expect("settled focus underline quad should be present");
        assert!(
            (unscale(bar.border_widths.bottom, scale) - 2.0).abs() <= 0.05,
            "settled focus underline should be 2 epx"
        );
        let bg = bar.border_color;
        assert!(
            hsla_close(bg, accent, 0.02),
            "settled focus underline should match AccentFillDefault"
        );

        // Focus `tb-reduced` (reduced_motion = true): settles to 2 epx Accent on the VERY SAME frame (0ms).
        // Meanwhile `tb-anim` starts its 83ms blur-out transition.
        reduced.update(cx, |s, cx| s.focus(window, cx));
        window.render_frame(cx);
        let reduced_bounds = window.find("tb-reduced").bounds();
        let reduced_bar = find_focus_underline_quad(window, reduced_bounds)
            .expect("reduced_motion TextBox must settle to 2 epx focus bar immediately");
        assert!((unscale(reduced_bar.border_widths.bottom, scale) - 2.0).abs() <= 0.05);
        assert!(hsla_close(reduced_bar.border_color, accent, 0.02));
    })
    .unwrap();

    // Advance 68ms (< 83ms blur duration): `tb-anim` still transitioning down; after 100ms, fully resting.
    // Note: SlowOutFastIn is an accelerating curve (starts slow, finishes fast), so mid-drop is near ~70ms.
    cx.executor().advance_clock(Duration::from_millis(68));
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        let scale = window.scale_factor();
        let anim_bounds = window.find("tb-anim").bounds();
        let bar = find_focus_underline_quad(window, anim_bounds)
            .expect("blurring focus underline should still animate at 68ms/83ms");
        let h = unscale(bar.border_widths.bottom, scale);
        assert!(h > 1.01 && h < 1.99, "expected mid-blur height, got {h}");
    })
    .unwrap();

    cx.executor().advance_clock(Duration::from_millis(30));
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        let anim_bounds = window.find("tb-anim").bounds();
        assert!(
            find_focus_underline_quad(window, anim_bounds).is_none(),
            "blurred TextBox should settle back to 1 epx resting border after 83ms"
        );

        // Error TextBox paints SystemFillCritical bottom bar even unfocused (1.5 epx -> 2.0 epx on focus).
        let err_bounds = window.find("tb-error").bounds();
        let err_bar = find_focus_underline_quad(window, err_bounds)
            .expect("error TextBox should paint critical underline");
        assert!(hsla_close(err_bar.border_color, critical, 0.02));
        errored.update(cx, |s, cx| s.focus(window, cx));
        window.render_frame(cx);
    })
    .unwrap();
}

#[gpui::test]
fn winui_strings_localization_across_all_input_controls(cx: &mut TestAppContext) {
    cx.update(|cx| {
        WinUiRoot::init(WinUiTheme::light().reduced_motion(true), cx);
    });

    struct StringsHarness {
        tb: Entity<TextBoxState>,
        pw: Entity<TextBoxState>,
        asb: Entity<TextBoxState>,
        nb: Entity<TextBoxState>,
    }

    impl Render for StringsHarness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let localized = WinUiStrings::default()
                .clear("清空")
                .password("密码")
                .reveal_password("按住显示密码")
                .hide_password("隐藏密码")
                .search("搜索")
                .no_results("无匹配结果")
                .increment("增加")
                .decrement("减少");

            ThemeScope::new(
                div()
                    .w(px(360.0))
                    .p(px(16.0))
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .child(TextBox::new("loc-tb", &self.tb))
                    .child(PasswordBox::new("loc-pw", &self.pw))
                    .child(
                        AutoSuggestBox::new("loc-asb", &self.asb)
                            .suggestions(Vec::<AutoSuggestItem>::new())
                            .show_no_results(true),
                    )
                    .child(
                        NumberBox::new("loc-nb", &self.nb)
                            .spin_button_placement(SpinButtonPlacementMode::Inline),
                    ),
            )
            .strings(localized)
        }
    }

    let mut tb_ref = None;
    let mut pw_ref = None;
    let mut asb_ref = None;
    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(Default::default(), cx, |window, cx| {
                let tb = cx.new(|cx| TextBoxState::new(window, cx).default_value("abc"));
                let pw = cx.new(|cx| {
                    TextBoxState::new(window, cx)
                        .masked(true)
                        .default_value("secret")
                });
                let asb = cx.new(|cx| TextBoxState::new(window, cx));
                let nb = cx.new(|cx| TextBoxState::new(window, cx).default_value("5"));
                tb_ref = Some(tb.clone());
                pw_ref = Some(pw.clone());
                asb_ref = Some(asb.clone());
                cx.new(|_| StringsHarness { tb, pw, asb, nb })
            })
        })
        .unwrap();

    let tb = tb_ref.unwrap();
    let pw = pw_ref.unwrap();
    let asb = asb_ref.unwrap();

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);

        // PasswordBox default label & reveal button use localized WinUiStrings.
        assert_eq!(window.find("loc-pw").label(), Some("密码"));
        let reveal_snap = window.find(child_id("loc-pw", "reveal"));
        assert_eq!(reveal_snap.label(), Some("按住显示密码"));

        // Hold reveal button -> label switches to localized `hide_password`.
        let reveal_pos = reveal_snap.bounds().center();
        dispatch_mouse_down(window, reveal_pos, cx);
        assert_eq!(
            window.find(child_id("loc-pw", "reveal")).label(),
            Some("隐藏密码")
        );
        dispatch_mouse_up(window, reveal_pos, cx);
        assert!(pw.read(cx).presentation().is_masked());

        // TextBox clear button uses localized `clear`.
        tb.update(cx, |s, cx| s.focus(window, cx));
        window.render_frame(cx);
        assert_eq!(
            window.find(child_id("loc-tb", "clear")).label(),
            Some("清空")
        );

        // AutoSuggestBox uses localized `search`, `clear`, and `no_results`.
        assert_eq!(window.find("loc-asb").label(), Some("搜索"));
        assert_eq!(
            window.find(child_id("loc-asb", "query")).label(),
            Some("搜索")
        );
        asb.update(cx, |s, cx| {
            s.set_value("zzz", window, cx);
            s.focus(window, cx);
        });
        window.render_frame(cx);
        assert_eq!(
            window.find(child_id("loc-asb", "clear")).label(),
            Some("清空")
        );
        assert_eq!(
            window.find("winui-autosuggest-no-results").label(),
            Some("无匹配结果"),
            "AutoSuggestBox empty flyout must expose localized WinUiStrings::no_results"
        );

        // NumberBox spin buttons use localized `increment` and `decrement`.
        assert_eq!(window.find(child_id("loc-nb", "inc")).label(), Some("增加"));
        assert_eq!(window.find(child_id("loc-nb", "dec")).label(), Some("减少"));
    })
    .unwrap();
}

#[gpui::test]
fn autosuggestbox_flyout_acrylic_and_popup_theme_transition(cx: &mut TestAppContext) {
    cx.update(|cx| {
        WinUiRoot::init(WinUiTheme::light().reduced_motion(false), cx);
    });

    struct SuggestTransitionHarness {
        state: Entity<TextBoxState>,
        chosen: Rc<RefCell<Option<SharedString>>>,
    }

    impl Render for SuggestTransitionHarness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let chosen = self.chosen.clone();
            div().w(px(360.0)).p(px(24.0)).child(
                AutoSuggestBox::new("asb-fx", &self.state)
                    .header("Search")
                    .suggestions([
                        AutoSuggestItem::new("one", "One"),
                        AutoSuggestItem::new("two", "Two"),
                        AutoSuggestItem::new("three", "Three"),
                    ])
                    .update_text_on_select(false)
                    .max_suggestion_list_height(px(120.0))
                    .on_suggestion_chosen(move |item, _, _| {
                        *chosen.borrow_mut() = Some(item.label.clone());
                    }),
            )
        }
    }

    let chosen = Rc::new(RefCell::new(None));
    let mut state_ref = None;
    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(Default::default(), cx, |window, cx| {
                let state = cx.new(|cx| TextBoxState::new(window, cx));
                state_ref = Some(state.clone());
                cx.new(|_| SuggestTransitionHarness {
                    state,
                    chosen: chosen.clone(),
                })
            })
        })
        .unwrap();
    let state = state_ref.unwrap();

    // Open suggestion flyout: PopupThemeTransition starts with upward negative Y offset (-12 epx -> 0).
    let mut initial_flyout_y = px(0.0);
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        state.update(cx, |s, cx| {
            s.set_value("O", window, cx);
            s.focus(window, cx);
        });
        window.render_frame(cx);
        let flyout = window.find(child_id("asb-fx", "flyout"));
        initial_flyout_y = flyout.bounds().origin.y;
        assert!(
            flyout.bounds().size.height <= px(124.0),
            "max_suggestion_list_height (120 epx + 2 epx flyout border) should clamp flyout height, got {:?}",
            flyout.bounds().size.height
        );
    })
    .unwrap();

    // Advance past 167ms: flyout settles downward to its final resting position, painted with
    // InAppAcrylic fill + OverlayCornerRadius (8 epx).
    cx.executor().advance_clock(Duration::from_millis(200));
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        let flyout = window.find(child_id("asb-fx", "flyout"));
        let settled_y = flyout.bounds().origin.y;
        assert!(
            f32::from(settled_y - initial_flyout_y) > 8.0,
            "PopupThemeTransition::from_placement(Bottom) should slide flyout downward on open (start={initial_flyout_y:?}, settled={settled_y:?})"
        );

        let scale = window.scale_factor();
        let overlay_radius = MaterialSurface::corner_radius_pixels(CornerRadiusRole::Overlay);
        let light = WinUiTheme::light();
        let mat_ctx = gpui_winui_foundation::MaterialContext {
            active_window: window.is_window_active(),
            transparency_enabled: gpui_winui_foundation::system_transparency_enabled(),
            native_backdrop_supported: false,
        };
        let resolved_acrylic =
            gpui_winui_foundation::Backdrop::resolve_desktop_acrylic(&light, mat_ctx);
        let expected_fill = resolved_acrylic.fill;
        let expected_border = resolved_acrylic
            .border
            .unwrap_or_else(|| resolve_color_role(ColorRole::SurfaceStrokeFlyout, &light));
        let expected_flyout_bounds = flyout.bounds().scale(scale);
        let expected_radii = Corners::all(overlay_radius.scale(scale));
        let matching_bounds: Vec<_> = painted_quads(window)
            .into_iter()
            .filter(|q| q.bounds == expected_flyout_bounds)
            .collect();
        let has_fill_and_radius = matching_bounds.iter().any(|q| {
            q.corner_radii == expected_radii
                && q.background
                    .as_solid()
                    .is_some_and(|c| hsla_close(c, expected_fill, 0.02))
        });
        let has_border = matching_bounds
            .iter()
            .any(|q| hsla_close(q.border_color, expected_border, 0.02));
        assert!(
            has_fill_and_radius && has_border,
            "AutoSuggestBox flyout should use Desktop Acrylic fill ({expected_fill:?}), SurfaceStrokeFlyout border ({expected_border:?}), and OverlayCornerRadius ({expected_radii:?}); saw {matching_bounds:?}"
        );

        let std_row_h = f32::from(window.find("suggest-item-one").bounds().size.height);
        assert!(
            (std_row_h - 36.0).abs() <= 0.5,
            "Standard AutoSuggestBox row height should be 36 epx, got {std_row_h}"
        );

        // Selecting a suggestion with `update_text_on_select(false)` fires callback without overwriting text.
        window.click("suggest-item-one", cx);
        assert_eq!(chosen.borrow().as_deref(), Some("One"));
        assert_eq!(state.read(cx).value().as_ref(), "O");
    })
    .unwrap();
}

#[gpui::test]
fn autosuggestbox_reduced_motion_and_dark_hc_inputs(cx: &mut TestAppContext) {
    cx.update(|cx| {
        WinUiRoot::init(WinUiTheme::dark().reduced_motion(true), cx);
    });

    struct ThemeModesHarness {
        asb: Entity<TextBoxState>,
        tb_dark: Entity<TextBoxState>,
        tb_hc: Entity<TextBoxState>,
    }

    impl Render for ThemeModesHarness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .w(px(360.0))
                .p(px(16.0))
                .flex()
                .flex_col()
                .gap(px(12.0))
                .child(
                    AutoSuggestBox::new("asb-rm", &self.asb)
                        .suggestions([AutoSuggestItem::new("item1", "Alpha")]),
                )
                .child(TextBox::new("tb-dark", &self.tb_dark).header("Dark"))
                .child(
                    ThemeScope::new(TextBox::new("tb-hc", &self.tb_hc).header("High Contrast"))
                        .theme(WinUiTheme::high_contrast().reduced_motion(true)),
                )
        }
    }

    let mut asb_ref = None;
    let mut dark_ref = None;
    let mut hc_ref = None;

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(Default::default(), cx, |window, cx| {
                let asb = cx.new(|cx| TextBoxState::new(window, cx));
                let tb_dark = cx.new(|cx| TextBoxState::new(window, cx));
                let tb_hc = cx.new(|cx| TextBoxState::new(window, cx));
                asb_ref = Some(asb.clone());
                dark_ref = Some(tb_dark.clone());
                hc_ref = Some(tb_hc.clone());
                cx.new(|_| ThemeModesHarness {
                    asb,
                    tb_dark,
                    tb_hc,
                })
            })
        })
        .unwrap();

    let asb = asb_ref.unwrap();
    let tb_dark = dark_ref.unwrap();
    let tb_hc = hc_ref.unwrap();
    let dark_accent = resolve_color_role(ColorRole::AccentFillDefault, &WinUiTheme::dark());

    let mut frame0_y = px(0.0);
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        asb.update(cx, |s, cx| {
            s.set_value("A", window, cx);
            s.focus(window, cx);
        });
        window.render_frame(cx);
        frame0_y = window.find(child_id("asb-rm", "flyout")).bounds().origin.y;
    })
    .unwrap();

    // Under reduced_motion(true), PopupThemeTransition settles immediately on frame 0 (no Y shift later).
    cx.executor().advance_clock(Duration::from_millis(200));
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        let settled_y = window.find(child_id("asb-rm", "flyout")).bounds().origin.y;
        assert!(
            (f32::from(settled_y) - f32::from(frame0_y)).abs() <= 0.1,
            "reduced_motion AutoSuggestBox flyout must settle immediately on open (frame0={frame0_y:?}, later={settled_y:?})"
        );

        // Dark mode focused TextBox immediately shows Dark AccentFillDefault 2 epx bar.
        tb_dark.update(cx, |s, cx| s.focus(window, cx));
        window.render_frame(cx);
        let dark_bounds = window.find("tb-dark").bounds();
        let dark_bar = find_focus_underline_quad(window, dark_bounds)
            .expect("focused Dark TextBox should paint 2 epx Accent underline");
        assert!(hsla_close(dark_bar.border_color, dark_accent, 0.02));

        // High Contrast focused TextBox paints uniform 2 epx HC outline (no separate thick bottom bar).
        tb_hc.update(cx, |s, cx| s.focus(window, cx));
        window.render_frame(cx);
        let scale = window.scale_factor();
        let hc_bounds = window.find("tb-hc").bounds().scale(scale);
        let hc_outline = painted_quads(window).into_iter().find(|q| {
            q.bounds == hc_bounds && (unscale(q.border_widths.top, scale) - 2.0).abs() <= 0.1
        });
        assert!(
            hc_outline.is_some(),
            "focused High Contrast TextBox should paint uniform 2 epx HC outline"
        );
    })
    .unwrap();
}

#[gpui::test]
fn compact_density_and_scoped_rtl_slot_mirroring(cx: &mut TestAppContext) {
    cx.update(|cx| {
        WinUiRoot::init(WinUiTheme::light().reduced_motion(true), cx);
    });

    struct DensityRtlHarness {
        tb_std: Entity<TextBoxState>,
        tb_cmp: Entity<TextBoxState>,
        tb_rtl: Entity<TextBoxState>,
        pw_rtl: Entity<TextBoxState>,
        asb_cmp: Entity<TextBoxState>,
        asb_rtl: Entity<TextBoxState>,
        nb_inline_rtl: Entity<TextBoxState>,
        nb_compact_rtl: Entity<TextBoxState>,
        last_nb: Rc<Cell<f64>>,
    }

    impl Render for DensityRtlHarness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let last_nb = self.last_nb.clone();
            div()
                .w(px(400.0))
                .p(px(16.0))
                .flex()
                .flex_col()
                .gap(px(10.0))
                // Standard LTR TextBox
                .child(
                    TextBox::new("tb-std", &self.tb_std)
                        .leading(
                            div()
                                .id("tb-std-lead")
                                .test_support()
                                .child(Icon::new(IconName::Search).size(px(14.0))),
                        )
                        .trailing(
                            div()
                                .id("tb-std-trail")
                                .test_support()
                                .child(Icon::new(IconName::Checkmark).size(px(14.0))),
                        ),
                )
                // Compact LTR TextBox & AutoSuggestBox
                .child(
                    ThemeScope::new(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .child(TextBox::new("tb-cmp", &self.tb_cmp))
                            .child(
                                AutoSuggestBox::new("asb-cmp", &self.asb_cmp)
                                    .suggestions([AutoSuggestItem::new("c1", "Compact Row")]),
                            ),
                    )
                    .density(Density::Compact),
                )
                // Scoped RTL subtree (global stays LTR!)
                .child(
                    ThemeScope::new(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .child(
                                TextBox::new("tb-rtl", &self.tb_rtl)
                                    .leading(
                                        div()
                                            .id("tb-rtl-lead")
                                            .test_support()
                                            .child(Icon::new(IconName::Search).size(px(14.0))),
                                    )
                                    .trailing(
                                        div()
                                            .id("tb-rtl-trail")
                                            .test_support()
                                            .child(Icon::new(IconName::Checkmark).size(px(14.0))),
                                    ),
                            )
                            .child(PasswordBox::new("pw-rtl", &self.pw_rtl))
                            .child(AutoSuggestBox::new("asb-rtl", &self.asb_rtl))
                            .child(
                                NumberBox::new("nb-inline-rtl", &self.nb_inline_rtl)
                                    .spin_button_placement(SpinButtonPlacementMode::Inline)
                                    .small_change(2.0)
                                    .large_change(10.0)
                                    .min(0.0)
                                    .max(20.0)
                                    .on_value_change(move |v, _, _| last_nb.set(v)),
                            )
                            .child(
                                NumberBox::new("nb-compact-rtl", &self.nb_compact_rtl)
                                    .spin_button_placement(SpinButtonPlacementMode::Compact),
                            ),
                    )
                    .direction(Direction::Rtl)
                    .density(Density::Compact),
                )
        }
    }

    let last_nb = Rc::new(Cell::new(0.0));
    let mut tb_std_ref = None;
    let mut tb_rtl_ref = None;
    let mut asb_cmp_ref = None;
    let mut asb_rtl_ref = None;
    let mut nb_inline_ref = None;
    let mut nb_compact_ref = None;

    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(Default::default(), cx, |window, cx| {
                let tb_std = cx.new(|cx| TextBoxState::new(window, cx).default_value("LTR"));
                let tb_cmp = cx.new(|cx| TextBoxState::new(window, cx).default_value("Compact"));
                let tb_rtl = cx.new(|cx| TextBoxState::new(window, cx).default_value("RTL"));
                let pw_rtl = cx.new(|cx| {
                    TextBoxState::new(window, cx)
                        .masked(true)
                        .default_value("pass")
                });
                let asb_cmp = cx.new(|cx| TextBoxState::new(window, cx));
                let asb_rtl = cx.new(|cx| TextBoxState::new(window, cx).default_value("q"));
                let nb_inline_rtl = cx.new(|cx| TextBoxState::new(window, cx).default_value("10"));
                let nb_compact_rtl = cx.new(|cx| TextBoxState::new(window, cx).default_value("4"));
                tb_std_ref = Some(tb_std.clone());
                tb_rtl_ref = Some(tb_rtl.clone());
                asb_cmp_ref = Some(asb_cmp.clone());
                asb_rtl_ref = Some(asb_rtl.clone());
                nb_inline_ref = Some(nb_inline_rtl.clone());
                nb_compact_ref = Some(nb_compact_rtl.clone());
                cx.new(|_| DensityRtlHarness {
                    tb_std,
                    tb_cmp,
                    tb_rtl,
                    pw_rtl,
                    asb_cmp,
                    asb_rtl,
                    nb_inline_rtl,
                    nb_compact_rtl,
                    last_nb: last_nb.clone(),
                })
            })
        })
        .unwrap();

    let tb_std = tb_std_ref.unwrap();
    let tb_rtl = tb_rtl_ref.unwrap();
    let asb_cmp = asb_cmp_ref.unwrap();
    let asb_rtl = asb_rtl_ref.unwrap();
    let nb_inline_rtl = nb_inline_ref.unwrap();
    let nb_compact_rtl = nb_compact_ref.unwrap();

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);

        // 1. Compact density metrics: Compact TextBox is shorter than Standard (24 vs 32 epx).
        let std_h = f32::from(window.find("tb-std").bounds().size.height);
        let cmp_h = f32::from(window.find("tb-cmp").bounds().size.height);
        assert!(
            std_h >= 31.5 && cmp_h <= 26.0 && cmp_h < std_h,
            "Compact TextBox should use Compact density height (std={std_h}, cmp={cmp_h})"
        );

        // Compact AutoSuggestBox suggestion row uses Compact list_item_height (32 epx).
        asb_cmp.update(cx, |s, cx| {
            s.set_value("C", window, cx);
            s.focus(window, cx);
        });
        window.render_frame(cx);
        let cmp_row_h = f32::from(window.find("suggest-item-c1").bounds().size.height);
        assert!(
            (cmp_row_h - 32.0).abs() <= 0.5,
            "Compact AutoSuggestBox row height should be 32 epx, got {cmp_row_h}"
        );

        // 2. LTR vs Scoped RTL TextBox slot order (leading, clear, trailing).
        tb_std.update(cx, |s, cx| s.focus(window, cx));
        window.render_frame(cx);
        let ltr_lead_x = window.find("tb-std-lead").bounds().origin.x;
        let ltr_clear_x = window.find(child_id("tb-std", "clear")).bounds().origin.x;
        let ltr_trail_x = window.find("tb-std-trail").bounds().origin.x;
        assert!(
            ltr_lead_x < ltr_clear_x && ltr_clear_x < ltr_trail_x,
            "LTR TextBox slots must order leading < clear < trailing"
        );

        tb_rtl.update(cx, |s, cx| s.focus(window, cx));
        window.render_frame(cx);
        let rtl_lead_x = window.find("tb-rtl-lead").bounds().origin.x;
        let rtl_clear_x = window.find(child_id("tb-rtl", "clear")).bounds().origin.x;
        let rtl_trail_x = window.find("tb-rtl-trail").bounds().origin.x;
        assert!(
            rtl_trail_x < rtl_clear_x && rtl_clear_x < rtl_lead_x,
            "Scoped RTL TextBox slots must mirror to trailing < clear < leading (trail={rtl_trail_x:?}, clear={rtl_clear_x:?}, lead={rtl_lead_x:?})"
        );

        // 3. Scoped RTL PasswordBox places reveal button on the physical left edge.
        let pw_bounds = window.find("pw-rtl").bounds();
        let pw_reveal_x = window.find(child_id("pw-rtl", "reveal")).bounds().center().x;
        assert!(
            pw_reveal_x < pw_bounds.center().x,
            "Scoped RTL PasswordBox reveal button must mirror to left half"
        );

        // 4. Scoped RTL AutoSuggestBox places query & clear buttons on the physical left edge.
        asb_rtl.update(cx, |s, cx| s.focus(window, cx));
        window.render_frame(cx);
        let asb_bounds = window.find("asb-rtl").bounds();
        let asb_query_x = window.find(child_id("asb-rtl", "query")).bounds().center().x;
        let asb_clear_x = window.find(child_id("asb-rtl", "clear")).bounds().center().x;
        assert!(
            asb_query_x < asb_clear_x && asb_clear_x < asb_bounds.center().x,
            "Scoped RTL AutoSuggestBox trailing buttons must mirror to left side"
        );

        // 5. Scoped RTL + Compact NumberBox (Inline & Compact spin buttons) + stepping.
        let nb_in_bounds = window.find("nb-inline-rtl").bounds();
        assert!(
            f32::from(nb_in_bounds.size.height) <= 26.0,
            "Compact NumberBox should use Compact height"
        );
        let nb_in_inc_x = window
            .find(child_id("nb-inline-rtl", "inc"))
            .bounds()
            .center()
            .x;
        assert!(
            nb_in_inc_x < nb_in_bounds.center().x,
            "Scoped RTL Inline NumberBox spin buttons must mirror to left half"
        );

        let nb_cmp_bounds = window.find("nb-compact-rtl").bounds();
        let nb_cmp_inc_x = window
            .find(child_id("nb-compact-rtl", "inc"))
            .bounds()
            .center()
            .x;
        assert!(
            nb_cmp_inc_x < nb_cmp_bounds.center().x,
            "Scoped RTL Compact NumberBox spin cluster must mirror to left half"
        );

        // Verify spin click and keyboard stepping in Compact + RTL.
        window.click(child_id("nb-inline-rtl", "inc"), cx);
        assert_eq!(nb_inline_rtl.read(cx).value().as_ref(), "12");
        assert_eq!(last_nb.get(), 12.0);
        window.press("pageup", cx);
        assert_eq!(nb_inline_rtl.read(cx).value().as_ref(), "20");
        window.press("pagedown", cx);
        assert_eq!(nb_inline_rtl.read(cx).value().as_ref(), "10");

        window.click(child_id("nb-compact-rtl", "inc"), cx);
        assert_eq!(nb_compact_rtl.read(cx).value().as_ref(), "5");
        window.click(child_id("nb-compact-rtl", "dec"), cx);
        assert_eq!(nb_compact_rtl.read(cx).value().as_ref(), "4");
    })
    .unwrap();
}
