//! Unit and headless UI integration tests for WinUI 3 `RichEditBox` and `RichEditDocument`.

use std::{cell::RefCell, rc::Rc};

use gpui::{
    AppContext as _, Context, ElementId, Entity, IntoElement, ParentElement as _, Render, Role,
    SharedString, Styled, TestAppContext, TextAlign, Window, WindowOptions, div, px,
};
use gpui_winui_extras::{
    RichEditBox, RichEditBoxState, RichEditDocument, RichEditSpan, RichTextAlignment,
    RichTextFormat,
};
use gpui_winui_foundation::{
    Argb, ColorRole, ColorSpec, Density, Direction, ThemeMode, WinUiRoot, WinUiStrings, WinUiTheme,
    current_winui_theme, set_winui_strings, set_winui_theme, test::TestWindowExt as _,
};

fn eid(a: &'static str, b: &'static str) -> ElementId {
    (ElementId::from(a), b).into()
}

// ---------------------------------------------------------------------------
// 1. Pure-value RichEditDocument model tests
// ---------------------------------------------------------------------------

#[test]
fn document_span_formatting_and_coalescing() {
    let mut doc = RichEditDocument::from_plain_text("Hello Fluent World");
    assert_eq!(doc.spans().len(), 1);
    assert_eq!(doc.plain_text(), "Hello Fluent World");

    // Select "Fluent" (bytes 6..12) and apply bold, italic, underline, colors, and font size.
    doc.select(6..12);
    doc.toggle_bold();
    doc.toggle_italic();
    doc.toggle_underline();
    doc.toggle_strikethrough();
    doc.set_foreground(Some(ColorSpec::Role(ColorRole::AccentTextFillPrimary)));
    doc.set_highlight(Some(ColorSpec::from(Argb::from_rgb(0xFF, 0xF1, 0x76))));
    doc.set_font_size(Some(18.0));

    assert_eq!(doc.spans().len(), 3);
    assert_eq!(doc.spans()[0].text.as_ref(), "Hello ");
    assert!(doc.spans()[0].format.is_plain());
    assert_eq!(doc.spans()[1].text.as_ref(), "Fluent");
    assert!(doc.spans()[1].format.bold);
    assert!(doc.spans()[1].format.italic);
    assert!(doc.spans()[1].format.underline);
    assert!(doc.spans()[1].format.strikethrough);
    assert_eq!(
        doc.spans()[1].format.foreground,
        Some(ColorSpec::Role(ColorRole::AccentTextFillPrimary))
    );
    assert_eq!(
        doc.spans()[1].format.highlight,
        Some(ColorSpec::from(Argb::from_rgb(0xFF, 0xF1, 0x76)))
    );
    assert_eq!(doc.spans()[1].format.font_size, Some(18.0));
    assert_eq!(doc.spans()[2].text.as_ref(), " World");
    assert!(doc.spans()[2].format.is_plain());

    // Selection spanning both plain and bold text reports bold=false, and toggle_bold makes all bold.
    doc.select(0..12);
    assert!(!doc.selection_format().bold);
    doc.toggle_bold();
    assert!(doc.selection_format().bold);

    // Clearing formatting on entire document coalesces back into a single plain span.
    doc.select_all();
    doc.clear_formatting();
    assert_eq!(doc.spans().len(), 1);
    assert!(doc.spans()[0].format.is_plain());
    assert_eq!(doc.plain_text(), "Hello Fluent World");
}

#[test]
fn document_selection_edits_utf8_and_max_length() {
    let mut doc = RichEditDocument::from_plain_text("你好 🌍!");
    assert_eq!(doc.char_count(), 5);

    // Clamping mid-UTF-8 byte offset safely snaps to a char boundary.
    doc.set_cursor(1);
    assert_eq!(doc.cursor(), 0);

    // Move right across CJK and emoji characters.
    doc.move_right(false); // past '你'
    doc.move_right(true); // select '好'
    assert_eq!(doc.selected_text(), "好");

    // Toggle bold on collapsed active typing format after replacing selection.
    doc.toggle_bold();
    assert!(doc.insert_text("世界"));
    assert_eq!(doc.plain_text(), "你世界 🌍!");
    assert_eq!(doc.spans().len(), 3);
    assert!(doc.spans()[1].format.bold);
    assert_eq!(doc.spans()[1].text.as_ref(), "世界");

    // Backspace and forward delete on multi-byte scalars.
    assert!(doc.backspace()); // removes '界'
    assert_eq!(doc.plain_text(), "你世 🌍!");
    assert!(doc.delete_forward()); // removes ' '
    assert_eq!(doc.plain_text(), "你世🌍!");

    // Enforce max_length in Unicode scalar characters.
    let mut limited = RichEditDocument::new();
    assert!(limited.insert_text_with_limit("ABCDEF", Some(4)));
    assert_eq!(limited.plain_text(), "ABCD");
    assert!(!limited.insert_text_with_limit("Z", Some(4)));
    assert_eq!(limited.plain_text(), "ABCD");

    // Replacing a 2-char selection when at max_length allows inserting up to 2 chars.
    limited.select(1..3);
    assert!(limited.insert_text_with_limit("1234", Some(4)));
    assert_eq!(limited.plain_text(), "A12D");
}

#[test]
fn document_multiline_navigation_and_alignment() {
    let mut doc = RichEditDocument::from_plain_text("First line\nSecond\nThird line");
    assert_eq!(doc.paragraph_alignments().len(), 3);
    assert_eq!(doc.current_alignment(), RichTextAlignment::Start);

    // Move up to middle paragraph and center it.
    doc.move_up(false);
    assert_eq!(doc.cursor(), 17); // end of "Second"
    doc.set_alignment(RichTextAlignment::Center);
    assert_eq!(doc.current_alignment(), RichTextAlignment::Center);
    assert_eq!(
        doc.paragraph_alignments(),
        &[
            RichTextAlignment::Start,
            RichTextAlignment::Center,
            RichTextAlignment::Start
        ]
    );

    // Home / End on current paragraph.
    doc.move_line_start(false);
    assert_eq!(doc.cursor(), 11);
    doc.move_line_end(true);
    assert_eq!(doc.selected_text(), "Second");

    // Doc start / end.
    doc.move_doc_start(false);
    assert_eq!(doc.cursor(), 0);
    doc.move_doc_end(false);
    assert_eq!(doc.cursor(), doc.byte_len());
    doc.set_alignment(RichTextAlignment::End);
    assert_eq!(doc.current_alignment(), RichTextAlignment::End);

    // Logical alignment resolves cleanly for LTR and RTL.
    assert_eq!(
        RichTextAlignment::Start.to_text_align(Direction::Ltr),
        TextAlign::Left
    );
    assert_eq!(
        RichTextAlignment::Start.to_text_align(Direction::Rtl),
        TextAlign::Right
    );
    assert_eq!(
        RichTextAlignment::End.to_text_align(Direction::Ltr),
        TextAlign::Right
    );
    assert_eq!(
        RichTextAlignment::End.to_text_align(Direction::Rtl),
        TextAlign::Left
    );
    assert_eq!(
        RichTextAlignment::Center.to_text_align(Direction::Rtl),
        TextAlign::Center
    );

    // Deleting the newline between paragraph 0 and paragraph 1 merges paragraph alignments.
    doc.select(10..11); // the first '\n'
    assert!(doc.backspace());
    assert_eq!(doc.plain_text(), "First lineSecond\nThird line");
    assert_eq!(
        doc.paragraph_alignments(),
        &[RichTextAlignment::Start, RichTextAlignment::End]
    );
}

#[test]
fn document_undo_redo_multi_step_history() {
    let mut doc = RichEditDocument::from_plain_text("Hello");
    assert!(!doc.can_undo());
    assert!(!doc.can_redo());

    // Step 1: insert text.
    doc.insert_text(" WinUI");
    assert_eq!(doc.plain_text(), "Hello WinUI");
    assert!(doc.can_undo());

    // Step 2: bold "WinUI".
    doc.select(6..11);
    doc.toggle_bold();
    assert!(doc.spans()[1].format.bold);

    // Step 3: center align.
    doc.set_alignment(RichTextAlignment::Center);
    assert_eq!(doc.current_alignment(), RichTextAlignment::Center);

    // Step 4: delete selection.
    doc.backspace();
    assert_eq!(doc.plain_text(), "Hello ");

    // Undo all 4 steps in reverse order.
    assert!(doc.undo());
    assert_eq!(doc.plain_text(), "Hello WinUI");
    assert_eq!(doc.current_alignment(), RichTextAlignment::Center);
    assert!(doc.can_redo());

    assert!(doc.undo());
    assert_eq!(doc.current_alignment(), RichTextAlignment::Start);
    assert!(doc.spans()[1].format.bold);

    assert!(doc.undo());
    assert_eq!(doc.spans().len(), 1);
    assert!(!doc.spans()[0].format.bold);

    assert!(doc.undo());
    assert_eq!(doc.plain_text(), "Hello");
    assert!(!doc.can_undo());
    assert!(!doc.undo());

    // Redo 2 steps, then diverge with a new edit (clears redo stack).
    assert!(doc.redo());
    assert_eq!(doc.plain_text(), "Hello WinUI");
    assert!(doc.redo());
    assert!(doc.spans()[1].format.bold);
    assert!(doc.can_redo());

    doc.set_cursor(doc.byte_len());
    doc.insert_text("!");
    assert!(!doc.can_redo());
    assert_eq!(doc.plain_text(), "Hello WinUI!");
}

#[test]
fn document_markdown_export() {
    let doc = RichEditDocument::from_spans([
        RichEditSpan::new("Plain "),
        RichEditSpan::formatted("bold", RichTextFormat::new().with_bold(true)),
        RichEditSpan::new(" "),
        RichEditSpan::formatted("italic", RichTextFormat::new().with_italic(true)),
        RichEditSpan::new(" "),
        RichEditSpan::formatted(
            "both",
            RichTextFormat::new().with_bold(true).with_italic(true),
        ),
        RichEditSpan::new("\n"),
        RichEditSpan::formatted("struck", RichTextFormat::new().with_strikethrough(true)),
        RichEditSpan::new(" "),
        RichEditSpan::formatted("under", RichTextFormat::new().with_underline(true)),
    ]);

    assert_eq!(
        doc.to_markdown(),
        "Plain **bold** *italic* ***both***\n~~struck~~ <u>under</u>"
    );
}

// ---------------------------------------------------------------------------
// 2. Headless #[gpui::test] integration tests for RichEditBox
// ---------------------------------------------------------------------------

struct RichEditHarness {
    state: Entity<RichEditBoxState>,
    show_toolbar: bool,
    show_selection_flyout: bool,
    read_only: bool,
    disabled: bool,
    accepts_return: bool,
    max_length: usize,
    error: Option<SharedString>,
    changes: Rc<RefCell<Vec<String>>>,
}

impl Render for RichEditHarness {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let changes = self.changes.clone();
        let mut editor = RichEditBox::new("test-reb", &self.state)
            .header("Notes")
            .placeholder_text("Write formatted notes...")
            .description("Supports Bold, Italic, Underline, and Undo/Redo")
            .is_read_only(self.read_only)
            .disabled(self.disabled)
            .accepts_return(self.accepts_return)
            .max_length(self.max_length)
            .show_toolbar(self.show_toolbar)
            .show_selection_flyout(self.show_selection_flyout)
            .accessibility_label("Rich Notes Editor")
            .accessibility_id("test.reb")
            .on_change(move |text, _, _| {
                changes.borrow_mut().push(text.to_owned());
            });
        if let Some(ref err) = self.error {
            editor = editor.error(err.clone());
        }
        div().w(px(520.0)).p(px(16.0)).child(editor)
    }
}

#[gpui::test]
fn rich_edit_box_typing_selection_and_keyboard_shortcuts(cx: &mut TestAppContext) {
    cx.update(|cx| WinUiRoot::init(WinUiTheme::light(), cx));

    let changes = Rc::new(RefCell::new(Vec::new()));
    let changes_capture = changes.clone();
    let mut state_ref = None;

    let window = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, |_, cx| {
                let state = cx.new(RichEditBoxState::new);
                state_ref = Some(state.clone());
                cx.new(|_| RichEditHarness {
                    state,
                    show_toolbar: true,
                    show_selection_flyout: true,
                    read_only: false,
                    disabled: false,
                    accepts_return: true,
                    max_length: 0,
                    error: None,
                    changes: changes_capture,
                })
            })
        })
        .expect("open RichEditBox window");

    let state = state_ref.unwrap();

    cx.update_window(window.into(), |_, window, cx| {
        window.render_frame(cx);

        let snap = window.find("test-reb");
        assert_eq!(snap.role(), Some(Role::MultilineTextInput));
        assert_eq!(snap.label(), Some("Rich Notes Editor"));
        assert_eq!(snap.value(), Some(""));
        assert!(snap.bounds().size.height >= px(96.0));

        // Click to focus and type text.
        window.click("test-reb", cx);
        window.input("Hello Fluent", cx);
        assert_eq!(state.read(cx).plain_text(), "Hello Fluent");
        assert_eq!(window.find("test-reb").value(), Some("Hello Fluent"));

        // Extend selection backward across "Fluent" (6 chars) with Shift+Left.
        for _ in 0..6 {
            window.press("shift-left", cx);
        }
        assert_eq!(state.read(cx).document().selected_text(), "Fluent");

        // Apply Bold (Ctrl+B), Italic (Ctrl+I), Underline (Ctrl+U).
        window.press("ctrl-b", cx);
        window.press("ctrl-i", cx);
        window.press("ctrl-u", cx);

        let fmt = state.read(cx).selection_format();
        assert!(fmt.bold);
        assert!(fmt.italic);
        assert!(fmt.underline);
        assert_eq!(state.read(cx).to_markdown(), "Hello ***<u>Fluent</u>***");

        // Toolbar buttons reflect toggled active state.
        assert_eq!(
            window.find(eid("test-reb", "toolbar-bold")).checked(),
            Some(true)
        );
        assert_eq!(
            window.find(eid("test-reb", "toolbar-italic")).checked(),
            Some(true)
        );
        assert_eq!(
            window.find(eid("test-reb", "toolbar-underline")).checked(),
            Some(true)
        );

        // Undo underline (Ctrl+Z) then redo (Ctrl+Y and Ctrl+Shift+Z).
        window.press("ctrl-z", cx);
        assert!(!state.read(cx).selection_format().underline);
        assert!(state.read(cx).selection_format().italic);

        window.press("ctrl-y", cx);
        assert!(state.read(cx).selection_format().underline);

        window.press("ctrl-z", cx);
        window.press("ctrl-shift-z", cx);
        assert!(state.read(cx).selection_format().underline);

        // Copy ("Fluent") and paste at end via Ctrl+C / Ctrl+V.
        window.press("ctrl-c", cx);
        window.press("end", cx);
        window.input(" ", cx);
        window.press("ctrl-v", cx);
        assert_eq!(state.read(cx).plain_text(), "Hello Fluent Fluent");
        window.press("ctrl-z", cx);
        window.press("ctrl-z", cx);
        assert_eq!(state.read(cx).plain_text(), "Hello Fluent");

        // Press End, Enter (newline), type second line, Home, Delete.
        window.press("end", cx);
        window.press("enter", cx);
        window.input("Line2", cx);
        assert_eq!(state.read(cx).plain_text(), "Hello Fluent\nLine2");

        window.press("home", cx);
        window.press("delete", cx);
        assert_eq!(state.read(cx).plain_text(), "Hello Fluent\nine2");

        // Ctrl+A selects all, Backspace clears all, Ctrl+Z restores.
        window.press("ctrl-a", cx);
        assert_eq!(
            state.read(cx).selection(),
            0..state.read(cx).plain_text().len()
        );
        window.press("backspace", cx);
        assert_eq!(state.read(cx).plain_text(), "");
        window.press("ctrl-z", cx);
        assert_eq!(state.read(cx).plain_text(), "Hello Fluent\nine2");

        assert!(!changes.borrow().is_empty());
    })
    .expect("keyboard shortcut assertions");
}

#[gpui::test]
fn rich_edit_box_toolbar_buttons_and_selection_flyout(cx: &mut TestAppContext) {
    cx.update(|cx| WinUiRoot::init(WinUiTheme::light(), cx));

    let mut state_ref = None;
    let mut harness_ref = None;

    let window = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, |_, cx| {
                let state = cx.new(|cx| RichEditBoxState::with_text("Format Me", cx));
                state_ref = Some(state.clone());
                let h = cx.new(|_| RichEditHarness {
                    state,
                    show_toolbar: true,
                    show_selection_flyout: true,
                    read_only: false,
                    disabled: false,
                    accepts_return: true,
                    max_length: 0,
                    error: None,
                    changes: Rc::new(RefCell::new(Vec::new())),
                });
                harness_ref = Some(h.clone());
                h
            })
        })
        .expect("open toolbar window");

    let state = state_ref.unwrap();
    let harness = harness_ref.unwrap();

    cx.update_window(window.into(), |_, window, cx| {
        window.render_frame(cx);

        // Select "Format" and click docked toolbar buttons.
        state.update(cx, |s, cx| {
            s.focus(window, cx);
            s.select(0..6, cx);
        });
        window.render_frame(cx);

        assert!(window.try_find(eid("test-reb", "toolbar")).is_some());
        window.click(eid("test-reb", "toolbar-bold"), cx);
        window.click(eid("test-reb", "toolbar-strikethrough"), cx);
        window.click(eid("test-reb", "toolbar-align-center"), cx);

        assert!(state.read(cx).spans()[0].format.bold);
        assert!(state.read(cx).spans()[0].format.strikethrough);
        assert_eq!(
            state.read(cx).current_alignment(),
            RichTextAlignment::Center
        );
        assert_eq!(
            window
                .find(eid("test-reb", "toolbar-align-center"))
                .checked(),
            Some(true)
        );
        // Editor retained focus after clicking toolbar buttons.
        assert!(state.read(cx).is_focused(window));

        // Click toolbar Undo -> reverts alignment back to Start; click Redo -> restores Center.
        window.click(eid("test-reb", "toolbar-undo"), cx);
        assert_eq!(state.read(cx).current_alignment(), RichTextAlignment::Start);
        window.click(eid("test-reb", "toolbar-redo"), cx);
        assert_eq!(
            state.read(cx).current_alignment(),
            RichTextAlignment::Center
        );

        // Switch to CommandBarFlyout-style selection formatting bar (docked toolbar hidden).
        harness.update(cx, |h, cx| {
            h.show_toolbar = false;
            cx.notify();
        });
        // Collapse selection -> flyout should NOT be shown.
        state.update(cx, |s, cx| {
            s.document_mut().set_cursor(0);
            cx.notify();
        });
        window.render_frame(cx);
        assert!(window.try_find(eid("test-reb", "toolbar")).is_none());
        assert!(
            window
                .try_find(eid("test-reb", "selection-flyout"))
                .is_none()
        );

        // Select all -> CommandBarFlyout-style selection bar appears!
        window.press("ctrl-a", cx);
        assert!(
            window
                .try_find(eid("test-reb", "selection-flyout"))
                .is_some()
        );

        // Click Italic inside the selection flyout.
        window.click(eid("test-reb", "toolbar-italic"), cx);
        assert!(state.read(cx).selection_format().italic);
    })
    .expect("toolbar & flyout assertions");
}

#[gpui::test]
fn rich_edit_box_read_only_disabled_max_length_and_single_line(cx: &mut TestAppContext) {
    cx.update(|cx| WinUiRoot::init(WinUiTheme::light(), cx));

    let mut state_ref = None;
    let mut harness_ref = None;

    let window = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, |_, cx| {
                let state = cx.new(|cx| RichEditBoxState::with_text("Locked", cx));
                state_ref = Some(state.clone());
                let h = cx.new(|_| RichEditHarness {
                    state,
                    show_toolbar: true,
                    show_selection_flyout: true,
                    read_only: true,
                    disabled: false,
                    accepts_return: true,
                    max_length: 0,
                    error: None,
                    changes: Rc::new(RefCell::new(Vec::new())),
                });
                harness_ref = Some(h.clone());
                h
            })
        })
        .expect("open readonly/disabled window");

    let state = state_ref.unwrap();
    let harness = harness_ref.unwrap();

    cx.update_window(window.into(), |_, window, cx| {
        window.render_frame(cx);

        // Read-only mode: allows focus and selection (Ctrl+A), blocks edits and formatting.
        window.click("test-reb", cx);
        assert!(state.read(cx).is_focused(window));
        window.press("ctrl-a", cx);
        assert_eq!(state.read(cx).document().selected_text(), "Locked");

        window.input("XYZ", cx);
        window.press("backspace", cx);
        window.press("ctrl-b", cx);
        assert_eq!(state.read(cx).plain_text(), "Locked");
        assert!(!state.read(cx).selection_format().bold);
        assert_eq!(
            window.find(eid("test-reb", "toolbar-bold")).disabled(),
            Some(true)
        );

        // Disabled mode: reports UIA disabled and disables toolbar.
        harness.update(cx, |h, cx| {
            h.read_only = false;
            h.disabled = true;
            cx.notify();
        });
        window.render_frame(cx);
        assert_eq!(window.find("test-reb").disabled(), Some(true));
        assert_eq!(
            window.find(eid("test-reb", "toolbar-bold")).disabled(),
            Some(true)
        );
        window.input("Nope", cx);
        assert_eq!(state.read(cx).plain_text(), "Locked");

        // Single-line (accepts_return=false) + max_length(8).
        harness.update(cx, |h, cx| {
            h.disabled = false;
            h.accepts_return = false;
            h.max_length = 8;
            cx.notify();
        });
        state.update(cx, |s, cx| {
            s.set_text("", cx);
            s.focus(window, cx);
        });
        window.render_frame(cx);
        assert_eq!(window.find("test-reb").role(), Some(Role::TextInput));

        window.input("1234567890", cx);
        assert_eq!(state.read(cx).plain_text(), "12345678");
        window.press("enter", cx);
        assert!(!state.read(cx).plain_text().contains('\n'));
    })
    .expect("read-only/disabled/limit assertions");
}

#[gpui::test]
fn rich_edit_box_themes_compact_rtl_and_strings(cx: &mut TestAppContext) {
    cx.update(|cx| {
        WinUiRoot::init(WinUiTheme::light(), cx);
        set_winui_strings(WinUiStrings::default().undo("撤销").redo("重做"), cx);
    });

    let mut state_ref = None;
    let mut harness_ref = None;

    let window = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, |_, cx| {
                let mut doc = RichEditDocument::from_spans([
                    RichEditSpan::new("Hello "),
                    RichEditSpan::formatted(
                        "Accent",
                        RichTextFormat::new()
                            .with_bold(true)
                            .with_foreground(ColorRole::AccentTextFillPrimary)
                            .with_font_size(Some(18.0)),
                    ),
                ]);
                doc.set_alignment(RichTextAlignment::Center);
                let state = cx.new(|cx| RichEditBoxState::with_document(doc, cx));
                state_ref = Some(state.clone());
                let h = cx.new(|_| RichEditHarness {
                    state,
                    show_toolbar: true,
                    show_selection_flyout: true,
                    read_only: false,
                    disabled: false,
                    accepts_return: true,
                    max_length: 0,
                    error: Some(SharedString::new_static("Validation error sample")),
                    changes: Rc::new(RefCell::new(Vec::new())),
                });
                harness_ref = Some(h.clone());
                h
            })
        })
        .expect("open theme window");

    let state = state_ref.unwrap();
    let _harness = harness_ref.unwrap();

    cx.update_window(window.into(), |_, window, cx| {
        window.render_frame(cx);

        // Verify localized WinUiStrings wired to Undo/Redo toolbar buttons.
        assert_eq!(
            window.find(eid("test-reb", "toolbar-undo")).label(),
            Some("撤销")
        );
        assert_eq!(
            window.find(eid("test-reb", "toolbar-redo")).label(),
            Some("重做")
        );

        // Switch across Dark + Compact + RTL and High Contrast.
        set_winui_theme(
            WinUiTheme::dark()
                .density(Density::Compact)
                .direction(Direction::Rtl),
            cx,
        );
        window.render_frame(cx);
        assert_eq!(
            current_winui_theme(window, cx).layout.direction,
            Direction::Rtl
        );

        // In RTL, physical Left moves logical cursor forward and physical Right moves backward.
        state.update(cx, |s, cx| {
            s.focus(window, cx);
            s.document_mut().set_cursor(1);
            cx.notify();
        });
        window.render_frame(cx);
        window.press("left", cx);
        assert_eq!(state.read(cx).cursor(), 2);
        window.press("right", cx);
        assert_eq!(state.read(cx).cursor(), 1);

        // High Contrast theme renders cleanly.
        set_winui_theme(WinUiTheme::high_contrast(), cx);
        window.render_frame(cx);
        assert_eq!(
            current_winui_theme(window, cx).mode(),
            ThemeMode::HighContrast
        );
    })
    .expect("theme/rtl/compact/strings assertions");
}
