use hew::parse_json;

fn main() {
    println!("Hew Unquoted Keys Examples");
    println!("==========================\n");

    let examples = vec![
        // Basic unquoted keys
        ("Basic unquoted keys", r#"{name: "John", age: 30, active: true}"#),

        // Mixed quoted and unquoted
        ("Mixed keys", r#"{name: "John", "special:key": "value", user_id: 123}"#),

        // Underscores and dollar signs
        ("Special identifiers", r#"{first_name: "John", $id: 456, _private: "hidden"}"#),

        // Complex nested structure
        ("Nested structure", r#"{
            user: {
                name: "Alice",
                profile: {
                    age: 28,
                    "email:address": "alice@example.com",
                    preferences: {
                        theme: "dark",
                        notifications: true
                    }
                }
            },
            config: {
                debug: false,
                timeout: 5000,
                endpoints: ["api.example.com", "backup.example.com"]
            }
        }"#),

        // Configuration-like example
        ("Config example", r#"{
            database: {
                host: "localhost",
                port: 5432,
                name: "myapp",
                "connection:pool": {
                    min: 5,
                    max: 20
                }
            },
            server: {
                host: "0.0.0.0",
                port: 8080,
                ssl: true
            },
            features: ["auth", "logging", "metrics"]
        }"#),

        // Hew-style configuration
        ("Hew style", r#"{
            valid: "hue",
            also: ["valid", "hue"],
            settings: {
                strict_mode: false,
                auto_format: true,
                file_extensions: [".hew", ".json"]
            }
        }"#),

        // Edge cases with quotes when needed
        ("Special characters requiring quotes", r#"{
            normal_key: "value",
            "key with spaces": "needs quotes",
            "key:with:colons": "needs quotes",
            "key-with-dashes": "needs quotes",
            "key.with.dots": "needs quotes",
            number_key123: "valid unquoted"
        }"#),
    ];

    for (description, input) in examples {
        println!("=== {} ===", description);
        println!("Input:");
        println!("{}", input);
        println!("\nParsed result:");

        match parse_json(input) {
            Ok(value) => {
                println!("✓ Success: {:#?}", value);
            }
            Err(error) => {
                println!("✗ Error: {}", error);
            }
        }
        println!("\n{}\n", "-".repeat(50));
    }

    // Demonstrate the difference between valid and invalid identifiers
    println!("=== Identifier Rules ===");
    println!("Valid unquoted keys:");
    let valid_keys = vec![
        "name",
        "firstName",
        "first_name",
        "_private",
        "$special",
        "key123",
        "API_KEY",
        "$_internal_123",
    ];

    for key in valid_keys {
        let input = format!(r#"{{{}: "value"}}"#, key);
        match parse_json(&input) {
            Ok(_) => println!("✓ {}", key),
            Err(_) => println!("✗ {}", key),
        }
    }

    println!("\nKeys requiring quotes:");
    let special_keys = vec![
        "key with spaces",
        "key:with:colons",
        "key-with-dashes",
        "key.with.dots",
        "123number",  // starts with number
        "",           // empty
    ];

    for key in special_keys {
        let input = format!(r#"{{"{key}": "value"}}"#);
        match parse_json(&input) {
            Ok(_) => println!("✓ \"{}\"", key),
            Err(_) => println!("✗ \"{}\"", key),
        }
    }
}