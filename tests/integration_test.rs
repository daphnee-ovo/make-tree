use std::process::Command;

fn mtree(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_make-tree"))
        .args(args)
        .output()
        .expect("failed to execute mtree")
}

#[test]
fn test_sample_python_ascii() {
    let output = mtree(&["tests/fixtures/sample.py"]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.starts_with("sample.py\n"));
    assert!(stdout.contains("class Database"));
    assert!(stdout.contains("class Cache"));
    assert!(stdout.contains("init_db()"));
    // dunder methods excluded
    assert!(!stdout.contains("__init__"));
}

#[test]
fn test_sample_rust_markdown() {
    let output = mtree(&["tests/fixtures/sample.rs", "--format", "markdown"]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.starts_with("```text\n"));
    assert!(stdout.contains("main()"));
    assert!(stdout.contains("struct Config"));
    assert!(stdout.contains("trait Executor"));
    assert!(stdout.ends_with("```\n"));
}

#[test]
fn test_sample_c_ascii() {
    let output = mtree(&["tests/fixtures/sample.c"]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.starts_with("sample.c\n"));
    assert!(stdout.contains("calculate()"));
    assert!(stdout.contains("struct Data"));
    assert!(stdout.contains("process()"));
    assert!(stdout.contains("main()"));
}

#[test]
fn test_sample_header_ascii() {
    let output = mtree(&["tests/fixtures/sample.h"]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.starts_with("sample.h\n"));
    assert!(stdout.contains("init()"));
    assert!(stdout.contains("struct Config"));
}

#[test]
fn test_write_and_update() {
    use std::fs;

    // Create temp copy
    let tmp = "tests/fixtures/.tmp_write_test.py";
    fs::copy("tests/fixtures/sample.py", tmp).unwrap();

    // Write tree with notes
    let output = mtree(&[tmp, "--write", "-n", "connect:connect to db", "-n", "close:close connection"]);
    assert!(output.status.success());

    let content = fs::read_to_string(tmp).unwrap();
    assert!(content.contains("# FrameworkTree"));
    assert!(content.contains("connect()  # connect to db"));
    assert!(content.contains("close()  # close connection"));

    // Update: add new note
    let output = mtree(&[tmp, "--write", "-n", "query:run SQL query"]);
    assert!(output.status.success());

    let content2 = fs::read_to_string(tmp).unwrap();
    assert!(content2.contains("query()  # run SQL query"));

    // Cleanup
    fs::remove_file(tmp).unwrap();
}

#[test]
fn test_no_notes() {
    let output = mtree(&["tests/fixtures/sample.py", "--no-notes"]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.contains(" # "));
}

#[test]
fn test_unsupported_language_error() {
    let output = mtree(&["tests/fixtures/sample.h.bak"]);
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("error:"));
    assert!(stderr.contains("unsupported"));
}

#[test]
fn test_mutual_exclusion_error() {
    let output = mtree(&["tests/fixtures/sample.py", "--write", "--output", "out.txt"]);
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("mutually exclusive"));
}

#[test]
fn test_file_not_found_error() {
    let output = mtree(&["nonexistent.py"]);
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("not found"));
}
