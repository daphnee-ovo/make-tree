// FrameworkTree
// main.rs
// ├── struct Cli  # clap 参数定义
// ├── main()  # CLI 入口，解析参数后调用 run
// └── run()  # 核心管线：检测语言→读取→解析→提取→建树→渲染→输出

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::process;

use clap::Parser;
use make_tree::block;
use make_tree::error::MtreeError;
use make_tree::extract;
use make_tree::lang::Language;
use make_tree::parse;
use make_tree::render;
use make_tree::tree;

#[derive(Parser)]
#[command(
    name = "mtree",
    version = "0.1.0",
    about = "Generate code structure trees with notes"
)]
struct Cli {
    /// Target source file
    file: String,

    /// Add a note (format: "name:note text", repeatable)
    #[arg(short = 'n', long = "note", value_name = "ITEM:NOTE")]
    notes: Vec<String>,

    /// Write tree back to source file
    #[arg(short = 'w', long = "write")]
    write: bool,

    /// Output format
    #[arg(short = 'f', long = "format", default_value = "ascii")]
    format: String,

    /// Output to file (instead of stdout)
    #[arg(short = 'o', long = "output", value_name = "FILE")]
    output: Option<String>,

    /// Generate without notes
    #[arg(long = "no-notes")]
    no_notes: bool,
}

fn main() {
    let cli = Cli::parse();

    if let Err(err) = run(cli) {
        eprintln!("{}", err);
        process::exit(1);
    }
}

fn run(cli: Cli) -> Result<(), MtreeError> {
    // Validate mutual exclusion
    if cli.write && cli.output.is_some() {
        return Err(MtreeError::MutuallyExclusiveOptions);
    }

    // Detect language
    let file_path = PathBuf::from(&cli.file);
    let lang = Language::from_path(&file_path).ok_or_else(|| {
        let ext = file_path
            .extension()
            .and_then(|e| e.to_str())
            .map(|s| format!(".{}", s))
            .unwrap_or_else(|| file_path.to_string_lossy().into());
        MtreeError::UnsupportedLanguage(ext)
    })?;

    // Read source
    let source =
        fs::read_to_string(&file_path).map_err(|_| MtreeError::FileNotFound(file_path.clone()))?;

    // Parse
    let tree = parse::parse_source(lang, &source);
    if parse::has_errors(&tree) {
        eprintln!(
            "warning: parse errors detected in '{}', output may be incomplete",
            file_path.display()
        );
    }

    // Extract
    let filename = file_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("unknown");
    let defs = extract::extract_defs(lang, &tree, &source);

    // Check unmatched --note keys early (before defs is moved)
    let unmatched_notes: Vec<String> = if !cli.no_notes && !cli.write {
        cli.notes
            .iter()
            .filter_map(|note_arg| {
                let (key, _) = note_arg.split_once(':')?;
                let key = key.trim();
                let matched = defs.iter().any(|d| match &d.parent {
                    Some(p) => format!("{}.{}", p, d.name) == key,
                    None => d.name == key,
                });
                if matched {
                    None
                } else {
                    Some(key.to_string())
                }
            })
            .collect()
    } else {
        Vec::new()
    };

    // Build tree
    let nodes = tree::build_tree(defs);

    // Collect notes: from existing block + CLI args
    let mut notes: render::Notes = if !cli.no_notes {
        // Try to read existing block notes
        if let Some(loc) = block::find_block(&source, lang) {
            loc.notes
        } else {
            HashMap::new()
        }
    } else {
        HashMap::new()
    };

    // Merge CLI notes (override existing)
    if !cli.no_notes {
        for note_arg in &cli.notes {
            if let Some((key, value)) = note_arg.split_once(':') {
                notes.insert(key.trim().to_string(), value.trim().to_string());
            } else {
                eprintln!(
                    "warning: invalid note format '{}' (expected 'name:note text'), ignored",
                    note_arg
                );
            }
        }
    }

    // Render
    let output = match cli.format.as_str() {
        "ascii" => render::render_ascii(&nodes, filename, &notes),
        "markdown" => render::render_markdown(&nodes, filename, &notes),
        other => {
            eprintln!(
                "warning: unknown format '{}', using ascii",
                other
            );
            render::render_ascii(&nodes, filename, &notes)
        }
    };

    // Report unmatched --note keys
    for key in &unmatched_notes {
        eprintln!("warning: note '{}' matches nothing, ignored", key);
    }

    // Output
    if cli.write {
        let tree_text = match cli.format.as_str() {
            "markdown" => {
                // For markdown blocks, embed inside comment
                render::render_ascii(&nodes, filename, &notes) // use ascii inside comment block
            }
            _ => output.clone(),
        };
        let new_block = block::generate_block(&tree_text, lang);
        let new_source = block::replace_block(&source, &new_block, lang);
        fs::write(&file_path, &new_source).map_err(|_| MtreeError::ParseError {
            file: file_path.clone(),
            message: "failed to write file".into(),
        })?;
    } else if let Some(out_path) = cli.output {
        fs::write(&out_path, &output).map_err(|_| MtreeError::ParseError {
            file: PathBuf::from(out_path),
            message: "failed to write output file".into(),
        })?;
    } else {
        print!("{}", output);
    }

    Ok(())
}