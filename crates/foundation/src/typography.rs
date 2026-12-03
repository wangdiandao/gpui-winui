use std::{cell::RefCell, collections::HashSet};

use gpui::{
    App, Font, FontFallbacks, FontWeight, Global, Hsla, ParentElement, Pixels, Point, ShapedLine,
    SharedString, Styled, TextAlign, TextRun, Window, div, px,
};
use gpui_winui_theme::{Direction, FontFamilies, OpticalRamp, TextStyleSpec, TypeRole, Typography};

/// Native wrapping text styled with the active Windows Type Ramp metrics and direction.
pub fn wrapped_text(
    text: impl Into<SharedString>,
    role: TypeRole,
    tint: Hsla,
    window: &Window,
    cx: &App,
) -> gpui::Div {
    text_style(div().min_w_0(), role, window, cx)
        .text_color(tint)
        .whitespace_normal()
        .child(text.into())
}

/// Applies WinUI 3 font family, fallback chain, weight, scaled size, line height, and alignment.
pub fn text_style<E: Styled>(element: E, role: TypeRole, window: &Window, cx: &App) -> E {
    let theme = crate::current_winui_theme(window, cx);
    let style = theme.type_style(role);
    let font = font_for_style(&theme.typography, style, cx);
    apply_type_metrics(element, font, style, theme.layout.direction)
}

/// Applies WinUI 3 monospace font family, fallback chain, weight, scaled size, line height, and alignment.
pub fn mono_text_style<E: Styled>(element: E, role: TypeRole, window: &Window, cx: &App) -> E {
    let theme = crate::current_winui_theme(window, cx);
    let style = theme.type_style(role);
    let font = mono_font_for_style(&theme.typography, style, cx);
    apply_type_metrics(element, font, style, theme.layout.direction)
}

fn apply_type_metrics<E: Styled>(
    element: E,
    font: Font,
    style: TextStyleSpec,
    direction: Direction,
) -> E {
    element
        .font(font)
        .text_size(px(style.size))
        .line_height(px(style.line_height))
        .text_align(if direction == Direction::Rtl {
            TextAlign::Right
        } else {
            TextAlign::Left
        })
}

/// Maps `Segoe UI Variable` to its Windows 11 DirectWrite optical-size font family name
/// (`Segoe UI Variable Small` / `Segoe UI Variable Text` / `Segoe UI Variable Display`).
///
/// Returns `None` for custom primary font families so caller-configured font stacks are preserved.
pub fn optical_font_family(primary: &str, optical: OpticalRamp) -> Option<&'static str> {
    if primary.eq_ignore_ascii_case("Segoe UI Variable") {
        Some(match optical {
            OpticalRamp::Caption => "Segoe UI Variable Small",
            OpticalRamp::Text => "Segoe UI Variable Text",
            OpticalRamp::Display => "Segoe UI Variable Display",
        })
    } else {
        None
    }
}

type ResolvedFontEntry = (
    FontFamilies,
    Option<OpticalRamp>,
    SharedString,
    Option<FontFallbacks>,
);

struct InstalledFonts {
    families: HashSet<String>,
    revision: u64,
    resolved: RefCell<Vec<ResolvedFontEntry>>,
}

impl Global for InstalledFonts {}

thread_local! {
    static FALLBACK_INSTALLED_FONTS: RefCell<Option<InstalledFonts>> = const { RefCell::new(None) };
}

fn resolve_family_from_set(
    installed_lowercase: &HashSet<String>,
    families: &FontFamilies,
    optical: Option<OpticalRamp>,
) -> (SharedString, Option<FontFallbacks>) {
    let optical_candidate =
        optical.and_then(|ramp| optical_font_family(families.primary.as_ref(), ramp));
    let family = optical_candidate
        .into_iter()
        .chain(std::iter::once(families.primary.as_ref()))
        .chain(families.fallback.iter().map(AsRef::as_ref))
        .find(|name| {
            *name == ".SystemUIFont" || installed_lowercase.contains(&name.to_ascii_lowercase())
        })
        .map_or_else(
            || SharedString::new_static(".SystemUIFont"),
            |name| SharedString::from(name.to_owned()),
        );
    let fallbacks = Some(FontFallbacks::from_fonts(
        families
            .fallback
            .iter()
            .map(|name| name.as_ref().to_owned())
            .collect(),
    ));
    (family, fallbacks)
}

impl InstalledFonts {
    fn enumerate(cx: &App) -> Self {
        Self {
            families: cx
                .text_system()
                .all_font_names()
                .into_iter()
                .map(|name| name.to_ascii_lowercase())
                .collect(),
            revision: font_cache_revision(cx).wrapping_add(1),
            resolved: RefCell::new(Vec::new()),
        }
    }

    fn resolve_family(
        &self,
        families: &FontFamilies,
        optical: Option<OpticalRamp>,
    ) -> (SharedString, Option<FontFallbacks>) {
        if let Some((_, _, family, fallbacks)) = self
            .resolved
            .borrow()
            .iter()
            .find(|(cached, cached_optical, _, _)| cached == families && *cached_optical == optical)
        {
            return (family.clone(), fallbacks.clone());
        }
        let (family, fallbacks) = resolve_family_from_set(&self.families, families, optical);
        let mut resolved = self.resolved.borrow_mut();
        if resolved.len() < 64 {
            resolved.push((families.clone(), optical, family.clone(), fallbacks.clone()));
        }
        (family, fallbacks)
    }
}

/// Refreshes the installed-font snapshot and increments [`font_cache_revision`].
pub(crate) fn refresh_installed_fonts(cx: &mut App) -> bool {
    let next = InstalledFonts::enumerate(cx);
    let changed = cx
        .try_global::<InstalledFonts>()
        .is_none_or(|prev| prev.families != next.families);
    cx.set_global(next);
    FALLBACK_INSTALLED_FONTS.with_borrow_mut(|slot| *slot = None);
    changed
}

/// Cache invalidation key for the installed-font snapshot.
#[doc(hidden)]
pub fn font_cache_revision(cx: &App) -> u64 {
    cx.try_global::<InstalledFonts>()
        .map_or(0, |fonts| fonts.revision)
}

/// Resolves the first installed UI font family for a [`TextStyleSpec`], selecting the matching
/// [`OpticalRamp`] variant (`Segoe UI Variable Small` / `Text` / `Display`) when installed.
pub fn font_for_style(typography: &Typography, style: TextStyleSpec, cx: &App) -> Font {
    resolve_font(&typography.ui, Some(style.optical), style.weight, cx)
}

/// Resolves the UI font for a [`TypeRole`] using `typography`.
pub fn font_for_role(typography: &Typography, role: TypeRole, cx: &App) -> Font {
    font_for_style(typography, typography.style(role), cx)
}

/// Resolves the first installed monospace font family for a [`TextStyleSpec`].
pub fn mono_font_for_style(typography: &Typography, style: TextStyleSpec, cx: &App) -> Font {
    resolve_font(&typography.mono, None, style.weight, cx)
}

/// Resolves the monospace font for a [`TypeRole`] using `typography`.
pub fn mono_font_for_role(typography: &Typography, role: TypeRole, cx: &App) -> Font {
    mono_font_for_style(typography, typography.style(role), cx)
}

fn resolve_font(
    families: &FontFamilies,
    optical: Option<OpticalRamp>,
    weight: u16,
    cx: &App,
) -> Font {
    let (family, fallbacks) = match cx.try_global::<InstalledFonts>() {
        Some(installed) => installed.resolve_family(families, optical),
        None => FALLBACK_INSTALLED_FONTS.with_borrow_mut(|slot| {
            slot.get_or_insert_with(|| InstalledFonts::enumerate(cx))
                .resolve_family(families, optical)
        }),
    };
    Font {
        family,
        features: Default::default(),
        fallbacks,
        weight: FontWeight(f32::from(weight)),
        style: Default::default(),
    }
}

/// A single line shaped by GPUI so measurement and painting share identical metrics.
pub struct ShapedText {
    line: ShapedLine,
    line_height: Pixels,
}

impl ShapedText {
    /// Returns the underlying GPUI [`ShapedLine`].
    pub fn line(&self) -> &ShapedLine {
        &self.line
    }

    /// Returns the resolved line height in logical pixels.
    pub fn line_height(&self) -> Pixels {
        self.line_height
    }

    /// Paints the shaped text line at `origin` with horizontal alignment.
    pub fn paint(
        &self,
        origin: Point<Pixels>,
        align: TextAlign,
        align_width: Option<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) -> gpui::Result<()> {
        self.line
            .paint(origin, self.line_height, align, align_width, window, cx)
    }
}

/// Shapes a single line of text with WinUI typography metrics. Returns `None` for multiline text.
pub fn shape_text(
    text: impl Into<SharedString>,
    style: TextStyleSpec,
    typography: &Typography,
    color: Hsla,
    window: &Window,
    cx: &App,
) -> Option<ShapedText> {
    let text = text.into();
    if text.contains(['\r', '\n']) {
        return None;
    }
    let style = typography.scale_style(style);
    let run = TextRun {
        len: text.len(),
        font: font_for_style(typography, style, cx),
        color,
        ..Default::default()
    };
    let line = window
        .text_system()
        .shape_line(text, px(style.size), &[run], None);
    Some(ShapedText {
        line,
        line_height: px(style.line_height),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn installed(names: &[&str]) -> HashSet<String> {
        names.iter().map(|n| n.to_ascii_lowercase()).collect()
    }

    #[test]
    fn optical_ramp_selects_segoe_ui_variable_variants_and_caches_per_ramp() {
        let fonts = InstalledFonts {
            families: installed(&[
                "Segoe UI Variable Small",
                "Segoe UI Variable Text",
                "Segoe UI Variable Display",
                "Segoe UI",
            ]),
            revision: 1,
            resolved: RefCell::new(Vec::new()),
        };
        let ui = FontFamilies::ui_default();

        assert_eq!(
            fonts.resolve_family(&ui, Some(OpticalRamp::Caption)).0,
            "Segoe UI Variable Small"
        );
        assert_eq!(
            fonts.resolve_family(&ui, Some(OpticalRamp::Text)).0,
            "Segoe UI Variable Text"
        );
        assert_eq!(
            fonts.resolve_family(&ui, Some(OpticalRamp::Display)).0,
            "Segoe UI Variable Display"
        );
        // Repeated lookups hit the per-ramp cache without colliding across optical ramps.
        assert_eq!(
            fonts.resolve_family(&ui, Some(OpticalRamp::Caption)).0,
            "Segoe UI Variable Small"
        );
        assert_eq!(
            fonts.resolve_family(&ui, Some(OpticalRamp::Display)).0,
            "Segoe UI Variable Display"
        );
    }

    #[test]
    fn optical_ramp_falls_back_gracefully_when_variable_fonts_absent() {
        let win10 = installed(&["Segoe UI", "Microsoft YaHei UI"]);
        let ui = FontFamilies::ui_default();
        assert_eq!(
            resolve_family_from_set(&win10, &ui, Some(OpticalRamp::Display)).0,
            "Segoe UI"
        );

        let empty = installed(&[]);
        assert_eq!(
            resolve_family_from_set(&empty, &ui, Some(OpticalRamp::Text)).0,
            ".SystemUIFont"
        );

        let custom = FontFamilies::new("Inter", ["Segoe UI"]);
        let with_inter = installed(&["Inter", "Segoe UI Variable Display"]);
        assert_eq!(
            resolve_family_from_set(&with_inter, &custom, Some(OpticalRamp::Display)).0,
            "Inter"
        );
    }

    #[test]
    fn monospace_resolution_prefers_cascadia_mono_then_consolas() {
        let mono = FontFamilies::monospace_default();
        let with_cascadia = installed(&["Cascadia Mono", "Consolas"]);
        assert_eq!(
            resolve_family_from_set(&with_cascadia, &mono, None).0,
            "Cascadia Mono"
        );

        let with_consolas = installed(&["Consolas", "SF Mono"]);
        assert_eq!(
            resolve_family_from_set(&with_consolas, &mono, None).0,
            "Consolas"
        );
    }
}
