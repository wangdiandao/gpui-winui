use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write as _,
    fs,
    path::Path,
};

use serde::Deserialize;
use serde_json::Value;

use crate::Result;

const INPUT: &str = "tokens/winui.json";
const RUST: &str = "crates/theme/src/generated.rs";
const INDEX: &str = "docs/theme/token-index.md";
const INDEX_ZH: &str = "docs/theme/token-index.zh.md";
const BEGIN_MARKER: &str = "<!-- BEGIN GENERATED TOKENS -->";
const END_MARKER: &str = "<!-- END GENERATED TOKENS -->";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    version: String,
    groups: Vec<Group>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Group {
    source: String,
    tokens: Vec<Token>,
}

#[derive(Debug, Deserialize, PartialEq, Eq, Clone, Copy)]
#[serde(rename_all = "kebab-case")]
enum Kind {
    Argb,
    ColorRole,
    ElevationBorder,
    TypeStyle,
    Corners,
    Epx,
    Elevation,
    Ms,
    Easing,
    DensityMetrics,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Token {
    name: String,
    kind: Kind,
    value: Option<Value>,
    #[serde(rename = "ref")]
    reference: Option<String>,
    upstream: String,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Layer {
    Reference,
    ThemeResource,
    Control,
}

impl Token {
    fn layer(&self) -> Layer {
        match self.name.split('.').nth(1) {
            Some("ref") => Layer::Reference,
            Some("sys") => Layer::ThemeResource,
            Some("ctrl") => Layer::Control,
            _ => unreachable!("token name has been validated"),
        }
    }
}

impl Kind {
    fn rust_type(self) -> &'static str {
        match self {
            Self::Argb => "Argb",
            Self::ColorRole => "ColorRole",
            Self::ElevationBorder => "[ElevationBorderSpec; 3]",
            Self::TypeStyle => "TextStyleSpec",
            Self::Corners => "CornerShape",
            Self::Epx => "f32",
            Self::Elevation => "ElevationSpecData",
            Self::Ms => "u16",
            Self::Easing => "CubicBezier",
            Self::DensityMetrics => "DensityMetrics",
        }
    }

    fn variant(self) -> &'static str {
        match self {
            Self::Argb => "Color",
            Self::ColorRole => "ColorRole",
            Self::ElevationBorder => "ElevationBorder",
            Self::TypeStyle => "TypeStyle",
            Self::Corners => "Corners",
            Self::Epx => "Epx",
            Self::Elevation => "Elevation",
            Self::Ms => "Milliseconds",
            Self::Easing => "Easing",
            Self::DensityMetrics => "DensityMetrics",
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ColorRoleModes {
    light: String,
    dark: String,
    high_contrast: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ElevationBorderModeSpec {
    top: String,
    bottom: String,
    stroke_width: f32,
    bottom_stroke_width: f32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ElevationBorderModes {
    light: ElevationBorderModeSpec,
    dark: ElevationBorderModeSpec,
    high_contrast: ElevationBorderModeSpec,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TypeStyleInput {
    size: f32,
    line_height: f32,
    weight: u16,
    optical: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ShadowInput {
    offset_y: f32,
    blur: f32,
    spread: f32,
    alpha: u8,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ElevationInput {
    depth: f32,
    stroke_width: f32,
    light_key: ShadowInput,
    light_ambient: ShadowInput,
    dark_key: ShadowInput,
    dark_ambient: ShadowInput,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DensityMetricsInput {
    control_height: f32,
    control_min_width: f32,
    list_item_height: f32,
    nav_item_height: f32,
    tree_item_height: f32,
    menu_item_height: f32,
    expander_header_height: f32,
    item_spacing: f32,
    padding_horizontal: f32,
    padding_vertical: f32,
    input_padding_horizontal: f32,
    input_padding_vertical: f32,
    checkbox_size: f32,
    radio_size: f32,
    toggle_width: f32,
    toggle_height: f32,
    slider_thumb_size: f32,
    slider_track_thickness: f32,
    font_size_delta: f32,
}

pub(crate) fn run(check: bool) -> Result {
    let manifest = serde_json::from_str::<Manifest>(&fs::read_to_string(INPUT)?)?;
    let (rust, index_section_en, index_section_zh) = generate(&manifest)?;
    let index_en = splice_markdown(&fs::read_to_string(INDEX)?, &index_section_en)?;
    let index_zh = splice_markdown(&fs::read_to_string(INDEX_ZH)?, &index_section_zh)?;

    for (path, contents) in [(RUST, rust), (INDEX, index_en), (INDEX_ZH, index_zh)] {
        if check {
            let matches = fs::read_to_string(path)
                .is_ok_and(|current| current.replace("\r\n", "\n") == contents);
            if !matches {
                return Err(format!("{path} is stale. Run cargo xtask tokens").into());
            }
        } else if !Path::new(path).exists()
            || fs::read_to_string(path)?.replace("\r\n", "\n") != contents
        {
            fs::write(path, contents)?;
        }
    }
    println!(
        "WinUI tokens verified ({})",
        if check { "check" } else { "generate" }
    );
    Ok(())
}

fn splice_markdown(existing: &str, generated_block: &str) -> Result<String> {
    let normalized = existing.replace("\r\n", "\n");
    let block = format!("{BEGIN_MARKER}\n{generated_block}\n{END_MARKER}\n");
    if let (Some(start), Some(end)) = (normalized.find(BEGIN_MARKER), normalized.find(END_MARKER)) {
        if end < start {
            return Err("invalid generated token markers".into());
        }
        let prefix = normalized[..start].trim_end();
        let suffix = normalized[end + END_MARKER.len()..].trim_start_matches('\n');
        let mut out = format!("{prefix}\n\n{block}");
        if !suffix.is_empty() {
            out.push('\n');
            out.push_str(suffix);
        }
        Ok(out)
    } else {
        Ok(format!("{}\n\n{block}", normalized.trim_end()))
    }
}

type TokenMap<'a> = BTreeMap<&'a str, (&'a Token, &'a str, String)>;

fn generate(manifest: &Manifest) -> Result<(String, String, String)> {
    if manifest.version.trim().is_empty() {
        return Err("manifest version must not be empty".into());
    }
    let mut tokens: TokenMap<'_> = BTreeMap::new();
    let mut identifiers = BTreeSet::new();
    for group in &manifest.groups {
        if !(group.source.starts_with("https://") || group.source == "docs/theme/theme.md")
            || group
                .source
                .contains(|c: char| c.is_whitespace() || "()|<>".contains(c))
            || group.tokens.is_empty()
        {
            return Err(format!("invalid source group: {}", group.source).into());
        }
        for token in &group.tokens {
            let parts = token.name.split('.').collect::<Vec<_>>();
            if !matches!(parts.as_slice(), ["winui", "ref" | "sys" | "ctrl", _, ..])
                || !parts.iter().all(|part| {
                    part.split('-').all(|segment| {
                        !segment.is_empty()
                            && segment
                                .bytes()
                                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
                    })
                })
                || token.upstream.trim().is_empty()
                || token.upstream.contains(['\n', '\r', '|', '`'])
            {
                return Err(format!("invalid name or upstream symbol: {}", token.name).into());
            }
            if token.value.is_some() == token.reference.is_some() {
                return Err(format!(
                    "{}: must specify exactly one of `value` or `ref`",
                    token.name
                )
                .into());
            }
            if token.layer() == Layer::Reference && token.reference.is_some() {
                return Err(format!(
                    "{}: Reference tokens must hold literal values only",
                    token.name
                )
                .into());
            }
            let ident = constant(&token.name);
            if !identifiers.insert(ident.clone())
                || tokens
                    .insert(token.name.as_str(), (token, group.source.as_str(), ident))
                    .is_some()
            {
                return Err(format!("duplicate name or Rust identifier: {}", token.name).into());
            }
        }
    }
    if tokens.is_empty() {
        return Err("no WinUI tokens".into());
    }

    let mut expressions = BTreeMap::new();
    let mut visiting = BTreeSet::new();
    for &(token, _, _) in tokens.values() {
        compile(token, &tokens, &mut visiting, &mut expressions)?;
    }

    let mut rust = String::from(
        "// Generated by `cargo xtask tokens` from `tokens/winui.json`.\n// Do not edit manually.\n\n",
    );

    let color_roles: Vec<&Token> = tokens
        .values()
        .filter_map(|&(t, _, _)| (t.kind == Kind::ColorRole && t.value.is_some()).then_some(t))
        .collect();
    write_color_roles(&mut rust, &color_roles, &tokens)?;

    for &(token, _, ref ident) in tokens.values() {
        writeln!(
            rust,
            "#[allow(dead_code)]\npub(crate) const {ident}: {} = {};",
            token.kind.rust_type(),
            expressions[token.name.as_str()]
        )?;
    }

    write_type_styles(&mut rust, &tokens)?;
    write_elevations(&mut rust, &tokens)?;
    write_elevation_borders(&mut rust, &tokens)?;

    writeln!(
        rust,
        "\npub(crate) static TOKENS: &[(&str, TokenValue)] = &["
    )?;
    for &(token, _, ref ident) in tokens.values() {
        writeln!(
            rust,
            "    ({:?}, TokenValue::{}({ident})),",
            token.name,
            token.kind.variant(),
        )?;
    }
    writeln!(rust, "];")?;

    let (index_en, index_zh) = render_index_sections(&tokens)?;
    Ok((rust, index_en, index_zh))
}

fn compile<'a>(
    token: &'a Token,
    tokens: &TokenMap<'a>,
    visiting: &mut BTreeSet<&'a str>,
    expressions: &mut BTreeMap<&'a str, String>,
) -> Result {
    if expressions.contains_key(token.name.as_str()) {
        return Ok(());
    }
    if !visiting.insert(token.name.as_str()) {
        return Err(format!("token alias cycle involving {}", token.name).into());
    }

    let expr = if let Some(target_name) = &token.reference {
        let &(target, _, ref target_ident) = tokens
            .get(target_name.as_str())
            .ok_or_else(|| format!("{}: missing alias target `{target_name}`", token.name))?;
        validate_layer_ref(token, target)?;
        if target.kind != token.kind {
            return Err(format!(
                "{}: alias target `{target_name}` has kind {:?}, expected {:?}",
                token.name, target.kind, token.kind
            )
            .into());
        }
        compile(target, tokens, visiting, expressions)?;
        target_ident.clone()
    } else {
        let value = token.value.as_ref().expect("validated");
        compile_literal(token, value, tokens)?
    };

    visiting.remove(token.name.as_str());
    expressions.insert(token.name.as_str(), expr);
    Ok(())
}

fn validate_layer_ref(from: &Token, to: &Token) -> Result {
    match (from.layer(), to.layer()) {
        (Layer::Reference, _) => Err(format!(
            "{}: Reference tokens cannot reference `{}`",
            from.name, to.name
        )
        .into()),
        (Layer::ThemeResource, Layer::Control) => Err(format!(
            "{}: ThemeResource token cannot reference Control token `{}`",
            from.name, to.name
        )
        .into()),
        _ => Ok(()),
    }
}

fn compile_literal(token: &Token, value: &Value, tokens: &TokenMap<'_>) -> Result<String> {
    match token.kind {
        Kind::Argb => {
            let hex = value
                .as_str()
                .ok_or_else(|| format!("{}: argb must be an 8-digit hex string", token.name))?;
            if hex.len() != 8 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err(format!("{}: invalid argb hex `{hex}`", token.name).into());
            }
            let parsed = u32::from_str_radix(hex, 16)?;
            Ok(format!("Argb::from_u32(0x{parsed:08X})"))
        }
        Kind::ColorRole => {
            if token.layer() != Layer::ThemeResource || !token.name.starts_with("winui.sys.color.")
            {
                return Err(format!(
                    "{}: color-role tokens must live under `winui.sys.color.*`",
                    token.name
                )
                .into());
            }
            let modes: ColorRoleModes = serde_json::from_value(value.clone())
                .map_err(|e| format!("{}: invalid color-role modes: {e}", token.name))?;
            for mode_ref in [&modes.light, &modes.dark, &modes.high_contrast] {
                let &(target, _, _) = tokens.get(mode_ref.as_str()).ok_or_else(|| {
                    format!(
                        "{}: missing color-role mode target `{mode_ref}`",
                        token.name
                    )
                })?;
                validate_layer_ref(token, target)?;
                if target.kind != Kind::Argb {
                    return Err(format!(
                        "{}: mode target `{mode_ref}` must have kind argb",
                        token.name
                    )
                    .into());
                }
            }
            let variant = role_variant(&token.name)?;
            Ok(format!("ColorRole::{variant}"))
        }
        Kind::ElevationBorder => {
            let modes: ElevationBorderModes = serde_json::from_value(value.clone())
                .map_err(|e| format!("{}: invalid elevation-border: {e}", token.name))?;
            let mut parts = Vec::with_capacity(3);
            for (mode_idx, spec) in [&modes.light, &modes.dark, &modes.high_contrast]
                .into_iter()
                .enumerate()
            {
                let top_var = resolve_color_role_ref(token, &spec.top, tokens)?;
                let bottom_var = resolve_color_role_ref(token, &spec.bottom, tokens)?;
                ensure_positive_f32(token, "stroke_width", spec.stroke_width)?;
                ensure_positive_f32(token, "bottom_stroke_width", spec.bottom_stroke_width)?;
                let flattened = mode_idx == 2;
                parts.push(format!(
                    "ElevationBorderSpec {{ top: ColorRole::{top_var}, bottom: ColorRole::{bottom_var}, stroke_width: {:?}, bottom_stroke_width: {:?}, flattened: {flattened} }}",
                    spec.stroke_width, spec.bottom_stroke_width
                ));
            }
            Ok(format!("[{}]", parts.join(", ")))
        }
        Kind::TypeStyle => {
            let input: TypeStyleInput = serde_json::from_value(value.clone())
                .map_err(|e| format!("{}: invalid type-style: {e}", token.name))?;
            ensure_positive_f32(token, "size", input.size)?;
            ensure_positive_f32(token, "line_height", input.line_height)?;
            if !(100..=900).contains(&input.weight) {
                return Err(format!(
                    "{}: font weight {} out of range 100..=900",
                    token.name, input.weight
                )
                .into());
            }
            let optical = match input.optical.as_str() {
                "caption" => "OpticalRamp::Caption",
                "text" => "OpticalRamp::Text",
                "display" => "OpticalRamp::Display",
                other => {
                    return Err(format!("{}: invalid optical ramp `{other}`", token.name).into());
                }
            };
            Ok(format!(
                "TextStyleSpec {{ size: {:?}, line_height: {:?}, weight: {}, optical: {optical} }}",
                input.size, input.line_height, input.weight
            ))
        }
        Kind::Corners => {
            if let Some(s) = value.as_str() {
                if s == "full" {
                    return Ok("CornerShape::Full".to_owned());
                }
                return Err(format!("{}: invalid corners string `{s}`", token.name).into());
            }
            if let Some(num) = value.as_f64() {
                let r = num as f32;
                ensure_non_negative_f32(token, "radius", r)?;
                return Ok(format!("CornerShape::uniform({r:?})"));
            }
            if let Some(arr) = value.as_array() {
                if arr.len() != 4 {
                    return Err(
                        format!("{}: corners array must have 4 elements", token.name).into(),
                    );
                }
                let mut radii = [0.0_f32; 4];
                for (i, item) in arr.iter().enumerate() {
                    let r = item
                        .as_f64()
                        .ok_or_else(|| format!("{}: corners element must be numeric", token.name))?
                        as f32;
                    ensure_non_negative_f32(token, "radius", r)?;
                    radii[i] = r;
                }
                return Ok(format!("CornerShape::Radii({radii:?})"));
            }
            Err(format!("{}: invalid corners value", token.name).into())
        }
        Kind::Epx => {
            let v = value
                .as_f64()
                .ok_or_else(|| format!("{}: epx must be numeric", token.name))?
                as f32;
            ensure_non_negative_f32(token, "epx", v)?;
            Ok(format!("{v:?}"))
        }
        Kind::Elevation => {
            let input: ElevationInput = serde_json::from_value(value.clone())
                .map_err(|e| format!("{}: invalid elevation: {e}", token.name))?;
            ensure_non_negative_f32(token, "depth", input.depth)?;
            ensure_non_negative_f32(token, "stroke_width", input.stroke_width)?;
            let format_shadow = |label: &str, s: &ShadowInput| -> Result<String> {
                ensure_finite_f32(token, label, s.offset_y)?;
                ensure_non_negative_f32(token, label, s.blur)?;
                ensure_finite_f32(token, label, s.spread)?;
                Ok(format!(
                    "ShadowLayerSpec {{ offset_x: 0.0, offset_y: {:?}, blur_radius: {:?}, spread_radius: {:?}, color: Argb::from_rgba(0, 0, 0, {}) }}",
                    s.offset_y, s.blur, s.spread, s.alpha
                ))
            };
            let lk = format_shadow("light_key", &input.light_key)?;
            let la = format_shadow("light_ambient", &input.light_ambient)?;
            let dk = format_shadow("dark_key", &input.dark_key)?;
            let da = format_shadow("dark_ambient", &input.dark_ambient)?;
            Ok(format!(
                "ElevationSpecData {{ depth: {:?}, stroke_width: {:?}, light: [{lk}, {la}], dark: [{dk}, {da}] }}",
                input.depth, input.stroke_width
            ))
        }
        Kind::Ms => {
            let v = value
                .as_u64()
                .ok_or_else(|| format!("{}: ms must be a non-negative integer", token.name))?;
            let ms = u16::try_from(v)
                .map_err(|_| format!("{}: ms value {v} exceeds u16::MAX", token.name))?;
            Ok(format!("{ms}"))
        }
        Kind::Easing => {
            let points: [f32; 4] = serde_json::from_value(value.clone())
                .map_err(|e| format!("{}: invalid easing points: {e}", token.name))?;
            for p in points {
                ensure_finite_f32(token, "easing", p)?;
            }
            if !(0.0..=1.0).contains(&points[0]) || !(0.0..=1.0).contains(&points[2]) {
                return Err(format!("{}: easing x1/x2 must be in 0.0..=1.0", token.name).into());
            }
            Ok(format!(
                "CubicBezier {{ x1: {:?}, y1: {:?}, x2: {:?}, y2: {:?} }}",
                points[0], points[1], points[2], points[3]
            ))
        }
        Kind::DensityMetrics => {
            let m: DensityMetricsInput = serde_json::from_value(value.clone())
                .map_err(|e| format!("{}: invalid density-metrics: {e}", token.name))?;
            ensure_positive_f32(token, "control_height", m.control_height)?;
            ensure_positive_f32(token, "control_min_width", m.control_min_width)?;
            ensure_positive_f32(token, "list_item_height", m.list_item_height)?;
            ensure_positive_f32(token, "nav_item_height", m.nav_item_height)?;
            ensure_positive_f32(token, "tree_item_height", m.tree_item_height)?;
            ensure_positive_f32(token, "menu_item_height", m.menu_item_height)?;
            ensure_positive_f32(token, "expander_header_height", m.expander_header_height)?;
            ensure_non_negative_f32(token, "item_spacing", m.item_spacing)?;
            ensure_non_negative_f32(token, "padding_horizontal", m.padding_horizontal)?;
            ensure_non_negative_f32(token, "padding_vertical", m.padding_vertical)?;
            ensure_non_negative_f32(
                token,
                "input_padding_horizontal",
                m.input_padding_horizontal,
            )?;
            ensure_non_negative_f32(token, "input_padding_vertical", m.input_padding_vertical)?;
            ensure_positive_f32(token, "checkbox_size", m.checkbox_size)?;
            ensure_positive_f32(token, "radio_size", m.radio_size)?;
            ensure_positive_f32(token, "toggle_width", m.toggle_width)?;
            ensure_positive_f32(token, "toggle_height", m.toggle_height)?;
            ensure_positive_f32(token, "slider_thumb_size", m.slider_thumb_size)?;
            ensure_positive_f32(token, "slider_track_thickness", m.slider_track_thickness)?;
            ensure_finite_f32(token, "font_size_delta", m.font_size_delta)?;
            Ok(format!(
                "DensityMetrics {{ control_height: {:?}, control_min_width: {:?}, list_item_height: {:?}, nav_item_height: {:?}, tree_item_height: {:?}, menu_item_height: {:?}, expander_header_height: {:?}, item_spacing: {:?}, padding_horizontal: {:?}, padding_vertical: {:?}, input_padding_horizontal: {:?}, input_padding_vertical: {:?}, checkbox_size: {:?}, radio_size: {:?}, toggle_width: {:?}, toggle_height: {:?}, slider_thumb_size: {:?}, slider_track_thickness: {:?}, font_size_delta: {:?} }}",
                m.control_height,
                m.control_min_width,
                m.list_item_height,
                m.nav_item_height,
                m.tree_item_height,
                m.menu_item_height,
                m.expander_header_height,
                m.item_spacing,
                m.padding_horizontal,
                m.padding_vertical,
                m.input_padding_horizontal,
                m.input_padding_vertical,
                m.checkbox_size,
                m.radio_size,
                m.toggle_width,
                m.toggle_height,
                m.slider_thumb_size,
                m.slider_track_thickness,
                m.font_size_delta
            ))
        }
    }
}

fn resolve_color_role_ref(
    token: &Token,
    target_name: &str,
    tokens: &TokenMap<'_>,
) -> Result<String> {
    let &(target, _, _) = tokens
        .get(target_name)
        .ok_or_else(|| format!("{}: missing color-role target `{target_name}`", token.name))?;
    validate_layer_ref(token, target)?;
    if target.kind != Kind::ColorRole {
        return Err(format!("{}: `{target_name}` must be a color-role token", token.name).into());
    }
    role_variant(&target.name)
}

fn write_color_roles(rust: &mut String, roles: &[&Token], tokens: &TokenMap<'_>) -> Result {
    let mut entries: Vec<(String, &Token, ColorRoleModes)> = Vec::with_capacity(roles.len());
    for &role in roles {
        let variant = role_variant(&role.name)?;
        let modes: ColorRoleModes =
            serde_json::from_value(role.value.as_ref().expect("validated").clone())?;
        entries.push((variant, role, modes));
    }
    entries.sort_by(|a, b| a.0.cmp(&b.0));

    writeln!(
        rust,
        "/// Semantic WinUI 3 color roles resolved against the active [`crate::ColorScheme`]."
    )?;
    writeln!(
        rust,
        "#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]"
    )?;
    writeln!(
        rust,
        "#[cfg_attr(feature = \"serde\", derive(serde::Serialize, serde::Deserialize))]"
    )?;
    writeln!(rust, "pub enum ColorRole {{")?;
    for (variant, role, _) in &entries {
        writeln!(rust, "    /// `{}` (`{}`).", role.upstream, role.name)?;
        writeln!(rust, "    {variant},")?;
    }
    writeln!(rust, "}}\n")?;

    writeln!(rust, "impl ColorRole {{")?;
    writeln!(
        rust,
        "    /// All {} WinUI 3 semantic color roles in stable order.",
        entries.len()
    )?;
    writeln!(rust, "    pub const ALL: [Self; {}] = [", entries.len())?;
    for (variant, _, _) in &entries {
        writeln!(rust, "        Self::{variant},")?;
    }
    writeln!(rust, "    ];\n")?;

    writeln!(
        rust,
        "    /// Returns the canonical token name for this role."
    )?;
    writeln!(rust, "    pub const fn name(self) -> &'static str {{")?;
    writeln!(rust, "        match self {{")?;
    for (variant, role, _) in &entries {
        writeln!(rust, "            Self::{variant} => {:?},", role.name)?;
    }
    writeln!(rust, "        }}")?;
    writeln!(rust, "    }}")?;
    writeln!(rust, "}}\n")?;

    for (const_name, selector) in [
        (
            "LIGHT_COLORS",
            (|m: &ColorRoleModes| m.light.as_str()) as fn(&ColorRoleModes) -> &str,
        ),
        (
            "DARK_COLORS",
            (|m: &ColorRoleModes| m.dark.as_str()) as fn(&ColorRoleModes) -> &str,
        ),
        (
            "HIGH_CONTRAST_COLORS",
            (|m: &ColorRoleModes| m.high_contrast.as_str()) as fn(&ColorRoleModes) -> &str,
        ),
    ] {
        writeln!(
            rust,
            "pub(crate) const {const_name}: [Argb; ColorRole::ALL.len()] = ["
        )?;
        for (_, _, modes) in &entries {
            let target = selector(modes);
            let ident = &tokens[target].2;
            writeln!(rust, "    {ident},")?;
        }
        writeln!(rust, "];\n")?;
    }
    Ok(())
}

fn write_type_styles(rust: &mut String, tokens: &TokenMap<'_>) -> Result {
    let order = [
        "winui.sys.type.caption",
        "winui.sys.type.body",
        "winui.sys.type.body-strong",
        "winui.sys.type.body-large",
        "winui.sys.type.body-large-strong",
        "winui.sys.type.subtitle",
        "winui.sys.type.title",
        "winui.sys.type.title-large",
        "winui.sys.type.display",
    ];
    writeln!(
        rust,
        "\npub(crate) const TYPE_STYLES: [TextStyleSpec; 9] = ["
    )?;
    for name in order {
        let ident = &tokens
            .get(name)
            .ok_or_else(|| format!("missing required type style token `{name}`"))?
            .2;
        writeln!(rust, "    {ident},")?;
    }
    writeln!(rust, "];")?;
    Ok(())
}

fn write_elevations(rust: &mut String, tokens: &TokenMap<'_>) -> Result {
    let order = [
        "winui.sys.elevation.layer",
        "winui.sys.elevation.control",
        "winui.sys.elevation.card",
        "winui.sys.elevation.tooltip",
        "winui.sys.elevation.flyout",
        "winui.sys.elevation.dialog",
    ];
    writeln!(
        rust,
        "\npub(crate) const ELEVATION_SPECS: [ElevationSpecData; 6] = ["
    )?;
    for name in order {
        let ident = &tokens
            .get(name)
            .ok_or_else(|| format!("missing required elevation token `{name}`"))?
            .2;
        writeln!(rust, "    {ident},")?;
    }
    writeln!(rust, "];")?;
    Ok(())
}

fn write_elevation_borders(rust: &mut String, tokens: &TokenMap<'_>) -> Result {
    let order = [
        "winui.sys.elevation-border.control",
        "winui.sys.elevation-border.accent-control",
        "winui.sys.elevation-border.text-control",
        "winui.sys.elevation-border.text-control-focused",
        "winui.sys.elevation-border.circle",
    ];
    writeln!(
        rust,
        "\npub(crate) const ELEVATION_BORDERS: [[ElevationBorderSpec; 3]; 5] = ["
    )?;
    for name in order {
        let ident = &tokens
            .get(name)
            .ok_or_else(|| format!("missing required elevation-border token `{name}`"))?
            .2;
        writeln!(rust, "    {ident},")?;
    }
    writeln!(rust, "];")?;
    Ok(())
}

fn render_index_sections(tokens: &TokenMap<'_>) -> Result<(String, String)> {
    let sources: BTreeSet<_> = tokens.values().map(|(_, source, _)| *source).collect();
    let sources: BTreeMap<_, _> = sources
        .into_iter()
        .enumerate()
        .map(|(i, s)| (s, i + 1))
        .collect();

    let mut rows = String::from("| --- | --- | --- | --- |\n");
    for &(token, source, ref ident) in tokens.values() {
        let idx = sources[source];
        writeln!(
            rows,
            "| `{}` | `{ident}` | `{}` | [S{idx}][s{idx}] |",
            token.name, token.upstream
        )?;
    }

    let mut links_en = String::new();
    let mut links_zh = String::new();
    for (source, idx) in &sources {
        let (en_target, zh_target) = if *source == "docs/theme/theme.md" {
            ("theme.md", "theme.zh.md")
        } else {
            (*source, *source)
        };
        writeln!(links_en, "[s{idx}]: {en_target}")?;
        writeln!(links_zh, "[s{idx}]: {zh_target}")?;
    }

    let en = format!(
        "<a id=\"生成的-token-索引\"></a>\n\n## Generated token index\n\nGenerated from `tokens/winui.json` by `cargo xtask tokens` ({} tokens).\n\n| Token | Rust constant | Upstream symbol | Source |\n{rows}\n{}",
        tokens.len(),
        links_en.trim_end()
    );
    let zh = format!(
        "<a id=\"generated-token-index\"></a>\n\n## 生成的 Token 索引\n\n由 `cargo xtask tokens` 基于 `tokens/winui.json` 自动生成（共 {} 个 Token）。\n\n| Token | Rust 常量 | 上游符号 | 来源 |\n{rows}\n{}",
        tokens.len(),
        links_zh.trim_end()
    );
    Ok((en, zh))
}

fn role_variant(name: &str) -> Result<String> {
    let suffix = name
        .strip_prefix("winui.sys.color.")
        .ok_or_else(|| format!("expected winui.sys.color.* prefix: {name}"))?;
    Ok(pascal_case(suffix))
}

fn pascal_case(input: &str) -> String {
    let mut out = String::new();
    for part in input.split(['-', '.']) {
        let mut chars = part.chars();
        if let Some(first) = chars.next() {
            out.push(first.to_ascii_uppercase());
            out.push_str(chars.as_str());
        }
    }
    out
}

fn constant(name: &str) -> String {
    name.chars()
        .map(|c| match c {
            '.' | '-' => '_',
            other => other.to_ascii_uppercase(),
        })
        .collect()
}

fn ensure_finite_f32(token: &Token, field: &str, v: f32) -> Result {
    if !v.is_finite() {
        return Err(format!("{}: {field} must be finite", token.name).into());
    }
    Ok(())
}

fn ensure_non_negative_f32(token: &Token, field: &str, v: f32) -> Result {
    if !v.is_finite() || v < 0.0 {
        return Err(format!("{}: {field} must be finite and >= 0", token.name).into());
    }
    Ok(())
}

fn ensure_positive_f32(token: &Token, field: &str, v: f32) -> Result {
    if !v.is_finite() || v <= 0.0 {
        return Err(format!("{}: {field} must be finite and > 0", token.name).into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_and_generate(json: &str) -> Result<(String, String, String)> {
        let manifest: Manifest = serde_json::from_str(json)?;
        generate(&manifest)
    }

    #[test]
    fn rejects_reference_layer_alias() {
        let json = r#"{
            "version": "test",
            "groups": [{
                "source": "docs/theme/theme.md",
                "tokens": [
                    {"name": "winui.ref.a", "kind": "epx", "value": 4.0, "upstream": "A"},
                    {"name": "winui.ref.b", "kind": "epx", "ref": "winui.ref.a", "upstream": "B"}
                ]
            }]
        }"#;
        let err = parse_and_generate(json).unwrap_err().to_string();
        assert!(
            err.contains("Reference tokens must hold literal values"),
            "{err}"
        );
    }

    #[test]
    fn rejects_backward_layer_reference() {
        let json = r#"{
            "version": "test",
            "groups": [{
                "source": "docs/theme/theme.md",
                "tokens": [
                    {"name": "winui.ctrl.a", "kind": "epx", "value": 4.0, "upstream": "A"},
                    {"name": "winui.sys.b", "kind": "epx", "ref": "winui.ctrl.a", "upstream": "B"}
                ]
            }]
        }"#;
        let err = parse_and_generate(json).unwrap_err().to_string();
        assert!(err.contains("cannot reference Control token"), "{err}");
    }

    #[test]
    fn rejects_alias_cycle() {
        let json = r#"{
            "version": "test",
            "groups": [{
                "source": "docs/theme/theme.md",
                "tokens": [
                    {"name": "winui.sys.a", "kind": "epx", "ref": "winui.sys.b", "upstream": "A"},
                    {"name": "winui.sys.b", "kind": "epx", "ref": "winui.sys.a", "upstream": "B"}
                ]
            }]
        }"#;
        let err = parse_and_generate(json).unwrap_err().to_string();
        assert!(err.contains("cycle"), "{err}");
    }

    #[test]
    fn rejects_duplicate_identifier() {
        let json = r#"{
            "version": "test",
            "groups": [{
                "source": "docs/theme/theme.md",
                "tokens": [
                    {"name": "winui.ref.a-b", "kind": "epx", "value": 4.0, "upstream": "A"},
                    {"name": "winui.ref.a.b", "kind": "epx", "value": 4.0, "upstream": "B"}
                ]
            }]
        }"#;
        let err = parse_and_generate(json).unwrap_err().to_string();
        assert!(err.contains("duplicate"), "{err}");
    }

    #[test]
    fn rejects_incomplete_color_role_modes() {
        let json = r#"{
            "version": "test",
            "groups": [{
                "source": "docs/theme/theme.md",
                "tokens": [
                    {"name": "winui.ref.c", "kind": "argb", "value": "ffffffff", "upstream": "C"},
                    {"name": "winui.sys.color.x", "kind": "color-role", "value": {"light": "winui.ref.c", "dark": "winui.ref.c"}, "upstream": "X"}
                ]
            }]
        }"#;
        let err = parse_and_generate(json).unwrap_err().to_string();
        assert!(err.contains("high_contrast"), "{err}");
    }
}
