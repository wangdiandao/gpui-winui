//! Port of WinUI-Gallery `Samples/ConnectedAnimation/ConnectedAnimationPage.xaml`
//! and the pages its frames host (`SampleSupport/SamplePages/CollectionPage`,
//! `DetailedInfoPage`, `CardPage`, `ItemsRepeaterCollectionPage`, `SamplePage1`,
//! `SamplePage2`).
//!
//! A connected animation moves an element's visual from its bounds on the source
//! page to the destination element's bounds while the destination is hidden. The
//! configurations follow `dxaml/xcp/components/animation/ConnectedAnimationService.cpp`
//! and `dxaml/xcp/dxaml/lib/*ConnectedAnimationConfiguration_partial.cpp`.

use std::{
    path::PathBuf,
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{
    AnyElement, AnyView, App, AppContext, Bounds, Context, Entity, InteractiveElement, IntoElement,
    ObjectFit, ParentElement, Pixels, Render, SharedString, StatefulInteractiveElement, Styled,
    StyledImage, Window, deferred, div, img, prelude::FluentBuilder, px,
};
use gpui_winui::{
    Button, FontIcon, GridView, ItemsRepeater, Layout, ListView, RadioButtons, SelectionMode,
    TextBlock, TextTrimming, TextWrapping, UniformGridLayout, active_theme,
    paint::hsla,
    text::{TextSpec, TypeRamp},
    theme::{StyleKey, Theme, Thickness, keys, styles},
};

use super::support::{
    BoundsProbe, Curve, ENTRANCE_OFFSET, Entrance, accent, sample_page_1, sample_page_2, text,
};
use crate::{
    control_example::ControlExample, sample_definition, sample_pages::scroll_viewer,
    samples::collections::data::DataObject,
};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| ConnectedAnimationPage::new()).into()
}

/// `CConnectedAnimationService`: `s_DefaultDuration` and the default easing.
const DEFAULT_DURATION: Duration = Duration::from_millis(300);
const DEFAULT_CURVE: Curve = Curve::Bezier(0.8, 0.0, 0.2, 1.0);
/// `DirectConnectedAnimationConfiguration`: `s_DefaultDuration` and its
/// deceleration curve.
const DIRECT_DURATION: Duration = Duration::from_millis(200);
const DIRECT_CURVE: Curve = Curve::Bezier(0.1, 0.9, 0.2, 1.0);
/// `GravityConnectedAnimationConfiguration`: the element dips `s_dippedY` and
/// grows to `s_dippedScale` at `animationPeakTime`.
const DIPPED_Y: f32 = 80.0;
const DIPPED_SCALE: f32 = 1.1;
const PEAK_TIME: f32 = 0.66;
const DIP_IN_CURVE: Curve = Curve::Bezier(0.35, 0.0, 0.55, 1.0);
const DIP_OUT_CURVE: Curve = Curve::Bezier(0.45, 0.0, 0.55, 1.0);

/// `ConnectedAnimationConfiguration`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Configuration {
    /// `GravityConnectedAnimationConfiguration`, the default.
    Gravity,
    /// `DirectConnectedAnimationConfiguration`.
    Direct,
    /// `BasicConnectedAnimationConfiguration`: the service's default timing
    /// without an effect.
    Basic,
}

/// `ConfigurationPanel`: "Default" leaves `Configuration` unset (Gravity).
const CONFIGURATIONS: [&str; 4] = ["Default", "Gravity", "Direct", "Basic"];

/// What the animated visual shows.
#[derive(Clone)]
enum Visual {
    /// An image, cropped to fill (`UniformToFill`) or stretched (`Fill`).
    Image {
        path: PathBuf,
        cover: bool,
    },
    Accent,
}

/// A running connected animation.
struct Flight {
    from: Bounds<Pixels>,
    to: BoundsProbe,
    start: Instant,
    configuration: Configuration,
    visual: Visual,
    radius: f32,
}

impl Flight {
    /// `ConnectedAnimationService.PrepareToAnimate` then `TryStart(destination)`.
    fn new(
        from: Option<Bounds<Pixels>>,
        to: &BoundsProbe,
        configuration: Configuration,
        visual: Visual,
        radius: f32,
    ) -> Option<Self> {
        to.clear();
        Some(Self {
            from: from?,
            to: to.clone(),
            start: Instant::now(),
            configuration,
            visual,
            radius,
        })
    }

    fn timing(&self) -> (Duration, Curve) {
        match self.configuration {
            Configuration::Gravity | Configuration::Basic => (DEFAULT_DURATION, DEFAULT_CURVE),
            Configuration::Direct => (DIRECT_DURATION, DIRECT_CURVE),
        }
    }

    fn progress(&self) -> f32 {
        let (duration, _) = self.timing();
        gpui_winui::common::motion::progress(self.start, Duration::ZERO, duration, Instant::now())
    }

    fn running(&self, cx: &App) -> bool {
        !cx.reduce_motion() && self.progress() < 1.0
    }

    /// The visual's bounds this frame, once the destination has been laid out.
    fn bounds(&self, window: &mut Window) -> Option<Bounds<Pixels>> {
        window.request_animation_frame();
        let to = self.to.get()?;
        let p = self.progress();
        let (_, curve) = self.timing();
        let t = curve.sample(p);
        let lerp = |a: Pixels, b: Pixels| a + (b - a) * t;
        let mut bounds = Bounds {
            origin: gpui::point(
                lerp(self.from.origin.x, to.origin.x),
                lerp(self.from.origin.y, to.origin.y),
            ),
            size: gpui::size(
                lerp(self.from.size.width, to.size.width),
                lerp(self.from.size.height, to.size.height),
            ),
        };
        if self.configuration == Configuration::Gravity {
            // The effect property set: offset (0, dippedY) and, when the element
            // keeps its size, scale dippedScale at the peak.
            let dip = if p < PEAK_TIME {
                DIP_IN_CURVE.sample(p / PEAK_TIME)
            } else {
                1.0 - DIP_OUT_CURVE.sample((p - PEAK_TIME) / (1.0 - PEAK_TIME))
            };
            bounds.origin.y += px(DIPPED_Y * dip);
            if self.from.size == to.size {
                let scale = 1.0 + (DIPPED_SCALE - 1.0) * dip;
                let center = bounds.center();
                bounds.size = gpui::size(bounds.size.width * scale, bounds.size.height * scale);
                bounds.origin = center - gpui::point(bounds.size.width, bounds.size.height) / 2.0;
            }
        }
        Some(bounds)
    }

    /// The visual, drawn above the frame whose top-left corner is at `origin`.
    fn layer(&self, origin: Option<Bounds<Pixels>>, window: &mut Window, cx: &App) -> AnyElement {
        let (Some(bounds), Some(origin)) = (self.bounds(window), origin) else {
            return div().into_any_element();
        };
        let visual = match &self.visual {
            Visual::Image { path, cover } => img(path.clone())
                .size_full()
                .object_fit(if *cover {
                    ObjectFit::Cover
                } else {
                    ObjectFit::Fill
                })
                .into_any_element(),
            Visual::Accent => div().size_full().bg(accent(cx)).into_any_element(),
        };
        div()
            .absolute()
            .top_0()
            .left_0()
            .child(
                deferred(
                    div()
                        .absolute()
                        .left(bounds.origin.x - origin.origin.x)
                        .top(bounds.origin.y - origin.origin.y)
                        .w(bounds.size.width)
                        .h(bounds.size.height)
                        .rounded(px(self.radius))
                        .overflow_hidden()
                        .child(visual),
                )
                .with_priority(1),
            )
            .into_any_element()
    }
}

/// The font of a `TextBlock` style that is not on the type ramp, such as
/// `SubheaderTextBlockStyle` or `BaseTextBlockStyle`.
fn style_spec(theme: &Theme, key: StyleKey) -> TextSpec {
    let style = theme.style(key);
    let size = style
        .and_then(|s| s.get("FontSize"))
        .and_then(|v| v.double())
        .unwrap_or_else(|| theme.double(keys::CONTROL_CONTENT_THEME_FONT_SIZE))
        as f32;
    let weight = style
        .and_then(|s| s.get("FontWeight"))
        .and_then(|v| v.font_weight())
        .map_or(400.0, |w| f32::from(w.0));
    TextSpec::new("XamlAutoFontFamily", size, weight)
}

fn styled_text(spec: &TextSpec, content: impl Into<SharedString>, window: &Window) -> gpui::Div {
    div()
        .font(spec.font())
        .text_size(spec.size)
        .line_height(spec.line_height(window))
        .child(content.into())
}

/// A `TextBlock` with `FontWeight="Bold"` over a ramp style.
fn bold(ramp: TypeRamp, content: &'static str, window: &Window, cx: &App) -> gpui::Div {
    text(ramp, content, window, cx).font_weight(gpui::FontWeight::BOLD)
}

/// `DetailedInfoPage`.
fn detailed_info_page(
    item: &DataObject,
    image: &BoundsProbe,
    hidden: bool,
    on_back: impl Fn(&mut Window, &mut App) + 'static,
    window: &Window,
    cx: &App,
) -> impl IntoElement {
    let theme = active_theme(cx);
    let subheader = style_spec(theme, styles::SUBHEADER_TEXT_BLOCK_STYLE);
    let height = 400.0_f32;
    let width = height * item.aspect_ratio();
    // The frame clips a page that is wider or taller than it is.
    div()
        .size_full()
        .overflow_hidden()
        .flex()
        .flex_col()
        .child(
            div()
                .relative()
                .flex_none()
                .child(
                    div().absolute().top_0().left_0().child(
                        Button::new("GoBackButton")
                            .content("Go Back")
                            .on_click(move |_, window, cx| on_back(window, cx)),
                    ),
                )
                // headerContent: Margin="20,52,20,20".
                .child(
                    div()
                        .mt(px(52.0))
                        .mx(px(20.0))
                        .mb(px(20.0))
                        .flex()
                        .items_start()
                        .child(
                            div()
                                .relative()
                                .flex_none()
                                .w(px(width))
                                .h(px(height))
                                .when(hidden, |image| image.opacity(0.0))
                                .child(
                                    img(item.image.clone())
                                        .size_full()
                                        .object_fit(ObjectFit::Contain),
                                )
                                .child(image.layer()),
                        )
                        .child(
                            div()
                                .mx(px(20.0))
                                .flex()
                                .flex_col()
                                .child(
                                    styled_text(&subheader, item.title.clone(), window)
                                        .mb(px(10.0)),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .child(bold(TypeRamp::Subtitle, "Views: ", window, cx))
                                        .child(
                                            text(
                                                TypeRamp::Subtitle,
                                                item.views.clone(),
                                                window,
                                                cx,
                                            )
                                            .ml(px(5.0)),
                                        ),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .child(bold(TypeRamp::Subtitle, "Likes: ", window, cx))
                                        .child(
                                            text(
                                                TypeRamp::Subtitle,
                                                item.likes.clone(),
                                                window,
                                                cx,
                                            )
                                            .ml(px(5.0)),
                                        ),
                                ),
                        ),
                ),
        )
        .child(
            text(TypeRamp::Subtitle, item.description.clone(), window, cx)
                .flex_none()
                .m(px(10.0)),
        )
}

/// A tile of `CardPage` and `ItemsRepeaterCollectionPage`: an image with an
/// acrylic caption, `CornerRadius="4"`.
fn tile(item: &DataObject, probe: &BoundsProbe, hidden: bool, cx: &App) -> gpui::Div {
    let theme = active_theme(cx);
    let caption = TextSpec::ramp(theme, TypeRamp::Caption);
    let acrylic = theme
        .brush(keys::ACRYLIC_BACKGROUND_FILL_COLOR_BASE_BRUSH)
        .representative_color();
    div()
        .relative()
        .size_full()
        .rounded(px(4.0))
        .overflow_hidden()
        .when(hidden, |tile| tile.opacity(0.0))
        .child(
            img(item.image.clone())
                .absolute()
                .inset_0()
                .size_full()
                .object_fit(ObjectFit::Cover),
        )
        .child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .bottom_0()
                .px(px(8.0))
                .py(px(4.0))
                .bg(hsla(acrylic))
                .text_color(hsla(theme.color(keys::TEXT_FILL_COLOR_PRIMARY_BRUSH)))
                .font(caption.font())
                .text_size(caption.size)
                .line_height(px(16.0).max(caption.size))
                .child(item.title.clone()),
        )
        .child(probe.layer())
}

struct Example {
    /// The open item, for a list/detail frame.
    detail: Option<usize>,
    flight: Option<Flight>,
    frame: BoundsProbe,
    items: Rc<Vec<BoundsProbe>>,
    detail_image: BoundsProbe,
}

impl Example {
    fn new(count: usize) -> Self {
        Self {
            detail: None,
            flight: None,
            frame: BoundsProbe::new(),
            items: Rc::new((0..count).map(|_| BoundsProbe::new()).collect()),
            detail_image: BoundsProbe::new(),
        }
    }

    fn running(&self, cx: &App) -> bool {
        self.flight
            .as_ref()
            .is_some_and(|flight| flight.running(cx))
    }

    /// Ends a finished animation; returns the overlay of a running one.
    fn layer(&mut self, window: &mut Window, cx: &App) -> Option<AnyElement> {
        if !self.running(cx) {
            self.flight = None;
            return None;
        }
        let origin = self.frame.get();
        self.flight
            .as_ref()
            .map(|flight| flight.layer(origin, window, cx))
    }
}

struct ConnectedAnimationPage {
    objects: Rc<Vec<DataObject>>,
    all_objects: Rc<Vec<DataObject>>,
    list: Example,
    cards: Example,
    /// `SamplePage1` (false) or `SamplePage2` (true).
    simple_on_page_2: bool,
    /// The selected `ConfigurationPanel` item.
    configuration: usize,
    simple: Example,
    simple_source: BoundsProbe,
    content_panel: Option<Entrance>,
    repeater: Example,
}

impl ConnectedAnimationPage {
    fn new() -> Self {
        let objects = DataObject::all(false);
        let all_objects = DataObject::all(true);
        Self {
            list: Example::new(objects.len()),
            cards: Example::new(all_objects.len()),
            simple: Example::new(0),
            simple_source: BoundsProbe::new(),
            simple_on_page_2: false,
            configuration: 0,
            content_panel: None,
            repeater: Example::new(all_objects.len()),
            objects: Rc::new(objects),
            all_objects: Rc::new(all_objects),
        }
    }

    /// `collection_ItemClick` and `ItemsRepeaterCollectionPage.NavigateToItem`:
    /// navigate to `DetailedInfoPage` with the default configuration.
    fn open(example: &mut Example, objects: &[DataObject], index: usize) {
        example.detail = Some(index);
        example.flight = Flight::new(
            example.items[index].get(),
            &example.detail_image,
            Configuration::Gravity,
            Visual::Image {
                path: objects[index].image.clone(),
                cover: false,
            },
            0.0,
        );
    }

    /// `DetailedInfoPage.BackButton_Click`: back to the collection, which starts
    /// `BackConnectedAnimation` with `DirectConnectedAnimationConfiguration`.
    fn close(example: &mut Example, objects: &[DataObject], radius: f32) {
        let Some(index) = example.detail.take() else {
            return;
        };
        example.flight = Flight::new(
            example.detail_image.get(),
            &example.items[index],
            Configuration::Direct,
            Visual::Image {
                path: objects[index].image.clone(),
                cover: false,
            },
            radius,
        );
    }

    /// `NavigateButton_Click`.
    fn navigate_simple(&mut self, cx: &App) {
        let (from, to) = if self.simple_on_page_2 {
            (&self.simple.detail_image, &self.simple_source)
        } else {
            (&self.simple_source, &self.simple.detail_image)
        };
        let from = from.get();
        // GetConfiguration.
        let configuration = match CONFIGURATIONS[self.configuration] {
            "Direct" => Configuration::Direct,
            "Basic" => Configuration::Basic,
            _ => Configuration::Gravity,
        };
        self.simple.flight = Flight::new(from, to, configuration, Visual::Accent, 0.0);
        self.simple_on_page_2 = !self.simple_on_page_2;
        // SamplePage2.AddContentPanelAnimations: an EntranceThemeTransition.
        self.content_panel = self
            .simple_on_page_2
            .then(|| Entrance::start(ENTRANCE_OFFSET, Duration::ZERO, cx));
    }

    fn collection(
        &mut self,
        entity: &Entity<Self>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let objects = self.objects.clone();
        let running = self.list.running(cx);
        let layer = self.list.layer(window, cx);
        let content = match self.list.detail {
            Some(index) => {
                let entity = entity.clone();
                detailed_info_page(
                    &objects[index],
                    &self.list.detail_image,
                    running,
                    move |_, cx| {
                        entity.update(cx, |page, cx| {
                            let objects = page.objects.clone();
                            Self::close(&mut page.list, &objects, 0.0);
                            cx.notify();
                        })
                    },
                    window,
                    cx,
                )
                .into_any_element()
            }
            None => {
                let probes = self.list.items.clone();
                let template_objects = objects.clone();
                let hidden = self.list.flight.as_ref().map(|flight| flight.to.clone());
                let entity = entity.clone();
                ListView::new("collection", objects.len(), move |ix, window, cx| {
                    let item = &template_objects[ix];
                    let probe = &probes[ix];
                    let is_target = hidden.as_ref().is_some_and(|to| to.same(probe));
                    collection_item(item, probe, is_target && running, window, cx)
                })
                .selection_mode(SelectionMode::None)
                .item_click_enabled(true)
                .item_label({
                    let objects = objects.clone();
                    move |ix| objects[ix].title.clone()
                })
                .on_item_click(move |ix, _, cx| {
                    entity.update(cx, |page, cx| {
                        let objects = page.objects.clone();
                        Self::open(&mut page.list, &objects, ix);
                        cx.notify();
                    })
                })
                .size_full()
                .into_any_element()
            }
        };
        div()
            .relative()
            .h(px(750.0))
            .min_w(px(500.0))
            .w_full()
            .child(content)
            .child(self.list.frame.layer())
            .children(layer)
            .into_any_element()
    }

    fn card_page(
        &mut self,
        entity: &Entity<Self>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = active_theme(cx).clone();
        let objects = self.all_objects.clone();
        let running = self.cards.running(cx);
        let layer = self.cards.layer(window, cx);
        let probes = self.cards.items.clone();
        let target = self.cards.flight.as_ref().map(|flight| flight.to.clone());
        let grid_entity = entity.clone();
        let template_objects = objects.clone();
        let grid = GridView::new("collection-cards", objects.len(), move |ix, _, cx| {
            let probe = &probes[ix];
            let is_target = target.as_ref().is_some_and(|to| to.same(probe));
            div()
                .w(px(150.0))
                .h(px(110.0))
                .child(tile(&template_objects[ix], probe, is_target && running, cx))
                .into_any_element()
        })
        .item_margin(Thickness::uniform(4.0))
        .item_click_enabled(true)
        .item_label({
            let objects = objects.clone();
            move |ix| objects[ix].title.clone()
        })
        .on_item_click(move |ix, _, cx| {
            grid_entity.update(cx, |page, cx| {
                // TipsGrid_ItemClick: forwardAnimation with the default configuration.
                page.cards.detail = Some(ix);
                page.cards.flight = Flight::new(
                    page.cards.items[ix].get(),
                    &page.cards.detail_image,
                    Configuration::Gravity,
                    Visual::Image {
                        path: page.all_objects[ix].image.clone(),
                        cover: true,
                    },
                    4.0,
                );
                cx.notify();
            })
        })
        .max_w(px(1400.0));

        // SmokeGrid stays until the backwards animation completes.
        let smoke = self.cards.detail.or_else(|| {
            running
                .then_some(())
                .and(self.cards.flight.as_ref().map(|_| usize::MAX))
        });
        let smoke = smoke.map(|index| {
            let destination = (index != usize::MAX).then(|| {
                let item = &objects[index];
                let subtitle = TextSpec::ramp(&theme, TypeRamp::Subtitle);
                let close_entity = entity.clone();
                div()
                    .relative()
                    .w(px(400.0))
                    .h(px(320.0))
                    .rounded(px(8.0))
                    .border_1()
                    .border_color(hsla(theme.color(keys::CARD_STROKE_COLOR_DEFAULT_BRUSH)))
                    .overflow_hidden()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .relative()
                            .flex_1()
                            .min_h_0()
                            .when(running, |image| image.opacity(0.0))
                            .child(
                                img(item.image.clone())
                                    .size_full()
                                    .object_fit(ObjectFit::Cover),
                            )
                            .child(self.cards.detail_image.layer()),
                    )
                    .child(
                        div()
                            .absolute()
                            .top(px(8.0))
                            .right(px(8.0))
                            .size(px(36.0))
                            .flex()
                            .child(
                                Button::new("close-card")
                                    .stretch(true)
                                    .accessibility_label("Close")
                                    .content(
                                        FontIcon::text("\u{E711}")
                                            .font_size(14.0)
                                            .into_any_element(),
                                    )
                                    .on_click(move |_, _, cx| {
                                        close_entity.update(cx, |page, cx| {
                                            let objects = page.all_objects.clone();
                                            if let Some(index) = page.cards.detail {
                                                page.cards.flight = Flight::new(
                                                    page.cards.detail_image.get(),
                                                    &page.cards.items[index],
                                                    Configuration::Direct,
                                                    Visual::Image {
                                                        path: objects[index].image.clone(),
                                                        cover: true,
                                                    },
                                                    4.0,
                                                );
                                                page.cards.detail = None;
                                            }
                                            cx.notify();
                                        })
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .flex_none()
                            .px(px(16.0))
                            .py(px(12.0))
                            .bg(hsla(
                                theme.color(keys::CARD_BACKGROUND_FILL_COLOR_DEFAULT_BRUSH),
                            ))
                            .child(styled_text(&subtitle, item.title.clone(), window))
                            .child(
                                TextBlock::new(item.description.clone())
                                    .style(TypeRamp::Body)
                                    .foreground(theme.color(keys::TEXT_FILL_COLOR_SECONDARY_BRUSH))
                                    .wrapping(TextWrapping::Wrap)
                                    .max_lines(3)
                                    .into_any_element(),
                            ),
                    )
            });
            div()
                .absolute()
                .inset_0()
                .bg(hsla(theme.color(keys::SMOKE_FILL_COLOR_DEFAULT_BRUSH)))
                .flex()
                .items_center()
                .justify_center()
                .children(destination)
        });
        div()
            .relative()
            .w_full()
            .min_w(px(500.0))
            .min_h(px(300.0))
            .max_h(px(700.0))
            .flex()
            .justify_center()
            .child(grid)
            .children(smoke)
            .child(self.cards.frame.layer())
            .children(layer)
            .into_any_element()
    }

    fn simple_frame(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let running = self.simple.running(cx);
        let layer = self.simple.layer(window, cx);
        let accent = accent(cx);
        let content = if self.simple_on_page_2 {
            let entrance = self.content_panel.map(|entrance| {
                (
                    entrance.offset.sample(window, cx),
                    entrance.opacity.sample(window, cx),
                )
            });
            let destination = div()
                .size_full()
                .bg(accent)
                .when(running, |element| element.opacity(0.0))
                .child(self.simple.detail_image.layer());
            sample_page_2(
                destination,
                |panel| match entrance {
                    Some((offset, opacity)) => panel.relative().left(px(offset)).opacity(opacity),
                    None => panel,
                },
                window,
                cx,
            )
            .into_any_element()
        } else {
            let source = div()
                .size_full()
                .bg(accent)
                .when(running, |element| element.opacity(0.0))
                .child(self.simple_source.layer());
            sample_page_1(source, window, cx).into_any_element()
        };
        div()
            .relative()
            .h(px(500.0))
            .min_w(px(500.0))
            .w_full()
            .child(
                scroll_viewer("simple-scroll", window, cx)
                    .size_full()
                    .child(content),
            )
            .child(self.simple.frame.layer())
            .children(layer)
            .into_any_element()
    }

    fn repeater_frame(
        &mut self,
        entity: &Entity<Self>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let objects = self.all_objects.clone();
        let running = self.repeater.running(cx);
        let layer = self.repeater.layer(window, cx);
        let content = match self.repeater.detail {
            Some(index) => {
                let entity = entity.clone();
                detailed_info_page(
                    &objects[index],
                    &self.repeater.detail_image,
                    running,
                    move |_, cx| {
                        entity.update(cx, |page, cx| {
                            let objects = page.all_objects.clone();
                            Self::close(&mut page.repeater, &objects, 4.0);
                            cx.notify();
                        })
                    },
                    window,
                    cx,
                )
                .into_any_element()
            }
            None => {
                let probes = self.repeater.items.clone();
                let target = self
                    .repeater
                    .flight
                    .as_ref()
                    .map(|flight| flight.to.clone());
                let entity = entity.clone();
                scroll_viewer("repeater-scroll", window, cx)
                    .size_full()
                    .child(
                        ItemsRepeater::new("repeater", objects.len(), move |ix, _, cx| {
                            let probe = &probes[ix];
                            let is_target = target.as_ref().is_some_and(|to| to.same(probe));
                            let entity = entity.clone();
                            div()
                                .id(("repeater-item", ix))
                                .size_full()
                                .cursor_pointer()
                                .on_click(move |_, _, cx| {
                                    entity.update(cx, |page, cx| {
                                        let objects = page.all_objects.clone();
                                        Self::open(&mut page.repeater, &objects, ix);
                                        cx.notify();
                                    })
                                })
                                .child(tile(&objects[ix], probe, is_target && running, cx))
                                .into_any_element()
                        })
                        .layout(Layout::UniformGrid(UniformGridLayout {
                            min_item_width: 150.0,
                            min_item_height: 120.0,
                            min_column_spacing: 8.0,
                            min_row_spacing: 8.0,
                            ..UniformGridLayout::default()
                        }))
                        .w_full(),
                    )
                    .into_any_element()
            }
        };
        div()
            .relative()
            .h(px(400.0))
            .min_w(px(500.0))
            .w_full()
            .child(content)
            .child(self.repeater.frame.layer())
            .children(layer)
            .into_any_element()
    }
}

/// The `CollectionPage` item template.
fn collection_item(
    item: &DataObject,
    probe: &BoundsProbe,
    hidden: bool,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let height = 100.0_f32;
    let width = height * item.aspect_ratio();
    div()
        .my(px(12.0))
        .flex()
        .items_start()
        .child(
            div().min_w(px(150.0)).child(
                div()
                    .relative()
                    .w(px(width))
                    .h(px(height))
                    .when(hidden, |image| image.opacity(0.0))
                    .child(
                        img(item.image.clone())
                            .size_full()
                            .object_fit(ObjectFit::Fill),
                    )
                    .child(probe.layer()),
            ),
        )
        .child(
            div()
                .ml(px(12.0))
                .flex()
                .flex_col()
                .child(text(TypeRamp::Subtitle, item.title.clone(), window, cx).mb(px(6.0)))
                .child(
                    div()
                        .flex()
                        .child(bold(TypeRamp::Caption, "Views: ", window, cx))
                        .child(text(TypeRamp::Caption, item.views.clone(), window, cx).ml(px(5.0)))
                        .child(bold(TypeRamp::Caption, "Likes: ", window, cx).ml(px(8.0)))
                        .child(text(TypeRamp::Caption, item.likes.clone(), window, cx).ml(px(5.0))),
                )
                .child(
                    div().max_w(px(500.0)).mt(px(8.0)).child(
                        TextBlock::new(item.description.clone())
                            .style(TypeRamp::Body)
                            .italic()
                            .wrapping(TextWrapping::Wrap)
                            .trimming(TextTrimming::CharacterEllipsis)
                            .max_lines(2),
                    ),
                ),
        )
        .into_any_element()
}

impl Render for ConnectedAnimationPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let source = include_str!("connected_animation.rs");
        let base = style_spec(active_theme(cx), styles::BASE_TEXT_BLOCK_STYLE);
        let collection = self.collection(&entity, window, cx);
        let cards = self.card_page(&entity, window, cx);
        let simple = self.simple_frame(window, cx);
        let repeater = self.repeater_frame(&entity, window, cx);
        let configurations = {
            let entity = entity.clone();
            RadioButtons::new("ConfigurationPanel")
                .items(CONFIGURATIONS)
                .selected_index(Some(self.configuration))
                .on_change(move |index, _, cx| {
                    entity.update(cx, |page, cx| {
                        page.configuration = index;
                        cx.notify();
                    })
                })
        };
        let navigate = {
            let entity = entity.clone();
            Button::new("navigate")
                .content("Navigate")
                .stretch(true)
                .on_click(move |_, _, cx| {
                    entity.update(cx, |page, cx| {
                        page.navigate_simple(cx);
                        cx.notify();
                    })
                })
        };
        div()
            .flex()
            .flex_col()
            .child(
                ControlExample::new(
                    "list",
                    sample_definition!("ConnectedAnimation/ConnectedAnimationListPage.txt"),
                )
                .example(collection)
                .source(source),
            )
            .child(
                ControlExample::new(
                    "cards",
                    sample_definition!("ConnectedAnimation/ConnectedAnimationElementsSame.txt"),
                )
                .example(cards)
                .source(source),
            )
            .child(
                ControlExample::new(
                    "simple",
                    sample_definition!("ConnectedAnimation/SimpleConnectedAnimation.txt"),
                )
                .example(simple)
                .options(
                    div()
                        .flex()
                        .flex_col()
                        .child(navigate)
                        .child(styled_text(&base, "Configurations", window).my(px(6.0)))
                        .child(configurations),
                )
                .source(source),
            )
            .child(
                ControlExample::new(
                    "repeater",
                    sample_definition!("ConnectedAnimation/ConnectedAnimationItemsrepeater.txt"),
                )
                .example(
                    div()
                        .w_full()
                        .flex()
                        .flex_col()
                        .child(
                            text(
                                TypeRamp::Body,
                                "Unlike ListView and GridView, ItemsRepeater does not have built-in ConnectedAnimation methods. Use ConnectedAnimationService.PrepareToAnimate() directly, and manually find the target element in the visual tree. Click an item to navigate with a connected animation.",
                                window,
                                cx,
                            )
                            .mb(px(12.0)),
                        )
                        .child(repeater),
                )
                .source(source),
            )
    }
}
