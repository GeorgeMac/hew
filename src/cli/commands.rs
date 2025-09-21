use crate::{parse_document, evaluate_document, parse_json};
use crate::cli::formatter::{format_document_pretty, format_hew_compact};
use std::fs;
use std::path::PathBuf;

pub fn eval_command(file_path: &PathBuf, pretty: bool, format: OutputFormat) -> Result<(), Box<dyn std::error::Error>> {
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

pub fn validate_command(file_path: &PathBuf, verbose: bool) -> Result<(), Box<dyn std::error::Error>> {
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

pub fn format_command(file_path: &PathBuf, output_file: Option<&PathBuf>, compact: bool, color: bool) -> Result<(), Box<dyn std::error::Error>> {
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

#[derive(clap::ValueEnum, Clone)]
pub enum OutputFormat {
    /// Standard JSON output
    Json,
    /// Compact JSON output (no whitespace)
    Compact,
}