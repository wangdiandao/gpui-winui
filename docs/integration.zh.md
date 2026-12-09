# 集成

[English](integration.md) | 中文

<a id="dependencies"></a>

## 依赖

应用依赖 `gpui-winui` 以及[设计来源](design-sources.zh.md#gpui-与-base)中列出的精确 GPUI 包版本，使 Cargo 只解析出一份 GPUI。

默认的 `full` 特性启用全部控件分组。只需部分控件的应用可关闭默认特性，并启用所用的[功能分组](component.zh.md#功能分组)。

<a id="theme"></a>

## 主题

`gpui_winui::theme` 重导出 `gpui-winui-theme`。`Theme` 为一个变体解析资源，见[主题](theme/theme.zh.md)。

<a id="application-setup"></a>

## 应用初始化

窗口初始化（`gpui_winui::init` 与窗口根）随核心渲染里程碑提供，届时本页将与该变更一同补充说明。
