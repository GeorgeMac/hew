use hew::parse_json;

fn main() {
    println!("Hew Comment Support Demonstration");
    println!("=================================\n");

    let examples = vec![
        (
            "Line Comments",
            r#"{
    // This is a line comment
    name: "John", // Inline comment
    age: 30
}"#,
        ),
        (
            "Block Comments",
            r#"{
    name: "Alice",
    /* This is a block comment */
    age: 25, /* inline block comment */
    active: true
}"#,
        ),
        (
            "Mixed Comments",
            r#"{
    // Configuration for user service
    service: {
        name: "user-service", // Service identifier
        /*
         * Multi-line block comment
         * explaining the configuration
         */
        port: 8080,
        endpoints: [
            "/users",     // User management
            "/profiles",  /* Profile management */
            "/auth"       // Authentication
        ]
    }
    // End of service config
}"#,
        ),
        (
            "Comments with Unquoted Keys",
            r#"{
    // Database settings
    database_host: "localhost",     // Host address
    database_port: 5432,           /* PostgreSQL port */
    "connection:pool": {            // Pool configuration
        min_size: 5,               // Minimum connections
        max_size: 20               /* Maximum connections */
    },
    // Feature flags
    feature_flags: {
        enable_caching: true,      // Enable Redis caching
        enable_logging: true,      /* Enable structured logging */
        debug_mode: false          // Production setting
    }
}"#,
        ),
        (
            "Comments at File Boundaries",
            r#"// File header comment
{
    version: "1.0",
    config: {
        timeout: 30
    }
}
// File footer comment"#,
        ),
    ];

    for (title, input) in examples {
        println!("=== {} ===", title);
        println!("Input:");
        println!("{}", input);
        println!("\nParsed Result:");

        match parse_json(input) {
            Ok(value) => {
                println!("✓ Successfully parsed!");
                println!("{:#?}", value);
            }
            Err(error) => {
                println!("✗ Parse error: {}", error);
            }
        }

        println!("\n{}\n", "=".repeat(60));
    }

    // Demonstrate comment syntax rules
    println!("=== Comment Syntax Rules ===");

    let invalid_examples = vec![
        (
            "Line comment consuming closing brace (INVALID)",
            r#"{name: "John" // this comment consumes the }}"#,
        ),
        (
            "Unterminated block comment (INVALID)",
            r#"{name: "John", /* unterminated comment
age: 30
}"#,
        ),
    ];

    for (title, input) in invalid_examples {
        println!("\n{}: {}", title, input);
        match parse_json(input) {
            Ok(_) => println!("✗ Unexpectedly succeeded (should fail)"),
            Err(_) => println!("✓ Correctly failed to parse"),
        }
    }

    println!("\n=== Comment Rules ===");
    println!("✓ Line comments (//) extend to end of line");
    println!("✓ Block comments (/* */) can span multiple lines");
    println!("✓ Comments can appear before/after any value");
    println!("✓ Inline comments require proper line termination");
    println!("✗ Line comments consume everything to end of line");
    println!("✗ Block comments must be properly terminated");
}