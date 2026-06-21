// FrameworkTree
// extract.rs
// ├── struct Def
// ├── enum DefKind
// ├── impl DefKind
// ├── as_str()
// ├── extract_defs()  # 按语言分发提取逻辑
// ├── is_dunder()
// ├── extract_python()  # Python class/def 提取，含嵌套和 dunder 排除
// ├── walk_python()
// ├── child_text()
// ├── extract_rust()  # Rust fn/struct/enum/trait/impl/mod 提取
// ├── walk_rust()
// ├── extract_c()  # C 函数/结构体/枚举提取
// ├── walk_c()
// ├── find_c_function_name()
// ├── find_declarator_name()
// └── has_child_of_kind()

use crate::lang::Language;
use tree_sitter::{Node, Tree};

/// A definition extracted from source code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Def {
    pub kind: DefKind,
    pub name: String,
    pub line: usize,
    pub parent: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DefKind {
    Function,
    Class,
    Struct,
    Enum,
    Trait,
    Impl,
    Mod,
}

impl DefKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            DefKind::Function => "fn",
            DefKind::Class => "class",
            DefKind::Struct => "struct",
            DefKind::Enum => "enum",
            DefKind::Trait => "trait",
            DefKind::Impl => "impl",
            DefKind::Mod => "mod",
        }
    }
}

/// Extract all definitions from a parsed tree.
pub fn extract_defs(lang: Language, tree: &Tree, source: &str) -> Vec<Def> {
    match lang {
        Language::Python => extract_python(tree, source),
        Language::Rust => extract_rust(tree, source),
        Language::C => extract_c(tree, source),
    }
}

/// Check if a function name is a dunder (e.g., __init__, __str__).
pub fn is_dunder(name: &str) -> bool {
    name.starts_with("__") && name.ends_with("__") && name.len() > 4
}

// ─── Python ───────────────────────────────────────────────────────

fn extract_python(tree: &Tree, source: &str) -> Vec<Def> {
    let root = tree.root_node();
    let mut defs = Vec::new();
    let mut class_names: Vec<(usize, String)> = Vec::new(); // (end_byte, name)

    walk_python(root, source, &mut defs, &mut class_names, 0);
    defs
}

fn walk_python(
    node: Node,
    source: &str,
    defs: &mut Vec<Def>,
    class_stack: &mut Vec<(usize, String)>,
    depth: usize,
) {
    // Clean up class stack: remove classes whose scope has ended
    while let Some(&(end, _)) = class_stack.last() {
        if node.start_byte() >= end {
            class_stack.pop();
        } else {
            break;
        }
    }

    match node.kind() {
        "class_definition" => {
            if let Some(name) = child_text(node, "name", source) {
                defs.push(Def {
                    kind: DefKind::Class,
                    name: name.clone(),
                    line: node.start_position().row + 1,
                    parent: class_stack.last().map(|(_, n)| n.clone()),
                });
                class_stack.push((node.end_byte(), name));
            }
        }
        "function_definition" => {
            if let Some(name) = child_text(node, "name", source) {
                if !is_dunder(&name) {
                    defs.push(Def {
                        kind: DefKind::Function,
                        name,
                        line: node.start_position().row + 1,
                        parent: class_stack.last().map(|(_, n)| n.clone()),
                    });
                }
            }
        }
        _ => {}
    }

    // Recurse into children (only if we haven't added a new class scope
    // that needs to be visible to deeper nodes)
    for i in 0..node.child_count() {
        if let Some(child) = node.child(i) {
            walk_python(child, source, defs, class_stack, depth + 1);
        }
    }

    // Pop class if we're exiting its scope
    while let Some(&(end, _)) = class_stack.last() {
        if node.end_byte() >= end {
            class_stack.pop();
        } else {
            break;
        }
    }
}

/// Get the text of a named child node.
fn child_text<'a>(node: Node<'a>, field: &str, source: &'a str) -> Option<String> {
    for i in 0..node.child_count() {
        if let Some(child) = node.child(i) {
            if node.field_name_for_child(i as u32) == Some(field) {
                return Some(child.utf8_text(source.as_bytes()).ok()?.to_string());
            }
        }
    }
    None
}

// ─── Rust ─────────────────────────────────────────────────────────

fn extract_rust(tree: &Tree, source: &str) -> Vec<Def> {
    let mut defs = Vec::new();
    walk_rust(tree.root_node(), source, &mut defs);
    defs
}

fn walk_rust(node: Node, source: &str, defs: &mut Vec<Def>) {
    let kind = match node.kind() {
        "function_item" => Some(DefKind::Function),
        "struct_item" => Some(DefKind::Struct),
        "enum_item" => Some(DefKind::Enum),
        "trait_item" => Some(DefKind::Trait),
        "impl_item" => Some(DefKind::Impl),
        "mod_item" => Some(DefKind::Mod),
        _ => None,
    };

    if let Some(def_kind) = kind {
        // impl_item uses `type` field instead of `name`
        let name = if node.kind() == "impl_item" {
            child_text(node, "type", source)
        } else {
            child_text(node, "name", source)
        };
        if let Some(name) = name {
            defs.push(Def {
                kind: def_kind,
                name,
                line: node.start_position().row + 1,
                parent: None, // MVP: Rust all flat
            });
        }
    }

    for i in 0..node.child_count() {
        if let Some(child) = node.child(i) {
            walk_rust(child, source, defs);
        }
    }
}

// ─── C ────────────────────────────────────────────────────────────

fn extract_c(tree: &Tree, source: &str) -> Vec<Def> {
    let mut defs = Vec::new();
    walk_c(tree.root_node(), source, &mut defs);
    defs
}

fn walk_c(node: Node, source: &str, defs: &mut Vec<Def>) {
    match node.kind() {
        "function_definition" => {
            // function_definition has a function_declarator child
            // which contains the declarator (name)
            if let Some(name) = find_c_function_name(node, source) {
                defs.push(Def {
                    kind: DefKind::Function,
                    name,
                    line: node.start_position().row + 1,
                    parent: None,
                });
            }
        }
        "declaration" => {
            // A declaration with a function_declarator is a function declaration
            if has_child_of_kind(node, "function_declarator") {
                if let Some(name) = find_c_function_name(node, source) {
                    defs.push(Def {
                        kind: DefKind::Function,
                        name,
                        line: node.start_position().row + 1,
                        parent: None,
                    });
                }
            }
        }
        "struct_specifier" => {
            if let Some(name) = child_text(node, "name", source) {
                defs.push(Def {
                    kind: DefKind::Struct,
                    name,
                    line: node.start_position().row + 1,
                    parent: None,
                });
            }
        }
        "enum_specifier" => {
            if let Some(name) = child_text(node, "name", source) {
                defs.push(Def {
                    kind: DefKind::Enum,
                    name,
                    line: node.start_position().row + 1,
                    parent: None,
                });
            }
        }
        _ => {}
    }

    for i in 0..node.child_count() {
        if let Some(child) = node.child(i) {
            walk_c(child, source, defs);
        }
    }
}

/// Find the function name from a function_definition or declaration node.
fn find_c_function_name(node: Node, source: &str) -> Option<String> {
    for i in 0..node.child_count() {
        if let Some(child) = node.child(i) {
            if child.kind() == "function_declarator" {
                // The function_declarator contains a declarator which has the identifier
                return find_declarator_name(child, source);
            }
        }
    }
    None
}

/// Recursively find the identifier inside a declarator chain.
fn find_declarator_name(node: Node, source: &str) -> Option<String> {
    if node.kind() == "identifier" {
        return node.utf8_text(source.as_bytes()).ok().map(|s| s.to_string());
    }
    // Handle pointer_declarator wrapping (e.g., `int *foo(void)`)
    if node.kind() == "pointer_declarator" {
        for i in 0..node.child_count() {
            if let Some(child) = node.child(i) {
                // Skip `*` nodes, look for identifier or inner declarator
                if child.kind() != "*" {
                    if let Some(name) = find_declarator_name(child, source) {
                        return Some(name);
                    }
                }
            }
        }
    }
    // For parenthesized_declarator or other wrappers, recurse
    for i in 0..node.child_count() {
        if let Some(child) = node.child(i) {
            if let Some(name) = find_declarator_name(child, source) {
                return Some(name);
            }
        }
    }
    None
}

/// Check if a node has a direct child of a given kind.
fn has_child_of_kind(node: Node, kind: &str) -> bool {
    for i in 0..node.child_count() {
        if let Some(child) = node.child(i) {
            if child.kind() == kind {
                return true;
            }
        }
    }
    false
}