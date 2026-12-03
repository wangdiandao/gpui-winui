use std::{cell::RefCell, collections::HashSet};

use gpui::{
    App, Font, FontFallbacks, FontWeight, Global, Hsla, ParentElement, Pixels, Point, ShapedLine,
    SharedString, Styled, TextAlign, TextRun, Window, div, px,
};
use gpui_winui_theme::{Direction, FontFamilies, TextStyleSpec, TypeRole, Typography};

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
    element
        .font(font)
        .text_size(px(style.size))
        .line_height(px(style.line_height))
        .text_align(if theme.layout.direction == Direction::Rtl {
            TextAlign::Right
        } else {
            TextAlign::Left
        })
}

type ResolvedFontEntry = (FontFamilies, SharedString, Option<FontFallbacks>);

struct InstalledFonts {
    families: HashSet<String>,
    revision: u64,
    resolved: RefCell<Vec<ResolvedFontEntry>>,
}

impl Global for InstalledFonts {}

thread_local! {
    static FALLBACK_INSTALLED_FONTS: RefCell<Option<InstalledFonts>> = const { RefCell::new(None) };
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

    fn resolve_family(&self, families: &FontFamilies) -> (SharedString, Option<FontFallbacks>) {
        if let Some((_, family, fallbacks)) = self
            .resolved
            .borrow()
            .iter()
            .find(|(cached, _, _)| cached == families)
        {
            return (family.clone(), fallbacks.clone());
        }
        let family = std::iter::once(&families.primary)
            .chain(families.fallback.iter())
            .find(|name| {
                name.as_ref() == ".SystemUIFont"
                    || self.families.contains(&name.to_ascii_lowercase())
            })
            .map_or_else(
                || SharedString::new_static(".SystemUIFont"),
                |name| SharedString::from(name.as_ref().to_owned()),
            );
        let fallbacks = Some(FontFallbacks::from_fonts(
            families
                .fallback
                .iter()
                .map(|name| name.as_ref().to_owned())
                .collect(),
        ));
        let mut resolved = self.resolved.borrow_mut();
        if resolved.len() < 32 {
            resolved.push((families.clone(), family.clone(), fallbacks.clone()));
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

/// Resolves the first installed UI font family for a [`TextStyleSpec`].
pub fn font_for_style(typography: &Typography, style: TextStyleSpec, cx: &App) -> Font {
    resolve_font(&typography.ui, style.weight, cx)
}

/// Resolves the UI font for a [`TypeRole`] using `typography`.
pub fn font_for_role(typography: &Typography, role: TypeRole, cx: &App) -> Font {
    font_for_style(typography, typography.style(role), cx)
}

fn resolve_font(families: &FontFamilies, weight: u16, cx: &App) -> Font {
    let (family, fallbacks) = match cx.try_global::<InstalledFonts>() {
        Some(installed) => installed.resolve_family(families),
        None => FALLBACK_INSTALLED_FONTS.with_borrow_mut(|slot| {
            slot.get_or_insert_with(|| InstalledFonts::enumerate(cx))
                .resolve_family(families)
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
