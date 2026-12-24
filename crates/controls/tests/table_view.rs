//! `TableView`: selection, keyboard, sorting, resizing, grouping, editing, and geometry.

mod support;

use std::{cell::RefCell, rc::Rc};

use gpui::{
    Context, ElementId, IntoElement, Modifiers, Render, ScrollDelta, ScrollEvent, SharedString,
    TestAppContext, VisualTestContext, Window, div, point, prelude::*, px,
};
use gpui_base::TestSupportExt;
use gpui_winui_controls::{
    collections::{
        SortDirection, TableView, TableViewCellEditEndingEvent, TableViewColumn, TableViewDensity,
        TableViewEditAction, TableViewFrozenEdge, TableViewGroup, TableViewSelectionMode,
        TableViewSortCycle, TableViewSortedEvent,
    },
    layout::GridLength,
};
use gpui_winui_theme::{Theme, ThemeVariant, keys};
use support::{bounds, open, press, redraw, snapshot};

#[derive(Default)]
struct Log {
    selected: Option<usize>,
    sorted: Vec<TableViewSortedEvent>,
    edits: Vec<TableViewCellEditEndingEvent>,
    began: Vec<(usize, usize)>,
    groups: Vec<(usize, bool)>,
}

struct Host {
    log: Rc<RefCell<Log>>,
    mode: TableViewSelectionMode,
    density: TableViewDensity,
    sort: Option<(usize, SortDirection)>,
    read_only: bool,
    accept_edits: bool,
    grouped: bool,
    expanded: [bool; 2],
    count: usize,
    width: f32,
    frozen: bool,
}

impl Host {
    fn new(log: Rc<RefCell<Log>>) -> Self {
        Self {
            log,
            mode: TableViewSelectionMode::Single,
            density: TableViewDensity::Standard,
            sort: None,
            read_only: true,
            accept_edits: true,
            grouped: false,
            expanded: [true, true],
            count: 5,
            width: 600.0,
            frozen: false,
        }
    }
}

fn name(item: usize) -> SharedString {
    format!("Item {}", item + 1).into()
}

impl Render for Host {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let direction = |column| match self.sort {
            Some((sorted, direction)) if sorted == column => direction,
            _ => SortDirection::None,
        };
        let columns = [
            TableViewColumn::text("ID", |item| (item + 1).to_string().into())
                .width(GridLength::Pixel(80.0))
                .can_sort(false)
                .can_resize(false)
                .read_only(true)
                .frozen_edge(if self.frozen {
                    TableViewFrozenEdge::Leading
                } else {
                    TableViewFrozenEdge::None
                }),
            TableViewColumn::text("Name", name)
                .width(GridLength::Pixel(200.0))
                .sort_cycle(TableViewSortCycle::AscendingDescendingNone)
                .sort_direction(direction(1)),
            TableViewColumn::text("Category", |_| "Alpha".into())
                .width(GridLength::Pixel(200.0))
                .min_width(150.0)
                .sort_direction(direction(2)),
        ];
        let selected = self.log.clone();
        let sorted = self.log.clone();
        let edits = self.log.clone();
        let began = self.log.clone();
        let groups = self.log.clone();
        let accept = self.accept_edits;
        let (select_entity, sort_entity, group_entity) =
            (entity.clone(), entity.clone(), entity.clone());
        let mut table = TableView::new("table", columns)
            .selection_mode(self.mode)
            .selected(self.log.borrow().selected)
            .density(self.density)
            .read_only(self.read_only)
            .on_selection_changed(move |item, _, cx| {
                selected.borrow_mut().selected = item;
                select_entity.update(cx, |_, cx| cx.notify());
            })
            .on_sorted(move |event, _, cx| {
                sorted.borrow_mut().sorted.push(*event);
                sort_entity.update(cx, |host, cx| {
                    host.sort = Some((event.column, event.direction));
                    cx.notify();
                });
            })
            .on_beginning_edit(move |item, column, _, _| {
                began.borrow_mut().began.push((item, column))
            })
            .on_cell_edit_ending(move |event, _, _| {
                edits.borrow_mut().edits.push(event.clone());
                accept
            })
            .on_group_expansion_changed(move |group, expanded, _, cx| {
                groups.borrow_mut().groups.push((group, expanded));
                group_entity.update(cx, |host, cx| {
                    host.expanded[group] = expanded;
                    cx.notify();
                });
            })
            .empty_template(|_, _| {
                div()
                    .id("empty")
                    .test_support()
                    .child("No items")
                    .into_any_element()
            })
            .w(px(self.width))
            .h(px(400.0));
        table = if self.grouped {
            table.groups([
                TableViewGroup::new("Alpha", [0, 2]).expanded(self.expanded[0]),
                TableViewGroup::new("Beta", [1, 3]).expanded(self.expanded[1]),
            ])
        } else {
            table.items(0..self.count)
        };
        div().p(px(10.0)).child(table)
    }
}

fn host(
    cx: &mut TestAppContext,
    setup: impl FnOnce(&mut Host) + 'static,
) -> (Rc<RefCell<Log>>, &mut VisualTestContext) {
    let log = Rc::new(RefCell::new(Log::default()));
    let view_log = log.clone();
    let (_, cx) = open(cx, move || {
        let mut host = Host::new(view_log);
        setup(&mut host);
        host
    });
    redraw(cx);
    redraw(cx);
    (log, cx)
}

fn row(index: usize) -> ElementId {
    (ElementId::from("table"), format!("row-{index}")).into()
}

fn header(column: usize) -> ElementId {
    (ElementId::from("table"), format!("header-{column}")).into()
}

fn group(index: usize) -> ElementId {
    (ElementId::from("table"), format!("group-{index}")).into()
}

fn click(cx: &mut VisualTestContext, id: ElementId, modifiers: Modifiers) {
    let center = bounds(cx, id).center();
    cx.simulate_click(center, modifiers);
    redraw(cx);
}

fn rendered(cx: &mut VisualTestContext, id: ElementId) -> bool {
    cx.update(|window, _| gpui_base::test_support::find(window, &[], &id).is_some())
}

#[gpui::test]
fn clicks_and_arrow_keys_select_rows(cx: &mut TestAppContext) {
    let (log, cx) = host(cx, |_| {});
    click(cx, row(1), Modifiers::none());
    assert_eq!(log.borrow().selected, Some(1));
    assert_eq!(snapshot(cx, row(1)).selected(), Some(true));
    assert_eq!(snapshot(cx, row(1)).role(), Some(gpui::Role::Row));
    assert_eq!(snapshot(cx, row(1)).focused(), Some(true));
    press(cx, "down");
    assert_eq!(log.borrow().selected, Some(2));
    assert_eq!(snapshot(cx, row(2)).focused(), Some(true));
    press(cx, "end");
    assert_eq!(log.borrow().selected, Some(4));
    press(cx, "home");
    assert_eq!(log.borrow().selected, Some(0));
    // Ctrl moves focus without selecting; Space selects the focused row.
    press(cx, "ctrl-down");
    assert_eq!(log.borrow().selected, Some(0));
    assert_eq!(snapshot(cx, row(1)).focused(), Some(true));
    press(cx, "space");
    assert_eq!(log.borrow().selected, Some(1));
    // Ctrl+click toggles the selected row off.
    click(cx, row(1), Modifiers::control());
    assert_eq!(log.borrow().selected, None);
}

#[gpui::test]
fn selection_mode_none_does_not_select(cx: &mut TestAppContext) {
    let (log, cx) = host(cx, |host| host.mode = TableViewSelectionMode::None);
    click(cx, row(2), Modifiers::none());
    press(cx, "down");
    assert_eq!(log.borrow().selected, None);
    assert_eq!(snapshot(cx, row(3)).focused(), Some(true));
}

#[gpui::test]
fn header_clicks_walk_the_sort_cycle(cx: &mut TestAppContext) {
    let (log, cx) = host(cx, |_| {});
    assert_eq!(
        snapshot(cx, header(1)).role(),
        Some(gpui::Role::ColumnHeader)
    );
    click(cx, header(1), Modifiers::none());
    click(cx, header(1), Modifiers::none());
    click(cx, header(1), Modifiers::none());
    let directions: Vec<_> = log
        .borrow()
        .sorted
        .iter()
        .map(|event| event.direction)
        .collect();
    assert_eq!(
        directions,
        [
            SortDirection::Ascending,
            SortDirection::Descending,
            SortDirection::None
        ]
    );
    // CanSort="False": no Sorted event.
    click(cx, header(0), Modifiers::none());
    assert_eq!(log.borrow().sorted.len(), 3);
    // The default cycle never returns to unsorted.
    assert_eq!(
        TableViewSortCycle::AscendingDescending.next(SortDirection::Descending),
        SortDirection::Ascending
    );
    assert_eq!(
        TableViewSortCycle::DescendingAscendingNone.next(SortDirection::None),
        SortDirection::Descending
    );
}

#[gpui::test]
fn rows_and_headers_follow_density_resources(cx: &mut TestAppContext) {
    let theme = Theme::new(ThemeVariant::Light);
    for (density, key) in [
        (
            TableViewDensity::Compact,
            keys::TABLE_VIEW_ROW_MIN_HEIGHT_COMPACT,
        ),
        (TableViewDensity::Standard, keys::TABLE_VIEW_ROW_MIN_HEIGHT),
        (
            TableViewDensity::Comfortable,
            keys::TABLE_VIEW_ROW_MIN_HEIGHT_COMFORTABLE,
        ),
    ] {
        let mut cx = cx.clone();
        let (_, cx) = host(&mut cx, move |host| host.density = density);
        let min_height = theme.double(key) as f32;
        let row = bounds(cx, row(0));
        assert!(row.size.height >= px(min_height));
        assert!(row.size.height <= px(min_height + 1.0));
        assert_eq!(bounds(cx, header(1)).size.width, px(200.0));
        assert!(bounds(cx, header(1)).size.height >= px(min_height));
    }
}

#[gpui::test]
fn focused_headers_resize_with_arrow_keys(cx: &mut TestAppContext) {
    let (_, cx) = host(cx, |_| {});
    // ID is not resizable, so the first tab stop is the Name header.
    press(cx, "tab");
    assert_eq!(snapshot(cx, header(1)).focused(), Some(true));
    press(cx, "right");
    assert_eq!(bounds(cx, header(1)).size.width, px(208.0));
    press(cx, "shift-left");
    assert_eq!(bounds(cx, header(1)).size.width, px(176.0));
    // MinWidth clamps.
    press(cx, "tab");
    for _ in 0..3 {
        press(cx, "shift-left");
    }
    assert_eq!(bounds(cx, header(2)).size.width, px(150.0));
}

#[gpui::test]
fn group_headers_toggle_and_hide_rows(cx: &mut TestAppContext) {
    let (log, cx) = host(cx, |host| host.grouped = true);
    assert_eq!(snapshot(cx, group(0)).expanded(), Some(true));
    // Rows: Alpha, 0, 2, Beta, 1, 3.
    assert!(rendered(cx, row(1)));
    click(cx, group(0), Modifiers::none());
    assert_eq!(log.borrow().groups, vec![(0, false)]);
    assert_eq!(snapshot(cx, group(0)).expanded(), Some(false));
    // Rows: Alpha, Beta, 1, 3.
    assert!(rendered(cx, row(3)));
    assert!(!rendered(cx, row(4)));
    press(cx, "right");
    assert_eq!(log.borrow().groups, vec![(0, false), (0, true)]);
    // Group headers are not selectable.
    press(cx, "space");
    assert_eq!(log.borrow().selected, None);
}

#[gpui::test]
fn f2_edits_and_escape_cancels(cx: &mut TestAppContext) {
    let (log, cx) = host(cx, |host| host.read_only = false);
    // Clicking the Name cell makes it the current cell.
    let row_bounds = bounds(cx, row(2));
    let name_cell = point(row_bounds.left() + px(100.0), row_bounds.center().y);
    cx.simulate_click(name_cell, Modifiers::none());
    redraw(cx);
    press(cx, "f2");
    assert_eq!(log.borrow().began, vec![(2, 1)]);
    press(cx, "escape");
    let edits = log.borrow().edits.clone();
    assert_eq!(edits.len(), 1);
    assert_eq!(edits[0].action, TableViewEditAction::Cancel);
    assert_eq!(edits[0].text, SharedString::from("Item 3"));
    assert_eq!(snapshot(cx, row(2)).focused(), Some(true));
}

#[gpui::test]
fn a_rejected_commit_keeps_the_editor_open(cx: &mut TestAppContext) {
    let (log, cx) = host(cx, |host| {
        host.read_only = false;
        host.accept_edits = false;
    });
    let row_bounds = bounds(cx, row(0));
    let category = point(row_bounds.left() + px(300.0), row_bounds.center().y);
    cx.simulate_click(category, Modifiers::none());
    redraw(cx);
    press(cx, "f2");
    press(cx, "enter");
    press(cx, "escape");
    let actions: Vec<_> = log.borrow().edits.iter().map(|edit| edit.action).collect();
    assert_eq!(
        actions,
        [TableViewEditAction::Commit, TableViewEditAction::Cancel]
    );
    // The read-only ID column cannot be edited.
    let id = point(row_bounds.left() + px(20.0), row_bounds.center().y);
    cx.simulate_click(id, Modifiers::none());
    redraw(cx);
    press(cx, "f2");
    assert_eq!(log.borrow().began.len(), 1);
}

#[gpui::test]
fn read_only_tables_do_not_edit(cx: &mut TestAppContext) {
    let (log, cx) = host(cx, |_| {});
    click(cx, row(0), Modifiers::none());
    press(cx, "f2");
    assert!(log.borrow().began.is_empty());
}

#[gpui::test]
fn the_empty_template_replaces_the_rows(cx: &mut TestAppContext) {
    let (_, cx) = host(cx, |host| host.count = 0);
    assert!(rendered(cx, "empty".into()));
    assert!(!rendered(cx, row(0)));
}

#[gpui::test]
fn frozen_columns_stay_while_the_others_scroll(cx: &mut TestAppContext) {
    let (_, cx) = host(cx, |host| {
        host.width = 300.0;
        host.frozen = true;
    });
    let id_before = bounds(cx, header(0));
    let name_before = bounds(cx, header(1));
    let center = bounds(cx, row(0)).center();
    cx.simulate_event(ScrollEvent {
        position: center,
        delta: ScrollDelta::Pixels(point(px(-50.0), px(0.0))),
        ..Default::default()
    });
    redraw(cx);
    assert_eq!(bounds(cx, header(0)).origin, id_before.origin);
    assert_eq!(
        bounds(cx, header(1)).origin.x,
        name_before.origin.x - px(50.0)
    );
}

/// An edit ends when its row is removed, so the table answers keys again, and a change of
/// the rows keeps the scroll position.
#[gpui::test]
fn removing_the_edited_row_ends_the_edit(cx: &mut TestAppContext) {
    let log = Rc::new(RefCell::new(Log::default()));
    let view_log = log.clone();
    let (view, cx) = open(cx, move || {
        let mut host = Host::new(view_log);
        host.read_only = false;
        host
    });
    redraw(cx);
    redraw(cx);
    let row_bounds = bounds(cx, row(4));
    let name_cell = point(row_bounds.left() + px(100.0), row_bounds.center().y);
    cx.simulate_click(name_cell, Modifiers::none());
    redraw(cx);
    press(cx, "f2");
    assert_eq!(log.borrow().began, vec![(4, 1)]);
    view.update(cx, |host, cx| {
        host.count = 4;
        cx.notify();
    });
    redraw(cx);
    redraw(cx);
    click(cx, row(1), Modifiers::none());
    press(cx, "down");
    assert_eq!(log.borrow().selected, Some(2));
    assert!(log.borrow().edits.is_empty());
}

#[gpui::test]
fn a_change_of_the_row_count_keeps_the_scroll_position(cx: &mut TestAppContext) {
    let log = Rc::new(RefCell::new(Log::default()));
    let (view, cx) = open(cx, move || {
        let mut host = Host::new(log);
        host.count = 100;
        host
    });
    redraw(cx);
    click(cx, row(1), Modifiers::none());
    press(cx, "end");
    redraw(cx);
    let top = bounds(cx, row(95)).top();
    view.update(cx, |host, cx| {
        host.count = 101;
        cx.notify();
    });
    redraw(cx);
    redraw(cx);
    assert_eq!(bounds(cx, row(95)).top(), top);
}
