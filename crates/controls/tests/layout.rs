//! Layout panels: geometry of arranged children.

use gpui::{
    AnyElement, AppContext, Bounds, Context, IntoElement, Pixels, Render, TestAppContext, Window,
    div, prelude::*, px,
};
use gpui_base::Root;
use gpui_winui_controls::layout::{
    Canvas, CanvasItem, Grid, GridItem, GridLength, Layout, LayoutPanel, NonVirtualizingLayout,
    Relation, RelativeItem, RelativePanel, SplitView, SplitViewDisplayMode, StackLayout,
    StackPanel, VariableSizedWrapGrid, WrapGridItem,
};
use gpui_winui_theme::Thickness;

struct View(fn() -> AnyElement);

impl Render for View {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().flex().flex_col().items_start().child((self.0)())
    }
}

fn layout(cx: &mut TestAppContext, build: fn() -> AnyElement) -> &mut gpui::VisualTestContext {
    cx.update(gpui_winui_core::init);
    let (_root, cx) = cx.add_window_view(move |window, cx| {
        let view = cx.new(|_| View(build));
        Root::new(view, window, cx)
    });
    // Panels that measure their children settle on the next frame.
    for _ in 0..3 {
        cx.update(|window, cx| window.draw(cx).clear(cx));
    }
    cx
}

fn bounds(cx: &mut gpui::VisualTestContext, id: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(id)
        .unwrap_or_else(|| panic!("{id} is rendered"))
}

fn origin(cx: &mut gpui::VisualTestContext, id: &'static str) -> (f32, f32) {
    let b = bounds(cx, id);
    (f32::from(b.origin.x), f32::from(b.origin.y))
}

fn marker(id: &'static str, size: f32) -> gpui::Div {
    div()
        .w(px(size))
        .h(px(size))
        .debug_selector(move || id.into())
}

#[gpui::test]
fn grid_places_children_in_tracks(cx: &mut TestAppContext) {
    let cx = layout(cx, || {
        Grid::new("grid")
            .columns(GridLength::parse_list("50, Auto, *"))
            .rows(GridLength::parse_list("50, 50"))
            .column_spacing(8.0)
            .row_spacing(4.0)
            .w(px(200.0))
            .h(px(104.0))
            .item(GridItem::new(div().child(marker("a", 50.0))))
            .item(GridItem::new(marker("b", 30.0)).column(1))
            .item(
                GridItem::new(div().debug_selector(|| "c".into()).size_full())
                    .column(2)
                    .row(1),
            )
            .into_any_element()
    });
    let (gx, gy) = origin(cx, "a");
    let (bx, by) = origin(cx, "b");
    assert_eq!((bx - gx, by - gy), (58.0, 0.0));
    let c = bounds(cx, "c");
    // Star column: 200 - 50 - 30 - 2 × 8 = 104 wide, at 50 + 8 + 30 + 8.
    assert_eq!(f32::from(c.origin.x) - gx, 96.0);
    assert_eq!(f32::from(c.origin.y) - gy, 54.0);
    assert_eq!(c.size.width, px(104.0));
    assert_eq!(c.size.height, px(50.0));
}

#[gpui::test]
fn grid_rows_fit_wrapped_and_spanning_children(cx: &mut TestAppContext) {
    const TEXT: &str = "A sentence that does not fit into the width of the grid";
    let cx = layout(cx, || {
        let text = |id: &'static str| {
            div()
                .debug_selector(move || id.into())
                .child(div().min_w_0().child(TEXT))
        };
        div()
            .debug_selector(|| "narrow".into())
            .w(px(120.0))
            .flex()
            .flex_col()
            .child(
                Grid::new("grid")
                    .columns(GridLength::parse_list("Auto, *"))
                    .rows(GridLength::parse_list("Auto, Auto, Auto"))
                    .item(GridItem::new(marker("cell", 20.0)))
                    .item(GridItem::new(text("star")).column(1))
                    .item(GridItem::new(text("span")).row(1).column_span(2))
                    .item(GridItem::new(marker("last", 20.0)).row(2)),
            )
            .into_any_element()
    });
    let narrow = bounds(cx, "narrow");
    let star = bounds(cx, "star");
    let span = bounds(cx, "span");
    let last = bounds(cx, "last");
    assert_eq!(star.size.width, px(100.0));
    assert_eq!(span.size.width, px(120.0));
    assert!(star.size.height > px(40.0), "the text wraps: {star:?}");
    assert_eq!(span.origin.y, star.bottom());
    assert_eq!(last.origin.y, span.bottom());
    assert_eq!(last.bottom(), narrow.bottom());
}

#[gpui::test]
fn stack_panel_spaces_children(cx: &mut TestAppContext) {
    let cx = layout(cx, || {
        StackPanel::new()
            .spacing(8.0)
            .child(marker("first", 40.0))
            .child(marker("second", 40.0))
            .into_any_element()
    });
    let (_, y1) = origin(cx, "first");
    let (_, y2) = origin(cx, "second");
    assert_eq!(y2 - y1, 48.0);
}

#[gpui::test]
fn canvas_positions_by_left_and_top(cx: &mut TestAppContext) {
    let cx = layout(cx, || {
        div()
            .debug_selector(|| "host".into())
            .child(
                Canvas::new()
                    .w(px(140.0))
                    .h(px(140.0))
                    .item(CanvasItem::new(20.0, 30.0, marker("child", 40.0)).z_index(1)),
            )
            .into_any_element()
    });
    let (hx, hy) = origin(cx, "host");
    let (cx_, cy) = origin(cx, "child");
    assert_eq!((cx_ - hx, cy - hy), (20.0, 30.0));
}

#[gpui::test]
fn relative_panel_resolves_constraints(cx: &mut TestAppContext) {
    let cx = layout(cx, || {
        RelativePanel::new("panel")
            .w(px(300.0))
            .item(RelativeItem::new("r1", marker("r1", 50.0)))
            .item(
                RelativeItem::new("r3", marker("r3", 50.0)).relation(Relation::AlignRightWithPanel),
            )
            .item(
                RelativeItem::new("r4", marker("r4", 50.0))
                    .relation(Relation::AlignHorizontalCenterWith("r3".into()))
                    .relation(Relation::Below("r3".into())),
            )
            .into_any_element()
    });
    let (x1, y1) = origin(cx, "r1");
    let (x3, _) = origin(cx, "r3");
    let (x4, y4) = origin(cx, "r4");
    assert_eq!(x3 - x1, 250.0);
    assert_eq!((x4 - x1, y4 - y1), (250.0, 50.0));
}

#[gpui::test]
fn variable_sized_wrap_grid_flows_in_columns(cx: &mut TestAppContext) {
    let cx = layout(cx, || {
        VariableSizedWrapGrid::new(44.0, 44.0)
            .maximum_rows_or_columns(3)
            .item(WrapGridItem::new(marker("a", 44.0)))
            .item(WrapGridItem::new(marker("b", 44.0)).row_span(2))
            .item(WrapGridItem::new(marker("c", 44.0)).column_span(2))
            .into_any_element()
    });
    let (ax, ay) = origin(cx, "a");
    let (bx, by) = origin(cx, "b");
    let (cx_, cy) = origin(cx, "c");
    // b is centered in two cells (88 high) of column 0, c in two columns of row 0.
    assert_eq!((bx - ax, by - ay), (0.0, 44.0 + 22.0));
    assert_eq!((cx_ - ax, cy - ay), (44.0 + 22.0, 0.0));
}

#[gpui::test]
fn inline_split_view_moves_content(cx: &mut TestAppContext) {
    let cx = layout(cx, || {
        SplitView::new("split")
            .w(px(400.0))
            .h(px(300.0))
            .display_mode(SplitViewDisplayMode::Inline)
            .pane_open(true)
            .open_pane_length(256.0)
            .pane(marker("pane", 10.0))
            .content(marker("content", 10.0))
            .into_any_element()
    });
    let (px_, _) = origin(cx, "pane");
    let (cx_, _) = origin(cx, "content");
    assert_eq!(cx_ - px_, 256.0);
}

#[gpui::test]
fn layout_panel_insets_its_layout_by_padding_and_border(cx: &mut TestAppContext) {
    let cx = layout(cx, || {
        div()
            .debug_selector(|| "panel-host".into())
            .child(
                LayoutPanel::new(
                    "panel",
                    Layout::Stack(StackLayout {
                        spacing: 8.0,
                        ..Default::default()
                    }),
                )
                .border_thickness(Thickness::uniform(1.0))
                .padding(Thickness::uniform(12.0))
                .w(px(200.0))
                .child(marker("first", 40.0))
                .child(marker("second", 40.0)),
            )
            .into_any_element()
    });
    let panel = bounds(cx, "panel-host");
    let (x1, y1) = origin(cx, "first");
    let (_, y2) = origin(cx, "second");
    // `ArrangeOverride`: children are offset by `Padding.Left + BorderThickness.Left`.
    assert_eq!(x1 - f32::from(panel.origin.x), 13.0);
    assert_eq!(y1 - f32::from(panel.origin.y), 13.0);
    assert_eq!(y2 - y1, 48.0);
    // `MeasureOverride`: the layout's height plus padding and border.
    assert_eq!(panel.size.height, px(40.0 + 8.0 + 40.0 + 26.0));
}

/// Places every child side by side in columns of equal width.
struct Columns;

impl NonVirtualizingLayout for Columns {
    fn arrange(&self, children: Vec<AnyElement>, width: Pixels) -> AnyElement {
        let column = width / children.len().max(1) as f32;
        div()
            .flex()
            .flex_row()
            .children(
                children
                    .into_iter()
                    .map(|child| div().flex_none().w(column).child(child)),
            )
            .into_any_element()
    }
}

#[gpui::test]
fn layout_panel_gives_custom_layouts_its_inner_width(cx: &mut TestAppContext) {
    let cx = layout(cx, || {
        LayoutPanel::new("panel", Layout::Custom(std::rc::Rc::new(Columns)))
            .padding(Thickness::uniform(10.0))
            .w(px(220.0))
            .child(marker("a", 10.0))
            .child(marker("b", 10.0))
            .into_any_element()
    });
    let (ax, _) = origin(cx, "a");
    let (bx, _) = origin(cx, "b");
    assert_eq!(bx - ax, 100.0);
}
