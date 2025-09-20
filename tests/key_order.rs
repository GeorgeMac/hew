use hew::{parse_json, Value};
use indexmap::IndexMap;
use pretty_assertions::assert_eq;

#[test]
fn test_key_order_preservation() {
    let input = r#"{
        "zebra": "z comes first",
        "alpha": "a comes second",
        "middle": "m comes third",
        "beta": "b comes fourth"
    }"#;

    let result = parse_json(input).unwrap();

    // Create expected IndexMap with specific order
    let mut expected = IndexMap::new();
    expected.insert("zebra".to_string(), Value::String("z comes first".to_string()));
    expected.insert("alpha".to_string(), Value::String("a comes second".to_string()));
    expected.insert("middle".to_string(), Value::String("m comes third".to_string()));
    expected.insert("beta".to_string(), Value::String("b comes fourth".to_string()));

    assert_eq!(result, Value::Object(expected));

    // Test that the order is preserved when serializing to JSON
    let json_output = serde_json::to_string(&result).unwrap();
    assert!(json_output.find("zebra").unwrap() < json_output.find("alpha").unwrap());
    assert!(json_output.find("alpha").unwrap() < json_output.find("middle").unwrap());
    assert!(json_output.find("middle").unwrap() < json_output.find("beta").unwrap());
}

#[test]
fn test_nested_key_order_preservation() {
    let input = r#"{
        "outer_z": {
            "inner_c": "third",
            "inner_a": "first",
            "inner_b": "second"
        },
        "outer_a": "first outer"
    }"#;

    let result = parse_json(input).unwrap();

    // Verify the structure matches our expectations
    if let Value::Object(outer_map) = &result {
        let keys: Vec<&String> = outer_map.keys().collect();
        assert_eq!(keys, vec!["outer_z", "outer_a"]); // Order should be preserved

        if let Some(Value::Object(inner_map)) = outer_map.get("outer_z") {
            let inner_keys: Vec<&String> = inner_map.keys().collect();
            assert_eq!(inner_keys, vec!["inner_c", "inner_a", "inner_b"]); // Order should be preserved
        } else {
            panic!("Expected inner object not found");
        }
    } else {
        panic!("Expected outer object not found");
    }
}

#[test]
fn test_unquoted_key_order_preservation() {
    let input = r#"{
        zebra_key: "z first",
        alpha_key: "a second",
        middle_key: "m third"
    }"#;

    let result = parse_json(input).unwrap();

    if let Value::Object(map) = &result {
        let keys: Vec<&String> = map.keys().collect();
        assert_eq!(keys, vec!["zebra_key", "alpha_key", "middle_key"]);
    } else {
        panic!("Expected object not found");
    }

    // Test JSON serialization preserves order
    let json_output = serde_json::to_string(&result).unwrap();
    assert!(json_output.find("zebra_key").unwrap() < json_output.find("alpha_key").unwrap());
    assert!(json_output.find("alpha_key").unwrap() < json_output.find("middle_key").unwrap());
}

#[test]
fn test_mixed_quoted_unquoted_key_order() {
    let input = r#"{
        "quoted_first": "first",
        unquoted_second: "second",
        "quoted:third": "third",
        unquoted_fourth: "fourth"
    }"#;

    let result = parse_json(input).unwrap();

    if let Value::Object(map) = &result {
        let keys: Vec<&String> = map.keys().collect();
        assert_eq!(keys, vec!["quoted_first", "unquoted_second", "quoted:third", "unquoted_fourth"]);
    } else {
        panic!("Expected object not found");
    }
}