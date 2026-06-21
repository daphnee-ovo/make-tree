// FrameworkTree
// lang.rs
// ├── enum Language
// ├── impl Language
// ├── from_extension()
// ├── from_path()
// └── comment_prefix()

use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    Python,
    Rust,
    C,
}

impl Language {
    /// Detect language from file extension.
    pub fn from_extension(ext: &str) -> Option<Self> {
        match ext {
            "py" => Some(Language::Python),
            "rs" => Some(Language::Rust),
            "c" | "h" => Some(Language::C),
            _ => None,
        }
    }

    /// Detect language from a file path.
    pub fn from_path(path: &Path) -> Option<Self> {
        let ext = path.extension()?.to_str()?;
        Self::from_extension(ext)
    }

    /// Get the inline comment prefix (without trailing space).
    pub fn comment_prefix(&self) -> &'static str {
        match self {
            Language::Python => "#",
            Language::Rust | Language::C => "//",
        }
    }
}