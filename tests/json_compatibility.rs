use hew::{parse_json, Value};
use indexmap::IndexMap;
use pretty_assertions::assert_eq;

#[test]
fn test_null() {
    let result = parse_json("null").unwrap();
    assert_eq!(result, Value::Null);
}

#[test]
fn test_booleans() {
    assert_eq!(parse_json("true").unwrap(), Value::Bool(true));
    assert_eq!(parse_json("false").unwrap(), Value::Bool(false));
}

#[test]
fn test_numbers() {
    assert_eq!(parse_json("0").unwrap(), Value::Number(0.0));
    assert_eq!(parse_json("42").unwrap(), Value::Number(42.0));
    assert_eq!(parse_json("-42").unwrap(), Value::Number(-42.0));
    assert_eq!(parse_json("3.14").unwrap(), Value::Number(3.14));
    assert_eq!(parse_json("-3.14").unwrap(), Value::Number(-3.14));
    assert_eq!(parse_json("1e10").unwrap(), Value::Number(1e10));
    assert_eq!(parse_json("1E10").unwrap(), Value::Number(1E10));
    assert_eq!(parse_json("1e-10").unwrap(), Value::Number(1e-10));
}

#[test]
fn test_strings() {
    assert_eq!(parse_json(r#""""#).unwrap(), Value::String("".to_string()));
    assert_eq!(
        parse_json(r#""hello""#).unwrap(),
        Value::String("hello".to_string())
    );
    assert_eq!(
        parse_json(r#""hello world""#).unwrap(),
        Value::String("hello world".to_string())
    );
}

#[test]
fn test_string_escapes() {
    assert_eq!(
        parse_json(r#""\"hello\"""#).unwrap(),
        Value::String(r#""hello""#.to_string())
    );
    assert_eq!(
        parse_json(r#""\\""#).unwrap(),
        Value::String("\\".to_string())
    );
    assert_eq!(
        parse_json(r#""\n\r\t""#).unwrap(),
        Value::String("\n\r\t".to_string())
    );
}

#[test]
fn test_arrays() {
    assert_eq!(parse_json("[]").unwrap(), Value::Array(vec![]));
    assert_eq!(
        parse_json("[1]").unwrap(),
        Value::Array(vec![Value::Number(1.0)])
    );
    assert_eq!(
        parse_json("[1, 2, 3]").unwrap(),
        Value::Array(vec![
            Value::Number(1.0),
            Value::Number(2.0),
            Value::Number(3.0)
        ])
    );
    assert_eq!(
        parse_json(r#"["hello", "world"]"#).unwrap(),
        Value::Array(vec![
            Value::String("hello".to_string()),
            Value::String("world".to_string())
        ])
    );
}

#[test]
fn test_objects() {
    assert_eq!(parse_json("{}").unwrap(), Value::Object(IndexMap::new()));

    let mut expected = IndexMap::new();
    expected.insert("name".to_string(), Value::String("John".to_string()));
    assert_eq!(
        parse_json(r#"{"name": "John"}"#).unwrap(),
        Value::Object(expected)
    );

    let mut expected = IndexMap::new();
    expected.insert("name".to_string(), Value::String("John".to_string()));
    expected.insert("age".to_string(), Value::Number(30.0));
    assert_eq!(
        parse_json(r#"{"name": "John", "age": 30}"#).unwrap(),
        Value::Object(expected)
    );
}

#[test]
fn test_nested_structures() {
    let input = r#"{
        "valid": "hue",
        "also": ["valid", "hue"],
        "nested": {
            "number": 42,
            "boolean": true,
            "null_value": null
        }
    }"#;

    let result = parse_json(input).unwrap();

    let mut nested = IndexMap::new();
    nested.insert("number".to_string(), Value::Number(42.0));
    nested.insert("boolean".to_string(), Value::Bool(true));
    nested.insert("null_value".to_string(), Value::Null);

    let mut expected = IndexMap::new();
    expected.insert("valid".to_string(), Value::String("hue".to_string()));
    expected.insert(
        "also".to_string(),
        Value::Array(vec![
            Value::String("valid".to_string()),
            Value::String("hue".to_string()),
        ]),
    );
    expected.insert("nested".to_string(), Value::Object(nested));

    assert_eq!(result, Value::Object(expected));
}

#[test]
fn test_whitespace() {
    assert_eq!(parse_json("  null  ").unwrap(), Value::Null);
    assert_eq!(parse_json("\t\n42\r\n").unwrap(), Value::Number(42.0));
    assert_eq!(
        parse_json("  [  1  ,  2  ,  3  ]  ").unwrap(),
        Value::Array(vec![
            Value::Number(1.0),
            Value::Number(2.0),
            Value::Number(3.0)
        ])
    );
}

#[test]
fn test_readme_example() {
    let input = r#"{
        "valid": "hue",
        "also": ["valid", "hue"]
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

#[test]
fn test_invalid_json() {
    assert!(parse_json("").is_err());
    assert!(parse_json("{").is_err());
    assert!(parse_json("}").is_err());
    assert!(parse_json("[").is_err());
    assert!(parse_json("]").is_err());
    assert!(parse_json(r#""unterminated string"#).is_err());
    assert!(parse_json("123invalid").is_err()); // Number followed by identifier is invalid
    assert!(parse_json("123abc").is_err()); // Another invalid number/identifier combo
    assert!(parse_json("@invalid").is_err()); // Invalid character
}