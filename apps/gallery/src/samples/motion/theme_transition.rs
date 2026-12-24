//! Port of WinUI-Gallery `Samples/ThemeTransition/ThemeTransitionPage.xaml`:
//! `EntranceThemeTransition`, `RepositionThemeTransition`, `ContentThemeTransition`,
//! `AddDeleteThemeTransition`, and `PopupThemeTransition`.

use std::time::Duration;

use gpui::{
    AnyView, App, AppContext, Context, FocusHandle, IntoElement, ParentElement, Render,
    SharedString, Styled, Window, div, point, prelude::FluentBuilder, px,
};
use gpui_winui::{
    Button, ListView, SelectionMode, Shape, active_theme,
    common::overlay::{FlyoutHost, FlyoutShowMode, OverlayMotion},
    paint::hsla,
    text::{TextSpec, TypeRamp},
    theme::keys,
};

use super::support::{
    ENTRANCE_OFFSET, Entrance, PVL_STAGGER_DELAY, PVL_TRANSLATE_CURVE, PVL_TRANSLATE_DURATION,
    Tween, named, pvl_fade_duration,
};
use crate::{control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(ThemeTransitionPage::new).into()
}

struct ThemeTransitionPage {
    /// `EntranceStackPanel` children.
    entrance: Vec<Entrance>,
    middle_visible: bool,
    /// The blue rectangle's `RepositionThemeTransition` offset.
    reposition: Tween,
    content: Vec<SharedString>,
    content_entrance: Entrance,
    add_remove: Vec<(SharedString, Option<Tween>)>,
    item_count: usize,
    /// The vertical offset the remaining items reposition from after a delete.
    delete_shift: Tween,
    popup_open: bool,
    show_popup: FocusHandle,
    close_popup: FocusHandle,
}

impl ThemeTransitionPage {
    fn new(cx: &mut Context<Self>) -> Self {
        let mut page = Self {
            entrance: Vec::new(),
            middle_visible: true,
            reposition: Tween::new(0.0),
            content: Vec::new(),
            content_entrance: Entrance::start(ENTRANCE_OFFSET, Duration::ZERO, cx),
            add_remove: Vec::new(),
            item_count: 10,
            delete_shift: Tween::new(0.0),
            popup_open: false,
            show_popup: cx.focus_handle(),
            close_popup: cx.focus_handle(),
        };
        page.add_rectangles(5, cx);
        for i in 0..page.item_count {
            page.add_remove.push((format!("Item {i}").into(), None));
        }
        page.set_content(false, cx);
        page
    }

    /// `EntranceAddButton_Click`: the stagger function delays each new child.
    fn add_rectangles(&mut self, count: usize, cx: &App) {
        for i in 0..count {
            self.entrance.push(Entrance::start(
                ENTRANCE_OFFSET,
                PVL_STAGGER_DELAY * i as u32,
                cx,
            ));
        }
    }

    /// `AddItemsToContentListView`.
    fn set_content(&mut self, show_different_content: bool, cx: &App) {
        self.content = (0..5)
            .map(|i| {
                if show_different_content {
                    format!("Updated content {i}").into()
                } else {
                    format!("Item {i}").into()
                }
            })
            .collect();
        self.content_entrance = Entrance::start(ENTRANCE_OFFSET, Duration::ZERO, cx);
    }

    /// `AddButton_Click`.
    fn add_item(&mut self, cx: &App) {
        let mut fade = Tween::new(1.0);
        fade.animate(
            0.0,
            1.0,
            pvl_fade_duration(cx),
            super::support::Curve::Linear,
        );
        self.add_remove
            .push((format!("New Item {}", self.item_count).into(), Some(fade)));
        self.item_count += 1;
    }

    /// `DeleteButton_Click`: the items below the deleted one move up into place.
    fn delete_item(&mut self, cx: &App) {
        if self.add_remove.is_empty() {
            return;
        }
        self.add_remove.remove(0);
        let height = active_theme(cx).double(keys::LIST_VIEW_ITEM_MIN_HEIGHT) as f32;
        self.delete_shift
            .animate(height, 0.0, PVL_TRANSLATE_DURATION, PVL_TRANSLATE_CURVE);
    }
}

/// A `Rectangle` with a solid fill.
fn rectangle(width: f32, height: f32, color: &str) -> gpui::Div {
    div()
        .flex_none()
        .w(px(width))
        .h(px(height))
        .m(px(5.0))
        .bg(hsla(named(color)))
}

/// A column of `HorizontalAlignment="Stretch"` buttons.
fn buttons(children: impl IntoIterator<Item = Button>) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .children(children.into_iter().map(|button| button.stretch(true)))
}

impl Render for ThemeTransitionPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let source = include_str!("theme_transition.rs");
        let theme = active_theme(cx).clone();

        // The rectangles stretch vertically, so their 50 px is centered.
        // The example clips the rectangles that do not fit.
        let mut entrance_panel = div().my_auto().flex().max_w_full().overflow_x_hidden();
        for entrance in &self.entrance {
            entrance_panel = entrance_panel.child(entrance.apply(
                rectangle(50.0, 50.0, "LightBlue"),
                false,
                window,
                cx,
            ));
        }
        let on = |f: fn(&mut Self, &mut Window, &mut Context<Self>)| {
            let entity = entity.clone();
            move |_: &gpui::ClickEvent, window: &mut Window, cx: &mut App| {
                entity.update(cx, |page, cx| {
                    f(page, window, cx);
                    cx.notify();
                })
            }
        };

        let shift = self.reposition.sample(window, cx);
        let reposition = div()
            .flex()
            .child(rectangle(75.0, 75.0, "Red"))
            .when(self.middle_visible, |row| {
                row.child(rectangle(75.0, 75.0, "Green"))
            })
            .child(rectangle(75.0, 75.0, "Blue").relative().left(px(shift)));

        let content_items = self.content.clone();
        let content_offset = self.content_entrance.offset.sample(window, cx);
        let content_opacity = self.content_entrance.opacity.sample(window, cx);
        let content = ListView::new("ContentList", content_items.len(), move |ix, _, _| {
            div()
                .relative()
                .left(px(content_offset))
                .opacity(content_opacity)
                .child(content_items[ix].clone())
                .into_any_element()
        })
        .item_label({
            let items = self.content.clone();
            move |ix| items[ix].clone().into()
        })
        .selection_mode(SelectionMode::Single);

        let delete_shift = self.delete_shift.sample(window, cx);
        let items: Vec<(SharedString, f32)> = self
            .add_remove
            .iter()
            .map(|(text, fade)| {
                (
                    text.clone(),
                    fade.map(|fade| fade.sample(window, cx)).unwrap_or(1.0),
                )
            })
            .collect();
        let labels: Vec<SharedString> = items.iter().map(|(text, _)| text.clone()).collect();
        let add_remove = ListView::new("AddRemoveListView", items.len(), move |ix, _, _| {
            div()
                .relative()
                .top(px(delete_shift))
                .opacity(items[ix].1)
                .child(items[ix].0.clone())
                .into_any_element()
        })
        .item_label(move |ix| labels[ix].clone());

        // ExamplePopup: Margin="-75", an ellipse with a text and a close button.
        let segoe = TextSpec::ramp(&theme, TypeRamp::Body);
        let close_focus = self.close_popup.clone();
        let popup_content = {
            let close = on(|page, window, cx| {
                page.popup_open = false;
                page.show_popup.focus(window, cx);
            });
            let fill = theme.brush(keys::FLYOUT_BACKGROUND_THEME_BRUSH);
            let stroke = theme.brush(keys::SYSTEM_CONTROL_FOREGROUND_CHROME_GRAY_BRUSH);
            let window_line_height = segoe.line_height(window);
            move |_: &_, _: &mut Window, _: &mut App| {
                div()
                    .relative()
                    .size(px(200.0))
                    .child(
                        div().absolute().inset_0().child(
                            Shape::ellipse()
                                .w(px(200.0))
                                .h(px(200.0))
                                .fill(fill)
                                .stroke(stroke)
                                .stroke_thickness(2.0),
                        ),
                    )
                    .child(
                        div()
                            .absolute()
                            .inset_0()
                            .flex()
                            .flex_col()
                            .justify_center()
                            .items_center()
                            .child(
                                div()
                                    .w(px(200.0 - 48.0))
                                    .m(px(12.0))
                                    .font_family("Segoe UI")
                                    .text_size(segoe.size)
                                    .line_height(window_line_height)
                                    .text_center()
                                    .child("This is a popup using PopupThemeTransition"),
                            )
                            .child(
                                Button::new("ClosePopupButton")
                                    .content("Close Popup")
                                    .track_focus(&close_focus)
                                    .on_click(close),
                            ),
                    )
            }
        };
        let popup = FlyoutHost::new("ExamplePopup")
            .motion(OverlayMotion::Popup)
            .show_mode(FlyoutShowMode::Transient)
            .light_dismiss(false)
            .role(gpui::Role::Group)
            .offset(point(px(-75.0), px(-75.0)))
            .open(self.popup_open)
            .content(popup_content);

        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "entrance",
                    sample_definition!(
                        "ThemeTransition/EntrancethemetransitionAddingItemsYour.txt"
                    ),
                )
                .example(entrance_panel)
                .options(buttons([
                    Button::new("add-one")
                        .content("Add one")
                        .on_click(on(|page, _, cx| page.add_rectangles(1, cx))),
                    Button::new("add-five")
                        .content("Add five")
                        .on_click(on(|page, _, cx| page.add_rectangles(5, cx))),
                    Button::new("clear-all")
                        .content("Clear all")
                        .on_click(on(|page, _, _| page.entrance.clear())),
                ]))
                .source(source),
            )
            .child(
                ControlExample::new(
                    "reposition",
                    sample_definition!(
                        "ThemeTransition/RepositionthemetransitionReactLayoutChanges.txt"
                    ),
                )
                .example(reposition)
                .options(
                    Button::new("reposition-button")
                        .content("Reposition")
                        .on_click(on(|page, _, _| {
                            // MiddleElement's slot: Width="75" plus Margin="5" on each side.
                            let slot = 85.0;
                            page.middle_visible = !page.middle_visible;
                            let from = if page.middle_visible { -slot } else { slot };
                            page.reposition.animate(
                                from,
                                0.0,
                                PVL_TRANSLATE_DURATION,
                                PVL_TRANSLATE_CURVE,
                            );
                        })),
                )
                .source(source),
            )
            .child(
                ControlExample::new(
                    "content",
                    sample_definition!(
                        "ThemeTransition/ContentthemetransitionAnimateContentRefreshes.txt"
                    ),
                )
                .example(div().w_full().child(content))
                .options(
                    Button::new("refresh")
                        .content("Refresh data")
                        .on_click(on(|page, _, cx| page.set_content(true, cx))),
                )
                .source(source),
            )
            .child(
                ControlExample::new(
                    "add-delete",
                    sample_definition!(
                        "ThemeTransition/AdddeletethemetransitionAnimateAddingRemoving.txt"
                    ),
                )
                .example(div().w_full().child(add_remove))
                .options(buttons([
                    Button::new("add")
                        .content("Add")
                        .on_click(on(|page, _, cx| page.add_item(cx))),
                    Button::new("delete")
                        .content("Delete")
                        .on_click(on(|page, _, cx| page.delete_item(cx))),
                    Button::new("add-and-delete")
                        .content("Add and Del")
                        .on_click(on(|page, _, cx| {
                            page.add_item(cx);
                            page.delete_item(cx);
                        })),
                ]))
                .source(source),
            )
            .child(
                ControlExample::new(
                    "popup",
                    sample_definition!(
                        "ThemeTransition/PopupthemetransitionAnimateOpeningClosing.txt"
                    ),
                )
                .example(
                    div()
                        .child(
                            Button::new("ShowPopupButton")
                                .content("Show Popup")
                                .track_focus(&self.show_popup)
                                .on_click(on(|page, window, cx| {
                                    page.popup_open = true;
                                    page.close_popup.focus(window, cx);
                                })),
                        )
                        .child(popup),
                )
                .source(source),
            )
    }
}
