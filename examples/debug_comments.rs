use hew::parse_json;

fn main() {
    println!("Debug comment parsing");
    println!("====================\n");

    let test_cases = vec![
        r#"{name: "John"}"#,
        r#"{name: "John" // comment}"#,
        r#"{name: "John", age: 30}"#,
        r#"{name: "John", age: 30 // comment}"#,
        r#"30 // comment"#,
    ];

    for (i, input) in test_cases.iter().enumerate() {
        println!("Test {}: {}", i + 1, input);
        match parse_json(input) {
            Ok(value) => println!("✓ Success: {:#?}", value),
            Err(error) => println!("✗ Error: {}", error),
        }
        println!();
    }
}