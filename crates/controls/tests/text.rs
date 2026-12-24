//! Text control behavior: TextBox, PasswordBox, NumberBox, AutoSuggestBox, TextBlock.

use std::{cell::RefCell, rc::Rc};

use gpui::{
    AnyElement, AppContext, Context, IntoElement, Modifiers, Render, SharedString, TestAppContext,
    VisualTestContext, Window, div, point, prelude::*, px,
};
use gpui_base::Root;
use gpui_winui_controls::common::accelerator::KeyboardAccelerator;
use gpui_winui_controls::text::{
    AutoSuggestBox, NumberBox, PasswordBox, PasswordRevealMode, QuerySubmitted,
    SpinButtonPlacement, TextBox, TextChangeReason,
};
use gpui_winui_theme::keys;

type Build = Box<dyn Fn(&mut Window, &mut Context<View>) -> AnyElement>;

struct View {
    build: Build,
}

impl Render for View {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().p(px(20.0)).child((self.build)(window, cx))
    }
}

fn open(
    cx: &mut TestAppContext,
    build: impl Fn(&mut Window, &mut Context<View>) -> AnyElement + 'static,
) -> &mut VisualTestContext {
    cx.update(gpui_winui_core::init);
    let (_root, cx) = cx.add_window_view(move |window, cx| {
        let view = cx.new(|_| View {
            build: Box::new(build),
        });
        Root::new(view, window, cx)
    });
    cx.update(|window, cx| {
        window.activate_window();
        window.draw(cx).clear(cx);
    });
    cx
}

fn find(cx: &mut VisualTestContext, id: &str) -> gpui_base::test_support::ElementSnapshot {
    cx.update(|window, _| {
        gpui_base::test_support::find(window, &[], &SharedString::from(id.to_owned()).into())
            .unwrap_or_else(|| panic!("{id} is rendered"))
    })
}

fn redraw(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

fn click(cx: &mut VisualTestContext, id: &str) {
    let bounds = find(cx, id).bounds();
    cx.simulate_click(bounds.center(), Modifiers::none());
    redraw(cx);
}

fn key(cx: &mut VisualTestContext, key: &str) {
    let keystroke =
        cx.update(|_, cx| gpui::Keystroke::parse_with_os(key, cx.platform_info().os).unwrap());
    cx.simulate_event(gpui::KeyDownEvent {
        keystroke: keystroke.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    cx.simulate_event(gpui::KeyUpEvent { keystroke });
    redraw(cx);
}

#[gpui::test]
fn text_box_edits_and_reports_changes(cx: &mut TestAppContext) {
    let changes = Rc::new(RefCell::new(Vec::<SharedString>::new()));
    let log = changes.clone();
    let cx = open(cx, move |_, _| {
        let log = log.clone();
        TextBox::new("name")
            .header("Enter your name:")
            .placeholder("Name")
            .on_text_changed(move |text, _, _| log.borrow_mut().push(text.clone()))
            .into_any_element()
    });
    let snapshot = find(cx, "name");
    assert_eq!(snapshot.role(), Some(gpui::Role::TextInput));
    assert_eq!(snapshot.label(), Some("Enter your name:"));
    assert_eq!(snapshot.placeholder(), Some("Name"));
    // TextControlThemeMinHeight (32) or one line plus TextControlThemePadding
    // (10,5,6,6) and TextControlBorderThemeThickness (1).
    let line = cx.update(|window, cx| {
        gpui_winui_core::text::TextSpec::control(gpui_winui_core::theme(cx)).line_height(window)
    });
    assert_eq!(
        snapshot.bounds().size.height,
        (line + px(5.0 + 6.0 + 2.0)).max(px(32.0))
    );

    click(cx, "name");
    assert_eq!(find(cx, "name").focused(), Some(true));
    cx.simulate_input("Ada");
    redraw(cx);
    assert_eq!(changes.borrow().last().map(|s| s.as_ref()), Some("Ada"));
    assert_eq!(find(cx, "name").value(), Some("Ada"));
}

#[gpui::test]
fn text_box_delete_button_clears_text(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| TextBox::new("box").into_any_element());
    click(cx, "box");
    cx.simulate_input("hello");
    redraw(cx);
    // DeleteButton: Width="30" at the right edge, inside TextBoxInnerButtonMargin (0,4,4,4).
    let frame = find(cx, "box").bounds();
    let delete = gpui::point(frame.right() - px(4.0 + 13.0), frame.center().y);
    cx.simulate_click(delete, Modifiers::none());
    redraw(cx);
    assert_eq!(find(cx, "box").value(), Some(""));
    assert_eq!(find(cx, "box").focused(), Some(true));
}

#[gpui::test]
fn disabled_text_box_ignores_input(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| {
        TextBox::new("off").disabled(true).into_any_element()
    });
    click(cx, "off");
    cx.simulate_input("x");
    redraw(cx);
    assert_eq!(find(cx, "off").value(), Some(""));
}

#[gpui::test]
fn password_box_masks_its_value(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| {
        PasswordBox::new("pw")
            .accessibility_label("Password")
            .into_any_element()
    });
    click(cx, "pw");
    cx.simulate_input("secret");
    redraw(cx);
    let snapshot = find(cx, "pw");
    assert_eq!(snapshot.role(), Some(gpui::Role::PasswordInput));
    assert_ne!(snapshot.value(), Some("secret"));
}

#[gpui::test]
fn number_box_evaluates_and_steps(cx: &mut TestAppContext) {
    let values = Rc::new(RefCell::new(Vec::<f64>::new()));
    let log = values.clone();
    let cx = open(cx, move |_, _| {
        let log = log.clone();
        NumberBox::new("number")
            .accepts_expression(true)
            .small_change(10.0)
            .on_value_changed(move |value, _, _| log.borrow_mut().push(value))
            .into_any_element()
    });
    assert_eq!(find(cx, "number").role(), Some(gpui::Role::SpinButton));
    click(cx, "number");
    cx.simulate_input("1 + 2^2");
    key(cx, "enter");
    assert_eq!(values.borrow().last(), Some(&5.0));
    assert_eq!(find(cx, "number").value(), Some("5"));
    key(cx, "up");
    assert_eq!(values.borrow().last(), Some(&15.0));
    key(cx, "pagedown");
    assert_eq!(values.borrow().last(), Some(&5.0));
    assert_eq!(find(cx, "number").value(), Some("5"));
}

#[gpui::test]
fn number_box_restores_invalid_text(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| NumberBox::new("n").value(3.0).into_any_element());
    assert_eq!(find(cx, "n").value(), Some("3"));
    click(cx, "n");
    cx.simulate_input("abc");
    key(cx, "enter");
    assert_eq!(find(cx, "n").value(), Some("3"));
}

#[derive(Default)]
struct SearchLog {
    texts: Vec<(SharedString, TextChangeReason)>,
    chosen: Vec<usize>,
    queries: Vec<QuerySubmitted>,
}

#[gpui::test]
fn auto_suggest_box_scrolls_to_the_last_suggestion(cx: &mut TestAppContext) {
    let log = Rc::new(RefCell::new(Vec::new()));
    let view_log = log.clone();
    let cx = open(cx, move |_, _| {
        let log = view_log.clone();
        AutoSuggestBox::new("search")
            .suggestions((0..30).map(|index| format!("Suggestion {index}")))
            .keyboard_accelerator(KeyboardAccelerator::control("F"))
            .on_query_submitted(move |query, _, _| log.borrow_mut().push(query.chosen_suggestion))
            .into_any_element()
    });
    // The accelerator moves focus to the box.
    key(cx, "ctrl-f");
    cx.simulate_input("s");
    redraw(cx);
    // Up selects the last suggestion, which scrolls to the bottom of the list.
    key(cx, "up");
    let list_height =
        cx.update(|_, cx| gpui_winui_core::theme(cx).double(keys::AUTO_SUGGEST_LIST_MAX_HEIGHT));
    let search = find(cx, "search").bounds();
    let bottom_row = search.bottom_left() + point(px(20.0), px(list_height as f32 - 15.0));
    cx.simulate_click(bottom_row, Modifiers::none());
    assert_eq!(*log.borrow(), [Some(29)]);
}

#[gpui::test]
fn auto_suggest_box_navigates_and_submits(cx: &mut TestAppContext) {
    let log = Rc::new(RefCell::new(SearchLog::default()));
    let view_log = log.clone();
    let cx = open(cx, move |_, _| {
        let (a, b, c) = (view_log.clone(), view_log.clone(), view_log.clone());
        AutoSuggestBox::new("search")
            .placeholder("Search")
            .suggestions(["Alpha", "Beta"])
            .on_text_changed(move |text, reason, _, _| {
                a.borrow_mut().texts.push((text.clone(), reason))
            })
            .on_suggestion_chosen(move |index, _, _| b.borrow_mut().chosen.push(index))
            .on_query_submitted(move |query, _, _| c.borrow_mut().queries.push(query.clone()))
            .into_any_element()
    });
    click(cx, "search");
    cx.simulate_input("a");
    redraw(cx);
    assert_eq!(
        log.borrow().texts.last(),
        Some(&("a".into(), TextChangeReason::UserInput))
    );
    key(cx, "down");
    assert_eq!(log.borrow().chosen, vec![0]);
    assert_eq!(find(cx, "search").value(), Some("Alpha"));
    key(cx, "down");
    key(cx, "down");
    // Past the last suggestion the typed text comes back.
    assert_eq!(find(cx, "search").value(), Some("a"));
    key(cx, "down");
    key(cx, "enter");
    assert_eq!(
        log.borrow().queries.last(),
        Some(&QuerySubmitted {
            query_text: "Alpha".into(),
            chosen_suggestion: Some(0),
        })
    );
}

/// The window bounds of the suggestion `index`.
fn suggestion(cx: &mut VisualTestContext, index: usize) -> gpui::Bounds<gpui::Pixels> {
    let id = (
        gpui::ElementId::from("search"),
        SharedString::from(format!("suggestion-{index}")),
    );
    cx.update(|window, _| {
        gpui_base::test_support::find(window, &[], &id.into())
            .expect("the suggestion is rendered")
            .bounds()
    })
}

fn suggestions_open(cx: &mut VisualTestContext) -> bool {
    let id = (gpui::ElementId::from("search"), "suggestion-0").into();
    cx.update(|window, _| gpui_base::test_support::find(window, &[], &id).is_some())
}

/// Opens the suggestions of a box `top` pixels down a 400 pixel high window.
fn open_suggestions(cx: &mut TestAppContext, top: f32) -> &mut VisualTestContext {
    let cx = open(cx, move |_, _| {
        div()
            .pt(px(top))
            .child(
                AutoSuggestBox::new("search")
                    .suggestions((0..20).map(|i| SharedString::from(format!("Item {i}")))),
            )
            .into_any_element()
    });
    cx.simulate_resize(gpui::size(px(600.0), px(400.0)));
    redraw(cx);
    click(cx, "search");
    cx.simulate_input("i");
    redraw(cx);
    redraw(cx);
    cx
}

#[gpui::test]
fn auto_suggest_box_scrolls_to_the_selected_suggestion(cx: &mut TestAppContext) {
    let cx = open_suggestions(cx, 0.0);
    for _ in 0..15 {
        key(cx, "down");
        redraw(cx);
    }
    assert_eq!(find(cx, "search").value(), Some("Item 14"));
    let item = suggestion(cx, 14);
    assert!(item.top() > find(cx, "search").bounds().bottom());
    assert!(item.bottom() <= px(400.0), "{item:?}");
}

#[gpui::test]
fn auto_suggest_box_opens_above_near_the_bottom(cx: &mut TestAppContext) {
    let cx = open_suggestions(cx, 320.0);
    // SuggestionListPosition::Above: the first suggestion is next to the box.
    let first = suggestion(cx, 0);
    let editor = find(cx, "search").bounds();
    assert!(first.bottom() <= editor.top(), "{first:?} {editor:?}");
    assert!(first.top() > suggestion(cx, 1).top());
    key(cx, "up");
    assert_eq!(find(cx, "search").value(), Some("Item 0"));
    for _ in 0..12 {
        key(cx, "up");
        redraw(cx);
    }
    assert_eq!(find(cx, "search").value(), Some("Item 12"));
    assert!(suggestion(cx, 12).top() >= px(0.0));
}

#[gpui::test]
fn auto_suggest_box_closes_on_a_press_elsewhere(cx: &mut TestAppContext) {
    let cx = open_suggestions(cx, 0.0);
    // A press in the box keeps the list.
    click(cx, "search");
    suggestion(cx, 0);
    cx.simulate_click(gpui::point(px(590.0), px(5.0)), Modifiers::none());
    redraw(cx);
    assert!(!suggestions_open(cx));
}

/// A control without a width grows with its text only up to its container.
#[gpui::test]
fn text_box_stays_in_its_container(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| {
        div()
            .w(px(300.0))
            .flex()
            .flex_col()
            .items_start()
            .child(TextBox::new("line"))
            .child(
                TextBox::new("wrap")
                    .accepts_return(true)
                    .wrapping(gpui_winui_controls::text::TextWrapping::Wrap),
            )
            .into_any_element()
    });
    let text = "long text ".repeat(20);
    for id in ["line", "wrap"] {
        let empty = find(cx, id).bounds();
        click(cx, id);
        cx.simulate_input(&text);
        redraw(cx);
        let filled = find(cx, id).bounds();
        assert!(filled.size.width > empty.size.width);
        assert!(filled.right() <= px(320.0), "{id} {filled:?}");
        assert_eq!(filled.size.height > empty.size.height, id == "wrap");
    }
}

#[gpui::test]
fn rich_text_block_raises_hyperlink_click(cx: &mut TestAppContext) {
    use gpui_winui_controls::text::{Inline, Paragraph, RichTextBlock};

    let clicked = Rc::new(RefCell::new(Vec::new()));
    let log = clicked.clone();
    let selectable = Rc::new(std::cell::Cell::new(false));
    let selection = selectable.clone();
    let cx = open(cx, move |_, _| {
        let log = log.clone();
        div()
            .debug_selector(|| "links".into())
            .child(
                RichTextBlock::new("links")
                    .text_selection_enabled(selection.get())
                    .paragraph(Paragraph::new([Inline::hyperlink("first", "")]))
                    .paragraph(Paragraph::new([Inline::hyperlink("second", "")]))
                    .on_hyperlink_click(move |index, _, _| log.borrow_mut().push(index)),
            )
            .into_any_element()
    });
    let bounds = cx.debug_bounds("links").expect("links are rendered");
    // Two one-line paragraphs: click near the start of each line.
    let line = bounds.size.height / 2.0;
    for row in [0.0, 1.0] {
        let point = gpui::point(
            bounds.origin.x + px(4.0),
            bounds.origin.y + line * row + line / 2.0,
        );
        cx.simulate_click(point, Modifiers::none());
    }
    assert_eq!(*clicked.borrow(), vec![0, 1]);
    // Selectable text keeps its hyperlinks.
    selectable.set(true);
    cx.update(|window, _| window.refresh());
    redraw(cx);
    let first = gpui::point(bounds.origin.x + px(4.0), bounds.origin.y + line / 2.0);
    cx.simulate_click(first, Modifiers::none());
    assert_eq!(*clicked.borrow(), vec![0, 1, 0]);
}

/// Elements whose accessible name is `label`.
fn labelled(cx: &mut VisualTestContext, label: &str) -> gpui_base::test_support::ElementSnapshot {
    cx.update(|window, _| {
        gpui_base::test_support::snapshots(window)
            .into_iter()
            .find(|element| element.label() == Some(label))
            .unwrap_or_else(|| panic!("{label} is rendered"))
    })
}

/// `NumberBox::OnValuePropertyChanged` and `CoerceValue`: a value outside the range moves
/// to the nearest limit and raises `ValueChanged`.
#[gpui::test]
fn number_box_coerces_the_given_value(cx: &mut TestAppContext) {
    let values = Rc::new(RefCell::new(Vec::<f64>::new()));
    let log = values.clone();
    let cx = open(cx, move |_, _| {
        let log = log.clone();
        NumberBox::new("number")
            .minimum(0.0)
            .maximum(10.0)
            .value(25.0)
            .on_value_changed(move |value, _, _| log.borrow_mut().push(value))
            .into_any_element()
    });
    redraw(cx);
    redraw(cx);
    assert_eq!(*values.borrow(), [10.0]);
    assert_eq!(find(cx, "number").value(), Some("10"));
}

/// A held spin button repeats up to the limit, and stays silent there.
#[gpui::test]
fn number_box_spin_buttons_are_named_and_stop_at_the_limit(cx: &mut TestAppContext) {
    let values = Rc::new(RefCell::new(Vec::<f64>::new()));
    let log = values.clone();
    let cx = open(cx, move |_, _| {
        let log = log.clone();
        NumberBox::new("number")
            .spin_button_placement(SpinButtonPlacement::Inline)
            .minimum(0.0)
            .maximum(3.0)
            .value(0.0)
            .on_value_changed(move |value, _, _| log.borrow_mut().push(value))
            .into_any_element()
    });
    assert_eq!(labelled(cx, "Decrease").role(), Some(gpui::Role::Button));
    let up = labelled(cx, "Increase").bounds().center();
    let left = gpui::MouseButton::Left;
    cx.simulate_mouse_move(up, None, Modifiers::none());
    cx.simulate_mouse_down(up, left, Modifiers::none());
    for _ in 0..30 {
        redraw(cx);
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(100));
    }
    redraw(cx);
    assert_eq!(*values.borrow(), [1.0, 2.0, 3.0]);
    cx.simulate_mouse_up(up, left, Modifiers::none());
}

/// `PasswordBoxAutomationPeer` never hands out the password, also while it is shown.
#[gpui::test]
fn a_revealed_password_stays_private(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| {
        PasswordBox::new("pw")
            .password("secret")
            .reveal_mode(PasswordRevealMode::Visible)
            .into_any_element()
    });
    let password = find(cx, "pw");
    assert_eq!(password.role(), Some(gpui::Role::PasswordInput));
    assert!(
        password
            .value()
            .is_none_or(|value| !value.contains("secret"))
    );
}

#[gpui::test]
fn suggestions_are_named_options(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| {
        AutoSuggestBox::new("search")
            .suggestions(["Alpha", "Beta"])
            .into_any_element()
    });
    click(cx, "search");
    cx.simulate_input("a");
    redraw(cx);
    key(cx, "down");
    let alpha = labelled(cx, "Alpha");
    assert_eq!(alpha.role(), Some(gpui::Role::ListBoxOption));
    assert_eq!(alpha.selected(), Some(true));
    assert_eq!(labelled(cx, "Beta").selected(), Some(false));
}
