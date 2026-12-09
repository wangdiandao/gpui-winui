# Token 分类与索引

[English](token-index.md) | 中文

本文档定义 WinUI 3 的 Token 分层模型、上游 `microsoft-ui-xaml` XAML 资源键与 Rust 类型/常量之间的命名映射约定，以及规划中单一数值源（`tokens/winui.json`）的校验规则。

<a id="three-layer-token-structure"></a>

## 三层 Token 结构

WinUI 3 主题资源单向映射到三个清晰层级：

| 层级 | `tokens/winui.json` 前缀 | 允许引用的目标 | 职责 |
| --- | --- | --- | --- |
| `Reference` | `winui.ref.*` | 仅字面量数值 | 原始 RGBA 色值锚点、Windows 11 中性灰阶、默认强调色种子（`#0078D4`）、字体回退栈、原始时长与三次贝塞尔控制点。 |
| `ThemeResource` | `winui.sys.*` | `Reference` 或同层别名 | 对应 `Common_themeresources_any.xaml` 的模式感知语义 Token（`Light`、`Dark`、`HighContrast`）：填充色、文本色、描边、高程渐变描边、材质回退、排版阶梯、圆角、高程阴影、动效曲线与响应式断点。 |
| `Control` | `winui.ctrl.*` | `ThemeResource` 或 `Reference` | 各控件结构度量（`Button`、`TextBox`、`CheckBox`、`ToggleSwitch`、`Slider`、`NavigationView`、`TabView`、`ContentDialog`、`InfoBar` 等）以及 `Compact` 密度覆盖（`Compact.xaml`）。 |

`Control` 层引用颜色时保留 `ColorRole` 语义引用而非展开为静态 RGBA，从而保证运行时覆盖（如动态切换 Windows 系统强调色或 `ThemeScope` 局部主题）自动生效。

<a id="xaml-resource-key-to-rust-mapping"></a>

## XAML 资源键与 Rust 命名映射

| 领域 | 上游 WinUI XAML 资源键示例 | 规划 Rust 符号 | 说明 |
| --- | --- | --- | --- |
| 文本填充色 | `TextFillColorPrimaryBrush` | `ColorRole::TextFillPrimary` | 枚举变体省去冗余的 `Color`/`Brush` 后缀，同时在 Token 元数据中保留完整上游键名。 |
| 控件填充色 | `ControlFillColorDefaultBrush` | `ColorRole::ControlFillDefault` | 映射 `Default`（静止）、`Secondary`（悬停）、`Tertiary`（按下）、`Disabled`、`InputActive`。 |
| 强调填充色 | `AccentFillColorDefaultBrush` | `ColorRole::AccentFillDefault` | 按当前 `AccentPalette` 与 `ThemeMode` 动态解析。 |
| 柔和填充色 | `SubtleFillColorSecondaryBrush` | `ColorRole::SubtleFillSecondary` | 用于 `NavigationViewItem`、`ListViewItem`、`MenuFlyoutItem`、`AppBarButton`。 |
| 描边与焦点 | `FocusStrokeColorOuterBrush` | `ColorRole::FocusStrokeOuter` | 与 `ColorRole::FocusStrokeInner` 成对构成 WinUI 双层键盘焦点框。 |
| 高程描边 | `ControlElevationBorderBrush` | `ElevationBorderRole::Control` | 按 `ThemeMode` 编码顶部/底部渐变色标角色。 |
| 系统状态 | `SystemFillColorCriticalBackgroundBrush` | `ColorRole::SystemFillCriticalBackground` | 与 `ColorRole::SystemFillCritical` 成对用于 `InfoBar` 与 `InfoBadge`。 |
| 高对比度 | `SystemColorHighlightColor` | `HighContrastRole::Highlight` | 在 `ThemeMode::HighContrast` 激活时解析。 |
| 排版样式 | `BodyStrongTextBlockStyle` | `TypeRole::BodyStrong` | 复合 Token，包含字号、行高、字重与光学校正类别。 |
| 圆角半径 | `ControlCornerRadius` / `OverlayCornerRadius` | `CornerRadiusRole::Control` / `CornerRadiusRole::Overlay` | 默认 `4.0 epx` 与 `8.0 epx`，RTL 逻辑镜像。 |
| 高程层级 | ThemeShadow（`2`、`8`、`16`、`32`、`128`） | `ElevationLevel::{Layer, Control, Card, Tooltip, Flyout, Dialog}` | 映射到针对浅/深色校准的 GPUI 双层阴影规格。 |
| 动效时长 | `ControlFastAnimationDuration` | `MotionDuration::Fast` | `83 ms`（`Faster`）、`167 ms`（`Fast`）、`250 ms`（`Normal`）、`367 ms`（`Slow`）、`500 ms`（`Slower`）。 |
| 紧凑密度 | `ControlContentThemeFontSize` / `TextControlThemeMinHeight`（`Compact.xaml`） | `DensityMetrics::{STANDARD, COMPACT}` | 由 `WinUiTheme::density` 或 `ThemeScope::density` 选择。 |

<a id="generation-and-validation-rules"></a>

## 生成与校验规则

引入 `tokens/winui.json` 与 `xtask` Token 生成器时，须强制校验以下规则：

1. **来源可追溯：** 每个 Token 条目均记录对应的上游 XAML 资源键（如 `Common_themeresources_any.xaml` 或 `Compact.xaml`），或显式标明为经文档确认的 GPUI 桌面适配约定。
2. **结构完整性：** 拒绝重复 Token 名、Rust 标识符冲突、非法单位或越界数值（如负圆角、非有限浮点数、超出 `0..=255` 的通道值）、逆向跨层引用（`Reference` → `ThemeResource` 或 `ThemeResource` → `Control`）、缺失目标与循环别名。
3. **三模式全覆盖：** 每个 `ThemeResource` 色彩 Token 必须同时具备 `light`、`dark` 与 `high_contrast` 定义（字面量或语义角色引用）。
4. **确定性入库输出：** `xtask` 将生成的 Rust 常量表写入 `gpui-winui-theme`，并同步更新 `docs/theme/token-index.md` 与 `docs/theme/token-index.zh.md` 中的生成表格，日常 Cargo 构建直接编译仓库内产物而无需在编译期触发代码生成。

<!-- BEGIN GENERATED TOKENS -->
<a id="generated-token-index"></a>

## 生成的 Token 索引

由 `cargo xtask tokens` 基于 `tokens/winui.json` 自动生成（共 319 个 Token）。

| Token | Rust 常量 | 上游符号 | 来源 |
| --- | --- | --- | --- |
| `winui.ctrl.button.corner-radius` | `WINUI_CTRL_BUTTON_CORNER_RADIUS` | `ControlCornerRadius (Button)` | [S1][s1] |
| `winui.ctrl.density.compact` | `WINUI_CTRL_DENSITY_COMPACT` | `Compact sizing overrides (DensityStyles/Compact.xaml)` | [S3][s3] |
| `winui.ctrl.density.standard` | `WINUI_CTRL_DENSITY_STANDARD` | `Standard WinUI 3 sizing baseline (Common_themeresources_any.xaml)` | [S3][s3] |
| `winui.ctrl.flyout.corner-radius` | `WINUI_CTRL_FLYOUT_CORNER_RADIUS` | `OverlayCornerRadius (Flyout)` | [S1][s1] |
| `winui.ctrl.focus.inner-stroke-width` | `WINUI_CTRL_FOCUS_INNER_STROKE_WIDTH` | `FocusVisualSecondaryThickness` | [S1][s1] |
| `winui.ctrl.focus.outer-stroke-width` | `WINUI_CTRL_FOCUS_OUTER_STROKE_WIDTH` | `FocusVisualPrimaryThickness` | [S1][s1] |
| `winui.ctrl.grid.unit` | `WINUI_CTRL_GRID_UNIT` | `WinUI 3 4 epx spatial grid baseline` | [S1][s1] |
| `winui.ctrl.nav-view.compact-pane-length` | `WINUI_CTRL_NAV_VIEW_COMPACT_PANE_LENGTH` | `NavigationViewCompactPaneLength` | [S1][s1] |
| `winui.ctrl.nav-view.open-pane-length` | `WINUI_CTRL_NAV_VIEW_OPEN_PANE_LENGTH` | `NavigationViewOpenPaneLength` | [S1][s1] |
| `winui.ref.accent.base` | `WINUI_REF_ACCENT_BASE` | `SystemAccentColor (Windows 11 baseline #0078D4)` | [S2][s2] |
| `winui.ref.accent.dark1` | `WINUI_REF_ACCENT_DARK1` | `SystemAccentColorDark1 (Windows 11 baseline #0078D4)` | [S2][s2] |
| `winui.ref.accent.dark2` | `WINUI_REF_ACCENT_DARK2` | `SystemAccentColorDark2 (Windows 11 baseline #0078D4)` | [S2][s2] |
| `winui.ref.accent.dark3` | `WINUI_REF_ACCENT_DARK3` | `SystemAccentColorDark3 (Windows 11 baseline #0078D4)` | [S2][s2] |
| `winui.ref.accent.light1` | `WINUI_REF_ACCENT_LIGHT1` | `SystemAccentColorLight1 (Windows 11 baseline #0078D4)` | [S2][s2] |
| `winui.ref.accent.light2` | `WINUI_REF_ACCENT_LIGHT2` | `SystemAccentColorLight2 (Windows 11 baseline #0078D4)` | [S2][s2] |
| `winui.ref.accent.light3` | `WINUI_REF_ACCENT_LIGHT3` | `SystemAccentColorLight3 (Windows 11 baseline #0078D4)` | [S2][s2] |
| `winui.ref.black` | `WINUI_REF_BLACK` | `SystemChromeBlackHighColor` | [S2][s2] |
| `winui.ref.control-stroke-on-accent-default` | `WINUI_REF_CONTROL_STROKE_ON_ACCENT_DEFAULT` | `ControlStrokeColorOnAccentDefault (Light/Dark)` | [S2][s2] |
| `winui.ref.control-stroke-on-accent-tertiary` | `WINUI_REF_CONTROL_STROKE_ON_ACCENT_TERTIARY` | `ControlStrokeColorOnAccentTertiary (Light/Dark)` | [S2][s2] |
| `winui.ref.corner.control` | `WINUI_REF_CORNER_CONTROL` | `ControlCornerRadius` | [S8][s8] |
| `winui.ref.corner.none` | `WINUI_REF_CORNER_NONE` | `CornerRadius(0)` | [S8][s8] |
| `winui.ref.corner.overlay` | `WINUI_REF_CORNER_OVERLAY` | `OverlayCornerRadius` | [S8][s8] |
| `winui.ref.corner.pill` | `WINUI_REF_CORNER_PILL` | `PillCornerRadius (half of shorter side)` | [S8][s8] |
| `winui.ref.dark.accent-fill-disabled` | `WINUI_REF_DARK_ACCENT_FILL_DISABLED` | `AccentFillColorDisabled (Dark)` | [S2][s2] |
| `winui.ref.dark.accent-fill-secondary` | `WINUI_REF_DARK_ACCENT_FILL_SECONDARY` | `AccentFillColorSecondary (Dark 90% AccentLight2)` | [S2][s2] |
| `winui.ref.dark.accent-fill-tertiary` | `WINUI_REF_DARK_ACCENT_FILL_TERTIARY` | `AccentFillColorTertiary (Dark 80% AccentLight2)` | [S2][s2] |
| `winui.ref.dark.acrylic-bg-base` | `WINUI_REF_DARK_ACRYLIC_BG_BASE` | `AcrylicBackgroundFillColorBase (Dark TintColor #202020 @ 0.96 luminosity)` | [S2][s2] |
| `winui.ref.dark.acrylic-bg-default` | `WINUI_REF_DARK_ACRYLIC_BG_DEFAULT` | `AcrylicBackgroundFillColorDefault (Dark TintColor #2C2C2C @ 0.96 luminosity)` | [S2][s2] |
| `winui.ref.dark.card-bg-default` | `WINUI_REF_DARK_CARD_BG_DEFAULT` | `CardBackgroundFillColorDefault (Dark)` | [S2][s2] |
| `winui.ref.dark.card-bg-default-solid` | `WINUI_REF_DARK_CARD_BG_DEFAULT_SOLID` | `CardBackgroundFillColorDefaultSolid (Dark opaque composite over SolidBackgroundFillBase)` | [S2][s2] |
| `winui.ref.dark.card-bg-on-thin-acrylic-default` | `WINUI_REF_DARK_CARD_BG_ON_THIN_ACRYLIC_DEFAULT` | `CardBackgroundFillColorOnThinAcrylicDefault (Dark)` | [S2][s2] |
| `winui.ref.dark.card-bg-on-thin-acrylic-secondary` | `WINUI_REF_DARK_CARD_BG_ON_THIN_ACRYLIC_SECONDARY` | `CardBackgroundFillColorOnThinAcrylicSecondary (Dark)` | [S2][s2] |
| `winui.ref.dark.card-bg-secondary` | `WINUI_REF_DARK_CARD_BG_SECONDARY` | `CardBackgroundFillColorSecondary (Dark)` | [S2][s2] |
| `winui.ref.dark.card-bg-tertiary` | `WINUI_REF_DARK_CARD_BG_TERTIARY` | `CardBackgroundFillColorTertiary (Dark)` | [S2][s2] |
| `winui.ref.dark.card-stroke-default` | `WINUI_REF_DARK_CARD_STROKE_DEFAULT` | `CardStrokeColorDefault (Dark)` | [S2][s2] |
| `winui.ref.dark.control-alt-fill-quarternary` | `WINUI_REF_DARK_CONTROL_ALT_FILL_QUARTERNARY` | `ControlAltFillColorQuarternary (Dark)` | [S2][s2] |
| `winui.ref.dark.control-alt-fill-secondary` | `WINUI_REF_DARK_CONTROL_ALT_FILL_SECONDARY` | `ControlAltFillColorSecondary (Dark)` | [S2][s2] |
| `winui.ref.dark.control-alt-fill-tertiary` | `WINUI_REF_DARK_CONTROL_ALT_FILL_TERTIARY` | `ControlAltFillColorTertiary (Dark)` | [S2][s2] |
| `winui.ref.dark.control-fill-default` | `WINUI_REF_DARK_CONTROL_FILL_DEFAULT` | `ControlFillColorDefault (Dark)` | [S2][s2] |
| `winui.ref.dark.control-fill-disabled` | `WINUI_REF_DARK_CONTROL_FILL_DISABLED` | `ControlFillColorDisabled (Dark)` | [S2][s2] |
| `winui.ref.dark.control-fill-input-active` | `WINUI_REF_DARK_CONTROL_FILL_INPUT_ACTIVE` | `ControlFillColorInputActive (Dark)` | [S2][s2] |
| `winui.ref.dark.control-fill-secondary` | `WINUI_REF_DARK_CONTROL_FILL_SECONDARY` | `ControlFillColorSecondary (Dark)` | [S2][s2] |
| `winui.ref.dark.control-fill-tertiary` | `WINUI_REF_DARK_CONTROL_FILL_TERTIARY` | `ControlFillColorTertiary (Dark)` | [S2][s2] |
| `winui.ref.dark.control-on-image-fill-default` | `WINUI_REF_DARK_CONTROL_ON_IMAGE_FILL_DEFAULT` | `ControlOnImageFillColorDefault (Dark)` | [S2][s2] |
| `winui.ref.dark.control-on-image-fill-disabled` | `WINUI_REF_DARK_CONTROL_ON_IMAGE_FILL_DISABLED` | `ControlOnImageFillColorDisabled (Dark)` | [S2][s2] |
| `winui.ref.dark.control-on-image-fill-secondary` | `WINUI_REF_DARK_CONTROL_ON_IMAGE_FILL_SECONDARY` | `ControlOnImageFillColorSecondary (Dark)` | [S2][s2] |
| `winui.ref.dark.control-on-image-fill-tertiary` | `WINUI_REF_DARK_CONTROL_ON_IMAGE_FILL_TERTIARY` | `ControlOnImageFillColorTertiary (Dark)` | [S2][s2] |
| `winui.ref.dark.control-solid-fill-default` | `WINUI_REF_DARK_CONTROL_SOLID_FILL_DEFAULT` | `ControlSolidFillColorDefault (Dark)` | [S2][s2] |
| `winui.ref.dark.control-stroke-default` | `WINUI_REF_DARK_CONTROL_STROKE_DEFAULT` | `ControlStrokeColorDefault (Dark)` | [S2][s2] |
| `winui.ref.dark.control-stroke-for-strong-fill-when-on-image` | `WINUI_REF_DARK_CONTROL_STROKE_FOR_STRONG_FILL_WHEN_ON_IMAGE` | `ControlStrokeColorForStrongFillWhenOnImage (Dark)` | [S2][s2] |
| `winui.ref.dark.control-stroke-on-accent-disabled` | `WINUI_REF_DARK_CONTROL_STROKE_ON_ACCENT_DISABLED` | `ControlStrokeColorOnAccentDisabled (Dark)` | [S2][s2] |
| `winui.ref.dark.control-stroke-on-accent-secondary` | `WINUI_REF_DARK_CONTROL_STROKE_ON_ACCENT_SECONDARY` | `ControlStrokeColorOnAccentSecondary (Dark)` | [S2][s2] |
| `winui.ref.dark.control-stroke-secondary` | `WINUI_REF_DARK_CONTROL_STROKE_SECONDARY` | `ControlStrokeColorSecondary (Dark)` | [S2][s2] |
| `winui.ref.dark.control-strong-fill-default` | `WINUI_REF_DARK_CONTROL_STRONG_FILL_DEFAULT` | `ControlStrongFillColorDefault (Dark)` | [S2][s2] |
| `winui.ref.dark.control-strong-fill-disabled` | `WINUI_REF_DARK_CONTROL_STRONG_FILL_DISABLED` | `ControlStrongFillColorDisabled (Dark)` | [S2][s2] |
| `winui.ref.dark.control-strong-stroke-default` | `WINUI_REF_DARK_CONTROL_STRONG_STROKE_DEFAULT` | `ControlStrongStrokeColorDefault (Dark)` | [S2][s2] |
| `winui.ref.dark.control-strong-stroke-disabled` | `WINUI_REF_DARK_CONTROL_STRONG_STROKE_DISABLED` | `ControlStrongStrokeColorDisabled (Dark)` | [S2][s2] |
| `winui.ref.dark.divider-stroke-default` | `WINUI_REF_DARK_DIVIDER_STROKE_DEFAULT` | `DividerStrokeColorDefault (Dark)` | [S2][s2] |
| `winui.ref.dark.focus-stroke-inner` | `WINUI_REF_DARK_FOCUS_STROKE_INNER` | `FocusStrokeColorInner (Dark)` | [S2][s2] |
| `winui.ref.dark.layer-fill-alt` | `WINUI_REF_DARK_LAYER_FILL_ALT` | `LayerFillColorAlt (Dark)` | [S2][s2] |
| `winui.ref.dark.layer-fill-default` | `WINUI_REF_DARK_LAYER_FILL_DEFAULT` | `LayerFillColorDefault (Dark)` | [S2][s2] |
| `winui.ref.dark.layer-on-acrylic-default` | `WINUI_REF_DARK_LAYER_ON_ACRYLIC_DEFAULT` | `LayerOnAcrylicFillColorDefault (Dark)` | [S2][s2] |
| `winui.ref.dark.layer-on-mica-base-alt-default` | `WINUI_REF_DARK_LAYER_ON_MICA_BASE_ALT_DEFAULT` | `LayerOnMicaBaseAltFillColorDefault (Dark)` | [S2][s2] |
| `winui.ref.dark.layer-on-mica-base-alt-secondary` | `WINUI_REF_DARK_LAYER_ON_MICA_BASE_ALT_SECONDARY` | `LayerOnMicaBaseAltFillColorSecondary (Dark)` | [S2][s2] |
| `winui.ref.dark.solid-bg-base` | `WINUI_REF_DARK_SOLID_BG_BASE` | `SolidBackgroundFillColorBase (Dark)` | [S2][s2] |
| `winui.ref.dark.solid-bg-base-alt` | `WINUI_REF_DARK_SOLID_BG_BASE_ALT` | `SolidBackgroundFillColorBaseAlt (Dark)` | [S2][s2] |
| `winui.ref.dark.solid-bg-quarternary` | `WINUI_REF_DARK_SOLID_BG_QUARTERNARY` | `SolidBackgroundFillColorQuarternary (Dark)` | [S2][s2] |
| `winui.ref.dark.solid-bg-quinary` | `WINUI_REF_DARK_SOLID_BG_QUINARY` | `SolidBackgroundFillColorQuinary (Dark)` | [S2][s2] |
| `winui.ref.dark.solid-bg-secondary` | `WINUI_REF_DARK_SOLID_BG_SECONDARY` | `SolidBackgroundFillColorSecondary (Dark)` | [S2][s2] |
| `winui.ref.dark.solid-bg-senary` | `WINUI_REF_DARK_SOLID_BG_SENARY` | `SolidBackgroundFillColorSenary (Dark)` | [S2][s2] |
| `winui.ref.dark.solid-bg-tertiary` | `WINUI_REF_DARK_SOLID_BG_TERTIARY` | `SolidBackgroundFillColorTertiary (Dark)` | [S2][s2] |
| `winui.ref.dark.subtle-fill-secondary` | `WINUI_REF_DARK_SUBTLE_FILL_SECONDARY` | `SubtleFillColorSecondary (Dark)` | [S2][s2] |
| `winui.ref.dark.subtle-fill-tertiary` | `WINUI_REF_DARK_SUBTLE_FILL_TERTIARY` | `SubtleFillColorTertiary (Dark)` | [S2][s2] |
| `winui.ref.dark.surface-stroke-flyout` | `WINUI_REF_DARK_SURFACE_STROKE_FLYOUT` | `SurfaceStrokeColorFlyout (Dark)` | [S2][s2] |
| `winui.ref.dark.surface-stroke-inverse` | `WINUI_REF_DARK_SURFACE_STROKE_INVERSE` | `SurfaceStrokeColorInverse (Dark)` | [S2][s2] |
| `winui.ref.dark.system-fill-attention-bg` | `WINUI_REF_DARK_SYSTEM_FILL_ATTENTION_BG` | `SystemFillColorAttentionBackground (Dark)` | [S2][s2] |
| `winui.ref.dark.system-fill-caution` | `WINUI_REF_DARK_SYSTEM_FILL_CAUTION` | `SystemFillColorCaution (Dark)` | [S2][s2] |
| `winui.ref.dark.system-fill-caution-bg` | `WINUI_REF_DARK_SYSTEM_FILL_CAUTION_BG` | `SystemFillColorCautionBackground (Dark)` | [S2][s2] |
| `winui.ref.dark.system-fill-critical` | `WINUI_REF_DARK_SYSTEM_FILL_CRITICAL` | `SystemFillColorCritical (Dark)` | [S2][s2] |
| `winui.ref.dark.system-fill-critical-bg` | `WINUI_REF_DARK_SYSTEM_FILL_CRITICAL_BG` | `SystemFillColorCriticalBackground (Dark)` | [S2][s2] |
| `winui.ref.dark.system-fill-neutral-bg` | `WINUI_REF_DARK_SYSTEM_FILL_NEUTRAL_BG` | `SystemFillColorNeutralBackground (Dark)` | [S2][s2] |
| `winui.ref.dark.system-fill-solid-neutral` | `WINUI_REF_DARK_SYSTEM_FILL_SOLID_NEUTRAL` | `SystemFillColorSolidNeutral (Dark)` | [S2][s2] |
| `winui.ref.dark.system-fill-solid-neutral-bg` | `WINUI_REF_DARK_SYSTEM_FILL_SOLID_NEUTRAL_BG` | `SystemFillColorSolidNeutralBackground (Dark)` | [S2][s2] |
| `winui.ref.dark.system-fill-success` | `WINUI_REF_DARK_SYSTEM_FILL_SUCCESS` | `SystemFillColorSuccess (Dark)` | [S2][s2] |
| `winui.ref.dark.system-fill-success-bg` | `WINUI_REF_DARK_SYSTEM_FILL_SUCCESS_BG` | `SystemFillColorSuccessBackground (Dark)` | [S2][s2] |
| `winui.ref.dark.text-fill-disabled` | `WINUI_REF_DARK_TEXT_FILL_DISABLED` | `TextFillColorDisabled (Dark)` | [S2][s2] |
| `winui.ref.dark.text-fill-primary` | `WINUI_REF_DARK_TEXT_FILL_PRIMARY` | `TextFillColorPrimary (Dark)` | [S2][s2] |
| `winui.ref.dark.text-fill-secondary` | `WINUI_REF_DARK_TEXT_FILL_SECONDARY` | `TextFillColorSecondary (Dark)` | [S2][s2] |
| `winui.ref.dark.text-fill-tertiary` | `WINUI_REF_DARK_TEXT_FILL_TERTIARY` | `TextFillColorTertiary (Dark)` | [S2][s2] |
| `winui.ref.dark.text-on-accent-disabled` | `WINUI_REF_DARK_TEXT_ON_ACCENT_DISABLED` | `TextOnAccentFillColorDisabled (Dark)` | [S2][s2] |
| `winui.ref.dark.text-on-accent-secondary` | `WINUI_REF_DARK_TEXT_ON_ACCENT_SECONDARY` | `TextOnAccentFillColorSecondary (Dark)` | [S2][s2] |
| `winui.ref.hc.button-face` | `WINUI_REF_HC_BUTTON_FACE` | `SystemColorButtonFaceColor (Windows 11 Aquatic High Contrast)` | [S2][s2] |
| `winui.ref.hc.button-text` | `WINUI_REF_HC_BUTTON_TEXT` | `SystemColorButtonTextColor (Windows 11 Aquatic High Contrast)` | [S2][s2] |
| `winui.ref.hc.gray-text` | `WINUI_REF_HC_GRAY_TEXT` | `SystemColorGrayTextColor (Windows 11 Aquatic High Contrast)` | [S2][s2] |
| `winui.ref.hc.highlight` | `WINUI_REF_HC_HIGHLIGHT` | `SystemColorHighlightColor (Windows 11 Aquatic High Contrast)` | [S2][s2] |
| `winui.ref.hc.highlight-text` | `WINUI_REF_HC_HIGHLIGHT_TEXT` | `SystemColorHighlightTextColor (Windows 11 Aquatic High Contrast)` | [S2][s2] |
| `winui.ref.hc.hotlight` | `WINUI_REF_HC_HOTLIGHT` | `SystemColorHotlightColor (Windows 11 Aquatic High Contrast)` | [S2][s2] |
| `winui.ref.hc.scrim` | `WINUI_REF_HC_SCRIM` | `SmokeFillColorDefault (High Contrast dimming scrim convention)` | [S2][s2] |
| `winui.ref.hc.window` | `WINUI_REF_HC_WINDOW` | `SystemColorWindowColor (Windows 11 Aquatic High Contrast)` | [S2][s2] |
| `winui.ref.hc.window-text` | `WINUI_REF_HC_WINDOW_TEXT` | `SystemColorWindowTextColor (Windows 11 Aquatic High Contrast)` | [S2][s2] |
| `winui.ref.light.accent-fill-disabled` | `WINUI_REF_LIGHT_ACCENT_FILL_DISABLED` | `AccentFillColorDisabled (Light)` | [S2][s2] |
| `winui.ref.light.accent-fill-secondary` | `WINUI_REF_LIGHT_ACCENT_FILL_SECONDARY` | `AccentFillColorSecondary (Light 90% AccentDark1)` | [S2][s2] |
| `winui.ref.light.accent-fill-tertiary` | `WINUI_REF_LIGHT_ACCENT_FILL_TERTIARY` | `AccentFillColorTertiary (Light 80% AccentDark1)` | [S2][s2] |
| `winui.ref.light.acrylic-bg-base` | `WINUI_REF_LIGHT_ACRYLIC_BG_BASE` | `AcrylicBackgroundFillColorBase (Light TintColor #F3F3F3 @ 0.90 luminosity)` | [S2][s2] |
| `winui.ref.light.acrylic-bg-default` | `WINUI_REF_LIGHT_ACRYLIC_BG_DEFAULT` | `AcrylicBackgroundFillColorDefault (Light TintColor #FCFCFC @ 0.85 luminosity)` | [S2][s2] |
| `winui.ref.light.card-bg-default` | `WINUI_REF_LIGHT_CARD_BG_DEFAULT` | `CardBackgroundFillColorDefault (Light)` | [S2][s2] |
| `winui.ref.light.card-bg-default-solid` | `WINUI_REF_LIGHT_CARD_BG_DEFAULT_SOLID` | `CardBackgroundFillColorDefaultSolid (Light opaque composite over SolidBackgroundFillBase)` | [S2][s2] |
| `winui.ref.light.card-bg-on-thin-acrylic-default` | `WINUI_REF_LIGHT_CARD_BG_ON_THIN_ACRYLIC_DEFAULT` | `CardBackgroundFillColorOnThinAcrylicDefault (Light)` | [S2][s2] |
| `winui.ref.light.card-bg-secondary` | `WINUI_REF_LIGHT_CARD_BG_SECONDARY` | `CardBackgroundFillColorSecondary (Light)` | [S2][s2] |
| `winui.ref.light.card-stroke-default-solid` | `WINUI_REF_LIGHT_CARD_STROKE_DEFAULT_SOLID` | `CardStrokeColorDefaultSolid (Light)` | [S2][s2] |
| `winui.ref.light.control-alt-fill-quarternary` | `WINUI_REF_LIGHT_CONTROL_ALT_FILL_QUARTERNARY` | `ControlAltFillColorQuarternary (Light)` | [S2][s2] |
| `winui.ref.light.control-alt-fill-secondary` | `WINUI_REF_LIGHT_CONTROL_ALT_FILL_SECONDARY` | `ControlAltFillColorSecondary (Light)` | [S2][s2] |
| `winui.ref.light.control-alt-fill-tertiary` | `WINUI_REF_LIGHT_CONTROL_ALT_FILL_TERTIARY` | `ControlAltFillColorTertiary (Light)` | [S2][s2] |
| `winui.ref.light.control-fill-default` | `WINUI_REF_LIGHT_CONTROL_FILL_DEFAULT` | `ControlFillColorDefault (Light)` | [S2][s2] |
| `winui.ref.light.control-fill-disabled` | `WINUI_REF_LIGHT_CONTROL_FILL_DISABLED` | `ControlFillColorDisabled (Light)` | [S2][s2] |
| `winui.ref.light.control-fill-quarternary` | `WINUI_REF_LIGHT_CONTROL_FILL_QUARTERNARY` | `ControlFillColorQuarternary (Light)` | [S2][s2] |
| `winui.ref.light.control-fill-secondary` | `WINUI_REF_LIGHT_CONTROL_FILL_SECONDARY` | `ControlFillColorSecondary (Light)` | [S2][s2] |
| `winui.ref.light.control-fill-tertiary` | `WINUI_REF_LIGHT_CONTROL_FILL_TERTIARY` | `ControlFillColorTertiary (Light)` | [S2][s2] |
| `winui.ref.light.control-on-image-fill-default` | `WINUI_REF_LIGHT_CONTROL_ON_IMAGE_FILL_DEFAULT` | `ControlOnImageFillColorDefault (Light)` | [S2][s2] |
| `winui.ref.light.control-on-image-fill-tertiary` | `WINUI_REF_LIGHT_CONTROL_ON_IMAGE_FILL_TERTIARY` | `ControlOnImageFillColorTertiary (Light)` | [S2][s2] |
| `winui.ref.light.control-stroke-default` | `WINUI_REF_LIGHT_CONTROL_STROKE_DEFAULT` | `ControlStrokeColorDefault (Light)` | [S2][s2] |
| `winui.ref.light.control-stroke-for-strong-fill-when-on-image` | `WINUI_REF_LIGHT_CONTROL_STROKE_FOR_STRONG_FILL_WHEN_ON_IMAGE` | `ControlStrokeColorForStrongFillWhenOnImage (Light)` | [S2][s2] |
| `winui.ref.light.control-stroke-on-accent-secondary` | `WINUI_REF_LIGHT_CONTROL_STROKE_ON_ACCENT_SECONDARY` | `ControlStrokeColorOnAccentSecondary (Light)` | [S2][s2] |
| `winui.ref.light.control-stroke-secondary` | `WINUI_REF_LIGHT_CONTROL_STROKE_SECONDARY` | `ControlStrokeColorSecondary (Light)` | [S2][s2] |
| `winui.ref.light.control-strong-fill-default` | `WINUI_REF_LIGHT_CONTROL_STRONG_FILL_DEFAULT` | `ControlStrongFillColorDefault (Light)` | [S2][s2] |
| `winui.ref.light.control-strong-fill-disabled` | `WINUI_REF_LIGHT_CONTROL_STRONG_FILL_DISABLED` | `ControlStrongFillColorDisabled (Light)` | [S2][s2] |
| `winui.ref.light.control-strong-stroke-default` | `WINUI_REF_LIGHT_CONTROL_STRONG_STROKE_DEFAULT` | `ControlStrongStrokeColorDefault (Light)` | [S2][s2] |
| `winui.ref.light.control-strong-stroke-disabled` | `WINUI_REF_LIGHT_CONTROL_STRONG_STROKE_DISABLED` | `ControlStrongStrokeColorDisabled (Light)` | [S2][s2] |
| `winui.ref.light.focus-stroke-inner` | `WINUI_REF_LIGHT_FOCUS_STROKE_INNER` | `FocusStrokeColorInner (Light)` | [S2][s2] |
| `winui.ref.light.layer-fill-default` | `WINUI_REF_LIGHT_LAYER_FILL_DEFAULT` | `LayerFillColorDefault (Light)` | [S2][s2] |
| `winui.ref.light.layer-on-acrylic-default` | `WINUI_REF_LIGHT_LAYER_ON_ACRYLIC_DEFAULT` | `LayerOnAcrylicFillColorDefault (Light)` | [S2][s2] |
| `winui.ref.light.layer-on-mica-base-alt-default` | `WINUI_REF_LIGHT_LAYER_ON_MICA_BASE_ALT_DEFAULT` | `LayerOnMicaBaseAltFillColorDefault (Light)` | [S2][s2] |
| `winui.ref.light.layer-on-mica-base-alt-secondary` | `WINUI_REF_LIGHT_LAYER_ON_MICA_BASE_ALT_SECONDARY` | `LayerOnMicaBaseAltFillColorSecondary (Light)` | [S2][s2] |
| `winui.ref.light.solid-bg-base` | `WINUI_REF_LIGHT_SOLID_BG_BASE` | `SolidBackgroundFillColorBase (Light)` | [S2][s2] |
| `winui.ref.light.solid-bg-base-alt` | `WINUI_REF_LIGHT_SOLID_BG_BASE_ALT` | `SolidBackgroundFillColorBaseAlt (Light)` | [S2][s2] |
| `winui.ref.light.solid-bg-quinary` | `WINUI_REF_LIGHT_SOLID_BG_QUINARY` | `SolidBackgroundFillColorQuinary (Light)` | [S2][s2] |
| `winui.ref.light.solid-bg-secondary` | `WINUI_REF_LIGHT_SOLID_BG_SECONDARY` | `SolidBackgroundFillColorSecondary (Light)` | [S2][s2] |
| `winui.ref.light.solid-bg-tertiary` | `WINUI_REF_LIGHT_SOLID_BG_TERTIARY` | `SolidBackgroundFillColorTertiary (Light)` | [S2][s2] |
| `winui.ref.light.subtle-fill-secondary` | `WINUI_REF_LIGHT_SUBTLE_FILL_SECONDARY` | `SubtleFillColorSecondary (Light)` | [S2][s2] |
| `winui.ref.light.subtle-fill-tertiary` | `WINUI_REF_LIGHT_SUBTLE_FILL_TERTIARY` | `SubtleFillColorTertiary (Light)` | [S2][s2] |
| `winui.ref.light.surface-stroke-inverse` | `WINUI_REF_LIGHT_SURFACE_STROKE_INVERSE` | `SurfaceStrokeColorInverse (Light)` | [S2][s2] |
| `winui.ref.light.system-fill-attention-bg` | `WINUI_REF_LIGHT_SYSTEM_FILL_ATTENTION_BG` | `SystemFillColorAttentionBackground (Light)` | [S2][s2] |
| `winui.ref.light.system-fill-caution` | `WINUI_REF_LIGHT_SYSTEM_FILL_CAUTION` | `SystemFillColorCaution (Light)` | [S2][s2] |
| `winui.ref.light.system-fill-caution-bg` | `WINUI_REF_LIGHT_SYSTEM_FILL_CAUTION_BG` | `SystemFillColorCautionBackground (Light)` | [S2][s2] |
| `winui.ref.light.system-fill-critical` | `WINUI_REF_LIGHT_SYSTEM_FILL_CRITICAL` | `SystemFillColorCritical (Light)` | [S2][s2] |
| `winui.ref.light.system-fill-critical-bg` | `WINUI_REF_LIGHT_SYSTEM_FILL_CRITICAL_BG` | `SystemFillColorCriticalBackground (Light)` | [S2][s2] |
| `winui.ref.light.system-fill-neutral-bg` | `WINUI_REF_LIGHT_SYSTEM_FILL_NEUTRAL_BG` | `SystemFillColorNeutralBackground (Light)` | [S2][s2] |
| `winui.ref.light.system-fill-solid-attention-bg` | `WINUI_REF_LIGHT_SYSTEM_FILL_SOLID_ATTENTION_BG` | `SystemFillColorSolidAttentionBackground (Light)` | [S2][s2] |
| `winui.ref.light.system-fill-solid-neutral` | `WINUI_REF_LIGHT_SYSTEM_FILL_SOLID_NEUTRAL` | `SystemFillColorSolidNeutral (Light)` | [S2][s2] |
| `winui.ref.light.system-fill-success` | `WINUI_REF_LIGHT_SYSTEM_FILL_SUCCESS` | `SystemFillColorSuccess (Light)` | [S2][s2] |
| `winui.ref.light.system-fill-success-bg` | `WINUI_REF_LIGHT_SYSTEM_FILL_SUCCESS_BG` | `SystemFillColorSuccessBackground (Light)` | [S2][s2] |
| `winui.ref.light.text-fill-disabled` | `WINUI_REF_LIGHT_TEXT_FILL_DISABLED` | `TextFillColorDisabled (Light)` | [S2][s2] |
| `winui.ref.light.text-fill-primary` | `WINUI_REF_LIGHT_TEXT_FILL_PRIMARY` | `TextFillColorPrimary (Light)` | [S2][s2] |
| `winui.ref.light.text-fill-secondary` | `WINUI_REF_LIGHT_TEXT_FILL_SECONDARY` | `TextFillColorSecondary (Light)` | [S2][s2] |
| `winui.ref.light.text-fill-tertiary` | `WINUI_REF_LIGHT_TEXT_FILL_TERTIARY` | `TextFillColorTertiary (Light)` | [S2][s2] |
| `winui.ref.light.text-on-accent-secondary` | `WINUI_REF_LIGHT_TEXT_ON_ACCENT_SECONDARY` | `TextOnAccentFillColorSecondary (Light)` | [S2][s2] |
| `winui.ref.motion.duration.fast` | `WINUI_REF_MOTION_DURATION_FAST` | `ControlFastAnimationDuration` | [S5][s5] |
| `winui.ref.motion.duration.faster` | `WINUI_REF_MOTION_DURATION_FASTER` | `ControlFasterAnimationDuration` | [S5][s5] |
| `winui.ref.motion.duration.normal` | `WINUI_REF_MOTION_DURATION_NORMAL` | `ControlNormalAnimationDuration` | [S5][s5] |
| `winui.ref.motion.duration.slow` | `WINUI_REF_MOTION_DURATION_SLOW` | `ControlSlowAnimationDuration (Connected / long transitions)` | [S5][s5] |
| `winui.ref.motion.duration.slower` | `WINUI_REF_MOTION_DURATION_SLOWER` | `ThemeTransitionSlowDuration (500 ms emphasis)` | [S5][s5] |
| `winui.ref.motion.easing.fast-out-slow-in` | `WINUI_REF_MOTION_EASING_FAST_OUT_SLOW_IN` | `ControlFastOutSlowInKeySpline` | [S5][s5] |
| `winui.ref.motion.easing.gravity` | `WINUI_REF_MOTION_EASING_GRAVITY` | `GravityConnectedAnimationKeySpline (0.5,0,1,1)` | [S5][s5] |
| `winui.ref.motion.easing.linear` | `WINUI_REF_MOTION_EASING_LINEAR` | `LinearKeySpline` | [S5][s5] |
| `winui.ref.motion.easing.point-to-point` | `WINUI_REF_MOTION_EASING_POINT_TO_POINT` | `PointToPointKeySpline (0.55,0.55,0,1)` | [S5][s5] |
| `winui.ref.motion.easing.slow-out-fast-in` | `WINUI_REF_MOTION_EASING_SLOW_OUT_FAST_IN` | `ControlSlowOutFastInKeySpline (Accelerate exit)` | [S5][s5] |
| `winui.ref.smoke-default` | `WINUI_REF_SMOKE_DEFAULT` | `SmokeFillColorDefault (Light/Dark)` | [S2][s2] |
| `winui.ref.surface-stroke-default` | `WINUI_REF_SURFACE_STROKE_DEFAULT` | `SurfaceStrokeColorDefault (Light/Dark)` | [S2][s2] |
| `winui.ref.transparent` | `WINUI_REF_TRANSPARENT` | `TransparentColor` | [S2][s2] |
| `winui.ref.transparent-white` | `WINUI_REF_TRANSPARENT_WHITE` | `TransparentWhiteColor` | [S2][s2] |
| `winui.ref.white` | `WINUI_REF_WHITE` | `SystemChromeWhiteColor` | [S2][s2] |
| `winui.sys.color.accent-fill-default` | `WINUI_SYS_COLOR_ACCENT_FILL_DEFAULT` | `AccentFillColorDefaultBrush` | [S2][s2] |
| `winui.sys.color.accent-fill-disabled` | `WINUI_SYS_COLOR_ACCENT_FILL_DISABLED` | `AccentFillColorDisabledBrush` | [S2][s2] |
| `winui.sys.color.accent-fill-secondary` | `WINUI_SYS_COLOR_ACCENT_FILL_SECONDARY` | `AccentFillColorSecondaryBrush` | [S2][s2] |
| `winui.sys.color.accent-fill-selected-text-background` | `WINUI_SYS_COLOR_ACCENT_FILL_SELECTED_TEXT_BACKGROUND` | `AccentFillColorSelectedTextBackgroundBrush` | [S2][s2] |
| `winui.sys.color.accent-fill-tertiary` | `WINUI_SYS_COLOR_ACCENT_FILL_TERTIARY` | `AccentFillColorTertiaryBrush` | [S2][s2] |
| `winui.sys.color.accent-text-fill-disabled` | `WINUI_SYS_COLOR_ACCENT_TEXT_FILL_DISABLED` | `AccentTextFillColorDisabledBrush` | [S2][s2] |
| `winui.sys.color.accent-text-fill-primary` | `WINUI_SYS_COLOR_ACCENT_TEXT_FILL_PRIMARY` | `AccentTextFillColorPrimaryBrush` | [S2][s2] |
| `winui.sys.color.accent-text-fill-secondary` | `WINUI_SYS_COLOR_ACCENT_TEXT_FILL_SECONDARY` | `AccentTextFillColorSecondaryBrush` | [S2][s2] |
| `winui.sys.color.accent-text-fill-tertiary` | `WINUI_SYS_COLOR_ACCENT_TEXT_FILL_TERTIARY` | `AccentTextFillColorTertiaryBrush` | [S2][s2] |
| `winui.sys.color.acrylic-background-fill-base` | `WINUI_SYS_COLOR_ACRYLIC_BACKGROUND_FILL_BASE` | `AcrylicBackgroundFillColorBaseBrush` | [S2][s2] |
| `winui.sys.color.acrylic-background-fill-base-fallback` | `WINUI_SYS_COLOR_ACRYLIC_BACKGROUND_FILL_BASE_FALLBACK` | `AcrylicBackgroundFillColorBaseFallbackBrush` | [S2][s2] |
| `winui.sys.color.acrylic-background-fill-default` | `WINUI_SYS_COLOR_ACRYLIC_BACKGROUND_FILL_DEFAULT` | `AcrylicBackgroundFillColorDefaultBrush` | [S2][s2] |
| `winui.sys.color.acrylic-background-fill-default-fallback` | `WINUI_SYS_COLOR_ACRYLIC_BACKGROUND_FILL_DEFAULT_FALLBACK` | `AcrylicBackgroundFillColorDefaultFallbackBrush` | [S2][s2] |
| `winui.sys.color.acrylic-in-app-fill-base` | `WINUI_SYS_COLOR_ACRYLIC_IN_APP_FILL_BASE` | `AcrylicInAppFillColorBaseBrush` | [S2][s2] |
| `winui.sys.color.acrylic-in-app-fill-base-fallback` | `WINUI_SYS_COLOR_ACRYLIC_IN_APP_FILL_BASE_FALLBACK` | `AcrylicInAppFillColorBaseFallbackBrush` | [S2][s2] |
| `winui.sys.color.acrylic-in-app-fill-default` | `WINUI_SYS_COLOR_ACRYLIC_IN_APP_FILL_DEFAULT` | `AcrylicInAppFillColorDefaultBrush` | [S2][s2] |
| `winui.sys.color.acrylic-in-app-fill-default-fallback` | `WINUI_SYS_COLOR_ACRYLIC_IN_APP_FILL_DEFAULT_FALLBACK` | `AcrylicInAppFillColorDefaultFallbackBrush` | [S2][s2] |
| `winui.sys.color.card-background-fill-default` | `WINUI_SYS_COLOR_CARD_BACKGROUND_FILL_DEFAULT` | `CardBackgroundFillColorDefaultBrush` | [S2][s2] |
| `winui.sys.color.card-background-fill-default-solid` | `WINUI_SYS_COLOR_CARD_BACKGROUND_FILL_DEFAULT_SOLID` | `CardBackgroundFillColorDefaultSolidBrush` | [S2][s2] |
| `winui.sys.color.card-background-fill-on-thin-acrylic-default` | `WINUI_SYS_COLOR_CARD_BACKGROUND_FILL_ON_THIN_ACRYLIC_DEFAULT` | `CardBackgroundFillColorOnThinAcrylicDefaultBrush` | [S2][s2] |
| `winui.sys.color.card-background-fill-on-thin-acrylic-secondary` | `WINUI_SYS_COLOR_CARD_BACKGROUND_FILL_ON_THIN_ACRYLIC_SECONDARY` | `CardBackgroundFillColorOnThinAcrylicSecondaryBrush` | [S2][s2] |
| `winui.sys.color.card-background-fill-secondary` | `WINUI_SYS_COLOR_CARD_BACKGROUND_FILL_SECONDARY` | `CardBackgroundFillColorSecondaryBrush` | [S2][s2] |
| `winui.sys.color.card-background-fill-tertiary` | `WINUI_SYS_COLOR_CARD_BACKGROUND_FILL_TERTIARY` | `CardBackgroundFillColorTertiaryBrush` | [S2][s2] |
| `winui.sys.color.card-stroke-default` | `WINUI_SYS_COLOR_CARD_STROKE_DEFAULT` | `CardStrokeColorDefaultBrush` | [S2][s2] |
| `winui.sys.color.card-stroke-default-solid` | `WINUI_SYS_COLOR_CARD_STROKE_DEFAULT_SOLID` | `CardStrokeColorDefaultSolidBrush` | [S2][s2] |
| `winui.sys.color.control-alt-fill-disabled` | `WINUI_SYS_COLOR_CONTROL_ALT_FILL_DISABLED` | `ControlAltFillColorDisabledBrush` | [S2][s2] |
| `winui.sys.color.control-alt-fill-quarternary` | `WINUI_SYS_COLOR_CONTROL_ALT_FILL_QUARTERNARY` | `ControlAltFillColorQuarternaryBrush` | [S2][s2] |
| `winui.sys.color.control-alt-fill-secondary` | `WINUI_SYS_COLOR_CONTROL_ALT_FILL_SECONDARY` | `ControlAltFillColorSecondaryBrush` | [S2][s2] |
| `winui.sys.color.control-alt-fill-tertiary` | `WINUI_SYS_COLOR_CONTROL_ALT_FILL_TERTIARY` | `ControlAltFillColorTertiaryBrush` | [S2][s2] |
| `winui.sys.color.control-alt-fill-transparent` | `WINUI_SYS_COLOR_CONTROL_ALT_FILL_TRANSPARENT` | `ControlAltFillColorTransparentBrush` | [S2][s2] |
| `winui.sys.color.control-fill-default` | `WINUI_SYS_COLOR_CONTROL_FILL_DEFAULT` | `ControlFillColorDefaultBrush` | [S2][s2] |
| `winui.sys.color.control-fill-disabled` | `WINUI_SYS_COLOR_CONTROL_FILL_DISABLED` | `ControlFillColorDisabledBrush` | [S2][s2] |
| `winui.sys.color.control-fill-input-active` | `WINUI_SYS_COLOR_CONTROL_FILL_INPUT_ACTIVE` | `ControlFillColorInputActiveBrush` | [S2][s2] |
| `winui.sys.color.control-fill-quarternary` | `WINUI_SYS_COLOR_CONTROL_FILL_QUARTERNARY` | `ControlFillColorQuarternaryBrush` | [S2][s2] |
| `winui.sys.color.control-fill-secondary` | `WINUI_SYS_COLOR_CONTROL_FILL_SECONDARY` | `ControlFillColorSecondaryBrush` | [S2][s2] |
| `winui.sys.color.control-fill-tertiary` | `WINUI_SYS_COLOR_CONTROL_FILL_TERTIARY` | `ControlFillColorTertiaryBrush` | [S2][s2] |
| `winui.sys.color.control-fill-transparent` | `WINUI_SYS_COLOR_CONTROL_FILL_TRANSPARENT` | `ControlFillColorTransparentBrush` | [S2][s2] |
| `winui.sys.color.control-on-image-fill-default` | `WINUI_SYS_COLOR_CONTROL_ON_IMAGE_FILL_DEFAULT` | `ControlOnImageFillColorDefaultBrush` | [S2][s2] |
| `winui.sys.color.control-on-image-fill-disabled` | `WINUI_SYS_COLOR_CONTROL_ON_IMAGE_FILL_DISABLED` | `ControlOnImageFillColorDisabledBrush` | [S2][s2] |
| `winui.sys.color.control-on-image-fill-secondary` | `WINUI_SYS_COLOR_CONTROL_ON_IMAGE_FILL_SECONDARY` | `ControlOnImageFillColorSecondaryBrush` | [S2][s2] |
| `winui.sys.color.control-on-image-fill-tertiary` | `WINUI_SYS_COLOR_CONTROL_ON_IMAGE_FILL_TERTIARY` | `ControlOnImageFillColorTertiaryBrush` | [S2][s2] |
| `winui.sys.color.control-solid-fill-default` | `WINUI_SYS_COLOR_CONTROL_SOLID_FILL_DEFAULT` | `ControlSolidFillColorDefaultBrush` | [S2][s2] |
| `winui.sys.color.control-stroke-default` | `WINUI_SYS_COLOR_CONTROL_STROKE_DEFAULT` | `ControlStrokeColorDefaultBrush` | [S2][s2] |
| `winui.sys.color.control-stroke-for-strong-fill-when-on-image` | `WINUI_SYS_COLOR_CONTROL_STROKE_FOR_STRONG_FILL_WHEN_ON_IMAGE` | `ControlStrokeColorForStrongFillWhenOnImageBrush` | [S2][s2] |
| `winui.sys.color.control-stroke-on-accent-default` | `WINUI_SYS_COLOR_CONTROL_STROKE_ON_ACCENT_DEFAULT` | `ControlStrokeColorOnAccentDefaultBrush` | [S2][s2] |
| `winui.sys.color.control-stroke-on-accent-disabled` | `WINUI_SYS_COLOR_CONTROL_STROKE_ON_ACCENT_DISABLED` | `ControlStrokeColorOnAccentDisabledBrush` | [S2][s2] |
| `winui.sys.color.control-stroke-on-accent-secondary` | `WINUI_SYS_COLOR_CONTROL_STROKE_ON_ACCENT_SECONDARY` | `ControlStrokeColorOnAccentSecondaryBrush` | [S2][s2] |
| `winui.sys.color.control-stroke-on-accent-tertiary` | `WINUI_SYS_COLOR_CONTROL_STROKE_ON_ACCENT_TERTIARY` | `ControlStrokeColorOnAccentTertiaryBrush` | [S2][s2] |
| `winui.sys.color.control-stroke-secondary` | `WINUI_SYS_COLOR_CONTROL_STROKE_SECONDARY` | `ControlStrokeColorSecondaryBrush` | [S2][s2] |
| `winui.sys.color.control-strong-fill-default` | `WINUI_SYS_COLOR_CONTROL_STRONG_FILL_DEFAULT` | `ControlStrongFillColorDefaultBrush` | [S2][s2] |
| `winui.sys.color.control-strong-fill-disabled` | `WINUI_SYS_COLOR_CONTROL_STRONG_FILL_DISABLED` | `ControlStrongFillColorDisabledBrush` | [S2][s2] |
| `winui.sys.color.control-strong-stroke-default` | `WINUI_SYS_COLOR_CONTROL_STRONG_STROKE_DEFAULT` | `ControlStrongStrokeColorDefaultBrush` | [S2][s2] |
| `winui.sys.color.control-strong-stroke-disabled` | `WINUI_SYS_COLOR_CONTROL_STRONG_STROKE_DISABLED` | `ControlStrongStrokeColorDisabledBrush` | [S2][s2] |
| `winui.sys.color.divider-stroke-default` | `WINUI_SYS_COLOR_DIVIDER_STROKE_DEFAULT` | `DividerStrokeColorDefaultBrush` | [S2][s2] |
| `winui.sys.color.focus-stroke-inner` | `WINUI_SYS_COLOR_FOCUS_STROKE_INNER` | `FocusStrokeColorInnerBrush` | [S2][s2] |
| `winui.sys.color.focus-stroke-outer` | `WINUI_SYS_COLOR_FOCUS_STROKE_OUTER` | `FocusStrokeColorOuterBrush` | [S2][s2] |
| `winui.sys.color.layer-fill-alt` | `WINUI_SYS_COLOR_LAYER_FILL_ALT` | `LayerFillColorAltBrush` | [S2][s2] |
| `winui.sys.color.layer-fill-default` | `WINUI_SYS_COLOR_LAYER_FILL_DEFAULT` | `LayerFillColorDefaultBrush` | [S2][s2] |
| `winui.sys.color.layer-on-accent-acrylic-fill-default` | `WINUI_SYS_COLOR_LAYER_ON_ACCENT_ACRYLIC_FILL_DEFAULT` | `LayerOnAccentAcrylicFillColorDefaultBrush` | [S2][s2] |
| `winui.sys.color.layer-on-acrylic-fill-default` | `WINUI_SYS_COLOR_LAYER_ON_ACRYLIC_FILL_DEFAULT` | `LayerOnAcrylicFillColorDefaultBrush` | [S2][s2] |
| `winui.sys.color.layer-on-mica-base-alt-fill-default` | `WINUI_SYS_COLOR_LAYER_ON_MICA_BASE_ALT_FILL_DEFAULT` | `LayerOnMicaBaseAltFillColorDefaultBrush` | [S2][s2] |
| `winui.sys.color.layer-on-mica-base-alt-fill-secondary` | `WINUI_SYS_COLOR_LAYER_ON_MICA_BASE_ALT_FILL_SECONDARY` | `LayerOnMicaBaseAltFillColorSecondaryBrush` | [S2][s2] |
| `winui.sys.color.layer-on-mica-base-alt-fill-tertiary` | `WINUI_SYS_COLOR_LAYER_ON_MICA_BASE_ALT_FILL_TERTIARY` | `LayerOnMicaBaseAltFillColorTertiaryBrush` | [S2][s2] |
| `winui.sys.color.layer-on-mica-base-alt-fill-transparent` | `WINUI_SYS_COLOR_LAYER_ON_MICA_BASE_ALT_FILL_TRANSPARENT` | `LayerOnMicaBaseAltFillColorTransparentBrush` | [S2][s2] |
| `winui.sys.color.layer-on-thin-acrylic-fill-default` | `WINUI_SYS_COLOR_LAYER_ON_THIN_ACRYLIC_FILL_DEFAULT` | `LayerOnThinAcrylicFillColorDefaultBrush` | [S2][s2] |
| `winui.sys.color.mica-background-fill-base` | `WINUI_SYS_COLOR_MICA_BACKGROUND_FILL_BASE` | `MicaBackgroundFillColorBaseBrush` | [S2][s2] |
| `winui.sys.color.mica-background-fill-base-alt` | `WINUI_SYS_COLOR_MICA_BACKGROUND_FILL_BASE_ALT` | `MicaBackgroundFillColorBaseAltBrush` | [S2][s2] |
| `winui.sys.color.smoke-fill-default` | `WINUI_SYS_COLOR_SMOKE_FILL_DEFAULT` | `SmokeFillColorDefaultBrush` | [S2][s2] |
| `winui.sys.color.solid-background-fill-base` | `WINUI_SYS_COLOR_SOLID_BACKGROUND_FILL_BASE` | `SolidBackgroundFillColorBaseBrush` | [S2][s2] |
| `winui.sys.color.solid-background-fill-base-alt` | `WINUI_SYS_COLOR_SOLID_BACKGROUND_FILL_BASE_ALT` | `SolidBackgroundFillColorBaseAltBrush` | [S2][s2] |
| `winui.sys.color.solid-background-fill-quarternary` | `WINUI_SYS_COLOR_SOLID_BACKGROUND_FILL_QUARTERNARY` | `SolidBackgroundFillColorQuarternaryBrush` | [S2][s2] |
| `winui.sys.color.solid-background-fill-quinary` | `WINUI_SYS_COLOR_SOLID_BACKGROUND_FILL_QUINARY` | `SolidBackgroundFillColorQuinaryBrush` | [S2][s2] |
| `winui.sys.color.solid-background-fill-secondary` | `WINUI_SYS_COLOR_SOLID_BACKGROUND_FILL_SECONDARY` | `SolidBackgroundFillColorSecondaryBrush` | [S2][s2] |
| `winui.sys.color.solid-background-fill-senary` | `WINUI_SYS_COLOR_SOLID_BACKGROUND_FILL_SENARY` | `SolidBackgroundFillColorSenaryBrush` | [S2][s2] |
| `winui.sys.color.solid-background-fill-tertiary` | `WINUI_SYS_COLOR_SOLID_BACKGROUND_FILL_TERTIARY` | `SolidBackgroundFillColorTertiaryBrush` | [S2][s2] |
| `winui.sys.color.subtle-fill-disabled` | `WINUI_SYS_COLOR_SUBTLE_FILL_DISABLED` | `SubtleFillColorDisabledBrush` | [S2][s2] |
| `winui.sys.color.subtle-fill-secondary` | `WINUI_SYS_COLOR_SUBTLE_FILL_SECONDARY` | `SubtleFillColorSecondaryBrush` | [S2][s2] |
| `winui.sys.color.subtle-fill-tertiary` | `WINUI_SYS_COLOR_SUBTLE_FILL_TERTIARY` | `SubtleFillColorTertiaryBrush` | [S2][s2] |
| `winui.sys.color.subtle-fill-transparent` | `WINUI_SYS_COLOR_SUBTLE_FILL_TRANSPARENT` | `SubtleFillColorTransparentBrush` | [S2][s2] |
| `winui.sys.color.surface-stroke-default` | `WINUI_SYS_COLOR_SURFACE_STROKE_DEFAULT` | `SurfaceStrokeColorDefaultBrush` | [S2][s2] |
| `winui.sys.color.surface-stroke-flyout` | `WINUI_SYS_COLOR_SURFACE_STROKE_FLYOUT` | `SurfaceStrokeColorFlyoutBrush` | [S2][s2] |
| `winui.sys.color.surface-stroke-inverse` | `WINUI_SYS_COLOR_SURFACE_STROKE_INVERSE` | `SurfaceStrokeColorInverseBrush` | [S2][s2] |
| `winui.sys.color.system-fill-attention` | `WINUI_SYS_COLOR_SYSTEM_FILL_ATTENTION` | `SystemFillColorAttentionBrush` | [S2][s2] |
| `winui.sys.color.system-fill-attention-background` | `WINUI_SYS_COLOR_SYSTEM_FILL_ATTENTION_BACKGROUND` | `SystemFillColorAttentionBackgroundBrush` | [S2][s2] |
| `winui.sys.color.system-fill-caution` | `WINUI_SYS_COLOR_SYSTEM_FILL_CAUTION` | `SystemFillColorCautionBrush` | [S2][s2] |
| `winui.sys.color.system-fill-caution-background` | `WINUI_SYS_COLOR_SYSTEM_FILL_CAUTION_BACKGROUND` | `SystemFillColorCautionBackgroundBrush` | [S2][s2] |
| `winui.sys.color.system-fill-critical` | `WINUI_SYS_COLOR_SYSTEM_FILL_CRITICAL` | `SystemFillColorCriticalBrush` | [S2][s2] |
| `winui.sys.color.system-fill-critical-background` | `WINUI_SYS_COLOR_SYSTEM_FILL_CRITICAL_BACKGROUND` | `SystemFillColorCriticalBackgroundBrush` | [S2][s2] |
| `winui.sys.color.system-fill-neutral` | `WINUI_SYS_COLOR_SYSTEM_FILL_NEUTRAL` | `SystemFillColorNeutralBrush` | [S2][s2] |
| `winui.sys.color.system-fill-neutral-background` | `WINUI_SYS_COLOR_SYSTEM_FILL_NEUTRAL_BACKGROUND` | `SystemFillColorNeutralBackgroundBrush` | [S2][s2] |
| `winui.sys.color.system-fill-solid-attention-background` | `WINUI_SYS_COLOR_SYSTEM_FILL_SOLID_ATTENTION_BACKGROUND` | `SystemFillColorSolidAttentionBackgroundBrush` | [S2][s2] |
| `winui.sys.color.system-fill-solid-neutral` | `WINUI_SYS_COLOR_SYSTEM_FILL_SOLID_NEUTRAL` | `SystemFillColorSolidNeutralBrush` | [S2][s2] |
| `winui.sys.color.system-fill-solid-neutral-background` | `WINUI_SYS_COLOR_SYSTEM_FILL_SOLID_NEUTRAL_BACKGROUND` | `SystemFillColorSolidNeutralBackgroundBrush` | [S2][s2] |
| `winui.sys.color.system-fill-success` | `WINUI_SYS_COLOR_SYSTEM_FILL_SUCCESS` | `SystemFillColorSuccessBrush` | [S2][s2] |
| `winui.sys.color.system-fill-success-background` | `WINUI_SYS_COLOR_SYSTEM_FILL_SUCCESS_BACKGROUND` | `SystemFillColorSuccessBackgroundBrush` | [S2][s2] |
| `winui.sys.color.text-fill-disabled` | `WINUI_SYS_COLOR_TEXT_FILL_DISABLED` | `TextFillColorDisabledBrush` | [S2][s2] |
| `winui.sys.color.text-fill-inverse` | `WINUI_SYS_COLOR_TEXT_FILL_INVERSE` | `TextFillColorInverseBrush` | [S2][s2] |
| `winui.sys.color.text-fill-primary` | `WINUI_SYS_COLOR_TEXT_FILL_PRIMARY` | `TextFillColorPrimaryBrush` | [S2][s2] |
| `winui.sys.color.text-fill-secondary` | `WINUI_SYS_COLOR_TEXT_FILL_SECONDARY` | `TextFillColorSecondaryBrush` | [S2][s2] |
| `winui.sys.color.text-fill-tertiary` | `WINUI_SYS_COLOR_TEXT_FILL_TERTIARY` | `TextFillColorTertiaryBrush` | [S2][s2] |
| `winui.sys.color.text-on-accent-fill-disabled` | `WINUI_SYS_COLOR_TEXT_ON_ACCENT_FILL_DISABLED` | `TextOnAccentFillColorDisabledBrush` | [S2][s2] |
| `winui.sys.color.text-on-accent-fill-primary` | `WINUI_SYS_COLOR_TEXT_ON_ACCENT_FILL_PRIMARY` | `TextOnAccentFillColorPrimaryBrush` | [S2][s2] |
| `winui.sys.color.text-on-accent-fill-secondary` | `WINUI_SYS_COLOR_TEXT_ON_ACCENT_FILL_SECONDARY` | `TextOnAccentFillColorSecondaryBrush` | [S2][s2] |
| `winui.sys.color.text-on-accent-fill-selected-text` | `WINUI_SYS_COLOR_TEXT_ON_ACCENT_FILL_SELECTED_TEXT` | `TextOnAccentFillColorSelectedTextBrush` | [S2][s2] |
| `winui.sys.corner.control` | `WINUI_SYS_CORNER_CONTROL` | `ControlCornerRadius` | [S8][s8] |
| `winui.sys.corner.none` | `WINUI_SYS_CORNER_NONE` | `CornerRadius(0)` | [S8][s8] |
| `winui.sys.corner.overlay` | `WINUI_SYS_CORNER_OVERLAY` | `OverlayCornerRadius` | [S8][s8] |
| `winui.sys.corner.pill` | `WINUI_SYS_CORNER_PILL` | `PillCornerRadius` | [S8][s8] |
| `winui.sys.elevation-border.accent-control` | `WINUI_SYS_ELEVATION_BORDER_ACCENT_CONTROL` | `AccentControlElevationBorderBrush` | [S2][s2] |
| `winui.sys.elevation-border.circle` | `WINUI_SYS_ELEVATION_BORDER_CIRCLE` | `CircleElevationBorderBrush` | [S2][s2] |
| `winui.sys.elevation-border.control` | `WINUI_SYS_ELEVATION_BORDER_CONTROL` | `ControlElevationBorderBrush` | [S2][s2] |
| `winui.sys.elevation-border.text-control` | `WINUI_SYS_ELEVATION_BORDER_TEXT_CONTROL` | `TextControlElevationBorderBrush` | [S2][s2] |
| `winui.sys.elevation-border.text-control-focused` | `WINUI_SYS_ELEVATION_BORDER_TEXT_CONTROL_FOCUSED` | `TextControlElevationBorderFocusedBrush` | [S2][s2] |
| `winui.sys.elevation.card` | `WINUI_SYS_ELEVATION_CARD` | `ThemeShadow (Card depth 8)` | [S6][s6] |
| `winui.sys.elevation.control` | `WINUI_SYS_ELEVATION_CONTROL` | `ThemeShadow (Control depth 2)` | [S6][s6] |
| `winui.sys.elevation.dialog` | `WINUI_SYS_ELEVATION_DIALOG` | `ThemeShadow (Dialog depth 128)` | [S6][s6] |
| `winui.sys.elevation.flyout` | `WINUI_SYS_ELEVATION_FLYOUT` | `ThemeShadow (Flyout depth 32)` | [S6][s6] |
| `winui.sys.elevation.layer` | `WINUI_SYS_ELEVATION_LAYER` | `ThemeShadow (Layer depth 1)` | [S6][s6] |
| `winui.sys.elevation.tooltip` | `WINUI_SYS_ELEVATION_TOOLTIP` | `ThemeShadow (Tooltip depth 16)` | [S6][s6] |
| `winui.sys.layout.breakpoint.large-min` | `WINUI_SYS_LAYOUT_BREAKPOINT_LARGE_MIN` | `Windows Large breakpoint lower bound (>= 1008 epx)` | [S4][s4] |
| `winui.sys.layout.breakpoint.medium-max` | `WINUI_SYS_LAYOUT_BREAKPOINT_MEDIUM_MAX` | `Windows Medium breakpoint upper bound (641..=1007 epx)` | [S4][s4] |
| `winui.sys.layout.breakpoint.small-max` | `WINUI_SYS_LAYOUT_BREAKPOINT_SMALL_MAX` | `Windows Small breakpoint upper bound (<= 640 epx)` | [S4][s4] |
| `winui.sys.motion.duration.fast` | `WINUI_SYS_MOTION_DURATION_FAST` | `ControlFastAnimationDuration` | [S5][s5] |
| `winui.sys.motion.duration.faster` | `WINUI_SYS_MOTION_DURATION_FASTER` | `ControlFasterAnimationDuration` | [S5][s5] |
| `winui.sys.motion.duration.normal` | `WINUI_SYS_MOTION_DURATION_NORMAL` | `ControlNormalAnimationDuration` | [S5][s5] |
| `winui.sys.motion.duration.slow` | `WINUI_SYS_MOTION_DURATION_SLOW` | `ControlSlowAnimationDuration` | [S5][s5] |
| `winui.sys.motion.duration.slower` | `WINUI_SYS_MOTION_DURATION_SLOWER` | `ThemeTransitionSlowDuration` | [S5][s5] |
| `winui.sys.motion.easing.fast-out-slow-in` | `WINUI_SYS_MOTION_EASING_FAST_OUT_SLOW_IN` | `ControlFastOutSlowInKeySpline` | [S5][s5] |
| `winui.sys.motion.easing.gravity` | `WINUI_SYS_MOTION_EASING_GRAVITY` | `GravityConnectedAnimationKeySpline` | [S5][s5] |
| `winui.sys.motion.easing.linear` | `WINUI_SYS_MOTION_EASING_LINEAR` | `LinearKeySpline` | [S5][s5] |
| `winui.sys.motion.easing.point-to-point` | `WINUI_SYS_MOTION_EASING_POINT_TO_POINT` | `PointToPointKeySpline` | [S5][s5] |
| `winui.sys.motion.easing.slow-out-fast-in` | `WINUI_SYS_MOTION_EASING_SLOW_OUT_FAST_IN` | `ControlSlowOutFastInKeySpline` | [S5][s5] |
| `winui.sys.spacing.lg` | `WINUI_SYS_SPACING_LG` | `WinUI 3 4 epx grid (4 units)` | [S1][s1] |
| `winui.sys.spacing.md` | `WINUI_SYS_SPACING_MD` | `WinUI 3 4 epx grid (3 units)` | [S1][s1] |
| `winui.sys.spacing.sm` | `WINUI_SYS_SPACING_SM` | `WinUI 3 4 epx grid (2 units)` | [S1][s1] |
| `winui.sys.spacing.xl` | `WINUI_SYS_SPACING_XL` | `WinUI 3 4 epx grid (5 units)` | [S1][s1] |
| `winui.sys.spacing.xs` | `WINUI_SYS_SPACING_XS` | `WinUI 3 4 epx grid (1 unit)` | [S1][s1] |
| `winui.sys.spacing.xxl` | `WINUI_SYS_SPACING_XXL` | `WinUI 3 4 epx grid (6 units)` | [S1][s1] |
| `winui.sys.spacing.xxxl` | `WINUI_SYS_SPACING_XXXL` | `WinUI 3 4 epx grid (8 units)` | [S1][s1] |
| `winui.sys.type.body` | `WINUI_SYS_TYPE_BODY` | `BodyTextBlockStyle` | [S7][s7] |
| `winui.sys.type.body-large` | `WINUI_SYS_TYPE_BODY_LARGE` | `BodyLargeTextBlockStyle` | [S7][s7] |
| `winui.sys.type.body-large-strong` | `WINUI_SYS_TYPE_BODY_LARGE_STRONG` | `BodyLargeStrongTextBlockStyle` | [S7][s7] |
| `winui.sys.type.body-strong` | `WINUI_SYS_TYPE_BODY_STRONG` | `BodyStrongTextBlockStyle` | [S7][s7] |
| `winui.sys.type.caption` | `WINUI_SYS_TYPE_CAPTION` | `CaptionTextBlockStyle` | [S7][s7] |
| `winui.sys.type.display` | `WINUI_SYS_TYPE_DISPLAY` | `DisplayTextBlockStyle` | [S7][s7] |
| `winui.sys.type.subtitle` | `WINUI_SYS_TYPE_SUBTITLE` | `SubtitleTextBlockStyle` | [S7][s7] |
| `winui.sys.type.title` | `WINUI_SYS_TYPE_TITLE` | `TitleTextBlockStyle` | [S7][s7] |
| `winui.sys.type.title-large` | `WINUI_SYS_TYPE_TITLE_LARGE` | `TitleLargeTextBlockStyle` | [S7][s7] |

[s1]: theme.zh.md
[s2]: https://github.com/microsoft/microsoft-ui-xaml/blob/main/controls/dev/CommonStyles/Common_themeresources_any.xaml
[s3]: https://github.com/microsoft/microsoft-ui-xaml/blob/main/controls/dev/dll/DensityStyles/Compact.xaml
[s4]: https://learn.microsoft.com/en-us/windows/apps/design/layout/screen-sizes-and-breakpoints-for-responsive-design
[s5]: https://learn.microsoft.com/en-us/windows/apps/design/motion/timing-and-easing
[s6]: https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/layering
[s7]: https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/typography
[s8]: https://learn.microsoft.com/en-us/windows/apps/design/style/rounded-corner
<!-- END GENERATED TOKENS -->
