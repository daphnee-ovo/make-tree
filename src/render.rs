// FrameworkTree
// render.rs
// ├── render_ascii()  # 经典 Unicode 树线（├── └── │）
// ├── render_ascii_children()
// ├── def_label()
// ├── format_note_ascii()
// ├── render_markdown()  # 嵌入 code fence 的 Markdown 树
// ├── render_md_children()
// └── format_note_markdown()

use crate::extract::DefKind;
use crate::tree::Node;
use std::collections::HashMap;

pub type Notes = HashMap<String, String>;

/// Render a tree in ASCII format.
pub fn render_ascii(nodes: &[Node], filename: &str, notes: &Notes) -> String {
    let mut lines = vec![filename.to_string()];
    render_ascii_children(nodes, notes, &mut lines, "");
    lines.join("\n") + "\n"
}

fn render_ascii_children(nodes: &[Node], notes: &Notes, lines: &mut Vec<String>, prefix: &str) {
    let count = nodes.len();
    for (i, node) in nodes.iter().enumerate() {
        let is_last = i == count - 1;
        let connector = if is_last { "└── " } else { "├── " };
        let child_prefix = if is_last { "    " } else { "│   " };

        let label = def_label(&node.def);
        let note_str = format_note_ascii(&node.def, notes);

        lines.push(format!("{}{}{}{}", prefix, connector, label, note_str));

        if !node.children.is_empty() {
            let new_prefix = format!("{}{}", prefix, child_prefix);
            render_ascii_children(&node.children, notes, lines, &new_prefix);
        }
    }
}

fn def_label(def: &crate::extract::Def) -> String {
    match def.kind {
        DefKind::Function => format!("{}()", def.name),
        _ => format!("{} {}", def.kind.as_str(), def.name),
    }
}

fn format_note_ascii(def: &crate::extract::Def, notes: &Notes) -> String {
    // Try path match first, then simple name match
    let key = match &def.parent {
        Some(parent) => {
            let path_key = format!("{}.{}", parent, def.name);
            if notes.contains_key(&path_key) {
                path_key
            } else {
                def.name.clone()
            }
        }
        None => def.name.clone(),
    };

    if let Some(note) = notes.get(&key) {
        format!("  # {}", note)
    } else {
        String::new()
    }
}

/// Render a tree in Markdown format.
pub fn render_markdown(nodes: &[Node], filename: &str, notes: &Notes) -> String {
    let mut lines = vec![format!("```text")];
    lines.push(filename.to_string());
    render_md_children(nodes, notes, &mut lines, "");
    lines.push("```".to_string());
    lines.join("\n") + "\n"
}

fn render_md_children(nodes: &[Node], notes: &Notes, lines: &mut Vec<String>, indent: &str) {
    let count = nodes.len();
    for (i, node) in nodes.iter().enumerate() {
        let is_last = i == count - 1;
        let connector = if is_last { "└── " } else { "├── " };
        let child_indent = if is_last { "    " } else { "│   " };

        let label = def_label(&node.def);
        let note_str = format_note_markdown(&node.def, notes);

        lines.push(format!("{}{}{}{}", indent, connector, label, note_str));

        if !node.children.is_empty() {
            let new_indent = format!("{}{}", indent, child_indent);
            render_md_children(&node.children, notes, lines, &new_indent);
        }
    }
}

fn format_note_markdown(def: &crate::extract::Def, notes: &Notes) -> String {
    let key = match &def.parent {
        Some(parent) => {
            let path_key = format!("{}.{}", parent, def.name);
            if notes.contains_key(&path_key) {
                path_key
            } else {
                def.name.clone()
            }
        }
        None => def.name.clone(),
    };

    if let Some(note) = notes.get(&key) {
        format!(" <!-- {} -->", note)
    } else {
        String::new()
    }
}