use make_tree::extract::{self, DefKind};
use make_tree::lang::Language;
use make_tree::parse;

#[test]
fn test_extract_python_top_level_functions() {
    let source = "def foo():\n    pass\n\ndef bar():\n    pass\n";
    let tree = parse::parse_source(Language::Python, source);
    let defs = extract::extract_defs(Language::Python, &tree, source);
    assert_eq!(defs.len(), 2);
    assert_eq!(defs[0].kind, DefKind::Function);
    assert_eq!(defs[0].name, "foo");
    assert_eq!(defs[0].parent, None);
    assert_eq!(defs[1].name, "bar");
}

#[test]
fn test_extract_python_class_with_methods() {
    let source = "class Parser:\n    def parse(self):\n        pass\n    def render(self):\n        pass\n";
    let tree = parse::parse_source(Language::Python, source);
    let defs = extract::extract_defs(Language::Python, &tree, source);
    assert_eq!(defs.len(), 3);
    assert_eq!(defs[0].kind, DefKind::Class);
    assert_eq!(defs[0].name, "Parser");
    assert_eq!(defs[1].kind, DefKind::Function);
    assert_eq!(defs[1].name, "parse");
    assert_eq!(defs[1].parent, Some("Parser".to_string()));
    assert_eq!(defs[2].name, "render");
    assert_eq!(defs[2].parent, Some("Parser".to_string()));
}

#[test]
fn test_extract_python_excludes_dunder() {
    let source = "class Foo:\n    def __init__(self):\n        pass\n    def bar(self):\n        pass\n    def __str__(self):\n        pass\n";
    let tree = parse::parse_source(Language::Python, source);
    let defs = extract::extract_defs(Language::Python, &tree, source);
    assert_eq!(defs.len(), 2);
    assert_eq!(defs[0].kind, DefKind::Class);
    assert_eq!(defs[1].name, "bar");
}

#[test]
fn test_extract_python_async_def() {
    let source = "async def fetch():\n    pass\n";
    let tree = parse::parse_source(Language::Python, source);
    let defs = extract::extract_defs(Language::Python, &tree, source);
    assert_eq!(defs.len(), 1);
    assert_eq!(defs[0].kind, DefKind::Function);
    assert_eq!(defs[0].name, "fetch");
}

#[test]
fn test_extract_python_nested_class() {
    let source = "class Outer:\n    class Inner:\n        def foo(self):\n            pass\n";
    let tree = parse::parse_source(Language::Python, source);
    let defs = extract::extract_defs(Language::Python, &tree, source);
    assert_eq!(defs.len(), 3);
    assert_eq!(defs[0].name, "Outer");
    assert_eq!(defs[1].name, "Inner");
    assert_eq!(defs[1].parent, Some("Outer".to_string()));
    assert_eq!(defs[2].name, "foo");
    assert_eq!(defs[2].parent, Some("Inner".to_string()));
}

#[test]
fn test_is_dunder() {
    assert!(extract::is_dunder("__init__"));
    assert!(extract::is_dunder("__str__"));
    assert!(extract::is_dunder("__repr__"));
    assert!(!extract::is_dunder("__custom"));
    assert!(!extract::is_dunder("custom__"));
    assert!(!extract::is_dunder("__"));
    assert!(!extract::is_dunder("foo"));
}

// ─── Rust tests ────────────────────────────────────────────

#[test]
fn test_extract_rust_functions() {
    let source = "fn main() {}\nfn helper() {}\n";
    let tree = parse::parse_source(Language::Rust, source);
    let defs = extract::extract_defs(Language::Rust, &tree, source);
    assert_eq!(defs.len(), 2);
    assert_eq!(defs[0].kind, DefKind::Function);
    assert_eq!(defs[0].name, "main");
    assert_eq!(defs[1].name, "helper");
}

#[test]
fn test_extract_rust_struct() {
    let source = "pub struct Foo {\n    x: i32,\n}\n";
    let tree = parse::parse_source(Language::Rust, source);
    let defs = extract::extract_defs(Language::Rust, &tree, source);
    assert_eq!(defs.len(), 1);
    assert_eq!(defs[0].kind, DefKind::Struct);
    assert_eq!(defs[0].name, "Foo");
}

#[test]
fn test_extract_rust_enum() {
    let source = "enum Color { Red, Green, Blue }\n";
    let tree = parse::parse_source(Language::Rust, source);
    let defs = extract::extract_defs(Language::Rust, &tree, source);
    assert_eq!(defs.len(), 1);
    assert_eq!(defs[0].kind, DefKind::Enum);
    assert_eq!(defs[0].name, "Color");
}

#[test]
fn test_extract_rust_trait() {
    let source = "pub trait Draw {\n    fn draw(&self);\n}\n";
    let tree = parse::parse_source(Language::Rust, source);
    let defs = extract::extract_defs(Language::Rust, &tree, source);
    assert_eq!(defs.len(), 1);
    assert_eq!(defs[0].kind, DefKind::Trait);
    assert_eq!(defs[0].name, "Draw");
}

#[test]
fn test_extract_rust_impl() {
    let source = "impl Foo {\n    fn new() -> Self { Foo }\n}\n";
    let tree = parse::parse_source(Language::Rust, source);
    let defs = extract::extract_defs(Language::Rust, &tree, source);
    assert_eq!(defs.len(), 2);
    assert_eq!(defs[0].kind, DefKind::Impl);
    assert_eq!(defs[0].name, "Foo");
}

#[test]
fn test_extract_rust_mod() {
    let source = "mod utils;\npub mod helpers {}\n";
    let tree = parse::parse_source(Language::Rust, source);
    let defs = extract::extract_defs(Language::Rust, &tree, source);
    assert_eq!(defs.len(), 2);
    assert_eq!(defs[0].kind, DefKind::Mod);
    assert_eq!(defs[0].name, "utils");
    assert_eq!(defs[1].name, "helpers");
}

#[test]
fn test_extract_rust_all_flat() {
    let source = "fn top() {}\nmod m { fn inner() {} }\nstruct S;\n";
    let tree = parse::parse_source(Language::Rust, source);
    let defs = extract::extract_defs(Language::Rust, &tree, source);
    for def in &defs {
        assert_eq!(def.parent, None, "{} should have no parent", def.name);
    }
}

// ─── C tests ───────────────────────────────────────────────

#[test]
fn test_extract_c_function_definition() {
    let source = "int main(void) {\n    return 0;\n}\n";
    let tree = parse::parse_source(Language::C, source);
    let defs = extract::extract_defs(Language::C, &tree, source);
    assert_eq!(defs.len(), 1);
    assert_eq!(defs[0].kind, DefKind::Function);
    assert_eq!(defs[0].name, "main");
}

#[test]
fn test_extract_c_function_declaration() {
    let source = "void foo(int x);\nint bar(void);\n";
    let tree = parse::parse_source(Language::C, source);
    let defs = extract::extract_defs(Language::C, &tree, source);
    assert_eq!(defs.len(), 2);
    assert_eq!(defs[0].name, "foo");
    assert_eq!(defs[1].name, "bar");
}

#[test]
fn test_extract_c_struct() {
    let source = "struct Point {\n    int x;\n    int y;\n};\n";
    let tree = parse::parse_source(Language::C, source);
    let defs = extract::extract_defs(Language::C, &tree, source);
    assert_eq!(defs.len(), 1);
    assert_eq!(defs[0].kind, DefKind::Struct);
    assert_eq!(defs[0].name, "Point");
}

#[test]
fn test_extract_c_enum() {
    let source = "enum Color { RED, GREEN, BLUE };\n";
    let tree = parse::parse_source(Language::C, source);
    let defs = extract::extract_defs(Language::C, &tree, source);
    assert_eq!(defs.len(), 1);
    assert_eq!(defs[0].kind, DefKind::Enum);
    assert_eq!(defs[0].name, "Color");
}

#[test]
fn test_extract_c_mixed() {
    let source = "#include <stdio.h>\n\nint add(int a, int b);\n\nstruct Data {\n    int id;\n};\n\nvoid run(void) {\n    printf(\"running\");\n}\n";
    let tree = parse::parse_source(Language::C, source);
    let defs = extract::extract_defs(Language::C, &tree, source);
    assert_eq!(defs.len(), 3);
    assert_eq!(defs[0].name, "add");
    assert_eq!(defs[1].kind, DefKind::Struct);
    assert_eq!(defs[1].name, "Data");
    assert_eq!(defs[2].name, "run");
}
