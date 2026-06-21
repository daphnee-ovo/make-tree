# make-tree (CLI: mtree)

为代码文件生成结构树，解析 Python/Rust/C 源码，嵌入 FrameworkTree 注释块。

## 开发

- 构建：`cargo build`
- 测试：`cargo test`
- 运行：`cargo run -- <args>`

## 技术栈

Rust + tree-sitter + clap

## 项目结构

- `src/main.rs` — CLI 入口
- `src/lang.rs` — 语言检测
- `src/parse.rs` — tree-sitter 解析
- `src/extract.rs` — 定义提取
- `src/tree.rs` — 树构建
- `src/render.rs` — ASCII/Markdown 渲染
- `src/block.rs` — FrameworkTree 块
- `src/error.rs` — 错误类型
- `tests/fixtures/` — 测试用源码
- `tests/integration_test.rs` — 集成测试
- `.dev-doc/` — dev-flow 文档
