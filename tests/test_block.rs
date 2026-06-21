use make_tree::block;
use make_tree::lang::Language;

// ─── find_block tests ──────────────────────────────────────

#[test]
fn test_find_block_python() {
    let source = "\n# FrameworkTree\n# foo.py\n# ├── main()\n# └── parse()  # parse input\n\nimport os\n";
    let loc = block::find_block(source, Language::Python).unwrap();
    assert_eq!(loc.start, 1);
    assert_eq!(loc.notes.get("parse"), Some(&"parse input".to_string()));
}

#[test]
fn test_find_block_rust() {
    let source = "// FrameworkTree\n// main.rs\n// ├── main()\n// ├── struct Config\n// └── mod utils\n\nfn main() {}\n";
    let loc = block::find_block(source, Language::Rust).unwrap();
    assert_eq!(loc.start, 0);
}

#[test]
fn test_find_block_not_present() {
    let source = "def foo():\n    pass\n";
    assert!(block::find_block(source, Language::Python).is_none());
}

#[test]
fn test_find_block_extracts_notes() {
    let source = "# FrameworkTree\n# test.py\n# ├── main()  # program entry\n# └── parse()  # data parser\n\ncode here\n";
    let loc = block::find_block(source, Language::Python).unwrap();
    assert_eq!(loc.notes.len(), 2);
    assert_eq!(loc.notes.get("main"), Some(&"program entry".to_string()));
    assert_eq!(loc.notes.get("parse"), Some(&"data parser".to_string()));
}

// ─── generate_block tests ──────────────────────────────────

#[test]
fn test_generate_block_python() {
    let tree = "handlers.py\n├── class AuthHandler\n│   ├── login()  # handles login\n└── init_app()\n";
    let block = block::generate_block(tree, Language::Python);
    assert!(block.starts_with("# FrameworkTree\n"));
    assert!(block.contains("# handlers.py\n"));
    assert!(block.contains("# ├── class AuthHandler\n"));
}

#[test]
fn test_generate_block_rust() {
    let tree = "main.rs\n├── main()\n└── mod utils\n";
    let block = block::generate_block(tree, Language::Rust);
    assert!(block.starts_with("// FrameworkTree\n"));
    assert!(block.contains("// main.rs\n"));
    assert!(block.contains("// ├── main()\n"));
}

#[test]
fn test_generate_block_c() {
    let tree = "main.c\n├── main()\n└── struct Config\n";
    let block = block::generate_block(tree, Language::C);
    assert!(block.starts_with("// FrameworkTree\n"));
}

// ─── replace_block tests ───────────────────────────────────

#[test]
fn test_replace_block_updates() {
    let source = "# FrameworkTree\n# test.py\n# ├── old()\n\nimport os\n";
    let new_block = "# FrameworkTree\n# test.py\n# ├── new_func()\n";
    let result = block::replace_block(source, new_block, Language::Python);
    assert!(result.contains("new_func()"));
    assert!(!result.contains("old()"));
    assert!(result.contains("import os"));
}

#[test]
fn test_replace_block_no_existing() {
    let source = "import os\n\ndef foo():\n    pass\n";
    let new_block = "# FrameworkTree\n# test.py\n# └── foo()\n";
    let result = block::replace_block(source, new_block, Language::Python);
    assert!(result.contains("# FrameworkTree"));
    assert!(result.contains("import os"));
}

// ─── insert_block tests ────────────────────────────────────

#[test]
fn test_insert_block_basic() {
    let source = "import os\n\ndef foo():\n    pass\n";
    let new_block = "# FrameworkTree\n# test.py\n# └── foo()\n";
    let result = block::insert_block(source, new_block);
    assert!(result.starts_with("# FrameworkTree\n"));
    assert!(result.contains("import os"));
    assert!(result.contains("# └── foo()\n\nimport os"));
}

#[test]
fn test_insert_block_preserves_shebang() {
    let source = "#!/usr/bin/env python3\n\nimport os\n\ndef main():\n    pass\n";
    let new_block = "# FrameworkTree\n# test.py\n# └── main()\n";
    let result = block::insert_block(source, new_block);
    assert!(result.starts_with("#!/usr/bin/env python3\n"));
    assert!(result.contains("# FrameworkTree"));
    assert!(result.contains("#!/usr/bin/env python3\n\n# FrameworkTree"));
}

#[test]
fn test_parse_note_from_line() {
    let result = block::parse_note_from_line("├── main()  # program entry");
    assert_eq!(result, Some(("main".into(), "program entry".into())));

    let result = block::parse_note_from_line("└── class Parser  # core parser");
    assert_eq!(result, Some(("Parser".into(), "core parser".into())));

    let result = block::parse_note_from_line("├── main()");
    assert_eq!(result, None);
}
