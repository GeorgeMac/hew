use hew::parse_json;

fn main() {
    println!("Testing comment parsing");
    println!("=======================\n");

    let valid_examples = vec![
        (
            "Simple comment",
            r#"{
    // This is a comment
    name: "John"
}"#,
        ),
        (
            "Inline comment with proper closing",
            r#"{name: "John", age: 30 // inline comment
}"#,
        ),
        (
            "Multiple comments",
            r#"{
    // Configuration object
    name: "John", // user name
    age: 30       // user age
}"#,
        ),
        (
            "Block comment",
            r#"{name: "John", /* block comment */ age: 30}"#,
        ),
        (
            "Mixed comments",
            r#"{
    /* Configuration start */
    name: "John", // user name
    /* user details */
    age: 30
    // end of config
}"#,
        ),
    ];

    let invalid_examples = vec![
        (
            "Inline comment consuming closing brace (invalid)",
            r#"{name: "John", age: 30 // comment}"#,
        ),
        (
            "Unterminated block comment (invalid)",
            r#"{name: "John", /* unterminated comment
    age: 30
}"#,
        ),
    ];

    println!("=== VALID EXAMPLES (should parse successfully) ===\n");
    for (description, input) in valid_examples {
        println!("=== {} ===", description);
        println!("Input:");
        println!("{}", input);
        println!("\nResult:");

        match parse_json(input) {
            Ok(value) => {
                println!("✓ Parsed successfully: {:#?}", value);
            }
            Err(error) => {
                println!("✗ Unexpected parse error: {}", error);
            }
        }
        println!("\n{}\n", "-".repeat(50));
    }

    println!("=== INVALID EXAMPLES (should fail to parse) ===\n");
    for (description, input) in invalid_examples {
        println!("=== {} ===", description);
        println!("Input:");
        println!("{}", input);
        println!("\nResult:");

        match parse_json(input) {
            Ok(value) => {
                println!("✗ Unexpected success (should have failed): {:#?}", value);
            }
            Err(error) => {
                println!("✓ Correctly failed to parse: {}", error);
            }
        }
        println!("\n{}\n", "-".repeat(50));
    }
}