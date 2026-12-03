use std::{rc::Rc, sync::Arc};

use gpui::{
    App, Bounds, ElementId, Font, FontFallbacks, Hsla, InteractiveElement, IntoElement,
    ParentElement, Path, PathBuilder, Pixels, RenderOnce, Role, SharedString,
    StatefulInteractiveElement, Styled, Transformation, Window, canvas, div, point, px, size, svg,
};
use gpui_base::TestSupportExt as _;
use gpui_winui_foundation::{
    ColorRole, ColorSpec, Direction, current_winui_theme, resolve_color_role, resolve_color_spec,
};
use gpui_winui_icons::{IconName, IconVariant, SegoeGlyph};

/// Renders a Fluent UI System Icon SVG or custom embedded SVG bytes.
///
/// Inherits foreground color from its parent slot unless `.color(...)` is set, supports
/// [`IconVariant::Filled`] via `.filled(true)`, mirrors directional glyphs automatically
/// in RTL windows, and remains decorative unless `.label(id, name)` is set.
#[derive(IntoElement)]
pub struct Icon {
    source: IconSource,
    variant: IconVariant,
    size: Pixels,
    color: Option<ColorSpec>,
    custom_color: Option<Hsla>,
    mirror_in_rtl: Option<bool>,
    label: Option<(ElementId, SharedString)>,
    accessibility_id: Option<SharedString>,
}

enum IconSource {
    Builtin(IconName),
    SvgBytes(Arc<[u8]>),
}

impl Icon {
    /// Creates an icon from the built-in [`IconName`] Fluent catalog.
    pub fn new(name: IconName) -> Self {
        Self {
            source: IconSource::Builtin(name),
            variant: IconVariant::Regular,
            size: px(16.0),
            color: None,
            custom_color: None,
            mirror_in_rtl: None,
            label: None,
            accessibility_id: None,
        }
    }

    /// Creates an icon from raw SVG bytes (`fill="currentColor"` recommended for tinting).
    pub fn svg_data(bytes: impl Into<Arc<[u8]>>) -> Self {
        Self {
            source: IconSource::SvgBytes(bytes.into()),
            variant: IconVariant::Regular,
            size: px(16.0),
            color: None,
            custom_color: None,
            mirror_in_rtl: None,
            label: None,
            accessibility_id: None,
        }
    }

    /// Selects the Filled (`true`) or Regular (`false`) Fluent outline variant.
    pub fn filled(mut self, filled: bool) -> Self {
        self.variant = if filled {
            IconVariant::Filled
        } else {
            IconVariant::Regular
        };
        self
    }

    /// Sets the square logical icon size in effective pixels (defaults to `16 epx`).
    pub fn size(mut self, size: impl Into<Pixels>) -> Self {
        self.size = size.into();
        self
    }

    /// Sets a semantic [`ColorRole`] or [`ColorSpec`] tint for this icon.
    pub fn color_spec(mut self, color: impl Into<ColorSpec>) -> Self {
        self.color = Some(color.into());
        self.custom_color = None;
        self
    }

    /// Sets an explicit GPUI [`Hsla`] tint color for this icon.
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.custom_color = Some(color.into());
        self.color = None;
        self
    }

    /// Explicitly enables or disables horizontal mirroring in RTL layouts.
    pub fn mirror_in_rtl(mut self, mirror: bool) -> Self {
        self.mirror_in_rtl = Some(mirror);
        self
    }

    /// Promotes this icon from decorative to a semantic `Role::Image` accessibility node.
    pub fn label(mut self, id: impl Into<ElementId>, name: impl Into<SharedString>) -> Self {
        self.label = Some((id.into(), name.into()));
        self
    }

    /// Sets the Windows UIA `AutomationId` when [`Self::label`] is also configured.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }
}

impl RenderOnce for Icon {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let (bytes, default_mirror): (&[u8], bool) = match &self.source {
            IconSource::Builtin(name) => (
                name.svg_bytes_for(self.variant),
                name.default_mirror_in_rtl(),
            ),
            IconSource::SvgBytes(bytes) => (bytes.as_ref(), false),
        };
        let should_mirror = theme.layout.direction == Direction::Rtl
            && self.mirror_in_rtl.unwrap_or(default_mirror);

        let color = self
            .custom_color
            .or_else(|| self.color.map(|spec| resolve_color_spec(spec, &theme)))
            .unwrap_or_else(|| resolve_color_role(ColorRole::TextFillPrimary, &theme));
        let mut graphic = svg()
            .data(bytes)
            .size(self.size)
            .flex_shrink_0()
            .text_color(color);
        if should_mirror {
            graphic = graphic.with_transformation(Transformation::scale(size(-1.0, 1.0)));
        }

        if let Some((id, label)) = self.label {
            let mut host = div()
                .id(id)
                .test_support()
                .role(Role::Image)
                .aria_label(label)
                .flex()
                .items_center()
                .justify_center()
                .size(self.size)
                .child(graphic);
            if let Some(a11y_id) = self.accessibility_id {
                host = host.accessibility_id(a11y_id);
            }
            host.into_any_element()
        } else {
            graphic.into_any_element()
        }
    }
}

/// Renders an OS glyph codepoint using a system symbol font (defaults to `Segoe Fluent Icons`
/// with `Segoe MDL2 Assets` fallback).
///
/// Use [`SegoeGlyph`] constants for official Windows 11 symbol codepoints, or pass any Unicode
/// `char` with a custom `.font_family(...)`. Decorative unless `.label(id, name)` is set.
#[derive(IntoElement)]
pub struct FontIcon {
    glyph: SharedString,
    font_family: SharedString,
    size: Pixels,
    color: Option<ColorSpec>,
    custom_color: Option<Hsla>,
    mirror_in_rtl: bool,
    label: Option<(ElementId, SharedString)>,
    accessibility_id: Option<SharedString>,
}

impl FontIcon {
    /// Creates a [`FontIcon`] from a Unicode glyph codepoint (for example, [`SegoeGlyph::SETTING`]).
    pub fn new(glyph: char) -> Self {
        Self {
            glyph: SharedString::from(glyph.to_string()),
            font_family: SharedString::new_static(SegoeGlyph::FONT_FAMILY),
            size: px(16.0),
            color: None,
            custom_color: None,
            mirror_in_rtl: false,
            label: None,
            accessibility_id: None,
        }
    }

    /// Creates a [`FontIcon`] from a string glyph sequence.
    pub fn from_glyph(glyph: impl Into<SharedString>) -> Self {
        Self {
            glyph: glyph.into(),
            font_family: SharedString::new_static(SegoeGlyph::FONT_FAMILY),
            size: px(16.0),
            color: None,
            custom_color: None,
            mirror_in_rtl: false,
            label: None,
            accessibility_id: None,
        }
    }

    /// Overrides the glyph font family (defaults to `"Segoe Fluent Icons"`).
    pub fn font_family(mut self, family: impl Into<SharedString>) -> Self {
        self.font_family = family.into();
        self
    }

    /// Sets the glyph size in effective pixels (defaults to `16 epx`).
    pub fn size(mut self, size: impl Into<Pixels>) -> Self {
        self.size = size.into();
        self
    }

    /// Sets a semantic [`ColorRole`] or [`ColorSpec`] tint for this glyph.
    pub fn color_spec(mut self, color: impl Into<ColorSpec>) -> Self {
        self.color = Some(color.into());
        self.custom_color = None;
        self
    }

    /// Sets an explicit GPUI [`Hsla`] tint color for this glyph.
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.custom_color = Some(color.into());
        self.color = None;
        self
    }

    /// Enables or disables horizontal mirroring in RTL layouts.
    pub fn mirror_in_rtl(mut self, mirror: bool) -> Self {
        self.mirror_in_rtl = mirror;
        self
    }

    /// Promotes this glyph from decorative to a semantic `Role::Image` accessibility node.
    pub fn label(mut self, id: impl Into<ElementId>, name: impl Into<SharedString>) -> Self {
        self.label = Some((id.into(), name.into()));
        self
    }

    /// Sets the Windows UIA `AutomationId` when [`Self::label`] is also configured.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }
}

impl RenderOnce for FontIcon {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let font = Font {
            family: self.font_family,
            features: Default::default(),
            fallbacks: Some(FontFallbacks::from_fonts(vec![
                SegoeGlyph::FALLBACK_FONT_FAMILY.to_owned(),
            ])),
            weight: Default::default(),
            style: Default::default(),
        };

        let mut glyph_el = div()
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .size(self.size)
            .font(font)
            .text_size(self.size)
            .line_height(self.size)
            .child(self.glyph);

        if let Some(color) = self.custom_color {
            glyph_el = glyph_el.text_color(color);
        } else if let Some(spec) = self.color {
            glyph_el = glyph_el.text_color(resolve_color_spec(spec, &theme));
        }

        if let Some((id, label)) = self.label {
            let mut host = div()
                .id(id)
                .test_support()
                .role(Role::Image)
                .aria_label(label)
                .flex()
                .items_center()
                .justify_center()
                .size(self.size)
                .child(glyph_el);
            if let Some(a11y_id) = self.accessibility_id {
                host = host.accessibility_id(a11y_id);
            }
            host.into_any_element()
        } else {
            glyph_el.into_any_element()
        }
    }
}

type PathFactory = Rc<dyn Fn(Bounds<Pixels>, bool) -> Option<Path>>;

/// Renders a custom vector icon painted directly through GPUI's [`PathBuilder`] pipeline.
///
/// Construct via [`PathIcon::new`] for arbitrary [`PathBuilder`] geometry or [`PathIcon::polygon`]
/// for normalized `0.0..=1.0` polygon coordinates. Decorative unless `.label(id, name)` is set.
#[derive(IntoElement)]
pub struct PathIcon {
    build_path: PathFactory,
    size: Pixels,
    color: Option<ColorSpec>,
    custom_color: Option<Hsla>,
    mirror_in_rtl: bool,
    label: Option<(ElementId, SharedString)>,
    accessibility_id: Option<SharedString>,
}

impl PathIcon {
    /// Creates a [`PathIcon`] from a closure building a GPUI [`Path`] for the icon's bounds.
    pub fn new(build: impl Fn(Bounds<Pixels>) -> Option<Path> + 'static) -> Self {
        Self {
            build_path: Rc::new(move |bounds, _| build(bounds)),
            size: px(16.0),
            color: None,
            custom_color: None,
            mirror_in_rtl: false,
            label: None,
            accessibility_id: None,
        }
    }

    /// Creates a filled [`PathIcon`] from normalized `(x, y)` coordinates in `0.0..=1.0`.
    ///
    /// Automatically mirrors `x -> 1.0 - x` when [`Self::mirror_in_rtl`] is enabled in RTL windows.
    pub fn polygon(points: impl Into<Vec<(f32, f32)>>) -> Self {
        let points: Rc<[(f32, f32)]> = points.into().into();
        Self {
            build_path: Rc::new(move |bounds, mirrored| {
                if points.len() < 3 {
                    return None;
                }
                let mut builder = PathBuilder::fill();
                let mapped: Vec<_> = points
                    .iter()
                    .map(|&(nx, ny)| {
                        let x = if mirrored { 1.0 - nx } else { nx };
                        point(
                            bounds.origin.x + bounds.size.width * x,
                            bounds.origin.y + bounds.size.height * ny,
                        )
                    })
                    .collect();
                builder.add_polygon(&mapped, true);
                builder.build().ok()
            }),
            size: px(16.0),
            color: None,
            custom_color: None,
            mirror_in_rtl: false,
            label: None,
            accessibility_id: None,
        }
    }

    /// Sets the square logical icon size in effective pixels (defaults to `16 epx`).
    pub fn size(mut self, size: impl Into<Pixels>) -> Self {
        self.size = size.into();
        self
    }

    /// Sets a semantic [`ColorRole`] or [`ColorSpec`] fill tint for this path icon.
    pub fn color_spec(mut self, color: impl Into<ColorSpec>) -> Self {
        self.color = Some(color.into());
        self.custom_color = None;
        self
    }

    /// Sets an explicit GPUI [`Hsla`] fill tint color for this path icon.
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.custom_color = Some(color.into());
        self.color = None;
        self
    }

    /// Enables or disables horizontal mirroring in RTL layouts.
    pub fn mirror_in_rtl(mut self, mirror: bool) -> Self {
        self.mirror_in_rtl = mirror;
        self
    }

    /// Promotes this path icon from decorative to a semantic `Role::Image` accessibility node.
    pub fn label(mut self, id: impl Into<ElementId>, name: impl Into<SharedString>) -> Self {
        self.label = Some((id.into(), name.into()));
        self
    }

    /// Sets the Windows UIA `AutomationId` when [`Self::label`] is also configured.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }
}

impl RenderOnce for PathIcon {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let color = self
            .custom_color
            .or_else(|| self.color.map(|spec| resolve_color_spec(spec, &theme)))
            .unwrap_or_else(|| resolve_color_role(ColorRole::TextFillPrimary, &theme));
        let mirrored = self.mirror_in_rtl && theme.layout.direction == Direction::Rtl;
        let build_path = self.build_path;

        let graphic = canvas(
            |bounds, _, _| bounds,
            move |bounds, _, window, _| {
                if let Some(path) = build_path(bounds, mirrored) {
                    window.paint_path(path, color);
                }
            },
        )
        .flex_shrink_0()
        .size(self.size);

        if let Some((id, label)) = self.label {
            let mut host = div()
                .id(id)
                .test_support()
                .role(Role::Image)
                .aria_label(label)
                .flex()
                .items_center()
                .justify_center()
                .size(self.size)
                .child(graphic);
            if let Some(a11y_id) = self.accessibility_id {
                host = host.accessibility_id(a11y_id);
            }
            host.into_any_element()
        } else {
            graphic.into_any_element()
        }
    }
}
