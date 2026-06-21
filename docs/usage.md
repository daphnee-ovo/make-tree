# 使用指南

## 基本用法

```bash
# 输出 Python 文件的结构树到 stdout
mtree src/main.py
```

输出：
```
main.py
├── class App
│   ├── run()
│   └── shutdown()
└── main()
```

## 添加备注

```bash
# 使用 --note 添加备注，格式：name:文本
mtree src/main.py -n "run:启动服务" -n "shutdown:优雅关闭" -n "main:入口"
```

输出：
```
main.py
├── class App
│   ├── run()         # 启动服务
│   └── shutdown()    # 优雅关闭
└── main()            # 入口
```

## 写入源文件

```bash
# --write 将树写入源文件头部
mtree src/main.py --write -n "run:启动服务"
```

运行后，文件头部会出现：

```python
# FrameworkTree
# main.py
# ├── class App
# │   ├── run()         # 启动服务
# │   └── shutdown()
# └── main()

import os
...
```

重复运行 `--write` 会更新已有 `FrameworkTree` 块，保留已有备注。

## 输出格式

```bash
# ASCII（默认）
mtree src/main.py

# Markdown（嵌入 code fence）
mtree src/main.py --format markdown
```

## 输出到文件

```bash
# 输出到指定文件而不修改源文件
mtree src/main.py -o docs/tree.md -f markdown
```

## 纯结构（无备注）

```bash
mtree src/main.py --no-notes
```

## 备注 key 格式

- 简单匹配：`login` 匹配 `login()`
- 路径匹配：`AuthHandler.login` 匹配 class AuthHandler 下的 `login()`

```bash
mtree src/main.py -n "AuthHandler.login:用户认证"
```
