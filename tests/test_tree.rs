use make_tree::extract::{Def, DefKind};
use make_tree::tree;

#[test]
fn test_build_flat_tree() {
    let defs = vec![
        Def {
            kind: DefKind::Function,
            name: "foo".into(),
            line: 1,
            parent: None,
        },
        Def {
            kind: DefKind::Function,
            name: "bar".into(),
            line: 2,
            parent: None,
        },
    ];
    let nodes = tree::build_tree(defs);
    assert_eq!(nodes.len(), 2);
    assert!(nodes[0].children.is_empty());
    assert!(nodes[1].children.is_empty());
}

#[test]
fn test_build_nested_tree() {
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
    let nodes = tree::build_tree(defs);
    assert_eq!(nodes.len(), 2);
    assert_eq!(nodes[0].def.name, "Parser");
    assert_eq!(nodes[0].children.len(), 2);
    assert_eq!(nodes[0].children[0].def.name, "parse");
    assert_eq!(nodes[0].children[1].def.name, "render");
    assert_eq!(nodes[1].def.name, "main");
    assert!(nodes[1].children.is_empty());
}

#[test]
fn test_build_empty() {
    let nodes = tree::build_tree(Vec::new());
    assert!(nodes.is_empty());
}
