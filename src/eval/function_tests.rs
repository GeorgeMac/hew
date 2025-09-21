use crate::eval::{FunctionRegistry, evaluate_document_with_functions};
use crate::parser::parse_document;
use crate::ast::Value;

#[test]
fn test_format_function_basic() {
    let input = r#"format("test")"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults()).unwrap();

    if let Value::String(s) = result {
        assert_eq!(s, "test");
    } else {
        panic!("Expected string result");
    }
}

#[test]
fn test_format_function_with_placeholder() {
    let input = r#"format("Hello, {}", "world")"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults()).unwrap();

    if let Value::String(s) = result {
        assert_eq!(s, "Hello, world");
    } else {
        panic!("Expected string result");
    }
}

#[test]
fn test_format_function_multiple_placeholders() {
    let input = r#"format("{} is {} years old", "Alice", 30)"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults()).unwrap();

    if let Value::String(s) = result {
        assert_eq!(s, "Alice is 30 years old");
    } else {
        panic!("Expected string result");
    }
}

#[test]
fn test_format_function_with_boolean() {
    let input = r#"format("Success: {}", true)"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults()).unwrap();

    if let Value::String(s) = result {
        assert_eq!(s, "Success: true");
    } else {
        panic!("Expected string result");
    }
}

#[test]
fn test_format_function_with_null() {
    let input = r#"format("Value: {}", null)"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults()).unwrap();

    if let Value::String(s) = result {
        assert_eq!(s, "Value: null");
    } else {
        panic!("Expected string result");
    }
}

#[test]
fn test_format_function_in_object() {
    let input = r#"{message: format("Hello, {}", "world")}"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults()).unwrap();

    if let Value::Object(obj) = result {
        if let Some(Value::String(s)) = obj.get("message") {
            assert_eq!(s, "Hello, world");
        } else {
            panic!("Expected string in message field");
        }
    } else {
        panic!("Expected object result");
    }
}

#[test]
fn test_format_function_in_array() {
    let input = r#"[format("Item {}", 1), format("Item {}", 2)]"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults()).unwrap();

    if let Value::Array(arr) = result {
        assert_eq!(arr.len(), 2);
        if let Value::String(s1) = &arr[0] {
            assert_eq!(s1, "Item 1");
        } else {
            panic!("Expected string in first array element");
        }
        if let Value::String(s2) = &arr[1] {
            assert_eq!(s2, "Item 2");
        } else {
            panic!("Expected string in second array element");
        }
    } else {
        panic!("Expected array result");
    }
}

#[test]
fn test_format_function_with_variables() {
    let input = r#"
name = "Alice"
age = 25
{
    message: format("{} is {} years old", name, age)
}
"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults()).unwrap();

    if let Value::Object(obj) = result {
        if let Some(Value::String(s)) = obj.get("message") {
            assert_eq!(s, "Alice is 25 years old");
        } else {
            panic!("Expected string in message field");
        }
    } else {
        panic!("Expected object result");
    }
}

#[test]
fn test_nested_function_calls() {
    let input = r#"format("Nested: {}", format("Inner {}", "value"))"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults()).unwrap();

    if let Value::String(s) = result {
        assert_eq!(s, "Nested: Inner value");
    } else {
        panic!("Expected string result");
    }
}

#[test]
fn test_format_function_error_no_args() {
    let input = r#"format()"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults());

    assert!(result.is_err());
    assert!(result.unwrap_err().to_string().contains("requires at least one argument"));
}

#[test]
fn test_format_function_error_first_arg_not_string() {
    let input = r#"format(42, "test")"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults());

    assert!(result.is_err());
    assert!(result.unwrap_err().to_string().contains("first argument must be a string"));
}

#[test]
fn test_format_function_error_too_few_args() {
    let input = r#"format("Hello {} and {}", "world")"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults());

    assert!(result.is_err());
    assert!(result.unwrap_err().to_string().contains("not enough arguments"));
}

#[test]
fn test_format_function_error_too_many_args() {
    let input = r#"format("Hello {}", "world", "extra")"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults());

    assert!(result.is_err());
    assert!(result.unwrap_err().to_string().contains("too many arguments"));
}

#[test]
fn test_unknown_function_error() {
    let input = r#"unknown_function("test")"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults());

    assert!(result.is_err());
    assert!(result.unwrap_err().to_string().contains("Unknown function: unknown_function"));
}

#[test]
fn test_custom_function_registry() {

    // Define a custom function
    fn double_function(args: &[Value]) -> crate::Result<Value> {
        if args.len() != 1 {
            return Err(crate::Error::ParseError("double() requires exactly one argument".to_string()));
        }
        match &args[0] {
            Value::Number(n) => Ok(Value::Number(n * 2.0)),
            _ => Err(crate::Error::ParseError("double() argument must be a number".to_string())),
        }
    }

    let mut registry = FunctionRegistry::new();
    registry.register("double".to_string(), double_function);

    let input = r#"double(21)"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &registry).unwrap();

    if let Value::Number(n) = result {
        assert_eq!(n, 42.0);
    } else {
        panic!("Expected number result");
    }
}