use make_tree::extract::{Def, DefKind};
use make_tree::render;
use make_tree::tree;
use std::collections::HashMap;

fn make_tree() -> Vec<make_tree::tree::Node> {
    let defs = vec![
        Def {
            kind: DefKind::Class,
            name: "Parser".into(),
            line: 1,
            parent: None,
        },
        Def {
            kind: DefKind::Function,
            name: "parse".into(),
            line: 2,
            parent: Some("Parser".into()),
        },
        Def {
            kind: DefKind::Function,
            name: "render".into(),
            line: 4,
            parent: Some("Parser".into()),
        },
        Def {
            kind: DefKind::Function,
            name: "main".into(),
            line: 7,
            parent: None,
        },
    ];
    tree::build_tree(defs)
}

#[test]
fn test_render_ascii_no_notes() {
    let nodes = make_tree();
    let notes = HashMap::new();
    let output = render::render_ascii(&nodes, "test.py", &notes);

    assert!(output.starts_with("test.py\n"));
    assert!(output.contains("├── class Parser\n"));
    assert!(output.contains("│   ├── parse()\n"));
    assert!(output.contains("│   └── render()\n"));
    assert!(output.contains("└── main()\n"));
    assert!(!output.contains("├── main()"));
}

#[test]
fn test_render_ascii_with_notes() {
    let nodes = make_tree();
    let mut notes = HashMap::new();
    notes.insert("parse".into(), "parse input data".into());
    notes.insert("main".into(), "entry point".into());

    let output = render::render_ascii(&nodes, "test.py", &notes);
    assert!(output.contains("parse()  # parse input data"));
    assert!(output.contains("main()  # entry point"));
}

#[test]
fn test_render_ascii_path_notes() {
    let nodes = make_tree();
    let mut notes = HashMap::new();
    notes.insert("Parser.parse".into(), "core parser".into());

    let output = render::render_ascii(&nodes, "test.py", &notes);
    assert!(output.contains("parse()  # core parser"));
}

#[test]
fn test_render_markdown() {
    let nodes = make_tree();
    let mut notes = HashMap::new();
    notes.insert("parse".into(), "parses input".into());

    let output = render::render_markdown(&nodes, "test.py", &notes);
    assert!(output.starts_with("```text\n"));
    assert!(output.contains("test.py\n"));
    assert!(output.contains("├── class Parser\n"));
    assert!(output.contains("parse() <!-- parses input -->"));
    assert!(output.ends_with("```\n"));
}

#[test]
fn test_render_markdown_no_notes() {
    let nodes = make_tree();
    let notes = HashMap::new();
    let output = render::render_markdown(&nodes, "test.py", &notes);
    assert!(!output.contains("<!--"));
}
