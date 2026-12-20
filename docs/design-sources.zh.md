# 设计来源

[English](design-sources.md) | 中文

GPUI WinUI 只有一个设计来源和两个实现参考。控件的外观与行为不依据其他任何资料决定。

<a id="design-source"></a>

## 设计来源

[Microsoft Learn 上的 WinUI 3](https://learn.microsoft.com/en-us/windows/apps/winui/winui3/)及其链接的 Windows 应用设计页面，定义控件名称、结构、变体与交互语义。

<a id="implementation-references"></a>

## 实现参考

| 参考 | 锁定版本 | 用途 |
| --- | --- | --- |
| [microsoft/microsoft-ui-xaml](https://github.com/microsoft/microsoft-ui-xaml) | `winui3/release/2.5.4-experimental`（`7b12709347527238494ca28cb9fed326d513e779`） | 主题资源、默认样式、控件模板、视觉状态与控件行为。 |
| [microsoft/WinUI-Gallery](https://github.com/microsoft/WinUI-Gallery) | `v3.0.4`（`71b5f04d3f7e3d02f91dc0d86d4d92d6d31c719b`） | Gallery 页面、示例内容、目录数据与素材。 |

该 microsoft-ui-xaml 版本正是 WinUI 3 Gallery 3.0.4 所附带的 WinUI 构建，因此 Microsoft Store 发布的 WinUI 3 Gallery 3.0.4 所渲染的资源与我们导入的完全一致。该应用是[对照检查](development.zh.md#gallery-对照)的视觉基准。

导入器与控件移植所用的文件由 `cargo xtask vendor-xaml <checkout>` 存放到 [`third_party/microsoft-ui-xaml`](../third_party/microsoft-ui-xaml/README.md)：

- `dxaml/xcp/dxaml/themes/generic.xaml`：内置控件的资源与默认样式。
- WinUI 构建合并进控件库以及承载 `TableView` 的 Tabular 库的每个 XAML 页面：主题资源、默认样式与模板，以及紧凑密度覆盖。
- 定义这些页面及其合并顺序的项目文件（`controls/ProjectImports.targets`、`controls/Tabular.ProjectImports.targets`、各 `.vcxitems` 项目与控件库项目）。

`*_perf2026.xaml` 变体不随仓库存放：它们只是把故事板换成 Setter，数值相同。

<a id="rules"></a>

## 采用规则

1. 设计数值从不手写。若某个值不在随仓库存放的 XAML 中，则与 WinUI 一样在运行时从系统读取（强调色、高对比度颜色、字体）。
2. 控件的部件、布局与视觉状态遵循其上游模板；键盘、焦点与选择行为遵循其上游实现。
3. GPUI 无法表达模板中的某项内容时，移植代码以注释记录适配方式，并注明上游文件与元素。
4. 更新锁定版本须单独提交拉取请求：重新存放文件、重新生成资源并重新运行对照检查。

<a id="gpui-and-base"></a>

## GPUI 与 Base

| Cargo 包 | 版本 |
| --- | --- |
| `gpui-pre`（以 `gpui` 导入） | `=0.3.16` |
| `gpui-pre-platform`（以 `gpui_platform` 导入） | `=0.3.16` |
| `gpui-base` | `=0.13.0` |

`gpui-base` 提供 WinUI 控件所依赖的无样式行为：支持输入法的文本输入、焦点遍历、滚动、虚拟列表与浮层根。
