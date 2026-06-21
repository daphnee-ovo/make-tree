use make_tree::lang::Language;
use make_tree::parse;

#[test]
fn test_parse_valid_python() {
    let source = "def foo():\n    pass\n";
    let tree = parse::parse_source(Language::Python, source);
    assert_eq!(tree.root_node().kind(), "module");
    assert!(!parse::has_errors(&tree));
}

#[test]
fn test_parse_valid_python_with_class() {
    let source = "class Foo:\n    def bar(self):\n        pass\n";
    let tree = parse::parse_source(Language::Python, source);
    assert_eq!(tree.root_node().kind(), "module");
    assert!(!parse::has_errors(&tree));
}

#[test]
fn test_parse_valid_rust() {
    let source = "fn main() {\n    println!(\"hello\");\n}\n";
    let tree = parse::parse_source(Language::Rust, source);
    assert_eq!(tree.root_node().kind(), "source_file");
    assert!(!parse::has_errors(&tree));
}

#[test]
fn test_parse_valid_rust_struct() {
    let source = "pub struct Foo {\n    x: i32,\n}\n";
    let tree = parse::parse_source(Language::Rust, source);
    assert!(tree.root_node().child_count() > 0);
    assert!(!parse::has_errors(&tree));
}

#[test]
fn test_parse_valid_c() {
    let source = "int main(void) {\n    return 0;\n}\n";
    let tree = parse::parse_source(Language::C, source);
    assert_eq!(tree.root_node().kind(), "translation_unit");
    assert!(!parse::has_errors(&tree));
}

#[test]
fn test_parse_valid_c_header() {
    let source = "void foo(int x);\nstruct Point { int x; int y; };\n";
    let tree = parse::parse_source(Language::C, source);
    assert_eq!(tree.root_node().kind(), "translation_unit");
}

#[test]
fn test_parse_error_python() {
    let source = "def foo(\n";
    let tree = parse::parse_source(Language::Python, source);
    assert!(parse::has_errors(&tree));
}

#[test]
fn test_parse_error_rust() {
    let source = "fn foo( {\n}";
    let tree = parse::parse_source(Language::Rust, source);
    assert!(parse::has_errors(&tree));
}
