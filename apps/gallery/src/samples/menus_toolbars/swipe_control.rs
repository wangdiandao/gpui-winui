//! Port of WinUI-Gallery `Samples/SwipeControl/SwipeControlPage.xaml`.

use std::{path::Path, rc::Rc};

use gpui::{
    AnyView, App, AppContext, Context, Entity, IntoElement, ParentElement, Render, SharedString,
    Styled, Window, div, img, px,
};
use gpui_winui::{
    AppBarIcon, ListView, SwipeBehaviorOnInvoked, SwipeControl, SwipeItem, SwipeItems, SwipeMode,
    active_theme,
    icons::Glyph,
    text::TextSpec,
    theme::{Brush, Color, GradientMapping, GradientStop, LinearGradient, Point, Thickness, keys},
};

use crate::{catalog::GALLERY_ROOT, control_example::ControlExample, sample_definition};

/// `SwipeControl Width="500" Height="68" Margin="12"`.
const SWIPE_WIDTH: f32 = 500.0;
const SWIPE_HEIGHT: f32 = 68.0;
const SWIPE_MARGIN: f32 = 12.0;

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| SwipeControlPage {
        accepted: false,
        flagged: false,
        accept_touched: false,
        flag_touched: false,
        archived: false,
        items: [
            "Swipe Item 1",
            "Swipe Item 2",
            "Swipe Item 3",
            "Swipe Item 4",
        ]
        .map(SharedString::from)
        .to_vec(),
    })
    .into()
}

struct SwipeControlPage {
    accepted: bool,
    flagged: bool,
    /// The handlers replace the items' resource icons with new `FontIconSource`s.
    accept_touched: bool,
    flag_touched: bool,
    archived: bool,
    items: Vec<SharedString>,
}

impl SwipeControlPage {
    /// `CheckAcceptFlagBool`.
    fn reveal_text(&self) -> &'static str {
        match (self.accepted, self.flagged) {
            (true, false) => "Swipe Right - Accepted",
            (true, true) => "Swipe Right - Accepted & Flagged",
            (false, true) => "Swipe Right - Flagged",
            (false, false) => "Swipe Right",
        }
    }
}

fn update(entity: &Entity<SwipeControlPage>, cx: &mut App, f: impl FnOnce(&mut SwipeControlPage)) {
    entity.update(cx, |page, cx| {
        f(page);
        cx.notify();
    });
}

fn glyph(code: char) -> impl Fn() -> AppBarIcon + 'static {
    move || AppBarIcon::Symbol(Glyph::new(code))
}

/// A `TextBlock Margin="12"` centered in the control.
fn label(text: impl Into<SharedString>) -> impl IntoElement {
    div().flex().justify_center().m(px(12.0)).child(text.into())
}

/// The examples' `SwipeControl`: 500 × 68 with a `ButtonBackground` border.
fn swipe(id: &'static str, cx: &App) -> SwipeControl {
    SwipeControl::new(id)
        .w(px(SWIPE_WIDTH))
        .h(px(SWIPE_HEIGHT))
        .m(px(SWIPE_MARGIN))
        .border(
            active_theme(cx).brush(keys::BUTTON_BACKGROUND),
            Thickness::uniform(1.0),
        )
}

impl Render for SwipeControlPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let theme = active_theme(cx).clone();
        let button_background = theme.brush(keys::BUTTON_BACKGROUND_THEME_BRUSH);
        let app_bar_foreground = theme.color(keys::APP_BAR_ITEM_FOREGROUND_THEME_BRUSH);

        // 1. Reveal: Accept and Flag, which change their own text and icon.
        let accept = {
            let entity = entity.clone();
            let (text, code) = match (self.accepted, self.accept_touched) {
                (true, _) => ("Cancel", '\u{E711}'),
                (false, true) => ("Accept", '\u{E10B}'),
                (false, false) => ("Accept", '\u{E8FB}'),
            };
            SwipeItem::new(text)
                .icon(glyph(code))
                .background(button_background.clone())
                .foreground(app_bar_foreground)
                .on_invoked(move |_, cx| {
                    update(&entity, cx, |page| {
                        page.accepted = !page.accepted;
                        page.accept_touched = true;
                    })
                })
        };
        let flag = {
            let entity = entity.clone();
            let (text, code) = match (self.flagged, self.flag_touched) {
                (true, _) => ("Unmark", '\u{EB4B}'),
                (false, true) => ("Flag", '\u{E129}'),
                (false, false) => ("Flag", '\u{E7C1}'),
            };
            SwipeItem::new(text)
                .icon(glyph(code))
                .background(button_background.clone())
                .foreground(app_bar_foreground)
                .on_invoked(move |_, cx| {
                    update(&entity, cx, |page| {
                        page.flagged = !page.flagged;
                        page.flag_touched = true;
                    })
                })
        };
        let example1 = swipe("Swipe1", cx)
            .left_items(SwipeItems::new(SwipeMode::Reveal).item(accept).item(flag))
            .content(label(self.reveal_text()));

        // 2. Execute: Archive.
        let archive = {
            let entity = entity.clone();
            SwipeItem::new("Archive")
                .icon(glyph('\u{E7B8}'))
                .behavior_on_invoked(SwipeBehaviorOnInvoked::Close)
                .on_invoked(move |_, cx| update(&entity, cx, |page| page.archived = !page.archived))
        };
        let example2 = swipe("Swipe2", cx)
            .right_items(SwipeItems::new(SwipeMode::Execute).item(archive))
            .content(label(if self.archived {
                "Archived - Swipe Left"
            } else {
                "Swipe Left"
            }));

        // 3. A ListView whose items are SwipeControls.
        let white = Color::from_argb(0xFFFF_FFFF);
        let items = Rc::new(self.items.clone());
        let list_entity = entity.clone();
        let list_theme = theme.clone();
        let labels = items.clone();
        let example3 = ListView::new("lv", items.len(), move |index, window, _| {
            let text = items[index].clone();
            let delete_entity = list_entity.clone();
            let delete_text = text.clone();
            let large = TextSpec::control(&list_theme).with_size(24.0);
            SwipeControl::new(("ListSwipe", index))
                .h(px(SWIPE_HEIGHT))
                .min_w(px(200.0))
                .border(
                    list_theme.brush(keys::BUTTON_BACKGROUND),
                    Thickness::new(0.0, 1.0, 0.0, 0.0),
                )
                .left_items(
                    SwipeItems::new(SwipeMode::Reveal)
                        .item(
                            SwipeItem::new("Reply All")
                                .icon(glyph('\u{E8C2}'))
                                .background(Brush::Solid(Color::from_argb(0xFF3E_6FA7)))
                                .foreground(white),
                        )
                        .item(
                            SwipeItem::new("Open")
                                .icon(glyph('\u{E8C3}'))
                                .background(Brush::Solid(Color::from_argb(0xFFFF_9501)))
                                .foreground(white),
                        ),
                )
                .right_items(
                    SwipeItems::new(SwipeMode::Execute).item(
                        SwipeItem::new("Delete")
                            .icon(glyph('\u{E74D}'))
                            // XAML `Red`.
                            .background(Brush::Solid(Color::from_argb(0xFFFF_0000)))
                            .on_invoked(move |_, cx| {
                                let text = delete_text.clone();
                                update(&delete_entity, cx, |page| page.items.retain(|i| *i != text))
                            }),
                    ),
                )
                .content(
                    div()
                        .m(px(12.0))
                        .font(large.font())
                        .text_size(large.size)
                        .line_height(large.line_height(window))
                        .child(text),
                )
                .into_any_element()
        })
        .item_label(move |index| labels[index].clone().into())
        .item_padding(Thickness::default())
        .w(px(800.0))
        // XAML clips the list at the edge of the example.
        .max_w_full()
        .min_w(px(200.0))
        .h(px(300.0))
        .m(px(12.0));

        // 4. Execute with a gradient background.
        let gradient = Brush::LinearGradient(LinearGradient {
            start: Point { x: 0.0, y: 0.5 },
            end: Point { x: 1.0, y: 0.5 },
            mapping: GradientMapping::RelativeToBoundingBox,
            stops: vec![
                GradientStop {
                    offset: 0.0,
                    color: Color::from_argb(0xFF89_90F9),
                },
                GradientStop {
                    offset: 0.5,
                    color: Color::from_argb(0xFF5B_66FB),
                },
                GradientStop {
                    offset: 1.0,
                    color: Color::from_argb(0xFF5C_1DF4),
                },
            ],
            relative_transform: None,
            opacity: 1.0,
        });
        let example4 = swipe("Swipe4", cx)
            .right_items(
                SwipeItems::new(SwipeMode::Execute).item(
                    SwipeItem::new("Lock")
                        .icon(glyph('\u{E72E}'))
                        .background(gradient)
                        .behavior_on_invoked(SwipeBehaviorOnInvoked::Close),
                ),
            )
            .content(label("Swipe Left"));

        // 5. A bitmap icon.
        let example5 = swipe("Swipe5", cx)
            .left_items(
                SwipeItems::new(SwipeMode::Reveal).item(
                    SwipeItem::new("Coffee")
                        .icon(|| {
                            AppBarIcon::Element(
                                img(Path::new(GALLERY_ROOT)
                                    .join("Assets/SampleMedia/CoffeeCup.png"))
                                .into_any_element(),
                            )
                        })
                        .background(button_background.clone())
                        .foreground(app_bar_foreground),
                ),
            )
            .content(label("Swipe Right"));

        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "Example1",
                    sample_definition!("SwipeControl/SwipeControlSwipeRightRevealActions.txt"),
                )
                .example(example1)
                .source(include_str!("swipe_control.rs")),
            )
            .child(
                ControlExample::new(
                    "Example2",
                    sample_definition!("SwipeControl/SwipeControlSwipeLeftInvokeExecute.txt"),
                )
                .example(example2),
            )
            .child(
                ControlExample::new(
                    "Example3",
                    sample_definition!("SwipeControl/SwipeControlCustomSwipeListview.txt"),
                )
                .example(example3),
            )
            .child(
                ControlExample::new(
                    "Example4",
                    sample_definition!("SwipeControl/SwipeControlGradientBackground.txt"),
                )
                .example(example4),
            )
            .child(
                ControlExample::new(
                    "Example5",
                    sample_definition!("SwipeControl/SwipeControlCustomIcons.txt"),
                )
                .example(example5),
            )
    }
}
