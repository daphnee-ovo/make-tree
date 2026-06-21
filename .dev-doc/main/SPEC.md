# SPEC: mtree — Code Structure Tree Generator

## Goal

实现 `mtree` CLI 工具，解析 Python / Rust / C 源代码文件，提取顶层定义（函数、类、结构体等），生成 ASCII 结构树。支持嵌入源代码的 `FrameworkTree` 注释块，实现备注持久化。

## Out of scope

- 不解析函数内部实现细节（不进入函数体）
- 不处理跨文件引用或项目级依赖分析
- 不支持三语言之外的扩展（架构预留扩展点但不实现）
- 不生成非 ASCII/Markdown 格式（如 JSON、YAML、HTML）
- 不支持多文件批量操作（仅单文件模式）
- 不提供备注编辑的交互式 UI
- 不处理 C 宏定义中的结构体/函数声明

## Design

### 1. 运行时架构

```
CLI (clap 4.x)
  → detect_lang(file_path)          // 扩展名 → Language enum
  → parse_source(lang, source)      // tree-sitter → CST
  → extract_defs(lang, cst)         // query → Vec<Def>
  → build_tree(defs)                // Vec<Def> → Tree
  → render(tree, format, notes)     // Tree → String
  → output(output, format, target)  // stdout / --output / --write
```

**理由**：每步纯函数式、可独立测试。管道式数据流，无全局状态。

### 2. 模块边界

| 模块 | 职责 | 输入 | 输出 |
|------|------|------|------|
| `lang` | 语言检测、注释语法 | 文件路径 | `Language`, `CommentStyle` |
| `parse` | tree-sitter 解析，封装各语言 grammar | `&str`, `Language` | `tree_sitter::Tree` |
| `extract` | tree-sitter query，从 CST 提取定义节点 | `Tree`, `Language` | `Vec<Def>` |
| `tree` | 从平坦定义列表构建父子树 | `Vec<Def>` | `Tree<Def>` |
| `render` | 树渲染为 ASCII/Markdown 文本 | `Tree<Def>`, `Format`, `Notes` | `String` |
| `block` | FrameworkTree 注释块解析/生成 | `&str`, `Language` | `Block`, `HashMap<String, Note>` |
| `cli` | clap 参数定义和派发 | args | — |

**理由**：`parse` 和 `extract` 分离——语法解析可能失败（syntax error），但提取定义不一定需要完整 AST。`block` 独立出来因为注释块格式和备注持久化是核心功能，独立模块便于按语言扩展注释风格。

### 3. 核心数据结构

```rust
/// 定义节点——语法树中提取的"有意义单元"
struct Def {
    kind: DefKind,          // Function, Class, Struct, Enum, Trait, Impl, Mod
    name: String,
    line: usize,            // 定义行号（1-based）
    parent: Option<String>, // 父级名字（类名），用于嵌套方法
}

enum DefKind {
    Function,       // fn, def, async def
    Class,          // class (Python only)
    Struct,         // struct (Rust, C)
    Enum,           // enum (Rust, C)
    Trait,          // trait (Rust only)
    Impl,           // impl (Rust only)
    Mod,            // mod (Rust only)
}

/// 树节点——用于渲染
struct Node {
    def: Def,
    children: Vec<Node>,
}

/// 备注映射
type Notes = HashMap<String, String>; // key: "func_name" 或 "Class.method", value: note text

/// 注释块内容
struct Block {
    filename: String,   // 块第一行
    notes: Notes,       // 从注释行提取的备注
}
```

### 4. 语言检测

按文件扩展名映射：

| 扩展名 | 语言 |
|--------|------|
| `.py` | Python |
| `.rs` | Rust |
| `.c`, `.h` | C |

未识别扩展名 → warning + 退出码 1。

### 5. 定义提取 (tree-sitter query)

**Python** (`tree-sitter-python`):
- 匹配 `class_definition` → DefKind::Class
- 匹配 `function_definition` → 若父节点是 `class_definition` 的 `block` → parent = 类名, DefKind::Function
- 排除 dunder：`name` 匹配 `__.+__` 的 `function_definition` 忽略
- 顶层 `function_definition`（无 class 父节点）→ DefKind::Function, parent = None

**Rust** (`tree-sitter-rust`):
- `function_item` → DefKind::Function
- `struct_item` → DefKind::Struct
- `enum_item` → DefKind::Enum
- `trait_item` → DefKind::Trait
- `impl_item` → DefKind::Impl
- `mod_item` → DefKind::Mod

**C** (`tree-sitter-c`):
- `function_definition` / `declaration`（含函数声明符）→ DefKind::Function
- `struct_specifier` → DefKind::Struct
- `enum_specifier` → DefKind::Enum

### 6. 树构建

```
Vec<Def> → 按 parent 分组 → 构建 Node tree
```

算法：插入到一个 HashMap<String, Vec<Def>> 按 parent 分组，再递归构建。顶层定义 parent = None。

非类成员的父级检查：Rust `impl` 块内的 `fn` 应识别为 impl 方法，`mod` 内的定义为嵌套。但 MVP 阶段 Rust 的嵌套不做——Rust 全部视为顶层节点即可。**理由**：Rust 的嵌套场景（impl fn, mod 内定义）通常由开发者用 `pub` 标识，复杂嵌套导致树过于深层，MVP 先 flat 处理。

### 7. 渲染

**ASCII 格式**：
```
filename.py
├── class AuthHandler
│   ├── login()
│   └── logout()
├── class DataHandler
│   ├── fetch()
│   └── upsert()
└── init_app()
```

规则：
- 最后一项用 `└──`，其他用 `├──`
- 非末级连接线用 `│   `（4 字符宽）
- 条目格式：`<kind> <name>()`（函数带括号，类/结构体不带）
- 备注追加在条目后：`# note text`

**Markdown 格式**：
- 每行 2 空格缩进 + `-`
- 条目同 ASCII 格式
- 备注用 `<!-- note text -->` 追加

### 8. FrameworkTree 注释块格式

标记行后紧跟 tree body（全部是该语言的注释行），块前后各一个空行与代码分离。

**格式识别**（按行检测）：

```
标记行: /FrameworkTree\s*$/（前面加语言对应的注释前缀正则）
注释行: 后续行以注释前缀开头，直到非注释行 → 块结束
```

各语言检测正则：

| 语言 | 标记行正则 | 注释行前缀 |
|------|-----------|-----------|
| Python | `^#\s*FrameworkTree` | `# ` |
| Rust | `^//\s*FrameworkTree` | `// ` |
| C | `^//\s*FrameworkTree` | `// ` |
| C 块注释 | `^/\*\s*FrameworkTree` | ` * ` (中间行), ` */` (结束) |

MVP 只支持 Python `#`、Rust/C `//` 行注释形式。C 的 `/* */` 块注释留到后续迭代。

### 9. --write 流程

```
1. 读取源文件
2. 解析源代码 → 提取当前定义树
3. 检测是否已有 FrameworkTree 块
   ├── 有 → 从旧块提取备注 (block::extract_notes)
   └── 无 → Notes = HashMap::new()
4. 合并 --note CLI 参数（覆盖同名 key）
5. 渲染新树文本（含备注）
6. 生成新 FrameworkTree 块
7. 替换（有旧块）或插入（无旧块）
8. 写入文件
```

**备注 key 匹配规则**：
- 函数名直接匹配：`login` 匹配 `login()`
- 路径式匹配：`AuthHandler.login` 匹配 `class AuthHandler` 下的 `login()`
- 无匹配 → warning，不追加到输出

### 10. CLI 设计

```
mtree <FILE> [OPTIONS]

Arguments:
  <FILE>  目标源代码文件

Options:
  -n, --note <ITEM:NOTE>    添加备注（格式: "func_name:note text"，可多次指定）
  -w, --write               将新树写回源文件
  -f, --format <FORMAT>     输出格式 [default: ascii] [possible values: ascii, markdown]
  -o, --output <FILE>       输出到指定文件（不修改源文件）
  --no-notes                生成时不带任何备注
  -h, --help                显示帮助
  -V, --version             显示版本
```

`--output` 和 `--write` 互斥。同时指定时报错退出。

### 11. 错误处理

| 场景 | 行为 | 退出码 |
|------|------|--------|
| 文件不存在 | `error: 'xxx.py' not found` → stderr | 1 |
| 不支持的语言 | `error: unsupported language '.js'` → stderr | 1 |
| 解析失败 | `error: failed to parse 'xxx.py': <tree-sitter error>` → stderr | 1 |
| --note key 无匹配 | `warning: note 'Foo.bar' matches nothing, ignored` → stderr, 继续 | 0 |
| --output 和 --write 同时 | `error: --output and --write are mutually exclusive` → stderr | 1 |

### 12. 依赖

```toml
[dependencies]
clap = { version = "4", features = ["derive"] }
tree-sitter = "0.26"
tree-sitter-python = "0.25"
tree-sitter-rust = "0.24"
tree-sitter-c = "0.24"
```

**稳定性评估**：
- `clap` 4.x：Rust CLI 生态事实标准，稳定。
- `tree-sitter` 0.26+：稳定 API，tree-sitter 语法在编译期内嵌，无运行时依赖。
- 三个 grammar crate：都在 0.20+ 版本，覆盖目标语言成熟语法，风险低。

### 13. 项目结构

```
src/
├── main.rs          // CLI 入口，clap 派发
├── lang.rs          // Language enum, 扩展名检测, CommentStyle
├── parse.rs         // tree-sitter 初始化 + 解析
├── extract.rs       // query 定义，Def 提取
├── tree.rs          // Node, 树构建
├── render.rs        // ASCII 和 Markdown 渲染
├── block.rs         // FrameworkTree 块解析/生成
└── error.rs         // 统一错误类型
```

## Smoke Test

- `mtree sample.py` → 输出 ASCII tree，不修改文件
- `mtree sample.rs --format markdown -o tree.md` → Markdown 输出到 tree.md，不修改源文件
- `mtree sample.py --write -n "login:handles login"` → 文件内出现/更新 FrameworkTree 块，备注包含 "handles login"
- `mtree sample.py --no-notes` → 输出不带备注的 tree
- `mtree unknown.js` → exit 1 + error message
- `mtree sample.py -w -o out.txt` → exit 1 + mutual exclusion error

## Self Check

- [x] 目标清楚 — 单文件代码结构树生成，ASCII + Markdown，备注嵌入 FrameworkTree 块
- [x] 边界清楚 — 三语言、单文件、顶层定义、不进入函数体、不跨文件
- [x] 与当前 mode 匹配 — mvp 模式，仅覆盖三语言行注释形式，稍后再扩展 C 块注释和 Markdown 格式
