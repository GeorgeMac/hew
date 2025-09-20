use hew::parse_json;

fn main() {
    let input = r#"{"first": 1, "second": 2, "third": 3}"#;
    println!("Input: {}", input);

    let result = parse_json(input).unwrap();
    println!("Parsed result: {:?}", result);

    let json_compact = serde_json::to_string(&result).unwrap();
    println!("Compact JSON: {}", json_compact);

    let json_pretty = serde_json::to_string_pretty(&result).unwrap();
    println!("Pretty JSON:\n{}", json_pretty);

    // Check the position in output
    println!("\nChecking positions in compact JSON:");
    println!("  'first' position: {:?}", json_compact.find("first"));
    println!("  'second' position: {:?}", json_compact.find("second"));
    println!("  'third' position: {:?}", json_compact.find("third"));

    if let hew::Value::Object(map) = &result {
        println!("\nKeys in IndexMap order:");
        for (i, key) in map.keys().enumerate() {
            println!("  {}: {}", i, key);
        }
    }
}