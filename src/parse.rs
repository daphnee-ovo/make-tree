// FrameworkTree
// parse.rs
// ├── parse_source()  # tree-sitter 容错解析，三语言统一入口
// ├── has_errors()  # 递归检测 ERROR/MISSING 节点
// ├── has_error_node()
// └── language_for()

use crate::lang::Language;
use tree_sitter::Parser;

/// Parse source code into a tree-sitter concrete syntax tree.
/// Tree-sitter is fault-tolerant: even malformed source produces a tree
/// (with ERROR nodes). Use `has_errors()` to check for syntax problems.
pub fn parse_source(lang: Language, source: &str) -> tree_sitter::Tree {
    let mut parser = Parser::new();
    let language = language_for(lang);
    parser
        .set_language(&language)
        .expect("tree-sitter grammar failed to load");

    // tree-sitter always returns a tree (fault-tolerant parsing)
    parser.parse(source, None).expect("tree-sitter parse returned None")
}

/// Check if the tree contains any ERROR or MISSING nodes.
pub fn has_errors(tree: &tree_sitter::Tree) -> bool {
    has_error_node(tree.root_node())
}

fn has_error_node(node: tree_sitter::Node) -> bool {
    if node.is_error() || node.is_missing() {
        return true;
    }
    for i in 0..node.child_count() {
        if let Some(child) = node.child(i) {
            if has_error_node(child) {
                return true;
            }
        }
    }
    false
}

/// Get the tree-sitter Language for a given language.
fn language_for(lang: Language) -> tree_sitter::Language {
    match lang {
        Language::Python => tree_sitter_python::LANGUAGE.into(),
        Language::Rust => tree_sitter_rust::LANGUAGE.into(),
        Language::C => tree_sitter_c::LANGUAGE.into(),
    }
}