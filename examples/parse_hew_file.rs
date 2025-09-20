use hew::parse_json;
use std::fs;

fn main() {
    println!("Parsing sample.hew file");
    println!("=======================\n");

    match fs::read_to_string("examples/sample.hew") {
        Ok(content) => {
            println!("File content:");
            println!("{}", content);
            println!("\n{}", "=".repeat(50));
            println!("Parsing result:\n");

            match parse_json(&content) {
                Ok(value) => {
                    println!("✓ Successfully parsed sample.hew!");
                    println!("\nParsed structure:");
                    println!("{:#?}", value);
                }
                Err(error) => {
                    println!("✗ Parse error: {}", error);
                }
            }
        }
        Err(error) => {
            println!("Error reading file: {}", error);
        }
    }
}