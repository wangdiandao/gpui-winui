# 架构

[English](architecture.md) | 中文

<a id="crates"></a>

## Crate 划分

箭头由 crate 指向其依赖。

| Crate | 依赖 | 职责 |
| --- | --- | --- |
| `gpui-winui-theme` | 无（纯 Rust） | 生成的 WinUI 资源字典、主题变体、资源解析、强调色阶梯与系统颜色输入。 |
| `gpui-winui-icons` | 无（纯 Rust） | Segoe Fluent Icons 码位，以及字体不可用时使用的内置 Fluent System Icons SVG。 |
| `gpui-winui-core` | → `theme`、`icons`、`gpui`、`gpui-base` | 窗口根与背景材质、默认文本样式、渲染原语、视觉状态机、焦点视觉与弹出层定位。 |
| `gpui-winui-controls` | → `core`、`theme`、`icons` | 全部控件，按 Gallery 分组划分为 Cargo 特性。 |
| `gpui-winui` | → 以上全部 | 应用依赖的门面。 |
| `gpui-winui-gallery` | → `gpui-winui` | WinUI 3 Gallery 移植。 |
| `xtask` | 无 | 资源导入、文档检查与 Gallery 对照工具。 |

控件集中在一个 crate 中，使组合控件（例如由弹出层、列表与文本框组成的 `ComboBox`）共享私有辅助代码，而不是复制它们。

<a id="state-ownership"></a>

## 状态归属

- **应用**持有值、选中项与标识。控件是受控的：通过回调报告请求的变更，并渲染传入的状态。
- **`gpui-base`** 持有文本编辑与输入法、焦点句柄与遍历、滚动状态与虚拟列表状态。
- **GPUI WinUI** 持有呈现：已解析的主题资源、视觉状态及其过渡、材质与控件组合。

<a id="rendering-model"></a>

## 渲染模型

- **主题解析。**当前 `Theme` 为其变体一次性解析所有资源键并缓存结果。控件只通过生成的键读取资源。
- **视觉状态。**每个控件声明其上游模板的视觉状态组（例如 `CommonStates`：`Normal`、`PointerOver`、`Pressed`、`Disabled`）。当前状态按模板 Setter 的方式选用资源键。
- **描边与高程。**描边用 GPUI 四边形绘制，使 1 px 线条在任意缩放比例下保持清晰。高程描边复现上游渐变画刷。
- **材质。**平台支持时 Mica 与 Mica Alt 使用原生窗口背景，否则使用纯色回退色。应用内 Acrylic 在模糊实现就绪前使用其回退色。
- **文本。**窗口根依据 `ContentControlThemeFontFamily`、`ControlContentThemeFontSize` 与 `TextFillColorPrimary` 设置默认文本样式。
