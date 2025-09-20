use hew::parse_json;

fn main() {
    let examples = vec![
        r#"null"#,
        r#"true"#,
        r#"false"#,
        r#"42"#,
        r#"3.14"#,
        r#""hello world""#,
        r#"[]"#,
        r#"[1, 2, 3]"#,
        r#"{}"#,
        r#"{"name": "John", "age": 30}"#,
        r#"{"valid": "hue", "also": ["valid", "hue"]}"#,
        r#"{
            "name": "Hew Language",
            "version": "0.1.0",
            "features": [
                "JSON superset",
                "Gradual typing",
                "Type definitions"
            ],
            "config": {
                "strict": false,
                "debug": true
            }
        }"#,
    ];

    println!("Hew JSON Parser Examples");
    println!("========================\n");

    for (i, example) in examples.iter().enumerate() {
        println!("Example {}: {}", i + 1, example);

        match parse_json(example) {
            Ok(value) => {
                println!("✓ Parsed successfully: {:#?}", value);
            }
            Err(error) => {
                println!("✗ Parse error: {}", error);
            }
        }

        println!();
    }
}