# mtree

为代码文件生成结构树，支持嵌入 `FrameworkTree` 注释块。解析 Python / Rust / C 源码中的定义（函数、类、结构体等），生成 ASCII 结构树，支持备注。

## 安装

```bash
cargo install --path .
```

## 快速开始

```bash
# 输出单个文件的代码结构树
mtree src/main.py

# 生成带备注的树
mtree src/main.py --note "main:程序入口" --note "parse:配置解析"

# 将树写入源文件头部
mtree src/main.py --write -n "main:entry point"

# 输出 Markdown 格式
mtree src/main.py --format markdown

# 输出到指定文件
mtree src/main.py -o docs/tree.md
```

## 用法

```
mtree <FILE> [OPTIONS]

Arguments:
  <FILE>  目标源代码文件

Options:
  -n, --note <ITEM:NOTE>    添加备注（格式: "name:note text"，可多次指定）
  -w, --write               将新树写回源文件
  -f, --format <FORMAT>     输出格式 [default: ascii] [possible values: ascii, markdown]
  -o, --output <FILE>       输出到指定文件
  --no-notes                生成时不带任何备注
  -h, --help                显示帮助
  -V, --version             显示版本
```

## 支持语言

| 语言 | 扩展名 |
|------|--------|
| Python | `.py` |
| Rust | `.rs` |
| C | `.c`, `.h` |

## FrameworkTree 块

运行 `--write` 时，`mtree` 会在源文件中自动插入或更新 `FrameworkTree` 注释块：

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
```

## 退出码

| 码 | 含义 |
|----|------|
| 0 | 成功 |
| 1 | 错误（文件不存在、不支持的语言、解析失败等） |

## 文档

- [项目结构](docs/structure.md)
- [设计决策](docs/decisions.md)
- [使用指南](docs/usage.md)
