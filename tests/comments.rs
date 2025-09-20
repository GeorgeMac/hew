use hew::{parse_json, Value};
use indexmap::IndexMap;
use pretty_assertions::assert_eq;

#[test]
fn test_line_comment_before_content() {
    let input = r#"{
    // This is a comment
    name: "John"
}"#;
    let result = parse_json(input).unwrap();

    let mut expected = IndexMap::new();
    expected.insert("name".to_string(), Value::String("John".to_string()));
    assert_eq!(result, Value::Object(expected));
}

#[test]
fn test_line_comment_after_content() {
    let input = r#"{
    name: "John" // This is a comment
}"#;
    let result = parse_json(input).unwrap();

    let mut expected = IndexMap::new();
    expected.insert("name".to_string(), Value::String("John".to_string()));
    assert_eq!(result, Value::Object(expected));
}

#[test]
fn test_multiple_line_comments() {
    let input = r#"{
    // Configuration object
    name: "John", // user name
    age: 30       // user age
}"#;
    let result = parse_json(input).unwrap();

    let mut expected = IndexMap::new();
    expected.insert("name".to_string(), Value::String("John".to_string()));
    expected.insert("age".to_string(), Value::Number(30.0));
    assert_eq!(result, Value::Object(expected));
}

#[test]
fn test_block_comment_inline() {
    let input = r#"{name: "John", /* this is a block comment */ age: 30}"#;
    let result = parse_json(input).unwrap();

    let mut expected = IndexMap::new();
    expected.insert("name".to_string(), Value::String("John".to_string()));
    expected.insert("age".to_string(), Value::Number(30.0));
    assert_eq!(result, Value::Object(expected));
}

#[test]
fn test_block_comment_multiline() {
    let input = r#"{
    name: "John",
    /*
     * This is a multiline
     * block comment
     */
    age: 30
}"#;
    let result = parse_json(input).unwrap();

    let mut expected = IndexMap::new();
    expected.insert("name".to_string(), Value::String("John".to_string()));
    expected.insert("age".to_string(), Value::Number(30.0));
    assert_eq!(result, Value::Object(expected));
}

#[test]
fn test_comments_in_arrays() {
    let input = r#"[
    // First item
    1,
    /* second item */ 2,
    3 // third item
]"#;
    let result = parse_json(input).unwrap();

    let expected = Value::Array(vec![
        Value::Number(1.0),
        Value::Number(2.0),
        Value::Number(3.0),
    ]);
    assert_eq!(result, expected);
}

#[test]
fn test_comments_in_nested_objects() {
    let input = r#"{
    user: { // user object
        name: "John", // user name
        profile: {
            /* profile details */
            age: 30,
            active: true // user status
        }
    },
    // configuration section
    config: {
        debug: false /* production mode */
    }
}"#;
    let result = parse_json(input).unwrap();

    let mut profile = IndexMap::new();
    profile.insert("age".to_string(), Value::Number(30.0));
    profile.insert("active".to_string(), Value::Bool(true));

    let mut user = IndexMap::new();
    user.insert("name".to_string(), Value::String("John".to_string()));
    user.insert("profile".to_string(), Value::Object(profile));

    let mut config = IndexMap::new();
    config.insert("debug".to_string(), Value::Bool(false));

    let mut expected = IndexMap::new();
    expected.insert("user".to_string(), Value::Object(user));
    expected.insert("config".to_string(), Value::Object(config));

    assert_eq!(result, Value::Object(expected));
}

#[test]
fn test_comment_at_start_of_file() {
    let input = r#"// Configuration file
{
    name: "John",
    age: 30
}"#;
    let result = parse_json(input).unwrap();

    let mut expected = IndexMap::new();
    expected.insert("name".to_string(), Value::String("John".to_string()));
    expected.insert("age".to_string(), Value::Number(30.0));
    assert_eq!(result, Value::Object(expected));
}

#[test]
fn test_comment_at_end_of_file() {
    let input = r#"{
    name: "John",
    age: 30
}
// End of configuration"#;
    let result = parse_json(input).unwrap();

    let mut expected = IndexMap::new();
    expected.insert("name".to_string(), Value::String("John".to_string()));
    expected.insert("age".to_string(), Value::Number(30.0));
    assert_eq!(result, Value::Object(expected));
}

#[test]
fn test_empty_line_comment() {
    let input = r#"{
    name: "John",
    //
    age: 30
}"#;
    let result = parse_json(input).unwrap();

    let mut expected = IndexMap::new();
    expected.insert("name".to_string(), Value::String("John".to_string()));
    expected.insert("age".to_string(), Value::Number(30.0));
    assert_eq!(result, Value::Object(expected));
}

#[test]
fn test_empty_block_comment() {
    let input = r#"{
    name: "John",
    /**/
    age: 30
}"#;
    let result = parse_json(input).unwrap();

    let mut expected = IndexMap::new();
    expected.insert("name".to_string(), Value::String("John".to_string()));
    expected.insert("age".to_string(), Value::Number(30.0));
    assert_eq!(result, Value::Object(expected));
}

// Test cases that should fail

#[test]
fn test_line_comment_consuming_closing_brace_fails() {
    let input = r#"{name: "John", age: 30 // comment}"#;
    assert!(parse_json(input).is_err());
}

#[test]
fn test_unterminated_block_comment_fails() {
    let input = r#"{name: "John", /* unterminated
    age: 30
}"#;
    assert!(parse_json(input).is_err());
}

#[test]
fn test_nested_block_comments_not_supported() {
    // Most languages don't support nested block comments
    let input = r#"{name: "John", /* outer /* inner */ comment */ age: 30}"#;
    // This should fail because after "inner */ comment" we have an unexpected "*/"
    assert!(parse_json(input).is_err());
}

#[test]
fn test_comments_work_with_all_value_types() {
    let input = r#"{
    // Null value
    nullValue: null,
    // Boolean values
    boolTrue: true, /* true value */
    boolFalse: false,
    // Number values
    integer: 42, // whole number
    float: 3.14, /* decimal number */
    // String value
    text: "hello", // greeting
    // Array value
    items: [1, 2, 3], /* number list */
    // Nested object
    nested: { // inner object
        key: "value" // inner value
    }
}"#;

    let result = parse_json(input).unwrap();

    // Just verify it parses successfully - the structure is quite complex
    assert!(result.is_object());
    let obj = result.as_object().unwrap();
    assert_eq!(obj.len(), 8);
    assert!(obj.contains_key("nullValue"));
    assert!(obj.contains_key("nested"));
}