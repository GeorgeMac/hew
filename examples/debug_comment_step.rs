use hew::parse_json;

fn main() {
    // Let's test step by step to see where the issue is
    let test = r#"{name: "John" // comment}"#;

    println!("Testing: {}", test);
    println!("Length: {}", test.len());

    // Let's see what characters are at the end
    for (i, c) in test.char_indices() {
        println!("Position {}: '{}' (ASCII: {})", i, c, c as u32);
    }

    match parse_json(test) {
        Ok(value) => println!("\n✓ Success: {:#?}", value),
        Err(error) => println!("\n✗ Error: {}", error),
    }

    // Let's try with explicit newline
    let test_with_newline = r#"{name: "John" // comment
}"#;
    println!("\n\nTesting with newline: {:?}", test_with_newline);
    match parse_json(test_with_newline) {
        Ok(value) => println!("✓ Success: {:#?}", value),
        Err(error) => println!("✗ Error: {}", error),
    }
}