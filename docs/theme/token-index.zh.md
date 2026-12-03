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
| 动效时长 | `ControlFastAnimationDuration` | `MotionDuration::Fast` | `83 ms`（`Faster`）、`167 ms`（`Fast`）、`250 ms`（`Normal`）。 |
| 紧凑密度 | `ControlContentThemeFontSize` / `TextControlThemeMinHeight`（`Compact.xaml`） | `DensityMetrics::{STANDARD, COMPACT}` | 由 `WinUiTheme::density` 或 `ThemeScope::density` 选择。 |

<a id="generation-and-validation-rules"></a>

## 生成与校验规则

引入 `tokens/winui.json` 与 `xtask` Token 生成器时，须强制校验以下规则：

1. **来源可追溯：** 每个 Token 条目均记录对应的上游 XAML 资源键（如 `Common_themeresources_any.xaml` 或 `Compact.xaml`），或显式标明为经文档确认的 GPUI 桌面适配约定。
2. **结构完整性：** 拒绝重复 Token 名、Rust 标识符冲突、非法单位或越界数值（如负圆角、非有限浮点数、超出 `0..=255` 的通道值）、逆向跨层引用（`Reference` → `ThemeResource` 或 `ThemeResource` → `Control`）、缺失目标与循环别名。
3. **三模式全覆盖：** 每个 `ThemeResource` 色彩 Token 必须同时具备 `light`、`dark` 与 `high_contrast` 定义（字面量或语义角色引用）。
4. **确定性入库输出：** `xtask` 将生成的 Rust 常量表写入 `gpui-winui-theme`，并同步更新 `docs/theme/token-index.md` 与 `docs/theme/token-index.zh.md` 中的生成表格，日常 Cargo 构建直接编译仓库内产物而无需在编译期触发代码生成。
