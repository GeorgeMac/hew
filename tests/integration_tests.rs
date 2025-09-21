use std::process::Command;
use std::fs;
use std::path::Path;
use tempfile::TempDir;

fn hew_binary() -> Command {
    let mut cmd = Command::new("cargo");
    cmd.args(&["run", "--bin", "hew", "--"]);
    cmd
}

fn create_test_file(dir: &Path, filename: &str, content: &str) -> std::path::PathBuf {
    let file_path = dir.join(filename);
    fs::write(&file_path, content).unwrap();
    file_path
}

#[test]
fn test_eval_basic_json() {
    let temp_dir = TempDir::new().unwrap();
    let file_path = create_test_file(
        temp_dir.path(),
        "test.json",
        r#"{"name": "test", "value": 42}"#,
    );

    let output = hew_binary()
        .args(&["eval", file_path.to_str().unwrap()])
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("name"));
    assert!(stdout.contains("test"));
    assert!(stdout.contains("42"));
}

#[test]
fn test_eval_hew_unquoted_keys() {
    let temp_dir = TempDir::new().unwrap();
    let file_path = create_test_file(
        temp_dir.path(),
        "test.hew",
        r#"{name: "test", value: 42}"#,
    );

    let output = hew_binary()
        .args(&["eval", file_path.to_str().unwrap()])
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("name"));
    assert!(stdout.contains("test"));
    assert!(stdout.contains("42"));
}

#[test]
fn test_eval_with_comments() {
    let temp_dir = TempDir::new().unwrap();
    let file_path = create_test_file(
        temp_dir.path(),
        "test.hew",
        r#"{
    // This is a line comment
    name: "test",
    /* This is a block comment */
    value: 42
}"#,
    );

    let output = hew_binary()
        .args(&["eval", file_path.to_str().unwrap()])
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("name"));
    assert!(stdout.contains("test"));
    assert!(stdout.contains("42"));
    // Comments should be stripped from JSON output
    assert!(!stdout.contains("comment"));
}

#[test]
fn test_eval_with_variables() {
    let temp_dir = TempDir::new().unwrap();
    let file_path = create_test_file(
        temp_dir.path(),
        "test.hew",
        r#"port = 8080
host = "localhost"
{
    server: {
        host: host,
        port: port
    }
}"#,
    );

    let output = hew_binary()
        .args(&["eval", file_path.to_str().unwrap()])
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("localhost"));
    assert!(stdout.contains("8080"));
    assert!(stdout.contains("server"));
}

#[test]
fn test_eval_pretty_format() {
    let temp_dir = TempDir::new().unwrap();
    let file_path = create_test_file(
        temp_dir.path(),
        "test.hew",
        r#"{name: "test", value: 42}"#,
    );

    let output = hew_binary()
        .args(&["eval", "--pretty", file_path.to_str().unwrap()])
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    // Pretty format should have newlines and indentation
    assert!(stdout.contains("{\n"));
    assert!(stdout.contains("  "));
}

#[test]
fn test_eval_compact_format() {
    let temp_dir = TempDir::new().unwrap();
    let file_path = create_test_file(
        temp_dir.path(),
        "test.hew",
        r#"{name: "test", value: 42}"#,
    );

    let output = hew_binary()
        .args(&["eval", "--format", "compact", file_path.to_str().unwrap()])
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    // Compact format should have no extra whitespace
    assert!(!stdout.contains("  "));
    assert!(!stdout.contains("\n  "));
}

#[test]
fn test_eval_nonexistent_file() {
    let output = hew_binary()
        .args(&["eval", "nonexistent.hew"])
        .output()
        .expect("Failed to execute command");

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("File not found"));
}

#[test]
fn test_validate_valid_file() {
    let temp_dir = TempDir::new().unwrap();
    let file_path = create_test_file(
        temp_dir.path(),
        "test.hew",
        r#"{name: "test", value: 42}"#,
    );

    let output = hew_binary()
        .args(&["validate", file_path.to_str().unwrap()])
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
}

#[test]
fn test_validate_invalid_file() {
    let temp_dir = TempDir::new().unwrap();
    let file_path = create_test_file(
        temp_dir.path(),
        "test.hew",
        r#"{name: "test", value: 42"#, // Missing closing brace
    );

    let output = hew_binary()
        .args(&["validate", file_path.to_str().unwrap()])
        .output()
        .expect("Failed to execute command");

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("Validation failed") || stderr.contains("Failed to parse"));
}

#[test]
fn test_validate_verbose() {
    let temp_dir = TempDir::new().unwrap();
    let file_path = create_test_file(
        temp_dir.path(),
        "test.hew",
        r#"{name: "test", value: 42}"#,
    );

    let output = hew_binary()
        .args(&["validate", "--verbose", file_path.to_str().unwrap()])
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("Validating file"));
    assert!(stdout.contains("File size"));
    assert!(stdout.contains("valid Hew syntax"));
}

#[test]
fn test_format_basic() {
    let temp_dir = TempDir::new().unwrap();
    let file_path = create_test_file(
        temp_dir.path(),
        "test.hew",
        r#"{name:"test",value:42}"#, // No spaces
    );

    let output = hew_binary()
        .args(&["format", file_path.to_str().unwrap()])
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    // Formatted output should have proper spacing
    assert!(stdout.contains("name: "));
    assert!(stdout.contains("value: "));
}

#[test]
fn test_format_compact() {
    let temp_dir = TempDir::new().unwrap();
    let file_path = create_test_file(
        temp_dir.path(),
        "test.hew",
        r#"{
    name: "test",
    value: 42
}"#,
    );

    let output = hew_binary()
        .args(&["format", "--compact", file_path.to_str().unwrap()])
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    // Compact format should minimize whitespace
    assert!(!stdout.contains("\n    "));
}

#[test]
fn test_format_with_comments() {
    let temp_dir = TempDir::new().unwrap();
    let file_path = create_test_file(
        temp_dir.path(),
        "test.hew",
        r#"// This is a comment
{
    name: "test",
    value: 42
}"#,
    );

    let output = hew_binary()
        .args(&["format", file_path.to_str().unwrap()])
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    // Comments should be preserved in non-compact format
    assert!(stdout.contains("// This is a comment"));
}

#[test]
fn test_format_compact_strips_comments() {
    let temp_dir = TempDir::new().unwrap();
    let file_path = create_test_file(
        temp_dir.path(),
        "test.hew",
        r#"// This is a comment
{
    name: "test",
    value: 42
}"#,
    );

    let output = hew_binary()
        .args(&["format", "--compact", file_path.to_str().unwrap()])
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    // Comments should be stripped in compact format
    assert!(!stdout.contains("comment"));
}

#[test]
fn test_format_to_file() {
    let temp_dir = TempDir::new().unwrap();
    let input_path = create_test_file(
        temp_dir.path(),
        "input.hew",
        r#"{name:"test",value:42}"#,
    );
    let output_path = temp_dir.path().join("output.hew");

    let output = hew_binary()
        .args(&[
            "format",
            input_path.to_str().unwrap(),
            "--output",
            output_path.to_str().unwrap(),
        ])
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
    assert!(output_path.exists());

    let formatted_content = fs::read_to_string(&output_path).unwrap();
    assert!(formatted_content.contains("name: "));
    assert!(formatted_content.contains("value: "));
}

#[test]
fn test_format_color_output() {
    let temp_dir = TempDir::new().unwrap();
    let file_path = create_test_file(
        temp_dir.path(),
        "test.hew",
        r#"{name: "test", value: 42}"#,
    );

    let output = hew_binary()
        .args(&["format", "--color", file_path.to_str().unwrap()])
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    // Color output should contain ANSI escape codes
    assert!(stdout.contains("\x1b["));
}

#[test]
fn test_no_subcommand_shows_help() {
    let output = hew_binary()
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("hew"));
    assert!(stdout.contains("USAGE"));
    assert!(stdout.contains("SUBCOMMANDS"));
    assert!(stdout.contains("eval"));
    assert!(stdout.contains("validate"));
    assert!(stdout.contains("format"));
}

#[test]
fn test_eval_with_object_variables() {
    let temp_dir = TempDir::new().unwrap();
    let file_path = create_test_file(
        temp_dir.path(),
        "test.hew",
        r#"config = {host: "localhost", port: 8080}
{
    server: config
}"#,
    );

    let output = hew_binary()
        .args(&["eval", file_path.to_str().unwrap()])
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("localhost"));
    assert!(stdout.contains("8080"));
    assert!(stdout.contains("server"));
}

#[test]
fn test_eval_with_array_variables() {
    let temp_dir = TempDir::new().unwrap();
    let file_path = create_test_file(
        temp_dir.path(),
        "test.hew",
        r#"items = ["apple", "banana", "cherry"]
{
    fruits: items
}"#,
    );

    let output = hew_binary()
        .args(&["eval", file_path.to_str().unwrap()])
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("apple"));
    assert!(stdout.contains("banana"));
    assert!(stdout.contains("cherry"));
    assert!(stdout.contains("fruits"));
}

#[test]
fn test_eval_with_format_function() {
    let temp_dir = TempDir::new().unwrap();
    let file_path = create_test_file(
        temp_dir.path(),
        "test.hew",
        r#"format("Hello, {}", "world")"#,
    );

    let output = hew_binary()
        .args(&["eval", file_path.to_str().unwrap()])
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("Hello, world"));
}

#[test]
fn test_eval_with_function_in_object() {
    let temp_dir = TempDir::new().unwrap();
    let file_path = create_test_file(
        temp_dir.path(),
        "test.hew",
        r#"{
    greeting: format("Hello, {}", "Alice"),
    count: format("Count: {}", 42)
}"#,
    );

    let output = hew_binary()
        .args(&["eval", file_path.to_str().unwrap()])
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("Hello, Alice"));
    assert!(stdout.contains("Count: 42"));
}

#[test]
fn test_eval_with_function_and_variables() {
    let temp_dir = TempDir::new().unwrap();
    let file_path = create_test_file(
        temp_dir.path(),
        "test.hew",
        r#"name = "Bob"
age = 30
{
    message: format("{} is {} years old", name, age)
}"#,
    );

    let output = hew_binary()
        .args(&["eval", file_path.to_str().unwrap()])
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("Bob is 30 years old"));
}

#[test]
fn test_format_function_call() {
    let temp_dir = TempDir::new().unwrap();
    let file_path = create_test_file(
        temp_dir.path(),
        "test.hew",
        r#"format("Test: {}", "value")"#,
    );

    let output = hew_binary()
        .args(&["format", file_path.to_str().unwrap()])
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("format"));
    assert!(stdout.contains("Test: {}"));
    assert!(stdout.contains("value"));
}