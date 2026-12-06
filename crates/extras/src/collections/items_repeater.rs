//! WinUI 3 `ItemsRepeater` layout-agnostic, data-driven, selection-free virtualized repeater
//! supporting [`StackLayout`], [`UniformGridLayout`], and [`LinedFlowLayout`].

use std::rc::Rc;

use gpui::{
    AnyElement, App, Axis, Context, ElementId, InteractiveElement, IntoElement, ListSizingBehavior,
    ParentElement, Pixels, Render, RenderOnce, Role, SharedString, Size, Styled, Window, canvas,
    div, prelude::FluentBuilder as _, px, size,
};
use gpui_base::{
    Scrollbar, TestSupportExt as _, VirtualListScrollHandle, h_virtual_list, v_virtual_list,
};
use gpui_winui_foundation::{WinUiTheme, current_winui_theme};

use crate::support::{apply_a11y, row_for_direction};

type IndexItemBuilder = Rc<dyn Fn(usize, &mut Window, &mut App) -> AnyElement>;
type KeyedItemBuilder = Rc<dyn Fn(usize, &SharedString, &mut Window, &mut App) -> AnyElement>;

/// Linear stack layout for [`ItemsRepeater`] and [`super::ItemsView`]
/// (`Microsoft.UI.Xaml.Controls.StackLayout`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StackLayout {
    /// Stacking axis (`Axis::Vertical` default, or `Axis::Horizontal`).
    pub orientation: Axis,
    /// Spacing between adjacent items in `epx` (defaults to `4 epx`).
    pub spacing: Pixels,
}

impl Default for StackLayout {
    fn default() -> Self {
        Self::vertical()
    }
}

impl StackLayout {
    /// Creates a vertical [`StackLayout`] with `4 epx` spacing.
    pub fn vertical() -> Self {
        Self {
            orientation: Axis::Vertical,
            spacing: px(4.0),
        }
    }

    /// Creates a horizontal [`StackLayout`] with `4 epx` spacing.
    pub fn horizontal() -> Self {
        Self {
            orientation: Axis::Horizontal,
            spacing: px(4.0),
        }
    }

    /// Sets the stacking [`Axis`].
    pub fn orientation(mut self, orientation: Axis) -> Self {
        self.orientation = orientation;
        self
    }

    /// Sets the spacing between adjacent items.
    pub fn spacing(mut self, spacing: impl Into<Pixels>) -> Self {
        self.spacing = spacing.into().max(px(0.0));
        self
    }
}

/// Uniform-cell grid layout for [`ItemsRepeater`] and [`super::ItemsView`]
/// (`Microsoft.UI.Xaml.Controls.UniformGridLayout`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UniformGridLayout {
    /// Minimum item width in `epx` (defaults to `160 epx`).
    pub min_item_width: Pixels,
    /// Minimum item height in `epx` (defaults to `88 epx`).
    pub min_item_height: Pixels,
    /// Minimum horizontal spacing between columns (defaults to `8 epx`).
    pub min_column_spacing: Pixels,
    /// Minimum vertical spacing between rows (defaults to `8 epx`).
    pub min_row_spacing: Pixels,
    /// Optional hard cap on the number of items per row.
    pub maximum_rows_or_columns: Option<usize>,
}

impl Default for UniformGridLayout {
    fn default() -> Self {
        Self::new()
    }
}

impl UniformGridLayout {
    /// Creates a [`UniformGridLayout`] with WinUI 3 desktop defaults (`160 × 88 epx`, `8 epx` spacing).
    pub fn new() -> Self {
        Self {
            min_item_width: px(160.0),
            min_item_height: px(88.0),
            min_column_spacing: px(8.0),
            min_row_spacing: px(8.0),
            maximum_rows_or_columns: None,
        }
    }

    /// Sets the minimum cell width.
    pub fn min_item_width(mut self, width: impl Into<Pixels>) -> Self {
        self.min_item_width = width.into().max(px(16.0));
        self
    }

    /// Sets the minimum cell height.
    pub fn min_item_height(mut self, height: impl Into<Pixels>) -> Self {
        self.min_item_height = height.into().max(px(16.0));
        self
    }

    /// Sets horizontal spacing between columns.
    pub fn min_column_spacing(mut self, spacing: impl Into<Pixels>) -> Self {
        self.min_column_spacing = spacing.into().max(px(0.0));
        self
    }

    /// Sets vertical spacing between rows.
    pub fn min_row_spacing(mut self, spacing: impl Into<Pixels>) -> Self {
        self.min_row_spacing = spacing.into().max(px(0.0));
        self
    }

    /// Sets both column and row spacing uniformly.
    pub fn spacing(mut self, spacing: impl Into<Pixels>) -> Self {
        let s = spacing.into().max(px(0.0));
        self.min_column_spacing = s;
        self.min_row_spacing = s;
        self
    }

    /// Sets an explicit maximum number of columns per row.
    pub fn maximum_rows_or_columns(mut self, count: usize) -> Self {
        self.maximum_rows_or_columns = Some(count.max(1));
        self
    }

    /// Computes effective column count given an optional measured container width.
    pub(crate) fn effective_columns(
        &self,
        measured_width: Option<Pixels>,
        item_count: usize,
    ) -> usize {
        if let Some(max_cols) = self.maximum_rows_or_columns {
            if let Some(width) = measured_width {
                let w = f32::from(width);
                let iw = f32::from(self.min_item_width).max(1.0);
                let gap = f32::from(self.min_column_spacing).max(0.0);
                let fit = ((w + gap) / (iw + gap)).floor().max(1.0) as usize;
                return fit.min(max_cols).max(1);
            }
            return max_cols.max(1);
        }
        if let Some(width) = measured_width {
            let w = f32::from(width);
            let iw = f32::from(self.min_item_width).max(1.0);
            let gap = f32::from(self.min_column_spacing).max(0.0);
            ((w + gap) / (iw + gap)).floor().max(1.0) as usize
        } else {
            3.min(item_count.max(1))
        }
    }
}

/// Equal-height wrapping flow layout for [`ItemsRepeater`] and [`super::ItemsView`]
/// (`Microsoft.UI.Xaml.Controls.LinedFlowLayout`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LinedFlowLayout {
    /// Uniform height of every flow line in `epx` (defaults to `80 epx`).
    pub line_height: Pixels,
    /// Minimum horizontal spacing between items on the same line (defaults to `8 epx`).
    pub min_item_spacing: Pixels,
    /// Vertical spacing between adjacent lines (defaults to `8 epx`).
    pub line_spacing: Pixels,
    /// Optional explicit item count per line (used for deterministic row chunking & 2D keys).
    pub items_per_line: Option<usize>,
}

impl Default for LinedFlowLayout {
    fn default() -> Self {
        Self::new()
    }
}

impl LinedFlowLayout {
    /// Creates a [`LinedFlowLayout`] with `80 epx` line height and `8 epx` spacing.
    pub fn new() -> Self {
        Self {
            line_height: px(80.0),
            min_item_spacing: px(8.0),
            line_spacing: px(8.0),
            items_per_line: None,
        }
    }

    /// Sets the uniform line height.
    pub fn line_height(mut self, height: impl Into<Pixels>) -> Self {
        self.line_height = height.into().max(px(20.0));
        self
    }

    /// Sets the minimum horizontal spacing between items on a line.
    pub fn min_item_spacing(mut self, spacing: impl Into<Pixels>) -> Self {
        self.min_item_spacing = spacing.into().max(px(0.0));
        self
    }

    /// Sets the vertical spacing between lines.
    pub fn line_spacing(mut self, spacing: impl Into<Pixels>) -> Self {
        self.line_spacing = spacing.into().max(px(0.0));
        self
    }

    /// Sets an explicit number of items per line.
    pub fn items_per_line(mut self, count: usize) -> Self {
        self.items_per_line = Some(count.max(1));
        self
    }

    /// Computes effective items per line given an optional measured container width.
    pub(crate) fn effective_items_per_line(
        &self,
        measured_width: Option<Pixels>,
        item_count: usize,
    ) -> usize {
        if let Some(count) = self.items_per_line {
            return count.max(1);
        }
        if let Some(width) = measured_width {
            let w = f32::from(width);
            let approx_item = f32::from(self.line_height).max(80.0) * 1.5;
            let gap = f32::from(self.min_item_spacing).max(0.0);
            ((w + gap) / (approx_item + gap)).floor().max(1.0) as usize
        } else {
            4.min(item_count.max(1))
        }
    }
}

/// Pluggable layout strategy shared by [`ItemsRepeater`] and [`super::ItemsView`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ItemsRepeaterLayout {
    /// Linear vertical or horizontal stack ([`StackLayout`]).
    Stack(StackLayout),
    /// Uniform-sized responsive grid ([`UniformGridLayout`]).
    UniformGrid(UniformGridLayout),
    /// Equal-height wrapping flow lines ([`LinedFlowLayout`]).
    LinedFlow(LinedFlowLayout),
}

impl Default for ItemsRepeaterLayout {
    fn default() -> Self {
        Self::Stack(StackLayout::vertical())
    }
}

impl From<StackLayout> for ItemsRepeaterLayout {
    fn from(layout: StackLayout) -> Self {
        Self::Stack(layout)
    }
}

impl From<UniformGridLayout> for ItemsRepeaterLayout {
    fn from(layout: UniformGridLayout) -> Self {
        Self::UniformGrid(layout)
    }
}

impl From<LinedFlowLayout> for ItemsRepeaterLayout {
    fn from(layout: LinedFlowLayout) -> Self {
        Self::LinedFlow(layout)
    }
}

#[derive(Default)]
struct RepeaterMeasureState {
    measured_width: Option<Pixels>,
}

struct VirtualRepeaterHost {
    state: Rc<RepeaterRenderContext>,
}

impl Render for VirtualRepeaterHost {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

struct RepeaterRenderContext {
    repeater_id: ElementId,
    item_count: usize,
    item_keys: Option<Vec<SharedString>>,
    layout: ItemsRepeaterLayout,
    columns: usize,
    theme: WinUiTheme,
    item_builder: Option<IndexItemBuilder>,
    keyed_item_builder: Option<KeyedItemBuilder>,
}

impl RepeaterRenderContext {
    fn render_item(&self, ix: usize, window: &mut Window, cx: &mut App) -> AnyElement {
        let key = self
            .item_keys
            .as_ref()
            .and_then(|keys| keys.get(ix))
            .cloned()
            .unwrap_or_else(|| SharedString::from(ix.to_string()));
        let inner = if let Some(builder) = self.keyed_item_builder.as_ref() {
            builder(ix, &key, window, cx)
        } else if let Some(builder) = self.item_builder.as_ref() {
            builder(ix, window, cx)
        } else {
            div().into_any_element()
        };

        let wrapper_id = ElementId::Name(format!("{}-item-{key}", self.repeater_id).into());
        let mut wrapper = div().id(wrapper_id).test_support();
        match self.layout {
            ItemsRepeaterLayout::Stack(stack) => match stack.orientation {
                Axis::Vertical => wrapper = wrapper.w_full().flex_shrink_0(),
                Axis::Horizontal => wrapper = wrapper.flex_shrink_0(),
            },
            ItemsRepeaterLayout::UniformGrid(grid) => {
                wrapper = wrapper
                    .min_w(grid.min_item_width)
                    .min_h(grid.min_item_height)
                    .flex_1();
            }
            ItemsRepeaterLayout::LinedFlow(flow) => {
                wrapper = wrapper.h(flow.line_height).flex_shrink_0();
            }
        }
        wrapper.child(inner).into_any_element()
    }

    fn render_row(&self, row_ix: usize, window: &mut Window, cx: &mut App) -> AnyElement {
        let start = row_ix * self.columns;
        let end = (start + self.columns).min(self.item_count);
        let col_gap = match self.layout {
            ItemsRepeaterLayout::UniformGrid(g) => g.min_column_spacing,
            ItemsRepeaterLayout::LinedFlow(f) => f.min_item_spacing,
            ItemsRepeaterLayout::Stack(s) => s.spacing,
        };
        let mut children = Vec::with_capacity(end.saturating_sub(start));
        for ix in start..end {
            children.push(self.render_item(ix, window, cx));
        }
        row_for_direction(
            div().w_full().flex_shrink_0().gap(col_gap).items_stretch(),
            self.theme.layout.direction,
        )
        .children(children)
        .into_any_element()
    }
}

/// WinUI 3 `ItemsRepeater`: a layout-agnostic, data-driven, selection-free virtualized repeater.
///
/// Supports [`StackLayout`] (Vertical/Horizontal), [`UniformGridLayout`], and [`LinedFlowLayout`],
/// stable keyed item builders, and virtualized scrolling via `gpui_base::VirtualList` when
/// [`Self::max_height`] (or [`Self::max_width`] for horizontal stacks) is set.
#[derive(IntoElement)]
pub struct ItemsRepeater {
    id: ElementId,
    item_count: usize,
    item_keys: Option<Vec<SharedString>>,
    layout: ItemsRepeaterLayout,
    item_builder: Option<IndexItemBuilder>,
    keyed_item_builder: Option<KeyedItemBuilder>,
    item_extent: Option<Pixels>,
    max_height: Option<Pixels>,
    max_width: Option<Pixels>,
    scroll_handle: Option<VirtualListScrollHandle>,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
}

impl ItemsRepeater {
    /// Creates a new [`ItemsRepeater`] with a vertical [`StackLayout`].
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            item_count: 0,
            item_keys: None,
            layout: ItemsRepeaterLayout::default(),
            item_builder: None,
            keyed_item_builder: None,
            item_extent: None,
            max_height: None,
            max_width: None,
            scroll_handle: None,
            accessibility_label: None,
            accessibility_id: None,
        }
    }

    /// Sets the number of data items to materialize.
    pub fn item_count(mut self, count: usize) -> Self {
        self.item_count = count;
        self
    }

    /// Sets stable item keys (and updates `item_count` to match `keys.len()`).
    pub fn item_keys(mut self, keys: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        let keys: Vec<SharedString> = keys.into_iter().map(Into::into).collect();
        self.item_count = keys.len();
        self.item_keys = Some(keys);
        self
    }

    /// Sets the [`ItemsRepeaterLayout`] (`StackLayout`, `UniformGridLayout`, or `LinedFlowLayout`).
    pub fn layout(mut self, layout: impl Into<ItemsRepeaterLayout>) -> Self {
        self.layout = layout.into();
        self
    }

    /// Registers an index-based item builder invoked only for visible items when virtualized.
    pub fn item_builder(
        mut self,
        builder: impl Fn(usize, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.item_builder = Some(Rc::new(builder));
        self
    }

    /// Registers a keyed item builder receiving `(index, key)` for stable identity.
    pub fn keyed_item_builder(
        mut self,
        builder: impl Fn(usize, &SharedString, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.keyed_item_builder = Some(Rc::new(builder));
        self
    }

    /// Sets the estimated primary-axis extent per item for virtualized [`StackLayout`] sizing.
    pub fn item_extent(mut self, extent: impl Into<Pixels>) -> Self {
        self.item_extent = Some(extent.into().max(px(16.0)));
        self
    }

    /// Constrains viewport height and enables vertical `gpui_base::VirtualList` virtualization.
    pub fn max_height(mut self, height: impl Into<Pixels>) -> Self {
        self.max_height = Some(height.into());
        self
    }

    /// Constrains viewport width and enables horizontal `gpui_base::VirtualList` virtualization
    /// for horizontal [`StackLayout`]s.
    pub fn max_width(mut self, width: impl Into<Pixels>) -> Self {
        self.max_width = Some(width.into());
        self
    }

    /// Attaches a caller-owned [`VirtualListScrollHandle`].
    pub fn track_scroll(mut self, handle: &VirtualListScrollHandle) -> Self {
        self.scroll_handle = Some(handle.clone());
        self
    }

    /// Sets the accessible label for the repeater container.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` for the repeater container.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }
}

impl RenderOnce for ItemsRepeater {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = (*current_winui_theme(window, cx)).clone();
        let direction = theme.layout.direction;
        let metrics = theme.layout.metrics();

        let measure_state = window.use_keyed_state(
            ElementId::Name(format!("{}-repeater-measure", self.id).into()),
            cx,
            |_, _| RepeaterMeasureState::default(),
        );
        let measured_width = measure_state.read(cx).measured_width;

        let effective_columns = match self.layout {
            ItemsRepeaterLayout::Stack(_) => 1,
            ItemsRepeaterLayout::UniformGrid(g) => {
                g.effective_columns(measured_width, self.item_count)
            }
            ItemsRepeaterLayout::LinedFlow(f) => {
                f.effective_items_per_line(measured_width, self.item_count)
            }
        };

        let render_ctx = Rc::new(RepeaterRenderContext {
            repeater_id: self.id.clone(),
            item_count: self.item_count,
            item_keys: self.item_keys,
            layout: self.layout,
            columns: effective_columns,
            theme,
            item_builder: self.item_builder,
            keyed_item_builder: self.keyed_item_builder,
        });

        let needs_measure = matches!(
            self.layout,
            ItemsRepeaterLayout::UniformGrid(_) | ItemsRepeaterLayout::LinedFlow(_)
        );
        let state_for_probe = measure_state;
        let width_probe = needs_measure.then(|| {
            canvas(
                move |bounds, window, cx| {
                    let next_w = bounds.size.width;
                    if next_w > px(0.0) {
                        let changed = state_for_probe.update(cx, |s, _| {
                            let prev = s.measured_width.map(f32::from).unwrap_or(0.0);
                            if (prev - f32::from(next_w)).abs() > 1.0 {
                                s.measured_width = Some(next_w);
                                true
                            } else {
                                false
                            }
                        });
                        if changed {
                            window.refresh();
                        }
                    }
                    bounds
                },
                |_, _, _, _| {},
            )
            .w_full()
            .h(px(0.0))
        });

        let container = apply_a11y(
            div().id(self.id.clone()).test_support(),
            Role::Group,
            self.accessibility_label,
            None,
            self.accessibility_id,
        )
        .relative()
        .w_full();

        match self.layout {
            ItemsRepeaterLayout::Stack(stack) if stack.orientation == Axis::Vertical => {
                if let Some(max_height) = self.max_height {
                    let row_h = self
                        .item_extent
                        .unwrap_or_else(|| px(metrics.list_item_height));
                    let scroll_handle = self.scroll_handle.unwrap_or_else(|| {
                        window
                            .use_keyed_state(
                                ElementId::Name(format!("{}-repeater-scroll", self.id).into()),
                                cx,
                                |_, _| VirtualListScrollHandle::new(),
                            )
                            .read(cx)
                            .clone()
                    });
                    let host = window.use_keyed_state(
                        ElementId::Name(format!("{}-repeater-vhost", self.id).into()),
                        cx,
                        |_, _| VirtualRepeaterHost {
                            state: render_ctx.clone(),
                        },
                    );
                    host.update(cx, |h, _| {
                        h.state = render_ctx.clone();
                    });
                    let sizes: Rc<Vec<Size<Pixels>>> = Rc::new(
                        (0..self.item_count)
                            .map(|_| size(px(320.0), row_h))
                            .collect(),
                    );
                    let vlist = v_virtual_list(
                        host,
                        ElementId::Name(format!("{}-repeater-vlist", self.id).into()),
                        sizes,
                        |host, range, window, cx| {
                            let st = host.state.clone();
                            range.map(|ix| st.render_item(ix, window, cx)).collect()
                        },
                    )
                    .track_scroll(&scroll_handle)
                    .with_sizing_behavior(ListSizingBehavior::Infer)
                    .size_full()
                    .gap(stack.spacing);

                    let scrollbar = Scrollbar::vertical(&scroll_handle).id(ElementId::Name(
                        format!("{}-repeater-scrollbar", self.id).into(),
                    ));

                    container
                        .h(max_height)
                        .overflow_hidden()
                        .child(vlist)
                        .when(self.item_count > 0, |this| this.child(scrollbar))
                } else {
                    let mut items = Vec::with_capacity(self.item_count);
                    for ix in 0..self.item_count {
                        items.push(render_ctx.render_item(ix, window, cx));
                    }
                    container
                        .flex()
                        .flex_col()
                        .gap(stack.spacing)
                        .children(items)
                }
            }
            ItemsRepeaterLayout::Stack(stack) => {
                if let Some(max_width) = self.max_width {
                    let item_w = self.item_extent.unwrap_or(px(140.0));
                    let scroll_handle = self.scroll_handle.unwrap_or_else(|| {
                        window
                            .use_keyed_state(
                                ElementId::Name(format!("{}-repeater-hscroll", self.id).into()),
                                cx,
                                |_, _| VirtualListScrollHandle::new(),
                            )
                            .read(cx)
                            .clone()
                    });
                    let host = window.use_keyed_state(
                        ElementId::Name(format!("{}-repeater-hvhost", self.id).into()),
                        cx,
                        |_, _| VirtualRepeaterHost {
                            state: render_ctx.clone(),
                        },
                    );
                    host.update(cx, |h, _| {
                        h.state = render_ctx.clone();
                    });
                    let sizes: Rc<Vec<Size<Pixels>>> = Rc::new(
                        (0..self.item_count)
                            .map(|_| size(item_w, px(metrics.list_item_height)))
                            .collect(),
                    );
                    let hlist = h_virtual_list(
                        host,
                        ElementId::Name(format!("{}-repeater-hlist", self.id).into()),
                        sizes,
                        |host, range, window, cx| {
                            let st = host.state.clone();
                            range.map(|ix| st.render_item(ix, window, cx)).collect()
                        },
                    )
                    .track_scroll(&scroll_handle)
                    .with_sizing_behavior(ListSizingBehavior::Infer)
                    .size_full()
                    .gap(stack.spacing);

                    let scrollbar = Scrollbar::horizontal(&scroll_handle).id(ElementId::Name(
                        format!("{}-repeater-hscrollbar", self.id).into(),
                    ));

                    container
                        .w(max_width)
                        .h(self
                            .max_height
                            .unwrap_or(px(metrics.list_item_height + 16.0)))
                        .overflow_hidden()
                        .child(hlist)
                        .when(self.item_count > 0, |this| this.child(scrollbar))
                } else {
                    let mut items = Vec::with_capacity(self.item_count);
                    for ix in 0..self.item_count {
                        items.push(render_ctx.render_item(ix, window, cx));
                    }
                    row_for_direction(container.gap(stack.spacing).items_center(), direction)
                        .children(items)
                }
            }
            ItemsRepeaterLayout::UniformGrid(grid) => {
                let row_count = self.item_count.div_ceil(effective_columns);
                if let Some(max_height) = self.max_height {
                    let scroll_handle = self.scroll_handle.unwrap_or_else(|| {
                        window
                            .use_keyed_state(
                                ElementId::Name(format!("{}-repeater-gscroll", self.id).into()),
                                cx,
                                |_, _| VirtualListScrollHandle::new(),
                            )
                            .read(cx)
                            .clone()
                    });
                    let host = window.use_keyed_state(
                        ElementId::Name(format!("{}-repeater-gvhost", self.id).into()),
                        cx,
                        |_, _| VirtualRepeaterHost {
                            state: render_ctx.clone(),
                        },
                    );
                    host.update(cx, |h, _| {
                        h.state = render_ctx.clone();
                    });
                    let row_w = grid.min_item_width * effective_columns as f32
                        + grid.min_column_spacing * effective_columns.saturating_sub(1) as f32;
                    let sizes: Rc<Vec<Size<Pixels>>> = Rc::new(
                        (0..row_count)
                            .map(|_| size(row_w, grid.min_item_height))
                            .collect(),
                    );
                    let vlist = v_virtual_list(
                        host,
                        ElementId::Name(format!("{}-repeater-gvlist", self.id).into()),
                        sizes,
                        |host, range, window, cx| {
                            let st = host.state.clone();
                            range
                                .map(|row_ix| st.render_row(row_ix, window, cx))
                                .collect()
                        },
                    )
                    .track_scroll(&scroll_handle)
                    .with_sizing_behavior(ListSizingBehavior::Infer)
                    .size_full()
                    .gap(grid.min_row_spacing);

                    let scrollbar = Scrollbar::vertical(&scroll_handle).id(ElementId::Name(
                        format!("{}-repeater-gscrollbar", self.id).into(),
                    ));

                    container
                        .h(max_height)
                        .overflow_hidden()
                        .flex()
                        .flex_col()
                        .children(width_probe)
                        .child(
                            div()
                                .relative()
                                .flex_1()
                                .min_h_0()
                                .w_full()
                                .child(vlist)
                                .when(row_count > 0, |this| this.child(scrollbar)),
                        )
                } else {
                    let mut rows = Vec::with_capacity(row_count);
                    for row_ix in 0..row_count {
                        rows.push(render_ctx.render_row(row_ix, window, cx));
                    }
                    container
                        .flex()
                        .flex_col()
                        .gap(grid.min_row_spacing)
                        .children(width_probe)
                        .children(rows)
                }
            }
            ItemsRepeaterLayout::LinedFlow(flow) => {
                let line_count = self.item_count.div_ceil(effective_columns);
                if let Some(max_height) = self.max_height {
                    let scroll_handle = self.scroll_handle.unwrap_or_else(|| {
                        window
                            .use_keyed_state(
                                ElementId::Name(format!("{}-repeater-fscroll", self.id).into()),
                                cx,
                                |_, _| VirtualListScrollHandle::new(),
                            )
                            .read(cx)
                            .clone()
                    });
                    let host = window.use_keyed_state(
                        ElementId::Name(format!("{}-repeater-fvhost", self.id).into()),
                        cx,
                        |_, _| VirtualRepeaterHost {
                            state: render_ctx.clone(),
                        },
                    );
                    host.update(cx, |h, _| {
                        h.state = render_ctx.clone();
                    });
                    let sizes: Rc<Vec<Size<Pixels>>> = Rc::new(
                        (0..line_count)
                            .map(|_| size(px(480.0), flow.line_height))
                            .collect(),
                    );
                    let vlist = v_virtual_list(
                        host,
                        ElementId::Name(format!("{}-repeater-fvlist", self.id).into()),
                        sizes,
                        |host, range, window, cx| {
                            let st = host.state.clone();
                            range
                                .map(|line_ix| st.render_row(line_ix, window, cx))
                                .collect()
                        },
                    )
                    .track_scroll(&scroll_handle)
                    .with_sizing_behavior(ListSizingBehavior::Infer)
                    .size_full()
                    .gap(flow.line_spacing);

                    let scrollbar = Scrollbar::vertical(&scroll_handle).id(ElementId::Name(
                        format!("{}-repeater-fscrollbar", self.id).into(),
                    ));

                    container
                        .h(max_height)
                        .overflow_hidden()
                        .flex()
                        .flex_col()
                        .children(width_probe)
                        .child(
                            div()
                                .relative()
                                .flex_1()
                                .min_h_0()
                                .w_full()
                                .child(vlist)
                                .when(line_count > 0, |this| this.child(scrollbar)),
                        )
                } else if flow.items_per_line.is_some() {
                    let mut lines = Vec::with_capacity(line_count);
                    for line_ix in 0..line_count {
                        lines.push(render_ctx.render_row(line_ix, window, cx));
                    }
                    container
                        .flex()
                        .flex_col()
                        .gap(flow.line_spacing)
                        .children(lines)
                } else {
                    let mut items = Vec::with_capacity(self.item_count);
                    for ix in 0..self.item_count {
                        items.push(render_ctx.render_item(ix, window, cx));
                    }
                    container.flex().flex_col().children(width_probe).child(
                        row_for_direction(
                            div()
                                .w_full()
                                .flex_wrap()
                                .gap_x(flow.min_item_spacing)
                                .gap_y(flow.line_spacing),
                            direction,
                        )
                        .children(items),
                    )
                }
            }
        }
    }
}
