use hew::{parse_document, evaluate_document, Value};

#[test]
fn test_simple_variable_assignment() {
    let input = r#"
        x = 42
        {
            value: x
        }
    "#;

    let document = parse_document(input).unwrap();
    let result = evaluate_document(&document).unwrap();

    if let Value::Object(obj) = result {
        assert_eq!(obj.get("value"), Some(&Value::Number(42.0)));
    } else {
        panic!("Expected object result");
    }
}

#[test]
fn test_string_variable_assignment() {
    let input = r#"
        name = "test-service"
        {
            serviceName: name
        }
    "#;

    let document = parse_document(input).unwrap();
    let result = evaluate_document(&document).unwrap();

    if let Value::Object(obj) = result {
        assert_eq!(obj.get("serviceName"), Some(&Value::String("test-service".to_string())));
    } else {
        panic!("Expected object result");
    }
}

#[test]
fn test_nested_object_variables() {
    let input = r#"
        port = 8080
        {
            server: {
                timeout = 30,
                listenPort: port,
                connectionTimeout: timeout
            }
        }
    "#;

    let document = parse_document(input).unwrap();
    let result = evaluate_document(&document).unwrap();

    if let Value::Object(obj) = result {
        if let Some(Value::Object(server)) = obj.get("server") {
            assert_eq!(server.get("listenPort"), Some(&Value::Number(8080.0)));
            assert_eq!(server.get("connectionTimeout"), Some(&Value::Number(30.0)));
        } else {
            panic!("Expected server object");
        }
    } else {
        panic!("Expected object result");
    }
}

#[test]
fn test_variable_scoping() {
    let input = r#"
        x = 1
        {
            outer: x,
            nested: {
                x = 2,
                inner: x
            }
        }
    "#;

    let document = parse_document(input).unwrap();
    let result = evaluate_document(&document).unwrap();

    if let Value::Object(obj) = result {
        assert_eq!(obj.get("outer"), Some(&Value::Number(1.0)));
        if let Some(Value::Object(nested)) = obj.get("nested") {
            assert_eq!(nested.get("inner"), Some(&Value::Number(2.0)));
        } else {
            panic!("Expected nested object");
        }
    } else {
        panic!("Expected object result");
    }
}

#[test]
fn test_undefined_variable_error() {
    let input = r#"
        {
            value: undefinedVar
        }
    "#;

    let document = parse_document(input).unwrap();
    let result = evaluate_document(&document);

    assert!(result.is_err());
    assert!(result.unwrap_err().to_string().contains("Undefined variable: undefinedVar"));
}

#[test]
fn test_multiple_variables() {
    let input = r#"
        host = "localhost"
        port = 8080
        ssl = true
        {
            server: {
                address: host,
                port: port,
                secure: ssl
            }
        }
    "#;

    let document = parse_document(input).unwrap();
    let result = evaluate_document(&document).unwrap();

    if let Value::Object(obj) = result {
        if let Some(Value::Object(server)) = obj.get("server") {
            assert_eq!(server.get("address"), Some(&Value::String("localhost".to_string())));
            assert_eq!(server.get("port"), Some(&Value::Number(8080.0)));
            assert_eq!(server.get("secure"), Some(&Value::Bool(true)));
        } else {
            panic!("Expected server object");
        }
    } else {
        panic!("Expected object result");
    }
}

#[test]
fn test_variable_in_array() {
    let input = r#"
        item1 = "first"
        item2 = "second"
        {
            items: [item1, item2, "third"]
        }
    "#;

    let document = parse_document(input).unwrap();
    let result = evaluate_document(&document).unwrap();

    if let Value::Object(obj) = result {
        if let Some(Value::Array(items)) = obj.get("items") {
            assert_eq!(items.len(), 3);
            assert_eq!(items[0], Value::String("first".to_string()));
            assert_eq!(items[1], Value::String("second".to_string()));
            assert_eq!(items[2], Value::String("third".to_string()));
        } else {
            panic!("Expected items array");
        }
    } else {
        panic!("Expected object result");
    }
}

#[test]
fn test_mixed_assignment_and_reference() {
    let input = r#"
        base = 100
        {
            config: {
                multiplier = 2,
                value: base,
                result: multiplier
            }
        }
    "#;

    let document = parse_document(input).unwrap();
    let result = evaluate_document(&document).unwrap();

    if let Value::Object(obj) = result {
        if let Some(Value::Object(config)) = obj.get("config") {
            assert_eq!(config.get("value"), Some(&Value::Number(100.0)));
            assert_eq!(config.get("result"), Some(&Value::Number(2.0)));
        } else {
            panic!("Expected config object");
        }
    } else {
        panic!("Expected object result");
    }
}