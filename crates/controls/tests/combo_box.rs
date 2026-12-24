//! ComboBox behavior.

use std::{cell::RefCell, rc::Rc};

use gpui::{
    AppContext, Context, IntoElement, Modifiers, Render, SharedString, TestAppContext,
    VisualTestContext, Window, div, prelude::*, px,
};
use gpui_base::Root;
use gpui_winui_controls::basic_input::{ComboBox, DropDownMetrics, drop_down_layout};
use gpui_winui_core::text::TextSpec;
use gpui_winui_theme::keys;

type Log = Rc<RefCell<Vec<Option<usize>>>>;

struct View {
    log: Log,
    submitted: Rc<RefCell<Vec<SharedString>>>,
}

impl Render for View {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let log = self.log.clone();
        let submitted = self.submitted.clone();
        div()
            .p(px(200.0))
            .flex()
            .flex_col()
            .gap(px(40.0))
            .child(
                ComboBox::new("colors")
                    .header("Colors")
                    .placeholder("Pick a color")
                    .width(200.0)
                    .items(["Blue", "Green", "Red", "Yellow"])
                    .on_selection_change(move |index, _, _| log.borrow_mut().push(index)),
            )
            .child(
                ComboBox::new("sizes")
                    .editable(true)
                    .width(200.0)
                    .items(["8", "9", "10"])
                    .on_text_submitted(move |text, _, _| {
                        submitted.borrow_mut().push(text);
                        false
                    }),
            )
    }
}

fn open(cx: &mut TestAppContext) -> (Log, Rc<RefCell<Vec<SharedString>>>, &mut VisualTestContext) {
    cx.update(|cx| {
        gpui_winui_core::init(cx);
        gpui_base::set_reduce_motion_preference(gpui_base::ReduceMotionPreference::Reduce, cx);
    });
    let log = Log::default();
    let submitted = Rc::new(RefCell::new(Vec::new()));
    let (view_log, view_submitted) = (log.clone(), submitted.clone());
    let (_root, cx) = cx.add_window_view(move |window, cx| {
        let view = cx.new(|_| View {
            log: view_log,
            submitted: view_submitted,
        });
        Root::new(view, window, cx)
    });
    cx.update(|window, cx| {
        window.activate_window();
        window.draw(cx).clear(cx);
    });
    (log, submitted, cx)
}

fn redraw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

fn find(cx: &mut VisualTestContext, id: &str) -> Option<gpui_base::test_support::ElementSnapshot> {
    cx.update(|window, _| gpui_base::test_support::find(window, &[], &id.to_string().into()))
}

fn bounds(cx: &mut VisualTestContext, id: &str) -> Option<gpui::Bounds<gpui::Pixels>> {
    find(cx, id).map(|s| s.bounds())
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
fn face_geometry_and_accessibility(cx: &mut TestAppContext) {
    let (_, _, cx) = open(cx);
    let face = find(cx, "colors").expect("face");
    assert_eq!(face.role(), Some(gpui::Role::ComboBox));
    assert_eq!(face.expanded(), Some(false));
    assert_eq!(face.bounds().size.width, px(200.0));
    // ComboBoxPadding 12,5,0,7 and a 1px border around one line, at least ComboBoxMinHeight.
    let (line, min_height) = cx.update(|window, cx| {
        let theme = gpui_winui_core::theme(cx);
        (
            TextSpec::control(theme).line_height(window),
            theme.double(keys::COMBO_BOX_MIN_HEIGHT) as f32,
        )
    });
    let expected = (line + px(5.0 + 7.0 + 2.0)).max(px(min_height));
    assert_eq!(face.bounds().size.height, expected);
}

#[gpui::test]
fn click_opens_and_item_click_selects(cx: &mut TestAppContext) {
    let (log, _, cx) = open(cx);
    let face = bounds(cx, "colors").expect("face");
    cx.simulate_click(face.center(), Modifiers::none());
    redraw(cx);
    assert_eq!(find(cx, "colors").and_then(|s| s.expanded()), Some(true));
    let blue = bounds(cx, "combo-item-0").expect("items are shown");
    let red = bounds(cx, "combo-item-2").expect("items are shown");
    // No selection: the middle item (index 2) is laid over the box.
    let red_center = red.center().y;
    assert!((red_center - face.center().y).abs() <= px(1.0));
    assert!(blue.top() < face.top());
    cx.simulate_click(red.center(), Modifiers::none());
    redraw(cx);
    assert_eq!(&*log.borrow(), &[Some(2)]);
    assert!(
        bounds(cx, "combo-item-0").is_none(),
        "selecting closes the drop-down"
    );

    // Reopen: the selected item is over the box and reports itself selected.
    cx.simulate_click(face.center(), Modifiers::none());
    redraw(cx);
    let red = find(cx, "combo-item-2").expect("open");
    assert_eq!(red.selected(), Some(true));
    assert!((red.bounds().center().y - face.center().y).abs() <= px(1.0));
    // A press outside light-dismisses without changing the selection.
    cx.simulate_click(gpui::point(px(5.0), px(5.0)), Modifiers::none());
    redraw(cx);
    assert!(bounds(cx, "combo-item-0").is_none());
    assert_eq!(log.borrow().len(), 1);
}

#[gpui::test]
fn keyboard_selection(cx: &mut TestAppContext) {
    let (log, _, cx) = open(cx);
    key(cx, "tab");
    assert_eq!(find(cx, "colors").and_then(|s| s.focused()), Some(true));
    // Closed: Down selects the next item.
    key(cx, "down");
    key(cx, "down");
    assert_eq!(&*log.borrow(), &[Some(0), Some(1)]);
    // Alt+Down opens; Down moves the focused item without selecting; Escape cancels.
    key(cx, "alt-down");
    assert!(bounds(cx, "combo-item-0").is_some());
    key(cx, "down");
    key(cx, "escape");
    assert!(bounds(cx, "combo-item-0").is_none());
    assert_eq!(log.borrow().len(), 2);
    // F4 opens; Down then Enter commits.
    key(cx, "f4");
    key(cx, "down");
    key(cx, "enter");
    assert!(bounds(cx, "combo-item-0").is_none());
    assert_eq!(log.borrow().last(), Some(&Some(2)));
    // Home selects the first item while closed.
    key(cx, "home");
    assert_eq!(log.borrow().last(), Some(&Some(0)));
}

#[gpui::test]
fn editable_submits_text(cx: &mut TestAppContext) {
    let (_, submitted, cx) = open(cx);
    let face = bounds(cx, "sizes").expect("editable face");
    cx.simulate_click(face.center(), Modifiers::none());
    redraw(cx);
    cx.simulate_input("9");
    redraw(cx);
    key(cx, "enter");
    assert_eq!(&*submitted.borrow(), &[SharedString::from("9")]);
}

struct Stretched;

impl Render for Stretched {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .w(px(300.0))
            .flex()
            .flex_col()
            .child(ComboBox::new("stretched").stretch(true).items(["Auto"]))
            .child(ComboBox::new("natural").items(["Auto"]))
    }
}

#[gpui::test]
fn stretch_fills_the_container_width(cx: &mut TestAppContext) {
    cx.update(gpui_winui_core::init);
    let (_root, cx) = cx.add_window_view(|window, cx| {
        let view = cx.new(|_| Stretched);
        Root::new(view, window, cx)
    });
    redraw(cx);
    // HorizontalAlignment="Stretch" fills the 300 px column; the default (Left) keeps
    // ComboBoxThemeMinWidth.
    assert_eq!(bounds(cx, "stretched").expect("face").size.width, px(300.0));
    let min_width = cx
        .update(|_, cx| gpui_winui_core::theme(cx).double(keys::COMBO_BOX_THEME_MIN_WIDTH) as f32);
    assert_eq!(
        bounds(cx, "natural").expect("face").size.width,
        px(min_width)
    );
}

struct WithHeader;

impl Render for WithHeader {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(600.0)).flex().flex_col().child(
            ComboBox::new("headed")
                .header("A header much wider than the selected item")
                .items(["A"])
                .selected_index(Some(0)),
        )
    }
}

#[gpui::test]
fn the_face_is_as_wide_as_the_header(cx: &mut TestAppContext) {
    cx.update(gpui_winui_core::init);
    let (_root, cx) = cx.add_window_view(|window, cx| {
        let view = cx.new(|_| WithHeader);
        Root::new(view, window, cx)
    });
    redraw(cx);
    // HeaderContentPresenter and the face Border share the template's column.
    let face = bounds(cx, "headed").expect("face").size.width;
    let min_width = cx
        .update(|_, cx| gpui_winui_core::theme(cx).double(keys::COMBO_BOX_THEME_MIN_WIDTH) as f32);
    assert!(face > px(200.0), "{face:?} {min_width}");
    assert!(face < px(600.0), "{face:?}");
}

/// An editable combo box that rejects everything but numbers, as the Gallery's does.
struct Editable {
    index: Option<usize>,
    text: SharedString,
}

impl Render for Editable {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (page, submit) = (cx.entity(), cx.entity());
        div().pt(px(40.0)).child(
            ComboBox::new("sizes")
                .editable(true)
                .width(200.0)
                .items(["8", "9", "10"])
                .selected_index(self.index)
                .text(self.text.clone())
                .on_selection_change(move |index, _, cx| {
                    page.update(cx, |page, cx| {
                        page.index = index;
                        cx.notify();
                    })
                })
                .on_text_submitted(move |text, _, cx| {
                    submit.update(cx, |page, cx| {
                        if text.parse::<u32>().is_ok() {
                            page.index = None;
                            page.text = text;
                        }
                        cx.notify();
                    });
                    true
                }),
        )
    }
}

fn open_editable(cx: &mut TestAppContext) -> (gpui::Entity<Editable>, &mut VisualTestContext) {
    cx.update(|cx| {
        gpui_winui_core::init(cx);
        gpui_base::set_reduce_motion_preference(gpui_base::ReduceMotionPreference::Reduce, cx);
    });
    let slot = Rc::new(RefCell::new(None));
    let inner = slot.clone();
    let (_root, cx) = cx.add_window_view(move |window, cx| {
        let view = cx.new(|_| Editable {
            index: Some(2),
            text: "10".into(),
        });
        *inner.borrow_mut() = Some(view.clone());
        Root::new(view, window, cx)
    });
    cx.update(|window, _| window.activate_window());
    redraw(cx);
    let view = slot.borrow_mut().take().expect("view");
    (view, cx)
}

fn editable_text(cx: &mut VisualTestContext) -> String {
    key(cx, "secondary-a");
    key(cx, "secondary-c");
    cx.read_from_clipboard()
        .and_then(|item| item.text())
        .unwrap_or_default()
}

/// `CommitRevertEditableSearch`: an invalid entry shows the committed value again, custom
/// or listed, and Escape reverts a pending edit.
#[gpui::test]
fn editable_reverts_to_the_committed_value(cx: &mut TestAppContext) {
    let (view, cx) = open_editable(cx);
    let face = bounds(cx, "sizes").expect("editable face");
    cx.simulate_click(face.center(), Modifiers::none());
    redraw(cx);
    let enter = |cx: &mut VisualTestContext, text: &str| {
        key(cx, "secondary-a");
        cx.simulate_input(text);
        redraw(cx);
    };
    enter(cx, "13");
    key(cx, "enter");
    assert_eq!(view.read_with(cx, |view, _| view.text.clone()), "13");
    enter(cx, "abc");
    key(cx, "enter");
    assert_eq!(editable_text(cx), "13");
    enter(cx, "7");
    key(cx, "escape");
    assert_eq!(editable_text(cx), "13");
    // Arrowing through the open list and pressing Escape restores the value too.
    key(cx, "down");
    key(cx, "down");
    assert_eq!(editable_text(cx), "8");
    key(cx, "escape");
    assert_eq!(editable_text(cx), "13");
    assert_eq!(view.read_with(cx, |view, _| view.index), None);
}

/// Losing focus commits the text (`ComboBox::OnLostFocus`).
#[gpui::test]
fn editable_commits_on_lost_focus(cx: &mut TestAppContext) {
    let (view, cx) = open_editable(cx);
    let face = bounds(cx, "sizes").expect("editable face");
    cx.simulate_click(face.center(), Modifiers::none());
    redraw(cx);
    key(cx, "secondary-a");
    cx.simulate_input("42");
    redraw(cx);
    cx.update(|window, cx| window.blur(cx));
    redraw(cx);
    assert_eq!(view.read_with(cx, |view, _| view.text.clone()), "42");
}

#[test]
fn an_editable_drop_down_stays_in_a_short_window() {
    let metrics = DropDownMetrics {
        item_count: 14,
        item_height: 40.0,
        content_margin: (4.0, 4.0),
        border: (1.0, 1.0),
        max_height: 504.0,
        max_items: 15,
        max_items_on_one_side: 7,
        box_top: 300.0,
        box_height: 32.0,
        window_height: 500.0,
    };
    let above = drop_down_layout(metrics, None, true);
    assert_eq!((above.top, above.height), (10.0, 290.0));
    let below = drop_down_layout(
        DropDownMetrics {
            box_top: 100.0,
            ..metrics
        },
        None,
        true,
    );
    assert_eq!((below.top, below.height), (132.0, 330.0));
}
