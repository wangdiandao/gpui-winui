# 开发规范

[English](development.md) | 中文

本文档定义 GPUI WinUI 的工作区结构、编码约定、双语文档维护规则、分层测试体系以及上游协作规范。

<a id="contribution-workflow-and-branch-naming"></a>

## 贡献流程与分支命名

- 遵循[贡献指南](../CONTRIBUTING.zh.md)的设计合规要求、PR 评审规范与上游边界划分。
- 从最新的 `main` 创建分支，使用小写英文与连字符 `<类型>/<简短主题>` 命名（例如 `docs/winui-theme-tokens`、`feat/navigation-view` 或 `fix/flyout-focus-restore`），并在 PR 说明中关联对应 Issue。
- 按改动目的选择 `feat/`、`fix/`、`docs/`、`test/`、`refactor/`、`ci/` 或 `chore/` 前缀。
- 多会话或多 Agent 并行工作时，每个任务独占独立分支与独立 worktree（置于仓库和 `target/` 目录之外），保持主检出干净。

<a id="workspace-and-component-organization"></a>

## Workspace 与组件组织

- 生产库 crate 位于 `crates/`（`theme`、`foundation`、`components`、`extras`、`icons` 与 `winui` 门面），按 WinUI 3 功能域与 Cargo 特性分组组织。见[架构与依赖](architecture.zh.md)与[组件规格](component.zh.md)。
- 交互式展示应用位于 `apps/gallery/`，对标 WinUI 3 Gallery，通过独立 Story 仅调用公开的 `gpui-winui` 门面。
- 单一数值源 Token 数据位于 `tokens/winui.json`，独立于 GPUI 的工程检查与 Token 离线生成工具位于 `xtask/`。

<a id="coding-conventions"></a>

## 编码规范

- 从[文档索引](index.zh.md)定位当前设计规格；定义或修改 WinUI 3 视觉呈现时遵守[设计规范要求](../CONTRIBUTING.zh.md#设计规范)。
- **文档先行：** 变更涉及设计或公开契约时，先完成或随实现在同一 PR 中更新相关文档。
- **双语文档同步：** 英文（`foo.md`）与中文（`foo.zh.md`）页面成对维护。在 `#` 标题下方紧跟语言互链，页面内链接使用当前页面语言指向对应语言文档，并在章节标题前放置对方语言锚点 `<a id="..."></a>` 以保证跨语言锚点稳定。
- **分层纪律：** 保持 `gpui-winui-theme` 为零 GPUI 依赖的纯 Rust；将 GPUI/`gpui-base` 与平台适配集中在 `gpui-winui-foundation`；保持应用层或 `gpui-base` 拥有业务状态与输入状态。
- **模块组织：** 按职责拆分模块（公开 API、状态迁移、几何与布局计算、Fluent 样式与高程解析、呈现与测试），保持窄内部可见性（`pub(super)` / `pub(crate)`）与同级无环依赖；大型测试集置于独立 `#[cfg(test)]` 子模块中，不手改生成的 Token 数据表。
- **惯用 Rust 与 WinUI 命名：** 控件类型名称与 WinUI 3 官方命名保持一致（`NavigationView`、`ContentDialog`、`InfoBar`、`ToggleSwitch`、`AutoSuggestBox`、`NumberBox`、`SettingsCard`），构建器方法与枚举遵循惯用 Rust 风格。所有公开 API 须注明状态所有权、默认值、键盘遍历、回调次序、高对比度行为与跨平台差异。

<a id="testing-conventions"></a>

## 测试规范

根据验证目标选择成本最低的有效测试层：

| 层级 | 机制与位置 | 验证范围 |
| --- | --- | --- |
| 纯逻辑单元测试 | `crates/theme` 及纯逻辑模块中的普通 `#[test]` | Token 表、浅/深/高对比度解析、7 级强调色阶梯算法、WCAG 对比度不变量、断点与密度几何、无需 GPUI `App`/`Window` 的状态迁移。 |
| 门面 UI 集成测试 | `crates/winui/tests/integration/` 下的单二进制 `#[gpui::test]` | `gpui-winui` 公开门面契约、`gpui_winui::test` 辅助语义、受控回调、`ThemeScope` 与 `WinUiStrings` 隔离以及仅使用公开导出的端到端流程。 |
| Gallery 无头 UI 测试 | `apps/gallery/src/` 下的 `#[gpui::test]` | WinUI 3 组件呈现、方向性高程描边与双层焦点框几何、Fluent 动效与减弱动效落位，以及 Gallery Story 交互流程。 |
| 离屏像素渲染测试 | 按需运行的 `apps/gallery/tests/rendering.rs`（`harness = false`） | 真实 GPU 光栅化断言（Windows DirectX + WARP 回退、macOS Metal、Linux WGPU/lavapipe），验证内嵌 Fluent UI System Icons SVG、方向性高程描边、双层焦点框、浅/深/高对比度表面、文本可读性与 RTL 镜像。 |
| 原生桌面与界面验证 | `agent-desktop` 与本地运行 `cargo gallery` | 无头 GPUI 之外的真实平台边界：Windows 11 Mica/Mica Alt 背景与贴靠布局、系统输入法候选窗（如微软拼音）、系统剪贴板、UI Automation / 讲述人，以及与 WinUI 3 Gallery 的实时视觉对照。 |

测试编写原则：

- **高信噪比场景：** 将相关变体与状态断言组织进聚焦的场景测试，避免为琐碎 setter 拆碎测试；不需要 GPUI 上下文时一律使用普通 `#[test]`。
- **聚合集成测试二进制：** 每个 crate 的集成测试聚合在单一 `tests/integration/main.rs` 中，避免重复链接 GPUI 与全量组件。
- **如实观测原生语义：** 将 `.test_support()` 置于 `.track_focus(&handle)` 之前，使 `focused()` 观测真实焦点句柄；不添加仅测试用的状态属性，通过真实交互同时断言无障碍快照与应用状态。
- **必测覆盖矩阵：** 覆盖指针与键盘路径、漫游焦点与回焦、禁用与校验态、指针捕获丢失/`Escape` 取消、`Standard` 与 `Compact` 密度、浅/深/高对比度模式、RTL 以及减弱动效。

<a id="upstream-contributions"></a>

## 上游贡献

- 在锁定版本上用最小复现确认 `gpui-base` 或 GPUI 缺陷，检索上游已有 Issue 与 PR，并遵守上游贡献与许可规范。
- 上游补丁仅聚焦单一共享缺陷；本地如引入临时适配，须在跟踪 Issue 中记录移除条件。
- 更新[设计依据](design-sources.zh.md#gpui-与-base)中锁定的 GPUI/`gpui-base` 版本前，核对精确版本号、提交哈希与包身份。

<a id="development-environment-and-local-checks"></a>

## 开发环境与本地检查

- 以 **Windows 11 x64（MSVC + Windows SDK）** 为主要开发环境，并在 **macOS ARM64（Xcode CLT）** 与 **Ubuntu 24.04 x64** 上执行跨平台验证。
- 跨 worktree 通过 `CARGO_TARGET_DIR` 复用主检出的 `target/debug` 构建缓存；任务结束时及时清理临时脚本、日志、截图与隔离构建目录。
- 提交前检查空白与格式整洁（`git diff --check`）、双语 Markdown 链接与锚点一致；引入 Rust crate 与 `xtask` 后，执行 `cargo xtask check`、`cargo fmt --all --check`、`cargo clippy --locked --workspace --all-targets --all-features -- -D warnings`、`cargo doc --locked --workspace --no-deps --all-features`（`RUSTDOCFLAGS=-D warnings`）及对应测试套件。
