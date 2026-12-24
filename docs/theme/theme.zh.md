# 主题

[English](theme.md) | 中文

主题是用 Rust 复现的 WinUI 资源系统。它本身不包含任何设计数值：每个值都从随仓库存放的 microsoft-ui-xaml XAML 导入，或在 WinUI 同样如此处理的地方于运行时从系统读取。

<a id="resource-import"></a>

## 资源导入

`cargo xtask xaml-import` 读取随仓库存放的 XAML（见[设计来源](../design-sources.zh.md#实现参考)），并写入 `crates/theme/src/generated/`。

- **字典。**每个文件提供其主题字典（`Default`、`Light`、`HighContrast`）及与主题无关的资源。与 WinUI 一致，`Default` 即深色主题。
- **合并顺序。**导入器复现 WinUI 的构建过程。它读取 `controls/ProjectImports.targets`、`controls/Tabular.ProjectImports.targets` 及其导入的每个 `.vcxitems` 项目，得到每个页面的类型、`Priority` 与视觉样式，再按优先级从低到高合并四层：框架的 `generic.xaml`、默认样式、主题资源以及紧凑密度覆盖。同一层内页面先按优先级、再按导入顺序排列；与上游合并工具一致，同一个键的后续定义会替换先前的定义。由于应用在 `XamlControlsResources` 之后合并 `TabularControlsResources`，Tabular 库的页面在各层中排在控件库页面之后。
- **资源类型。**`Color`、`SolidColorBrush`（颜色与不透明度）、`LinearGradientBrush`（色标、起止点与变换）、`AcrylicBrush`（色调、色调不透明度、明度与回退色）、`StaticResource` 别名、`Thickness`、`CornerRadius`、`x:Double`、`x:Int32`、`x:Boolean`、`x:String`、`FontWeight`、`FontFamily` 以及系统背景对象（`DesktopAcrylicBackdrop`）。其他类型会被跳过并计入导入报告。
- **样式。**带键与隐式 `Style` 元素连同其 `BasedOn` 链作为 Setter 列表导入，使控件从 WinUI 所用的同一组 Setter 读取 `Padding`、`CornerRadius` 等值。模板不导入，而是手工移植（见[控件](../component.zh.md)）。
- **密度。**`Compact.xaml` 作为覆盖字典导入，在紧凑密度下替换其定义的键。
- **高对比度颜色。**`HighContrast` 字典中部分原始颜色（例如 `TextFillColorPrimary`）是刻意设置的占位值；模板使用对应的 `*Brush` 键，它们映射到系统颜色。凡模板使用画刷之处，控件都解析画刷，而不是原始颜色。
- **出处。**生成的模块记录锁定的上游版本及每个输入文件的 SHA-256。`cargo xtask check` 会重新生成模块，若与已提交的输出不同则失败。

<a id="resolution"></a>

## 解析

`Theme` 针对一个变体（`Light`、`Dark` 或 `HighContrast`）和一种密度创建。解析键时，沿该变体字典中的 `StaticResource` 与 `ThemeResource` 引用一路查找，直到得到值。

WinUI 从系统获取的键由 `SystemInputs` 解析：

- **强调色：**`SystemAccentColor` 及其 `Light1`–`Light3`、`Dark1`–`Dark3` 色阶。在 Windows 上从系统读取；其他平台使用 Windows 默认色阶。应用可用 `set_accent_colors` 换成自己的品牌色，等同于在 `App.xaml` 中重新定义这些资源；传入 `None` 则恢复跟随系统。
- **高对比度颜色：**`SystemColor*Color` 键。在 Windows 上从当前对比度主题读取。
- **字体：**与 Windows 11 一致，`XamlAutoFontFamily` 解析为 Segoe UI Variable 及系统回退字体。

解析结果按主题缓存，渲染时的查找只是一次表索引。

<a id="theme-changes"></a>

## 主题切换

除非应用指定变体，应用主题跟随系统的浅色或深色设置。在 Windows 中开启对比度主题会切换到 `HighContrast`。变体、密度或系统输入发生变化时，会构建新的解析表并刷新所有窗口。
