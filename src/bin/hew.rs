use clap::{Parser, Subcommand};
use hew::parse_json;
use std::fs;
use std::path::PathBuf;
use std::process;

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

    // Parse the Hew content
    let value = parse_json(&contents)
        .map_err(|e| format!("Failed to parse Hew file: {}", e))?;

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

    // Parse the Hew content (validation)
    match parse_json(&contents) {
        Ok(_) => {
            if verbose {
                println!("✓ File is valid Hew syntax");
            }
            Ok(())
        }
        Err(e) => {
            if verbose {
                eprintln!("✗ Validation failed:");
                eprintln!("  {}", e);
            } else {
                eprintln!("Invalid: {}", e);
            }
            Err(format!("Validation failed: {}", e).into())
        }
    }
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
}
