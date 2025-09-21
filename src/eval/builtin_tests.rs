use crate::eval::{FunctionRegistry, evaluate_document_with_functions};
use crate::parser::parse_document;
use crate::ast::Value;

// String function tests

#[test]
fn test_upper_function() {
    let input = r#"upper("hello world")"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults()).unwrap();
    assert_eq!(result, Value::String("HELLO WORLD".to_string()));
}

#[test]
fn test_lower_function() {
    let input = r#"lower("HELLO WORLD")"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults()).unwrap();
    assert_eq!(result, Value::String("hello world".to_string()));
}

#[test]
fn test_trim_function() {
    let input = r#"trim("  hello world  ")"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults()).unwrap();
    assert_eq!(result, Value::String("hello world".to_string()));
}

#[test]
fn test_replace_function() {
    let input = r#"replace("hello world", "world", "rust")"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults()).unwrap();
    assert_eq!(result, Value::String("hello rust".to_string()));
}

#[test]
fn test_split_function() {
    let input = r#"split("a,b,c", ",")"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults()).unwrap();
    if let Value::Array(arr) = result {
        assert_eq!(arr.len(), 3);
        assert_eq!(arr[0], Value::String("a".to_string()));
        assert_eq!(arr[1], Value::String("b".to_string()));
        assert_eq!(arr[2], Value::String("c".to_string()));
    } else {
        panic!("Expected array result");
    }
}

#[test]
fn test_join_function() {
    let input = r#"join(["a", "b", "c"], ",")"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults()).unwrap();
    assert_eq!(result, Value::String("a,b,c".to_string()));
}

#[test]
fn test_length_function_string() {
    let input = r#"length("hello")"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults()).unwrap();
    assert_eq!(result, Value::Number(5.0));
}

#[test]
fn test_length_function_array() {
    let input = r#"length([1, 2, 3, 4])"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults()).unwrap();
    assert_eq!(result, Value::Number(4.0));
}

#[test]
fn test_substring_function() {
    let input = r#"substring("hello world", 0, 5)"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults()).unwrap();
    assert_eq!(result, Value::String("hello".to_string()));
}

// Path function tests

#[test]
fn test_path_join_function() {
    let input = r#"path_join("/home", "user", "documents", "file.txt")"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults()).unwrap();
    if let Value::String(path) = result {
        assert!(path.contains("home"));
        assert!(path.contains("user"));
        assert!(path.contains("documents"));
        assert!(path.contains("file.txt"));
    } else {
        panic!("Expected string result");
    }
}

#[test]
fn test_path_dirname_function() {
    let input = r#"path_dirname("/home/user/file.txt")"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults()).unwrap();
    if let Value::String(dirname) = result {
        assert!(dirname.contains("home"));
        assert!(dirname.contains("user"));
        assert!(!dirname.contains("file.txt"));
    } else {
        panic!("Expected string result");
    }
}

#[test]
fn test_path_basename_function() {
    let input = r#"path_basename("/home/user/file.txt")"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults()).unwrap();
    assert_eq!(result, Value::String("file.txt".to_string()));
}

#[test]
fn test_path_extension_function() {
    let input = r#"path_extension("/home/user/file.txt")"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults()).unwrap();
    assert_eq!(result, Value::String("txt".to_string()));
}

// Array function tests

#[test]
fn test_first_function() {
    let input = r#"first([1, 2, 3])"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults()).unwrap();
    assert_eq!(result, Value::Number(1.0));
}

#[test]
fn test_first_function_empty() {
    let input = r#"first([])"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults()).unwrap();
    assert_eq!(result, Value::Null);
}

#[test]
fn test_last_function() {
    let input = r#"last([1, 2, 3])"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults()).unwrap();
    assert_eq!(result, Value::Number(3.0));
}

#[test]
fn test_contains_function_true() {
    let input = r#"contains([1, 2, 3], 2)"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults()).unwrap();
    assert_eq!(result, Value::Bool(true));
}

#[test]
fn test_contains_function_false() {
    let input = r#"contains([1, 2, 3], 4)"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults()).unwrap();
    assert_eq!(result, Value::Bool(false));
}

#[test]
fn test_unique_function() {
    let input = r#"unique([1, 2, 2, 3, 1])"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults()).unwrap();
    if let Value::Array(arr) = result {
        assert_eq!(arr.len(), 3);
        assert!(arr.contains(&Value::Number(1.0)));
        assert!(arr.contains(&Value::Number(2.0)));
        assert!(arr.contains(&Value::Number(3.0)));
    } else {
        panic!("Expected array result");
    }
}

#[test]
fn test_sort_function() {
    let input = r#"sort([3, 1, 2])"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults()).unwrap();
    if let Value::Array(arr) = result {
        assert_eq!(arr[0], Value::Number(1.0));
        assert_eq!(arr[1], Value::Number(2.0));
        assert_eq!(arr[2], Value::Number(3.0));
    } else {
        panic!("Expected array result");
    }
}

#[test]
fn test_reverse_function() {
    let input = r#"reverse([1, 2, 3])"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults()).unwrap();
    if let Value::Array(arr) = result {
        assert_eq!(arr[0], Value::Number(3.0));
        assert_eq!(arr[1], Value::Number(2.0));
        assert_eq!(arr[2], Value::Number(1.0));
    } else {
        panic!("Expected array result");
    }
}

// Math function tests

#[test]
fn test_min_function() {
    let input = r#"min(3, 1, 4, 1, 5)"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults()).unwrap();
    assert_eq!(result, Value::Number(1.0));
}

#[test]
fn test_max_function() {
    let input = r#"max(3, 1, 4, 1, 5)"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults()).unwrap();
    assert_eq!(result, Value::Number(5.0));
}

#[test]
fn test_round_function() {
    let input = r#"round(3.14159, 2)"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults()).unwrap();
    assert_eq!(result, Value::Number(3.14));
}

#[test]
fn test_abs_function() {
    let input = r#"abs(-42)"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults()).unwrap();
    assert_eq!(result, Value::Number(42.0));
}

#[test]
fn test_floor_function() {
    let input = r#"floor(3.7)"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults()).unwrap();
    assert_eq!(result, Value::Number(3.0));
}

#[test]
fn test_ceil_function() {
    let input = r#"ceil(3.2)"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults()).unwrap();
    assert_eq!(result, Value::Number(4.0));
}

// Date/time function tests

#[test]
fn test_now_function() {
    let input = r#"now()"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults()).unwrap();
    if let Value::String(timestamp) = result {
        // Just check it looks like a timestamp
        assert!(timestamp.contains("T"));
        assert!(timestamp.contains("+") || timestamp.contains("Z"));
    } else {
        panic!("Expected string result");
    }
}

#[test]
fn test_date_format_function() {
    let input = r#"date_format("2023-12-25T10:30:00+00:00", "%Y-%m-%d")"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults()).unwrap();
    assert_eq!(result, Value::String("2023-12-25".to_string()));
}

// Encoding function tests

#[test]
fn test_base64_encode_function() {
    let input = r#"base64_encode("hello")"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults()).unwrap();
    assert_eq!(result, Value::String("aGVsbG8=".to_string()));
}

#[test]
fn test_base64_decode_function() {
    let input = r#"base64_decode("aGVsbG8=")"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults()).unwrap();
    assert_eq!(result, Value::String("hello".to_string()));
}

#[test]
fn test_url_encode_function() {
    let input = r#"url_encode("hello world")"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults()).unwrap();
    assert_eq!(result, Value::String("hello%20world".to_string()));
}

// Hash/ID function tests

#[test]
fn test_uuid_function() {
    let input = r#"uuid()"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults()).unwrap();
    if let Value::String(uuid_str) = result {
        // Check UUID format (8-4-4-4-12 characters)
        let parts: Vec<&str> = uuid_str.split('-').collect();
        assert_eq!(parts.len(), 5);
        assert_eq!(parts[0].len(), 8);
        assert_eq!(parts[1].len(), 4);
        assert_eq!(parts[2].len(), 4);
        assert_eq!(parts[3].len(), 4);
        assert_eq!(parts[4].len(), 12);
    } else {
        panic!("Expected string result");
    }
}

#[test]
fn test_hash_sha256_function() {
    let input = r#"hash("hello", "sha256")"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults()).unwrap();
    assert_eq!(result, Value::String("2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824".to_string()));
}

#[test]
fn test_hash_md5_function() {
    let input = r#"hash("hello", "md5")"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults()).unwrap();
    assert_eq!(result, Value::String("5d41402abc4b2a76b9719d911017c592".to_string()));
}

#[test]
fn test_random_string_function() {
    let input = r#"random_string(10)"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults()).unwrap();
    if let Value::String(random_str) = result {
        assert_eq!(random_str.len(), 10);
        // Check it's alphanumeric
        assert!(random_str.chars().all(|c| c.is_alphanumeric()));
    } else {
        panic!("Expected string result");
    }
}

// Error testing

#[test]
fn test_function_error_wrong_args() {
    let input = r#"upper()"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults());
    assert!(result.is_err());
}

#[test]
fn test_function_error_wrong_type() {
    let input = r#"upper(42)"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults());
    assert!(result.is_err());
}

// Complex combination tests

#[test]
fn test_nested_function_calls() {
    let input = r#"upper(trim("  hello world  "))"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults()).unwrap();
    assert_eq!(result, Value::String("HELLO WORLD".to_string()));
}

#[test]
fn test_functions_with_variables() {
    let input = r#"
text = "hello world"
{
    original: text,
    upper: upper(text),
    length: length(text),
    words: split(text, " ")
}
"#;
    let document = parse_document(input).unwrap();
    let result = evaluate_document_with_functions(&document, &FunctionRegistry::with_defaults()).unwrap();

    if let Value::Object(obj) = result {
        assert_eq!(obj.get("original"), Some(&Value::String("hello world".to_string())));
        assert_eq!(obj.get("upper"), Some(&Value::String("HELLO WORLD".to_string())));
        assert_eq!(obj.get("length"), Some(&Value::Number(11.0)));
        if let Some(Value::Array(words)) = obj.get("words") {
            assert_eq!(words.len(), 2);
            assert_eq!(words[0], Value::String("hello".to_string()));
            assert_eq!(words[1], Value::String("world".to_string()));
        } else {
            panic!("Expected words array");
        }
    } else {
        panic!("Expected object result");
    }
}