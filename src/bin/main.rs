use clap::{Parser, Subcommand};
use hew::cli::{eval_command, validate_command, format_command, OutputFormat};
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