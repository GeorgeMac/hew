use clap::{Parser, Subcommand};
use hew::{parse_json, parse_document, evaluate_document, Value, Document};
use std::fs;
use std::path::PathBuf;
use std::process;

// ANSI color codes
const RESET: &str = "\x1b[0m";
const GREEN: &str = "\x1b[32m";
const YELLOW: &str = "\x1b[33m";
const BLUE: &str = "\x1b[34m";
const MAGENTA: &str = "\x1b[35m";
const CYAN: &str = "\x1b[36m";
const GRAY: &str = "\x1b[90m";

#[derive(Parser)]
#[command(name = "hew")]
#[command(about = "A configuration language that's a JSON superset with gradual typing")]
#[command(version = "0.1.0")]
#[command(author = "George Mac")]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Evaluate a Hew file and output JSON
    Eval {
        /// Path to the .hew or .json file to evaluate
        #[arg(value_name = "FILE")]
        file: PathBuf,

        /// Pretty-print the JSON output
        #[arg(short, long)]
        pretty: bool,

        /// Output format
        #[arg(short, long, value_enum, default_value_t = OutputFormat::Json)]
        format: OutputFormat,
    },
    /// Validate a Hew file for syntax errors
    Validate {
        /// Path to the .hew or .json file to validate
        #[arg(value_name = "FILE")]
        file: PathBuf,

        /// Show verbose output during validation
        #[arg(short, long)]
        verbose: bool,
    },
    /// Format a Hew file with standardized formatting
    Format {
        /// Path to the .hew or .json file to format
        #[arg(value_name = "FILE")]
        file: PathBuf,

        /// Output to file instead of stdout
        #[arg(short, long)]
        output: Option<PathBuf>,

        /// Use compact formatting (minimal whitespace)
        #[arg(short, long)]
        compact: bool,

        /// Enable colorized output with ANSI escape codes
        #[arg(long)]
        color: bool,
    },
}

#[derive(clap::ValueEnum, Clone)]
enum OutputFormat {
    /// Standard JSON output
    Json,
    /// Compact JSON output (no whitespace)
    Compact,
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Some(Commands::Eval { file, pretty, format }) => {
            if let Err(e) = eval_command(&file, pretty, format) {
                eprintln!("Error: {}", e);
                process::exit(1);
            }
        }
        Some(Commands::Validate { file, verbose }) => {
            if let Err(e) = validate_command(&file, verbose) {
                eprintln!("Error: {}", e);
                process::exit(1);
            }
        }
        Some(Commands::Format { file, output, compact, color }) => {
            if let Err(e) = format_command(&file, output.as_ref(), compact, color) {
                eprintln!("Error: {}", e);
                process::exit(1);
            }
        }
        None => {
            // Print help when no subcommand is provided
            print_help();
        }
    }
}

fn eval_command(file_path: &PathBuf, pretty: bool, format: OutputFormat) -> Result<(), Box<dyn std::error::Error>> {
    // Check if file exists
    if !file_path.exists() {
        return Err(format!("File not found: {}", file_path.display()).into());
    }

    // Check file extension
    if let Some(extension) = file_path.extension() {
        if extension != "hew" && extension != "json" {
            eprintln!("Warning: Expected .hew or .json file extension, got .{}", extension.to_string_lossy());
        }
    } else {
        eprintln!("Warning: No file extension detected, expected .hew or .json");
    }

    // Read file contents
    let contents = fs::read_to_string(file_path)
        .map_err(|e| format!("Failed to read file: {}", e))?;

    // Parse the Hew content with variable support
    let value = {
        let document = parse_document(&contents)
            .map_err(|e| format!("Failed to parse Hew file: {}", e))?;
        evaluate_document(&document)
            .map_err(|e| format!("Failed to evaluate variables: {}", e))?
    };

    // Convert to JSON string
    let json_output = match (pretty, format) {
        (true, _) => serde_json::to_string_pretty(&value)?,
        (false, OutputFormat::Json) => serde_json::to_string(&value)?,
        (false, OutputFormat::Compact) => serde_json::to_string(&value)?,
    };

    // Output the result
    println!("{}", json_output);

    Ok(())
}

fn validate_command(file_path: &PathBuf, verbose: bool) -> Result<(), Box<dyn std::error::Error>> {
    // Check if file exists
    if !file_path.exists() {
        return Err(format!("File not found: {}", file_path.display()).into());
    }

    // Check file extension
    if let Some(extension) = file_path.extension() {
        if extension != "hew" && extension != "json" {
            if verbose {
                eprintln!("Warning: Expected .hew or .json file extension, got .{}", extension.to_string_lossy());
            }
        }
    } else {
        if verbose {
            eprintln!("Warning: No file extension detected, expected .hew or .json");
        }
    }

    // Read file contents
    let contents = fs::read_to_string(file_path)
        .map_err(|e| format!("Failed to read file: {}", e))?;

    if verbose {
        println!("Validating file: {}", file_path.display());
        println!("File size: {} bytes", contents.len());
    }

    // Parse and validate the Hew content with variable support
    match parse_document(&contents).and_then(|doc| evaluate_document(&doc)) {
        Ok(_) => {
            if verbose {
                println!("✓ File is valid Hew syntax with variables resolved");
            }
            Ok(())
        }
        Err(e) => {
            if verbose {
                eprintln!("✗ Validation failed:");
                eprintln!("  {}", e);
            } else {
                eprintln!("{}", e);
            }
            Err(format!("Validation failed").into())
        }
    }
}

fn format_command(file_path: &PathBuf, output_file: Option<&PathBuf>, compact: bool, color: bool) -> Result<(), Box<dyn std::error::Error>> {
    // Check if file exists
    if !file_path.exists() {
        return Err(format!("File not found: {}", file_path.display()).into());
    }

    // Check file extension
    if let Some(extension) = file_path.extension() {
        if extension != "hew" && extension != "json" {
            eprintln!("Warning: Expected .hew or .json file extension, got .{}", extension.to_string_lossy());
        }
    } else {
        eprintln!("Warning: No file extension detected, expected .hew or .json");
    }

    // Read file contents
    let contents = fs::read_to_string(file_path)
        .map_err(|e| format!("Failed to read file: {}", e))?;

    // Format the output
    let formatted_output = if compact {
        // For compact mode, use the old parser that strips comments
        let value = parse_json(&contents)
            .map_err(|e| format!("Failed to parse Hew file: {}", e))?;
        format_hew_compact(&value, color)
    } else {
        // For pretty mode, use the new document parser that preserves comments
        let document = parse_document(&contents)
            .map_err(|e| format!("Failed to parse Hew file: {}", e))?;
        format_document_pretty(&document, color)
    };

    // Write output
    if let Some(output_path) = output_file {
        fs::write(output_path, formatted_output)
            .map_err(|e| format!("Failed to write output file: {}", e))?;
        eprintln!("Formatted output written to: {}", output_path.display());
    } else {
        print!("{}", formatted_output);
    }

    Ok(())
}

fn format_document_pretty(document: &Document, color: bool) -> String {
    let mut result = String::new();

    for item in &document.items {
        match item {
            Value::LineComment(content) => {
                if color {
                    result.push_str(&format!("{}// {}{}\n", GRAY, content, RESET));
                } else {
                    result.push_str(&format!("// {}\n", content));
                }
            }
            Value::BlockComment(content) => {
                if color {
                    result.push_str(&format!("{}/* {} */{}\n", GRAY, content, RESET));
                } else {
                    result.push_str(&format!("/* {} */\n", content));
                }
            }
            _ => {
                result.push_str(&format_value(item, 0, false, color));
                result.push('\n');
            }
        }
    }

    // Remove trailing newline if present
    if result.ends_with('\n') {
        result.pop();
    }

    result
}

fn format_hew_compact(value: &Value, color: bool) -> String {
    format_value(value, 0, true, color)
}

fn format_value(value: &Value, indent_level: usize, compact: bool, color: bool) -> String {
    match value {
        Value::Null => {
            if color {
                format!("{MAGENTA}null{RESET}")
            } else {
                "null".to_string()
            }
        }
        Value::Bool(b) => {
            if color {
                format!("{YELLOW}{}{RESET}", b)
            } else {
                b.to_string()
            }
        }
        Value::Number(n) => {
            let formatted = if n.fract() == 0.0 {
                format!("{}", *n as i64)
            } else {
                n.to_string()
            };
            if color {
                format!("{CYAN}{}{RESET}", formatted)
            } else {
                formatted
            }
        }
        Value::String(s) => {
            let escaped = escape_string(s);
            if color {
                format!("{GREEN}\"{}\"{RESET}", escaped)
            } else {
                format!("\"{}\"", escaped)
            }
        }
        Value::Array(arr) => format_array(arr, indent_level, compact, color),
        Value::Object(obj) => format_object(obj, indent_level, compact, color),
        Value::LineComment(content) => {
            if compact {
                String::new() // Strip comments in compact mode
            } else if color {
                format!("{GRAY}// {}{RESET}", content)
            } else {
                format!("// {}", content)
            }
        }
        Value::BlockComment(content) => {
            if compact {
                String::new() // Strip comments in compact mode
            } else if color {
                format!("{GRAY}/* {} */{RESET}", content)
            } else {
                format!("/* {} */", content)
            }
        }
        Value::VariableAssignment(name, value) => {
            if compact {
                format!("{}={}", name, format_value(value, indent_level, compact, color))
            } else if color {
                format!("{MAGENTA}{}{RESET} = {}", name, format_value(value, indent_level, compact, color))
            } else {
                format!("{} = {}", name, format_value(value, indent_level, compact, color))
            }
        }
        Value::VariableReference(name) => {
            if color {
                format!("{MAGENTA}{}{RESET}", name)
            } else {
                name.clone()
            }
        }
    }
}

fn format_array(arr: &[Value], indent_level: usize, compact: bool, color: bool) -> String {
    if arr.is_empty() {
        return "[]".to_string();
    }

    if compact {
        let items: Vec<String> = arr.iter()
            .map(|v| format_value(v, indent_level + 1, compact, color))
            .collect();
        if color {
            format!("[{}]", items.join(","))
        } else {
            format!("[{}]", items.join(","))
        }
    } else {
        let indent = "    ".repeat(indent_level);
        let item_indent = "    ".repeat(indent_level + 1);
        let items: Vec<String> = arr.iter()
            .map(|v| format!("{}{}", item_indent, format_value(v, indent_level + 1, compact, color)))
            .collect();
        if color {
            format!("[\n{}\n{}]", items.join(",\n"), indent)
        } else {
            format!("[\n{}\n{}]", items.join(",\n"), indent)
        }
    }
}

fn format_object(obj: &indexmap::IndexMap<String, Value>, indent_level: usize, compact: bool, color: bool) -> String {
    if obj.is_empty() {
        return "{}".to_string();
    }

    if compact {
        let pairs: Vec<String> = obj.iter()
            .map(|(k, v)| {
                if v.is_variable_assignment() {
                    format_value(v, indent_level + 1, compact, color) // Variable assignments format themselves
                } else {
                    format!("{}:{}", format_key(k, color), format_value(v, indent_level + 1, compact, color))
                }
            })
            .collect();
        if color {
            format!("{{{}}}", pairs.join(","))
        } else {
            format!("{{{}}}", pairs.join(","))
        }
    } else {
        let indent = "    ".repeat(indent_level);
        let item_indent = "    ".repeat(indent_level + 1);
        let pairs: Vec<String> = obj.iter()
            .map(|(k, v)| {
                if v.is_variable_assignment() {
                    format!("{}{}", item_indent, format_value(v, indent_level + 1, compact, color)) // Variable assignments format themselves
                } else {
                    format!("{}{}: {}", item_indent, format_key(k, color), format_value(v, indent_level + 1, compact, color))
                }
            })
            .collect();
        if color {
            format!("{{\n{}\n{}}}", pairs.join(",\n"), indent)
        } else {
            format!("{{\n{}\n{}}}", pairs.join(",\n"), indent)
        }
    }
}

fn format_key(key: &str, color: bool) -> String {
    // Check if key needs quotes (if it's not a valid identifier)
    if is_valid_unquoted_key(key) {
        if color {
            format!("{BLUE}{}{RESET}", key)
        } else {
            key.to_string()
        }
    } else {
        let escaped = escape_string(key);
        if color {
            format!("{BLUE}\"{}\"{RESET}", escaped)
        } else {
            format!("\"{}\"", escaped)
        }
    }
}

fn is_valid_unquoted_key(key: &str) -> bool {
    if key.is_empty() {
        return false;
    }

    let first_char = key.chars().next().unwrap();
    if !(first_char.is_alphabetic() || first_char == '_' || first_char == '$') {
        return false;
    }

    key.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '$')
}

fn escape_string(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '"' => "\\\"".to_string(),
            '\\' => "\\\\".to_string(),
            '\n' => "\\n".to_string(),
            '\r' => "\\r".to_string(),
            '\t' => "\\t".to_string(),
            '\u{08}' => "\\b".to_string(),
            '\u{0C}' => "\\f".to_string(),
            c if c.is_control() => format!("\\u{:04x}", c as u32),
            c => c.to_string(),
        })
        .collect()
}



fn print_help() {
    println!("hew {}", env!("CARGO_PKG_VERSION"));
    println!("{}", env!("CARGO_PKG_DESCRIPTION"));
    println!();
    println!("USAGE:");
    println!("    hew <SUBCOMMAND>");
    println!();
    println!("SUBCOMMANDS:");
    println!("    eval       Evaluate a Hew file and output JSON");
    println!("    validate   Validate a Hew file for syntax errors");
    println!("    format     Format a Hew file with standardized formatting");
    println!("    help       Print this message or the help of the given subcommand(s)");
    println!();
    println!("Run 'hew <SUBCOMMAND> --help' for more information on a subcommand.");
    println!();
    println!("EXAMPLES:");
    println!("    hew eval config.hew              # Evaluate and output JSON");
    println!("    hew eval config.json             # JSON files also supported");
    println!("    hew eval config.hew --pretty     # Pretty-print JSON output");
    println!("    hew eval config.hew --format compact  # Compact JSON output");
    println!("    hew validate config.hew          # Validate syntax only");
    println!("    hew validate config.hew --verbose # Validate with detailed output");
    println!("    hew format config.hew            # Format with standard whitespace");
    println!("    hew format config.hew --compact  # Format with minimal whitespace");
    println!("    hew format config.hew --color    # Format with ANSI color codes");
    println!("    hew format config.hew -o out.hew # Format and save to file");
}
