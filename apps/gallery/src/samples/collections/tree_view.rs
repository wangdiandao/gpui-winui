//! Port of WinUI-Gallery `Samples/TreeView/TreeViewPage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ObjectFit, ParentElement, Render, SharedString,
    Styled, StyledImage, Window, div, img, px,
};
use gpui_winui::{
    SelectionMode, TreeView, TreeViewNode, active_theme,
    paint::{BackgroundSizing, Chrome},
    text::TextSpec,
    theme::{Brush, CornerRadius, Thickness, keys},
};

use super::data::media;
use crate::{control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| TreeViewPage::default()).into()
}

#[derive(Default)]
struct TreeViewPage {
    selected: [Vec<SharedString>; 4],
}

/// `InitializeSampleTreeView`.
fn sample_nodes() -> Vec<TreeViewNode> {
    vec![
        TreeViewNode::new("work", "Work Documents")
            .expanded(true)
            .child(TreeViewNode::new("spec", "XYZ Functional Spec"))
            .child(TreeViewNode::new("schedule", "Feature Schedule")),
        TreeViewNode::new("personal", "Personal Documents")
            .expanded(true)
            .child(
                TreeViewNode::new("remodel", "Home Remodel")
                    .expanded(true)
                    .child(TreeViewNode::new("contractor", "Contractor Contact Info"))
                    .child(TreeViewNode::new("paint", "Paint Color Scheme")),
            ),
    ]
}

/// `GetData`: (name, is folder, children).
const DATA: [(&str, &[&str]); 2] = [
    ("Documents", &["ProjectProposal", "BudgetReport"]),
    ("Projects", &["Project Plan"]),
];

fn data_nodes(templated: bool) -> Vec<TreeViewNode> {
    DATA.iter()
        .map(|(folder, files)| {
            let node =
                TreeViewNode::new(*folder, *folder)
                    .expanded(true)
                    .children(files.iter().map(|file| {
                        let node = TreeViewNode::new(*file, *file);
                        if templated {
                            // FileTemplate: FontIcon U+E8A5, a 10 px spacer, the name.
                            node.content(move |_, cx| {
                                let symbol = TextSpec::symbol(active_theme(cx), 20.0);
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .child(
                                        div()
                                            .font(symbol.font())
                                            .text_size(symbol.size)
                                            .child("\u{E8A5}"),
                                    )
                                    .child(div().mr(px(10.0)))
                                    .child(*file)
                                    .into_any_element()
                            })
                        } else {
                            node
                        }
                    }));
            if templated {
                // FolderTemplate: folder.png (Width 20), a 10 px spacer, the name.
                node.content(move |_, _| {
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .child(
                            img(media("folder.png"))
                                .w(px(20.0))
                                .object_fit(ObjectFit::Contain),
                        )
                        .child(div().mr(px(10.0)))
                        .child(*folder)
                        .into_any_element()
                })
            } else {
                node
            }
        })
        .collect()
}

impl TreeViewPage {
    fn example(
        &self,
        id: &'static str,
        slot: usize,
        nodes: Vec<TreeViewNode>,
        mode: SelectionMode,
        height: f32,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let entity = cx.entity();
        // Grid BorderBrush="{ThemeResource TextControlBorderBrush}" (a gradient).
        let chrome = Chrome {
            background: Brush::Solid(Default::default()),
            background_sizing: BackgroundSizing::InnerBorderEdge,
            border_brush: active_theme(cx).brush(keys::TEXT_CONTROL_BORDER_BRUSH),
            border_thickness: Thickness::uniform(1.0),
            corner_radius: CornerRadius::default(),
        };
        div()
            .relative()
            .h(px(height))
            .p(px(1.0))
            .child(
                gpui::canvas(
                    |_, _, _| {},
                    move |bounds, _, window, _| chrome.paint(bounds, window),
                )
                .absolute()
                .inset_0()
                .size_full(),
            )
            .flex()
            .flex_col()
            .items_center()
            .child(
                TreeView::new(id, nodes)
                    .selection_mode(mode)
                    .selected(self.selected[slot].clone())
                    .on_selection_changed(move |keys, _, cx| {
                        let keys = keys.to_vec();
                        entity.update(cx, |page, cx| {
                            page.selected[slot] = keys;
                            cx.notify();
                        })
                    })
                    .min_w(px(345.0))
                    .max_h(px(400.0))
                    .mt(px(12.0)),
            )
    }
}

impl Render for TreeViewPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "treeview-1",
                    sample_definition!("TreeView/SimpleTreeviewDragDrop.txt"),
                )
                .example(self.example(
                    "sampleTreeView",
                    0,
                    sample_nodes(),
                    SelectionMode::Single,
                    280.0,
                    cx,
                ))
                .source(include_str!("tree_view.rs")),
            )
            .child(
                ControlExample::new(
                    "treeview-2",
                    sample_definition!("TreeView/TreeviewMultiSelectionEnabled.txt"),
                )
                .example(self.example(
                    "sampleTreeView2",
                    1,
                    sample_nodes(),
                    SelectionMode::Multiple,
                    280.0,
                    cx,
                )),
            )
            .child(
                ControlExample::new(
                    "treeview-3",
                    sample_definition!("TreeView/TreeviewDatabindingItemsource.txt"),
                )
                .example(self.example(
                    "TreeView1",
                    2,
                    data_nodes(false),
                    SelectionMode::Single,
                    200.0,
                    cx,
                )),
            )
            .child(
                ControlExample::new(
                    "treeview-4",
                    sample_definition!("TreeView/TreeviewItemtemplateselector.txt"),
                )
                .example(self.example(
                    "FileTree",
                    3,
                    data_nodes(true),
                    SelectionMode::Single,
                    200.0,
                    cx,
                )),
            )
    }
}
