// FrameworkTree
// tree.rs
// ├── struct Node
// ├── build_tree()  # 按 parent 分组构建父子节点树
// └── build_nodes()

use crate::extract::Def;

/// A node in the output tree.
#[derive(Debug, Clone)]
pub struct Node {
    pub def: Def,
    pub children: Vec<Node>,
}

/// Build a tree from flat definitions using parent relationships.
pub fn build_tree(defs: Vec<Def>) -> Vec<Node> {
    // Group defs with a parent
    let mut children_map: std::collections::HashMap<Option<String>, Vec<Def>> =
        std::collections::HashMap::new();

    for def in defs {
        children_map
            .entry(def.parent.clone())
            .or_default()
            .push(def);
    }

    // Build recursively from root (parent = None)
    build_nodes(None, &children_map)
}

fn build_nodes(
    parent: Option<String>,
    children_map: &std::collections::HashMap<Option<String>, Vec<Def>>,
) -> Vec<Node> {
    let defs = match children_map.get(&parent) {
        Some(d) => d.clone(),
        None => return Vec::new(),
    };

    defs.into_iter()
        .map(|def| {
            let key = Some(def.name.clone());
            let children = build_nodes(key, children_map);
            Node { def, children }
        })
        .collect()
}