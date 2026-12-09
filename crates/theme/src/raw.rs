//! Raw resource representation emitted by `cargo xtask xaml-import`.

/// Where a resource definition came from, in increasing precedence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Layer {
    /// The framework's `generic.xaml`.
    Generic,
    /// The controls library's default styles (`DefaultStyle` pages).
    DefaultStyles,
    /// The controls library's theme resources (`XamlControlsResources`).
    ThemeResources,
    /// The Compact density overrides, active only in Compact density.
    Compact,
}

/// The dictionary a definition belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Dict {
    /// Outside `ThemeDictionaries`.
    Shared,
    /// `ThemeDictionaries` entry `Default` (the dark theme).
    Default,
    /// `ThemeDictionaries` entry `Light`.
    Light,
    /// `ThemeDictionaries` entry `HighContrast`.
    HighContrast,
}

/// A color given literally (`0xAARRGGBB`) or by reference to another key.
#[derive(Clone, Copy, Debug)]
pub(crate) enum ColorSrc {
    Literal(u32),
    Ref(u16),
}

#[derive(Debug)]
pub(crate) struct RawGradient {
    pub start: (f32, f32),
    pub end: (f32, f32),
    pub absolute: bool,
    pub stops: &'static [(f32, ColorSrc)],
    /// `ScaleX`, `ScaleY`, `CenterX`, `CenterY` of a `RelativeTransform`.
    pub transform: Option<[f32; 4]>,
    pub opacity: f32,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Raw {
    Color(ColorSrc),
    Alias(u16),
    Solid {
        color: ColorSrc,
        opacity: f32,
    },
    Gradient(&'static RawGradient),
    Acrylic {
        tint: ColorSrc,
        tint_opacity: f32,
        luminosity: Option<f32>,
        fallback: ColorSrc,
    },
    Thickness([f32; 4]),
    CornerRadius([f32; 4]),
    Double(f64),
    Int(i64),
    Bool(bool),
    Str(&'static str),
    FontWeight(u16),
    FontFamily(&'static str),
    SystemBackdrop(&'static str),
}

#[derive(Debug)]
pub(crate) struct Entry {
    pub layer: Layer,
    pub dict: Dict,
    pub value: Raw,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum RawSetter {
    Resource(u16),
    Literal(&'static str),
}

#[derive(Debug)]
pub(crate) struct RawStyle {
    pub layer: Layer,
    pub target: &'static str,
    /// Name of the `BasedOn` style, if any.
    pub based_on: Option<&'static str>,
    pub setters: &'static [(&'static str, RawSetter)],
}
