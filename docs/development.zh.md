# 开发

[English](development.md) | 中文

<a id="workflow"></a>

## 工作流程

- 每项变更都从 Issue 开始，在独立分支上进行。分支基于最新的 `origin/main` 创建，命名为 `<类型>/<简短主题>`（`feat/`、`fix/`、`docs/`、`test/`、`refactor/`、`ci/` 或 `chore/`）。一个分支、一个拉取请求只处理一个 Issue。
- 并行工作时每个任务使用独立 worktree，放在仓库和 `target/` 之外。将 `CARGO_TARGET_DIR` 指向主检出的 `target` 以共享构建缓存。
- 文档先于或与其描述的代码一同更新，放在同一个拉取请求中。英文（`foo.md`）与中文（`foo.zh.md`）页面保持同步。

<a id="repository-layout"></a>

## 仓库结构

| 路径 | 内容 |
| --- | --- |
| `crates/` | 库 crate，见[架构](architecture.zh.md)。 |
| `apps/gallery/` | WinUI 3 Gallery 移植。 |
| `assets/icon/` | [项目图标](#项目图标)。 |
| `website/` | Astro 文档官网，见[官网](#官网)。 |
| `third_party/` | 随仓库存放的上游文件及其许可证，禁止手工修改。 |
| `xtask/` | 工程任务。 |

<a id="project-icon"></a>

## 项目图标

图标由窗口层、其上的亚克力层和一个 WinUI `Slider` 组成，遵循 [Windows 应用图标指南](https://learn.microsoft.com/en-us/windows/apps/design/iconography/app-icon-design)：48 × 48 网格、正视的平面图层、层间柔和阴影，且不含文字。主要颜色取自 Windows 默认强调色色阶（`#99EBFF` 至 `#003E92`）。图标为本项目自行绘制，不使用 Microsoft 徽标。

| `assets/icon/` 中的文件 | 用途 |
| --- | --- |
| `gpui-winui.svg` | 24 px 以上的图标。 |
| `gpui-winui-small.svg` | 基于 16 × 16 网格的简化图形，用于 24 px 及以下。 |
| `gpui-winui.ico` | Windows 可执行文件、任务栏与窗口图标：16、20、24 px 取自简化图形，32、40、48、64、96、128、256 px 取自常规图形。 |

修改 SVG 后，按相同尺寸重新导出 ICO。`apps/gallery/build.rs` 将其嵌入为资源 1，GPUI 会将该资源加载为窗口图标。

<a id="porting-a-control"></a>

## 移植控件

控件位于 `crates/controls/src/<feature>/`，每个控件一个文件，并遵循[移植约定](component.zh.md#移植约定)。`basic_input/button.rs` 是参考移植。

1. **阅读上游模板。**在随仓库存放的 XAML（`*_themeresources.xaml` 或控件自身的 `.xaml`）中找到控件的默认样式，并在 microsoft-ui-xaml 中找到其行为实现。记下模板部件、视觉状态组以及每个状态设置的资源。
2. **解析样式。**`theme.control_style("<TargetType>", explicit)` 返回默认样式，并在其上叠加可选的显式样式。通过 `common::style::StyleExt`（`thickness`、`corner_radius`、`brush`、`number`、`background_sizing`）读取 Setter。
3. **将视觉状态映射到资源键。**把每个状态使用的键写成常量（例如 `CommonStates` 使用 `common::style::StateKeys`），从模板的故事板与 Setter 中照抄。模板中的时长与关键样条照抄，并以注释注明模板元素。
4. **基于 `gpui-base` 构建行为。**激活、焦点、文本输入、弹出层与滚动使用其原语。用 `common::pointer` 跟踪悬停与按下，焦点视觉只在键盘焦点时显示，并遵循 `cx.reduce_motion()`。
5. **用 `gpui-winui-core` 绘制。**`common::presenter::Presenter` 绘制 `ContentPresenter`/`Border`，`common::presenter::chrome_layer` 在任意元素后绘制 `Border`；`common::button_base::ButtonChrome` 解析按钮家族共用的 `ButtonBase` 呈现器；其余由 `paint`、`text`、`focus` 与 `visual_state`（含用于 `SplineDoubleKeyFrame` 动画的 `transition_value`）覆盖。
6. **测试。**在 `crates/controls/tests/` 中为键盘、指针、焦点、状态与无障碍添加无头测试，并添加由资源推导的几何检查。
7. **移植该控件的 Gallery 页面**并运行[对照检查](#gallery-对照)。

<a id="local-checks"></a>

## 本地检查

每次提交前运行：

```sh
git diff --check origin/main...
cargo xtask check
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-features
```

`cargo xtask check` 校验文档链接与双语配对，并验证生成的主题和图标目录与随仓库存放的来源一致。

<a id="testing"></a>

## 测试

| 层级 | 用途 |
| --- | --- |
| 单元测试（`#[test]`） | 资源导入、解析及其他纯逻辑。 |
| 无头 UI 测试（`#[gpui::test]`） | 控件的键盘、指针、焦点与状态行为，以及按生成资源校验部件几何（高度、内边距、圆角）。 |
| Gallery 对照 | 与 WinUI 3 Gallery 的视觉对比，见下文。 |

<a id="gallery-parity"></a>

## Gallery 对照

从 Microsoft Store 安装的 WinUI 3 Gallery 3.0.4 是视觉基准。`cargo xtask parity <item-id>`（Windows，需安装 `agent-desktop`）以相同窗口尺寸与主题在两个 Gallery 中打开同一页面，用 `agent-desktop` 截取两个窗口，并将并排对比图与差异图写入临时目录。结果写在拉取请求中，图片不提交。

`cargo xtask parity <item-id>... --theme light|dark` 以同一主题对照多个页面：向本仓库的 Gallery 传入 `--theme`，并在 WinUI 3 Gallery 的设置页选择相同的应用主题。WinUI 3 Gallery 会保留该设置，因此完成后运行 `cargo xtask parity --theme system` 恢复其默认值。图片写入 `%TEMP%\gpui-winui-parity\<item-id>-<theme>`。

结构、文案、布局与状态一致时页面即通过。仅由 GPUI 文本光栅化造成的差异可以接受，并在拉取请求中注明。

<a id="website"></a>

## 官网

官网由 `website/` 中的 Astro 站点生成，推送到 `main` 后部署到 GitHub Pages。它直接渲染 `docs/` 中的页面；控件页面来自 `website/component/catalog.mjs`，其代码示例取自 `apps/gallery/tests/website_samples.rs`，与测试一起编译。

```sh
cd website
npm ci
npm run dev
npm run build
```

`npm run build` 还会生成搜索索引并检查链接。控件外观变化后，在 Windows 上重新截取 Gallery 页面（需安装 `agent-desktop`）：

```sh
cargo build -p gpui-winui-gallery
npm run capture -- ../target/debug/gpui-winui-gallery.exe button slider
```

不指定名称时截取全部页面。
