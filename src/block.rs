// FrameworkTree
// block.rs
// ├── struct BlockLocation
// ├── find_block()  # 定位 FrameworkTree 块并提取备注
// ├── parse_note_from_line()
// ├── extract_entry_name()
// ├── generate_block()  # 生成 FrameworkTree 注释块
// ├── replace_block()  # 替换已有块或插入新块
// └── insert_block()

use crate::lang::Language;
use crate::render::Notes;

/// Represents a found FrameworkTree block in source code.
#[derive(Debug)]
pub struct BlockLocation {
    /// Line index (0-based) where the block starts (the marker line)
    pub start: usize,
    /// Line index (0-based) where the block ends (exclusive)
    pub end: usize,
    /// Parsed notes from the block
    pub notes: Notes,
}

/// Find the FrameworkTree block in source code.
/// Returns None if no block found.
pub fn find_block(source: &str, lang: Language) -> Option<BlockLocation> {
    let comment_prefix = lang.comment_prefix();
    let marker_line = match lang {
        Language::Python => "# FrameworkTree",
        Language::Rust | Language::C => "// FrameworkTree",
    };
    let marker_alt = match lang {
        Language::Python => Some("\"\"\"FrameworkTree"),
        _ => None,
    };

    let lines: Vec<&str> = source.lines().collect();

    // Find marker line
    let marker_idx = lines.iter().position(|line| {
        let trimmed = line.trim();
        trimmed == marker_line || marker_alt.map(|m| trimmed == m).unwrap_or(false)
    })?;

    // Check if there's a blank line before (if not at very start)
    // For reading: we don't enforce this, just find it

    // Find end: first non-comment line after marker (excluding the marker itself)
    let mut end = marker_idx + 1;
    while end < lines.len() {
        let trimmed = lines[end].trim();
        if trimmed.is_empty() {
            // empty line — might be the separator after the block
            // But if the next line is a comment, continue
            end += 1;
            break;
        }
        if !trimmed.starts_with(comment_prefix) {
            break;
        }
        end += 1;
    }

    // Extract tree body: strip comment prefix from each line
    let mut notes = Notes::new();

    for i in (marker_idx + 1)..end {
        let line = lines[i];
        let trimmed = line.trim();
        if let Some(content) = trimmed.strip_prefix(comment_prefix) {
            let content = content.strip_prefix(' ').unwrap_or(content);
            // Parse note from content: "entry  # note text"
            if let Some((entry, note)) = parse_note_from_line(content) {
                notes.insert(entry, note);
            }
        }
    }

    Some(BlockLocation {
        start: marker_idx,
        end,
        notes,
    })
}

/// Parse a note from a tree line like "main()  # entry point"
pub fn parse_note_from_line(line: &str) -> Option<(String, String)> {
    let parts: Vec<&str> = line.splitn(2, "  # ").collect();
    if parts.len() == 2 {
        let entry = extract_entry_name(parts[0].trim());
        let note = parts[1].trim().to_string();
        Some((entry, note))
    } else {
        None
    }
}

/// Extract the definition name from a tree entry like "├── main()" or "└── class Parser"
fn extract_entry_name(entry: &str) -> String {
    // Strip tree-drawing prefix: "├── ", "└── ", "│   ", "    "
    let entry = entry
        .strip_prefix("├── ")
        .or_else(|| entry.strip_prefix("└── "))
        .or_else(|| entry.strip_prefix("│   "))
        .or_else(|| entry.strip_prefix("    "))
        .unwrap_or(entry);
    // Remove trailing "()" for functions
    let entry = entry.strip_suffix("()").unwrap_or(entry);
    // Remove kind prefix like "class ", "struct ", etc.
    let kinds = ["class ", "struct ", "enum ", "trait ", "impl ", "mod "];
    for kind in &kinds {
        if let Some(name) = entry.strip_prefix(kind) {
            return name.to_string();
        }
    }
    entry.to_string()
}

/// Generate a FrameworkTree block from rendered tree text.
/// The tree_text should be the rendered tree (with filename line, without comment prefixes).
pub fn generate_block(tree_text: &str, lang: Language) -> String {
    let comment_prefix = lang.comment_prefix();
    let marker = match lang {
        Language::Python => "# FrameworkTree",
        Language::Rust | Language::C => "// FrameworkTree",
    };

    let mut result = String::new();
    result.push_str(marker);
    result.push('\n');

    // Add comment prefix to each line of tree_text
    for line in tree_text.lines() {
        result.push_str(comment_prefix);
        result.push(' ');
        result.push_str(line);
        result.push('\n');
    }

    result
}

/// Replace an existing FrameworkTree block with new content.
pub fn replace_block(source: &str, new_block: &str, lang: Language) -> String {
    if let Some(loc) = find_block(source, lang) {
        let lines: Vec<&str> = source.lines().collect();

        // Ensure blank line before block (if not at start)
        let needs_leading_blank = loc.start > 0
            && !lines
                .get(loc.start.saturating_sub(1))
                .map(|l| l.trim().is_empty())
                .unwrap_or(true);

        // Ensure blank line after block (if not at end)
        let needs_trailing_blank = loc.end < lines.len()
            && !lines
                .get(loc.end)
                .map(|l| l.trim().is_empty())
                .unwrap_or(true);

        let mut result: Vec<String> = Vec::new();

        // Lines before block
        for i in 0..loc.start {
            result.push(lines[i].to_string());
        }

        // Remove trailing blank lines before inserting new block
        while result.last().map(|l| l.trim().is_empty()).unwrap_or(false) {
            result.pop();
        }

        if needs_leading_blank && !result.is_empty() {
            result.push(String::new());
        }

        // Insert new block
        for bline in new_block.lines() {
            result.push(bline.to_string());
        }

        if needs_trailing_blank {
            result.push(String::new());
        }

        // Lines after block (skip leading blank lines already covered)
        let mut after_idx = loc.end;
        while after_idx < lines.len() && lines[after_idx].trim().is_empty() {
            after_idx += 1;
        }
        for i in after_idx..lines.len() {
            result.push(lines[i].to_string());
        }

        result.join("\n")
    } else {
        // No block found, fall back to insert
        insert_block(source, new_block)
    }
}

/// Insert a FrameworkTree block at the top of the source (before code, after shebang if present).
pub fn insert_block(source: &str, new_block: &str) -> String {
    let lines: Vec<&str> = source.lines().collect();
    let mut result = Vec::new();
    let mut i = 0;

    // Keep shebang line if present
    if let Some(line) = lines.first() {
        if line.starts_with("#!") {
            result.push(line.to_string());
            i = 1;
        }
    }

    // Skip leading blank lines after shebang
    while i < lines.len() && lines[i].trim().is_empty() {
        i += 1;
    }

    // Add blank line before block if we have preceding content
    if !result.is_empty() {
        result.push(String::new());
    }

    // Insert block
    for bline in new_block.lines() {
        result.push(bline.to_string());
    }

    // Add blank line after block
    result.push(String::new());

    // Add rest of source
    for j in i..lines.len() {
        result.push(lines[j].to_string());
    }

    result.join("\n")
}