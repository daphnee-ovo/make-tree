# 项目结构

## 目录树

```
make-tree
├── src
│   ├── main.rs      # CLI 入口，clap 派发
│   ├── lang.rs      # Language 枚举，扩展名检测
│   ├── error.rs     # 统一错误类型
│   ├── parse.rs     # tree-sitter 解析封装
│   ├── extract.rs   # 定义提取（query + Def）
│   ├── tree.rs      # 树构建（Node + parent 分组）
│   ├── render.rs    # ASCII / Markdown 渲染
│   └── block.rs     # FrameworkTree 块解析/生成
├── tests
│   ├── fixtures/    # 测试用代码文件
│   │   ├── sample.py
│   │   ├── sample.rs
│   │   ├── sample.c
│   │   └── sample.h
│   └── integration_test.rs
├── docs
│   ├── structure.md
│   ├── decisions.md
│   └── usage.md
└── Cargo.toml
```

## 模块职责

| 模块 | 职责 |
|------|------|
| `main` | CLI 参数解析（clap），管道调度 |
| `lang` | 文件扩展名→语言映射，注释风格 |
| `error` | 统一错误类型 `MtreeError` |
| `parse` | tree-sitter 解析器初始化与容错解析 |
| `extract` | 按语言 query 提取 Def 列表 |
| `tree` | 从 Def 列表构建父子 Node 树 |
| `render` | Node 树渲染为 ASCII / Markdown |
| `block` | FrameworkTree 注释块查找、解析、生成、替换 |
