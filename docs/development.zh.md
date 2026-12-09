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
| `third_party/` | 随仓库存放的上游文件及其许可证，禁止手工修改。 |
| `xtask/` | 工程任务。 |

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

`cargo xtask check` 校验文档链接与双语配对，并验证生成的主题与随仓库存放的 XAML 一致。

<a id="testing"></a>

## 测试

| 层级 | 用途 |
| --- | --- |
| 单元测试（`#[test]`） | 资源导入、解析及其他纯逻辑。 |
| 无头 UI 测试（`#[gpui::test]`） | 控件的键盘、指针、焦点与状态行为，以及按生成资源校验部件几何（高度、内边距、圆角）。 |
| Gallery 对照 | 与 WinUI 3 Gallery 的视觉对比，见下文。 |

<a id="gallery-parity"></a>

## Gallery 对照

从 Microsoft Store 安装的 WinUI 3 Gallery 3.0.4 是视觉基准。`cargo xtask parity <item-id>`（随 Gallery 外壳一同加入）以相同窗口尺寸与主题在两个 Gallery 中打开同一页面，用 `agent-desktop` 截取两个窗口，并将并排对比图与差异图写入临时目录。结果写在拉取请求中，图片不提交。

结构、文案、布局与状态一致时页面即通过。仅由 GPUI 文本光栅化造成的差异可以接受，并在拉取请求中注明。
