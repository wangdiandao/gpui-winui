use std::{cell::Cell, rc::Rc, sync::Arc};

use gpui::{
    AnyElement, App, Bounds, ElementId, Font, FontFallbacks, Hsla, ImageSource, InteractiveElement,
    IntoElement, ObjectFit, ParentElement, Path, PathBuilder, Pixels, RenderOnce, Role,
    SharedString, StatefulInteractiveElement, Styled, StyledImage as _, Transformation, Window,
    canvas, div, img, point, px, size, svg,
};
use gpui_base::TestSupportExt as _;
use gpui_winui_foundation::{
    ColorRole, ColorSpec, Direction, current_winui_theme, font_cache_revision, resolve_color_role,
    resolve_color_spec,
};
use gpui_winui_icons::{IconName, IconVariant, SegoeGlyph, Symbol};

thread_local! {
    static CACHED_SEGOE_ICON_FONT: Cell<Option<(u64, Option<&'static str>)>> =
        const { Cell::new(None) };
}

fn resolve_segoe_icon_font_from_names<S: AsRef<str>>(names: &[S]) -> Option<&'static str> {
    let mut has_mdl2 = false;
    for name in names {
        let name = name.as_ref();
        if name.eq_ignore_ascii_case(SegoeGlyph::FONT_FAMILY) {
            return Some(SegoeGlyph::FONT_FAMILY);
        }
        if name.eq_ignore_ascii_case(SegoeGlyph::FALLBACK_FONT_FAMILY) {
            has_mdl2 = true;
        }
    }
    has_mdl2.then_some(SegoeGlyph::FALLBACK_FONT_FAMILY)
}

/// Returns the preferred installed Windows Fluent symbol font (`"Segoe Fluent Icons"` or
/// `"Segoe MDL2 Assets"`), cached per [`font_cache_revision`].
pub(crate) fn preferred_segoe_icon_font(cx: &App) -> Option<&'static str> {
    let rev = font_cache_revision(cx);
    if let Some((cached_rev, cached_family)) = CACHED_SEGOE_ICON_FONT.get()
        && cached_rev == rev
    {
        return cached_family;
    }
    let names = cx.text_system().all_font_names();
    let family = resolve_segoe_icon_font_from_names(&names);
    CACHED_SEGOE_ICON_FONT.set(Some((rev, family)));
    family
}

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
    use_system_font: Option<bool>,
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
            use_system_font: None,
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
            use_system_font: None,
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

    /// Explicitly enables or disables native `Segoe Fluent Icons` rendering for built-in regular
    /// icons when installed on Windows.
    ///
    /// By default, regular built-in icons render with `Segoe Fluent Icons` (or `Segoe MDL2 Assets`)
    /// when installed on Windows and fall back automatically to embedded Fluent SVGs otherwise.
    pub fn use_system_font(mut self, use_system_font: bool) -> Self {
        self.use_system_font = Some(use_system_font);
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
        let color = self
            .custom_color
            .or_else(|| self.color.map(|spec| resolve_color_spec(spec, &theme)))
            .unwrap_or_else(|| resolve_color_role(ColorRole::TextFillPrimary, &theme));

        if let IconSource::Builtin(name) = self.source {
            let want_system_font = self.use_system_font.unwrap_or(cfg!(target_os = "windows"));
            if want_system_font
                && self.variant == IconVariant::Regular
                && name != IconName::MoreVertical
                && let Some(glyph) = name.segoe_glyph()
                && let Some(font_family) = preferred_segoe_icon_font(cx)
            {
                let mut font_icon = FontIcon::new(glyph)
                    .font_family(font_family)
                    .size(self.size)
                    .color(color);
                if let Some(mirror) = self.mirror_in_rtl {
                    font_icon = font_icon.mirror_in_rtl(mirror);
                }
                if let Some((id, label)) = self.label {
                    font_icon = font_icon.label(id, label);
                }
                if let Some(a11y_id) = self.accessibility_id {
                    font_icon = font_icon.accessibility_id(a11y_id);
                }
                return font_icon.into_any_element();
            }
        }

        let (bytes, default_mirror): (&[u8], bool) = match &self.source {
            IconSource::Builtin(name) => (
                name.svg_bytes_for(self.variant),
                name.default_mirror_in_rtl(),
            ),
            IconSource::SvgBytes(bytes) => (bytes.as_ref(), false),
        };
        let should_mirror = theme.layout.direction == Direction::Rtl
            && self.mirror_in_rtl.unwrap_or(default_mirror);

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
///
/// # RTL Mirroring
///
/// By default (`mirror_in_rtl` unset), directional `Segoe Fluent Icons` / `Segoe MDL2 Assets`
/// glyphs (those with an official [`SegoeGlyph::mirrored_rtl`] pair or whose built-in [`IconName`]
/// defaults to RTL mirroring) mirror automatically in RTL layouts (including inside
/// [`gpui_winui_foundation::ThemeScope`]). Call `.mirror_in_rtl(bool)` to override explicitly:
/// 1. If the glyph has an official mirrored `Segoe Fluent Icons` counterpart in
///    [`SegoeGlyph::mirrored_rtl`] (for example, `Back` ↔ `Forward`, `ChevronLeft` ↔
///    `ChevronRight`, `BulletList` ↔ `BulletedListMirrored`, `Send` ↔ `SendMirrored`),
///    that mirrored glyph codepoint is rendered natively.
/// 2. Otherwise, for `Segoe Fluent Icons` / `Segoe MDL2 Assets` glyphs that map to a built-in
///    [`IconName`] via [`IconName::from_segoe_glyph`], `FontIcon` renders the horizontally
///    mirrored Fluent SVG (`Transformation::scale(size(-1.0, 1.0))`) so directional icons
///    such as `Volume` or `Share` still mirror accurately.
/// 3. For custom third-party glyph fonts without a mirrored codepoint mapping, GPUI's
///    `Window::paint_glyph` does not currently accept an arbitrary horizontal transform matrix,
///    so the original glyph is rendered directly.
#[derive(IntoElement)]
pub struct FontIcon {
    glyph: SharedString,
    font_family: SharedString,
    size: Pixels,
    color: Option<ColorSpec>,
    custom_color: Option<Hsla>,
    mirror_in_rtl: Option<bool>,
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
            mirror_in_rtl: None,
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
            mirror_in_rtl: None,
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

    /// Explicitly enables or disables horizontal mirroring in RTL layouts.
    pub fn mirror_in_rtl(mut self, mirror: bool) -> Self {
        self.mirror_in_rtl = Some(mirror);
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

    /// Returns whether this [`FontIcon`] should mirror in `direction`, honoring explicit
    /// `.mirror_in_rtl(...)` overrides and otherwise auto-mirroring directional Segoe glyphs.
    #[must_use]
    pub fn should_mirror_in(&self, direction: Direction) -> bool {
        direction == Direction::Rtl
            && self
                .mirror_in_rtl
                .unwrap_or_else(|| self.default_mirror_in_rtl())
    }

    /// Resolves the glyph string that will be rendered for the given layout [`Direction`],
    /// applying official [`SegoeGlyph::mirrored_rtl`] substitution when mirroring is active in RTL.
    #[must_use]
    pub fn resolved_glyph(&self, direction: Direction) -> SharedString {
        if self.should_mirror_in(direction)
            && let Some(single) = self.single_char()
            && let Some(mirrored) = SegoeGlyph::mirrored_rtl(single)
        {
            return SharedString::from(mirrored.to_string());
        }
        self.glyph.clone()
    }

    fn default_mirror_in_rtl(&self) -> bool {
        self.is_segoe_symbol_font()
            && self.single_char().is_some_and(|ch| {
                SegoeGlyph::mirrored_rtl(ch).is_some()
                    || IconName::from_segoe_glyph(ch)
                        .is_some_and(|icon| icon.default_mirror_in_rtl())
            })
    }

    fn single_char(&self) -> Option<char> {
        let mut chars = self.glyph.chars();
        let first = chars.next()?;
        chars.next().is_none().then_some(first)
    }

    fn is_segoe_symbol_font(&self) -> bool {
        self.font_family.as_ref() == SegoeGlyph::FONT_FAMILY
            || self.font_family.as_ref() == SegoeGlyph::FALLBACK_FONT_FAMILY
    }
}

impl RenderOnce for FontIcon {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let direction = theme.layout.direction;
        let should_mirror = self.should_mirror_in(direction);
        let is_segoe = self.is_segoe_symbol_font();
        let installed_segoe = is_segoe.then(|| preferred_segoe_icon_font(cx)).flatten();

        let needs_svg_fallback = is_segoe
            && (installed_segoe.is_none()
                || (should_mirror
                    && self
                        .single_char()
                        .is_some_and(|ch| SegoeGlyph::mirrored_rtl(ch).is_none())));

        let graphic: AnyElement = if needs_svg_fallback
            && let Some(single) = self.single_char()
            && let Some(icon_name) = IconName::from_segoe_glyph(single)
        {
            let color = self
                .custom_color
                .or_else(|| self.color.map(|spec| resolve_color_spec(spec, &theme)))
                .unwrap_or_else(|| resolve_color_role(ColorRole::TextFillPrimary, &theme));
            let mut graphic = svg()
                .data(icon_name.svg_bytes(false))
                .size(self.size)
                .flex_shrink_0()
                .text_color(color);
            if should_mirror {
                graphic = graphic.with_transformation(Transformation::scale(size(-1.0, 1.0)));
            }
            graphic.into_any_element()
        } else {
            let rendered_glyph = self.resolved_glyph(direction);
            let family = if is_segoe {
                installed_segoe
                    .map(SharedString::new_static)
                    .unwrap_or(self.font_family)
            } else {
                self.font_family
            };
            let font = Font {
                family,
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
                .child(rendered_glyph);

            if let Some(color) = self.custom_color {
                glyph_el = glyph_el.text_color(color);
            } else if let Some(spec) = self.color {
                glyph_el = glyph_el.text_color(resolve_color_spec(spec, &theme));
            }
            glyph_el.into_any_element()
        };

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
            graphic
        }
    }
}

/// Renders a standard WinUI 3 [`Symbol`] icon (`Microsoft.UI.Xaml.Controls.SymbolIcon`).
///
/// On Windows, defaults to crisp `Segoe Fluent Icons` (or `Segoe MDL2 Assets`) rendering via
/// [`FontIcon`] for regular symbols when installed, falling back automatically to the embedded
/// cross-platform Fluent SVG catalog when absent or when [`IconVariant::Filled`] is selected.
/// Call `.use_system_font(bool)` to override explicitly. Automatically mirrors directional
/// symbols in RTL layouts unless explicitly overridden via `.mirror_in_rtl(...)`.
#[derive(IntoElement)]
pub struct SymbolIcon {
    symbol: Symbol,
    variant: IconVariant,
    size: Pixels,
    color: Option<ColorSpec>,
    custom_color: Option<Hsla>,
    use_system_font: Option<bool>,
    mirror_in_rtl: Option<bool>,
    label: Option<(ElementId, SharedString)>,
    accessibility_id: Option<SharedString>,
}

impl SymbolIcon {
    /// Creates a [`SymbolIcon`] from a standard WinUI 3 [`Symbol`].
    pub fn new(symbol: Symbol) -> Self {
        Self {
            symbol,
            variant: IconVariant::Regular,
            size: px(16.0),
            color: None,
            custom_color: None,
            use_system_font: None,
            mirror_in_rtl: None,
            label: None,
            accessibility_id: None,
        }
    }

    /// Selects the Filled (`true`) or Regular (`false`) Fluent SVG variant (ignored when
    /// [`Self::use_system_font`] is `true`).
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

    /// Sets a semantic [`ColorRole`] or [`ColorSpec`] tint for this symbol.
    pub fn color_spec(mut self, color: impl Into<ColorSpec>) -> Self {
        self.color = Some(color.into());
        self.custom_color = None;
        self
    }

    /// Sets an explicit GPUI [`Hsla`] tint color for this symbol.
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.custom_color = Some(color.into());
        self.color = None;
        self
    }

    /// Overrides whether the symbol renders through [`FontIcon`] using `Segoe Fluent Icons`
    /// (`true`) or the embedded Fluent SVG catalog (`false`).
    ///
    /// When unset, defaults to `Segoe Fluent Icons` on Windows for regular symbols when installed,
    /// with automatic fallback to embedded Fluent SVGs.
    pub fn use_system_font(mut self, use_system_font: bool) -> Self {
        self.use_system_font = Some(use_system_font);
        self
    }

    /// Explicitly enables or disables horizontal mirroring in RTL layouts.
    pub fn mirror_in_rtl(mut self, mirror: bool) -> Self {
        self.mirror_in_rtl = Some(mirror);
        self
    }

    /// Promotes this symbol icon from decorative to a semantic `Role::Image` accessibility node.
    pub fn label(mut self, id: impl Into<ElementId>, name: impl Into<SharedString>) -> Self {
        self.label = Some((id.into(), name.into()));
        self
    }

    /// Sets the Windows UIA `AutomationId` when [`Self::label`] is also configured.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }
    /// Returns whether this [`SymbolIcon`] should mirror in `direction`.
    #[must_use]
    pub fn should_mirror_in(&self, direction: Direction) -> bool {
        direction == Direction::Rtl
            && self
                .mirror_in_rtl
                .unwrap_or_else(|| self.symbol.default_mirror_in_rtl())
    }
}

impl RenderOnce for SymbolIcon {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let direction = current_winui_theme(window, cx).layout.direction;
        let should_mirror = self.should_mirror_in(direction);
        let use_system_font = match self.use_system_font {
            Some(explicit) => explicit,
            None => {
                cfg!(target_os = "windows")
                    && self.variant == IconVariant::Regular
                    && preferred_segoe_icon_font(cx).is_some()
            }
        };

        if use_system_font {
            let mut icon = FontIcon::new(self.symbol.segoe_glyph())
                .size(self.size)
                .mirror_in_rtl(should_mirror);
            if let Some(color) = self.custom_color {
                icon = icon.color(color);
            } else if let Some(spec) = self.color {
                icon = icon.color_spec(spec);
            }
            if let Some((id, label)) = self.label {
                icon = icon.label(id, label);
            }
            if let Some(a11y_id) = self.accessibility_id {
                icon = icon.accessibility_id(a11y_id);
            }
            icon.into_any_element()
        } else {
            let mut icon = Icon::new(self.symbol.icon_name())
                .filled(self.variant.is_filled())
                .use_system_font(false)
                .size(self.size)
                .mirror_in_rtl(should_mirror);
            if let Some(color) = self.custom_color {
                icon = icon.color(color);
            } else if let Some(spec) = self.color {
                icon = icon.color_spec(spec);
            }
            if let Some((id, label)) = self.label {
                icon = icon.label(id, label);
            }
            if let Some(a11y_id) = self.accessibility_id {
                icon = icon.accessibility_id(a11y_id);
            }
            icon.into_any_element()
        }
    }
}

type FallbackFactory = Box<dyn Fn() -> AnyElement + 'static>;

/// Renders a raster bitmap icon (`Microsoft.UI.Xaml.Controls.BitmapIcon`) from any GPUI
/// [`ImageSource`] (URI, file path, embedded [`gpui::Image`], or [`gpui::RenderImage`]).
///
/// Matches WinUI 3's `ShowAsMonochrome` default (`true`): when `show_as_monochrome` is `true`,
/// renders the bitmap in monochrome via GPUI's `StyledImage::grayscale(true)` shader path;
/// when `false`, renders the bitmap in full original color. Decorative unless `.label(id, name)`
/// is set.
///
/// # GPUI Adaptation
///
/// GPUI's `PolychromeSprite` pipeline supports grayscale desaturation (`grayscale(true)`) rather
/// than arbitrary foreground alpha-mask recoloring of raster bitmaps. For vector icons that need
/// exact theme foreground color tinting, prefer [`Icon`] or [`SymbolIcon`].
#[derive(IntoElement)]
pub struct BitmapIcon {
    source: ImageSource,
    show_as_monochrome: bool,
    size: Pixels,
    object_fit: ObjectFit,
    fallback: Option<FallbackFactory>,
    label: Option<(ElementId, SharedString)>,
    accessibility_id: Option<SharedString>,
}

impl BitmapIcon {
    /// Creates a [`BitmapIcon`] from any GPUI [`ImageSource`] with `show_as_monochrome` enabled
    /// by default (matching WinUI 3 `BitmapIcon.ShowAsMonochrome`).
    pub fn new(source: impl Into<ImageSource>) -> Self {
        Self {
            source: source.into(),
            show_as_monochrome: true,
            size: px(16.0),
            object_fit: ObjectFit::Contain,
            fallback: None,
            label: None,
            accessibility_id: None,
        }
    }

    /// Controls whether the bitmap renders as monochrome (`true`, default) or full color (`false`).
    pub fn show_as_monochrome(mut self, monochrome: bool) -> Self {
        self.show_as_monochrome = monochrome;
        self
    }

    /// Sets the square logical icon size in effective pixels (defaults to `16 epx`).
    pub fn size(mut self, size: impl Into<Pixels>) -> Self {
        self.size = size.into();
        self
    }

    /// Sets how the bitmap fits inside its icon box (defaults to [`ObjectFit::Contain`]).
    pub fn object_fit(mut self, fit: ObjectFit) -> Self {
        self.object_fit = fit;
        self
    }

    /// Sets an optional fallback element rendered if the image source fails to load.
    pub fn fallback(mut self, fallback: impl Fn() -> AnyElement + 'static) -> Self {
        self.fallback = Some(Box::new(fallback));
        self
    }

    /// Promotes this bitmap icon from decorative to a semantic `Role::Image` accessibility node.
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

impl RenderOnce for BitmapIcon {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let mut graphic = img(self.source)
            .size(self.size)
            .flex_shrink_0()
            .object_fit(self.object_fit)
            .grayscale(self.show_as_monochrome);

        if let Some(fallback) = self.fallback {
            graphic = graphic.with_fallback(fallback);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn segoe_icon_font_resolution_prefers_fluent_then_mdl2_then_none() {
        assert_eq!(
            resolve_segoe_icon_font_from_names(&[
                "Segoe UI",
                "Segoe MDL2 Assets",
                "Segoe Fluent Icons"
            ]),
            Some(SegoeGlyph::FONT_FAMILY)
        );
        assert_eq!(
            resolve_segoe_icon_font_from_names(&["segoe mdl2 assets", "Segoe UI"]),
            Some(SegoeGlyph::FALLBACK_FONT_FAMILY)
        );
        assert_eq!(
            resolve_segoe_icon_font_from_names(&["Segoe UI", "Inter"]),
            None
        );
    }
}
