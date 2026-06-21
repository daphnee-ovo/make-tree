use make_tree::lang::Language;
use std::path::Path;

#[test]
fn test_from_extension_python() {
    assert_eq!(Language::from_extension("py"), Some(Language::Python));
}

#[test]
fn test_from_extension_rust() {
    assert_eq!(Language::from_extension("rs"), Some(Language::Rust));
}

#[test]
fn test_from_extension_c() {
    assert_eq!(Language::from_extension("c"), Some(Language::C));
}

#[test]
fn test_from_extension_h() {
    assert_eq!(Language::from_extension("h"), Some(Language::C));
}

#[test]
fn test_from_extension_unsupported() {
    assert_eq!(Language::from_extension("js"), None);
    assert_eq!(Language::from_extension("txt"), None);
}

#[test]
fn test_from_path() {
    assert_eq!(
        Language::from_path(Path::new("src/main.rs")),
        Some(Language::Rust)
    );
    assert_eq!(
        Language::from_path(Path::new("script.py")),
        Some(Language::Python)
    );
    assert_eq!(
        Language::from_path(Path::new("include/header.h")),
        Some(Language::C)
    );
    assert_eq!(Language::from_path(Path::new("README.md")), None);
}

#[test]
fn test_comment_prefix() {
    assert_eq!(Language::Python.comment_prefix(), "#");
    assert_eq!(Language::Rust.comment_prefix(), "//");
    assert_eq!(Language::C.comment_prefix(), "//");
}
