use std::{cell::Cell, rc::Rc};

use gpui::{
    AnyElement, App, ElementId, ImageSource, InteractiveElement as _, IntoElement, ObjectFit,
    ParentElement as _, Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    StyleRefinement, Styled, StyledImage as _, Window, canvas, div, img, px,
};
use gpui_base::{StyledExt as _, TestSupportExt as _};
use gpui_winui_foundation::{ColorRole, CornerRadiusRole, current_winui_theme, resolve_color_role};
use gpui_winui_icons::IconName;

use crate::display::Icon;

type PlaceholderFactory = Box<dyn Fn() -> AnyElement + 'static>;
type ImageEventHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// WinUI 3 image scaling mode (`Microsoft.UI.Xaml.Media.Stretch`) for [`Image`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ImageStretch {
    /// Preserves the image's native pixel dimensions without scaling (`ObjectFit::None`).
    None,
    /// Scales X and Y independently to fill the destination box without preserving aspect ratio (`ObjectFit::Fill`).
    Fill,
    /// Scales uniformly to fit inside the destination box while preserving aspect ratio (default, `ObjectFit::Contain`).
    #[default]
    Uniform,
    /// Scales uniformly to completely cover the destination box while preserving aspect ratio, clipping overflow (`ObjectFit::Cover`).
    UniformToFill,
}

impl ImageStretch {
    /// Converts this WinUI 3 stretch mode into its corresponding GPUI [`ObjectFit`].
    #[must_use]
    pub const fn to_object_fit(self) -> ObjectFit {
        match self {
            Self::None => ObjectFit::None,
            Self::Fill => ObjectFit::Fill,
            Self::Uniform => ObjectFit::Contain,
            Self::UniformToFill => ObjectFit::Cover,
        }
    }
}

/// Observed load lifecycle state of a WinUI 3 [`Image`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ImageLoadState {
    /// The image is currently loading or held in controlled loading state.
    #[default]
    Loading,
    /// The image decoded and rendered successfully.
    Opened,
    /// The image source was missing or failed to load.
    Failed,
}

#[derive(Default)]
struct ImageHookState {
    last_reported: Option<ImageLoadState>,
}

/// WinUI 3 [`Image`] control (`Microsoft.UI.Xaml.Controls.Image`).
///
/// Supports [`ImageStretch`] (`None`, `Fill`, `Uniform`, `UniformToFill`), Fluent
/// [`CornerRadiusRole`] or custom corner radii, controlled loading and failed-load fallback
/// placeholders, accessible `alt_text` (`Role::Image`), and optional `on_image_opened` /
/// `on_image_failed` lifecycle callbacks.
#[derive(IntoElement)]
pub struct Image {
    id: ElementId,
    source: Option<ImageSource>,
    stretch: ImageStretch,
    style: StyleRefinement,
    corner_radius_role: CornerRadiusRole,
    custom_corner_radius: Option<Pixels>,
    loading: bool,
    loading_placeholder: Option<PlaceholderFactory>,
    fallback: Option<PlaceholderFactory>,
    alt_text: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    on_image_opened: Option<ImageEventHandler>,
    on_image_failed: Option<ImageEventHandler>,
}

impl Image {
    /// Creates a WinUI 3 [`Image`] with a stable [`ElementId`] and [`ImageSource`].
    pub fn new(id: impl Into<ElementId>, source: impl Into<ImageSource>) -> Self {
        Self {
            id: id.into(),
            source: Some(source.into()),
            stretch: ImageStretch::Uniform,
            style: StyleRefinement::default(),
            corner_radius_role: CornerRadiusRole::None,
            custom_corner_radius: None,
            loading: false,
            loading_placeholder: None,
            fallback: None,
            alt_text: None,
            accessibility_id: None,
            on_image_opened: None,
            on_image_failed: None,
        }
    }

    /// Creates an [`Image`] without a source so its loading or fallback placeholder is shown.
    pub fn empty(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            source: None,
            stretch: ImageStretch::Uniform,
            style: StyleRefinement::default(),
            corner_radius_role: CornerRadiusRole::None,
            custom_corner_radius: None,
            loading: false,
            loading_placeholder: None,
            fallback: None,
            alt_text: None,
            accessibility_id: None,
            on_image_opened: None,
            on_image_failed: None,
        }
    }

    /// Replaces or clears the [`ImageSource`].
    pub fn source(mut self, source: Option<impl Into<ImageSource>>) -> Self {
        self.source = source.map(Into::into);
        self
    }

    /// Sets the WinUI 3 [`ImageStretch`] mode (defaults to [`ImageStretch::Uniform`]).
    pub fn stretch(mut self, stretch: ImageStretch) -> Self {
        self.stretch = stretch;
        self
    }

    /// Applies a Fluent [`CornerRadiusRole`] (`None`, `Control`, `Overlay`, or `Pill`).
    pub fn corner_radius(mut self, role: CornerRadiusRole) -> Self {
        self.corner_radius_role = role;
        self.custom_corner_radius = None;
        self
    }

    /// Applies an explicit uniform corner radius in logical pixels.
    pub fn custom_corner_radius(mut self, radius: impl Into<Pixels>) -> Self {
        self.custom_corner_radius = Some(radius.into().max(px(0.0)));
        self
    }

    /// Forces the controlled loading placeholder state (for example, while fetching remote data).
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Sets a custom element factory rendered while the image is loading.
    pub fn loading_placeholder(mut self, placeholder: impl Fn() -> AnyElement + 'static) -> Self {
        self.loading_placeholder = Some(Box::new(placeholder));
        self
    }

    /// Sets a custom element factory rendered when the image fails to load or has no source.
    pub fn fallback(mut self, fallback: impl Fn() -> AnyElement + 'static) -> Self {
        self.fallback = Some(Box::new(fallback));
        self
    }

    /// Sets the accessible alternative text (`Role::Image` + `aria_label`).
    pub fn alt_text(mut self, alt_text: impl Into<SharedString>) -> Self {
        self.alt_text = Some(alt_text.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` exposed via AccessKit `author_id`.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Registers a hook invoked once when the image transitions into the opened state.
    pub fn on_image_opened(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_image_opened = Some(Rc::new(handler));
        self
    }

    /// Registers a hook invoked once when the image transitions into the failed state.
    pub fn on_image_failed(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_image_failed = Some(Rc::new(handler));
        self
    }
}

impl Styled for Image {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

fn default_loading_surface(bg: gpui::Hsla, border: gpui::Hsla, fg: gpui::Hsla) -> AnyElement {
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .bg(bg)
        .border_1()
        .border_color(border)
        .child(Icon::new(IconName::Image).size(px(20.0)).color(fg))
        .into_any_element()
}

fn default_fallback_surface(bg: gpui::Hsla, border: gpui::Hsla, fg: gpui::Hsla) -> AnyElement {
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .bg(bg)
        .border_1()
        .border_color(border)
        .child(Icon::new(IconName::Image).size(px(24.0)).color(fg))
        .into_any_element()
}

impl RenderOnce for Image {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let placeholder_bg = resolve_color_role(ColorRole::ControlFillSecondary, &theme);
        let fallback_bg = resolve_color_role(ColorRole::ControlFillDisabled, &theme);
        let placeholder_border = resolve_color_role(ColorRole::CardStrokeDefault, &theme);
        let loading_fg = resolve_color_role(ColorRole::TextFillTertiary, &theme);
        let fallback_fg = resolve_color_role(ColorRole::TextFillSecondary, &theme);

        let hook_state =
            window.use_keyed_state((self.id.clone(), "winui-image-hook"), cx, |_, _| {
                ImageHookState::default()
            });
        let frame_signal = Rc::new(Cell::new(ImageLoadState::Opened));

        let content: AnyElement = if self.loading {
            frame_signal.set(ImageLoadState::Loading);
            let inner = if let Some(factory) = self.loading_placeholder {
                factory()
            } else {
                default_loading_surface(placeholder_bg, placeholder_border, loading_fg)
            };
            div()
                .id((self.id.clone(), "loading"))
                .test_support()
                .size_full()
                .child(inner)
                .into_any_element()
        } else if let Some(source) = self.source {
            let loading_signal = frame_signal.clone();
            let loading_factory = self.loading_placeholder;
            let loading_id = (self.id.clone(), "loading");

            let fallback_signal = frame_signal.clone();
            let fallback_factory = self.fallback;
            let fallback_id = (self.id.clone(), "fallback");

            img(source)
                .size_full()
                .object_fit(self.stretch.to_object_fit())
                .with_loading(move || {
                    loading_signal.set(ImageLoadState::Loading);
                    let inner = if let Some(factory) = loading_factory.as_ref() {
                        factory()
                    } else {
                        default_loading_surface(placeholder_bg, placeholder_border, loading_fg)
                    };
                    div()
                        .id(loading_id.clone())
                        .test_support()
                        .size_full()
                        .child(inner)
                        .into_any_element()
                })
                .with_fallback(move || {
                    fallback_signal.set(ImageLoadState::Failed);
                    let inner = if let Some(factory) = fallback_factory.as_ref() {
                        factory()
                    } else {
                        default_fallback_surface(fallback_bg, placeholder_border, fallback_fg)
                    };
                    div()
                        .id(fallback_id.clone())
                        .test_support()
                        .size_full()
                        .child(inner)
                        .into_any_element()
                })
                .into_any_element()
        } else {
            frame_signal.set(ImageLoadState::Failed);
            let inner = if let Some(factory) = self.fallback {
                factory()
            } else {
                default_fallback_surface(fallback_bg, placeholder_border, fallback_fg)
            };
            div()
                .id((self.id.clone(), "fallback"))
                .test_support()
                .size_full()
                .child(inner)
                .into_any_element()
        };

        let on_opened = self.on_image_opened;
        let on_failed = self.on_image_failed;
        let observer = (on_opened.is_some() || on_failed.is_some()).then(|| {
            let signal = frame_signal.clone();
            canvas(
                |bounds, _, _| bounds,
                move |_, _, window, cx| {
                    let current = signal.get();
                    let previous = hook_state.read(cx).last_reported;
                    if previous != Some(current) {
                        hook_state.update(cx, |state, _| {
                            state.last_reported = Some(current);
                        });
                        match current {
                            ImageLoadState::Opened => {
                                if let Some(handler) = on_opened.as_ref() {
                                    handler(window, cx);
                                }
                            }
                            ImageLoadState::Failed => {
                                if let Some(handler) = on_failed.as_ref() {
                                    handler(window, cx);
                                }
                            }
                            ImageLoadState::Loading => {}
                        }
                    }
                },
            )
            .absolute()
            .size(px(0.0))
        });

        let mut host = div()
            .id(self.id)
            .test_support()
            .relative()
            .overflow_hidden()
            .flex_shrink_0()
            .refine_style(&self.style);

        if let Some(radius) = self.custom_corner_radius {
            host = host.rounded(radius);
        } else {
            match self.corner_radius_role {
                CornerRadiusRole::None => {}
                CornerRadiusRole::Control | CornerRadiusRole::Overlay => {
                    if let Some(radius) = self.corner_radius_role.radius() {
                        host = host.rounded(px(radius));
                    }
                }
                CornerRadiusRole::Pill => {
                    host = host.rounded_full();
                }
            }
        }

        if let Some(alt_text) = self.alt_text {
            host = host.role(Role::Image).aria_label(alt_text);
        }
        if let Some(a11y_id) = self.accessibility_id {
            host = host.accessibility_id(a11y_id);
        }

        host = host.child(content);
        if let Some(observer) = observer {
            host = host.child(observer);
        }
        host
    }
}
