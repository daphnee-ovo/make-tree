# 头脑风暴记录 — mtree

**日期**：2026-06-21

## 背景与目的

`mtree` 为一个代码结构树生成器 CLI，核心目的是为代码文件嵌入结构树。解析 Python / Rust / C 源代码，提取函数、类、结构体等定义，生成经典 ASCII tree，并支持备注。输出可嵌入源文件的 `FrameworkTree` 块中。

## 关键决策
| 决策点 | 选择 | 理由 |
|--------|------|------|
| CLI 名称 | `mtree` | 简洁，"make-tree" → "mtree" |
| 代码解析 | tree-sitter | 语法级准确度，三语言有现成 grammar，易扩展 |
| 语言支持 | Python, Rust, C | 用户需求初期三种 |
| 输出格式 | ASCII tree（默认）+ Markdown | 经典可读，Markdown 用于文档 |
| 备注存储 | 嵌入 `FrameworkTree` 块 | 无需外部配置文件，数据与代码同文件 |
| 标记块 | `FrameworkTree` | 统一标识，按语言自动选择注释语法 |

## 设计方案

### 架构

```
CLI (clap) → 文件检测 (扩展名→语言) → tree-sitter 解析 → 节点提取 → 树构建 → 渲染 → 输出（stdout / 文件 / --write)
```

### 语言注释风格

| 语言 | 方式 1（注释块） | 方式 2（文档注释） |
|------|-----------------|-------------------|
| Python | `# FrameworkTree` | `"""FrameworkTree` |
| Rust | `// FrameworkTree` | `/// FrameworkTree` |
| C | `// FrameworkTree` | `/* FrameworkTree` |

### 块格式规则

- 标记后紧跟 tree body，块结束即 tree 结束，无显式结束标记
- 块前后必须有空行
- tree 第一行为文件名
- 备注用 `#` 追加在条目后

```python
# FrameworkTree
# handlers.py
# ├── class AuthHandler
# │   ├── login()              # 用户登录，返回 JWT token
# │   └── logout()             # 清除会话
# ├── class DataHandler
# │   ├── fetch()              # 从数据库拉取数据
# │   └── upsert()             # 插入或更新记录
# └── init_app()               # 注册所有路由

from flask import Blueprint, request, jsonify
...

### 提取节点

| 语言 | 提取 |
|------|------|
| Python | `class`, `def`（含 `async def`），嵌套方法挂 class。排除 dunder 方法（`__init__`、`__str__` 等） |
| Rust | `fn`, `struct`, `enum`, `trait`, `impl`, `mod` |
| C | 函数定义/声明、`struct`, `enum` |

### CLI

```
mtree <FILE> [OPTIONS]

Options:
  -n, --note <ITEM:NOTE>    添加备注（可多次指定）
  -w, --write               写入目标文件
  -f, --format <FORMAT>     ascii（默认）, markdown
  -o, --output <FILE>       输出到其他文件
  --no-notes                生成时不带备注
```

### 数据流

`--write` 流程：
1. 解析代码 → 当前结构
2. 已有 `FrameworkTree` → 提取旧备注
3. 按当前结构生成新 tree，匹配旧备注
4. 合并 `--note` 参数
5. 写入文件

### 错误处理

- 文件不存在：`error: 'xxx.py' not found`
- 不支持的语言：`warning: unsupported language '.js', skipping`
- 解析失败：`error: failed to parse 'xxx.py' — syntax error at line 42`
- `--note` key 无匹配：`warning: note key 'Foo.bar' matches nothing, ignored`
- 无 `FrameworkTree` + `--write`：自动插入新块

## 约束与边界

- 不解析函数内部实现细节
- 不处理跨文件引用
- 备注 key 匹配仅按函数名/类名（支持路径式 `Class.method`）

## 下一步

进入 `/spec` 编写技术规范
