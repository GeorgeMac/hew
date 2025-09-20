use hew::{parse_json, Value};
use indexmap::IndexMap;
use pretty_assertions::assert_eq;

#[test]
fn test_simple_unquoted_keys() {
    let input = r#"{name: "John", age: 30}"#;
    let result = parse_json(input).unwrap();

    let mut expected = IndexMap::new();
    expected.insert("name".to_string(), Value::String("John".to_string()));
    expected.insert("age".to_string(), Value::Number(30.0));

    assert_eq!(result, Value::Object(expected));
}

#[test]
fn test_mixed_quoted_and_unquoted_keys() {
    let input = r#"{name: "John", "special:key": "value", age: 30}"#;
    let result = parse_json(input).unwrap();

    let mut expected = IndexMap::new();
    expected.insert("name".to_string(), Value::String("John".to_string()));
    expected.insert("special:key".to_string(), Value::String("value".to_string()));
    expected.insert("age".to_string(), Value::Number(30.0));

    assert_eq!(result, Value::Object(expected));
}

#[test]
fn test_unquoted_keys_with_underscores() {
    let input = r#"{first_name: "John", last_name: "Doe", user_id: 123}"#;
    let result = parse_json(input).unwrap();

    let mut expected = IndexMap::new();
    expected.insert("first_name".to_string(), Value::String("John".to_string()));
    expected.insert("last_name".to_string(), Value::String("Doe".to_string()));
    expected.insert("user_id".to_string(), Value::Number(123.0));

    assert_eq!(result, Value::Object(expected));
}

#[test]
fn test_unquoted_keys_with_dollar_signs() {
    let input = r#"{$special: "value", _private: "hidden", $id123: 456}"#;
    let result = parse_json(input).unwrap();

    let mut expected = IndexMap::new();
    expected.insert("$special".to_string(), Value::String("value".to_string()));
    expected.insert("_private".to_string(), Value::String("hidden".to_string()));
    expected.insert("$id123".to_string(), Value::Number(456.0));

    assert_eq!(result, Value::Object(expected));
}

#[test]
fn test_nested_objects_with_unquoted_keys() {
    let input = r#"{
        user: {
            name: "John",
            details: {
                age: 30,
                "email:address": "john@example.com"
            }
        },
        config: {
            debug: true,
            timeout: 5000
        }
    }"#;

    let result = parse_json(input).unwrap();

    let mut details = IndexMap::new();
    details.insert("age".to_string(), Value::Number(30.0));
    details.insert("email:address".to_string(), Value::String("john@example.com".to_string()));

    let mut user = IndexMap::new();
    user.insert("name".to_string(), Value::String("John".to_string()));
    user.insert("details".to_string(), Value::Object(details));

    let mut config = IndexMap::new();
    config.insert("debug".to_string(), Value::Bool(true));
    config.insert("timeout".to_string(), Value::Number(5000.0));

    let mut expected = IndexMap::new();
    expected.insert("user".to_string(), Value::Object(user));
    expected.insert("config".to_string(), Value::Object(config));

    assert_eq!(result, Value::Object(expected));
}

#[test]
fn test_unquoted_keys_with_arrays() {
    let input = r#"{
        items: ["apple", "banana", "cherry"],
        count: 3,
        active: true
    }"#;

    let result = parse_json(input).unwrap();

    let mut expected = IndexMap::new();
    expected.insert(
        "items".to_string(),
        Value::Array(vec![
            Value::String("apple".to_string()),
            Value::String("banana".to_string()),
            Value::String("cherry".to_string()),
        ]),
    );
    expected.insert("count".to_string(), Value::Number(3.0));
    expected.insert("active".to_string(), Value::Bool(true));

    assert_eq!(result, Value::Object(expected));
}

#[test]
fn test_empty_object_still_works() {
    let input = r#"{}"#;
    let result = parse_json(input).unwrap();
    assert_eq!(result, Value::Object(IndexMap::new()));
}

#[test]
fn test_quoted_keys_with_special_characters() {
    let input = r#"{
        "key:with:colons": "value1",
        "key with spaces": "value2",
        "key-with-dashes": "value3",
        "key.with.dots": "value4"
    }"#;

    let result = parse_json(input).unwrap();

    let mut expected = IndexMap::new();
    expected.insert("key:with:colons".to_string(), Value::String("value1".to_string()));
    expected.insert("key with spaces".to_string(), Value::String("value2".to_string()));
    expected.insert("key-with-dashes".to_string(), Value::String("value3".to_string()));
    expected.insert("key.with.dots".to_string(), Value::String("value4".to_string()));

    assert_eq!(result, Value::Object(expected));
}

#[test]
fn test_whitespace_around_unquoted_keys() {
    let input = r#"{  name  :  "John"  ,  age  :  30  }"#;
    let result = parse_json(input).unwrap();

    let mut expected = IndexMap::new();
    expected.insert("name".to_string(), Value::String("John".to_string()));
    expected.insert("age".to_string(), Value::Number(30.0));

    assert_eq!(result, Value::Object(expected));
}

#[test]
fn test_hew_example_from_readme() {
    // This should now work with unquoted keys
    let input = r#"{
        valid: "hue",
        also: ["valid", "hue"]
    }"#;

    let result = parse_json(input).unwrap();

    let mut expected = IndexMap::new();
    expected.insert("valid".to_string(), Value::String("hue".to_string()));
    expected.insert(
        "also".to_string(),
        Value::Array(vec![
            Value::String("valid".to_string()),
            Value::String("hue".to_string()),
        ]),
    );

    assert_eq!(result, Value::Object(expected));
}