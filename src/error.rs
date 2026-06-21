// FrameworkTree
// error.rs
// ├── enum MtreeError
// ├── impl MtreeError
// ├── fmt()
// └── impl MtreeError

use std::fmt;
use std::path::PathBuf;

#[derive(Debug)]
pub enum MtreeError {
    FileNotFound(PathBuf),
    UnsupportedLanguage(String),
    ParseError {
        file: PathBuf,
        message: String,
    },
    MutuallyExclusiveOptions,
}

impl fmt::Display for MtreeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MtreeError::FileNotFound(path) => {
                write!(f, "error: '{}' not found", path.display())
            }
            MtreeError::UnsupportedLanguage(ext) => {
                write!(f, "error: unsupported language '{}'", ext)
            }
            MtreeError::ParseError { file, message } => {
                write!(f, "error: failed to parse '{}': {}", file.display(), message)
            }
            MtreeError::MutuallyExclusiveOptions => {
                write!(f, "error: --output and --write are mutually exclusive")
            }
        }
    }
}

impl std::error::Error for MtreeError {}