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

#[test]
fn test_array_variable_assignment() {
    let input = r#"
        items = ["apple", "banana", "cherry"]
        {
            fruits: items,
            firstFruit: items
        }
    "#;

    let document = parse_document(input).unwrap();
    let result = evaluate_document(&document).unwrap();

    if let Value::Object(obj) = result {
        if let Some(Value::Array(fruits)) = obj.get("fruits") {
            assert_eq!(fruits.len(), 3);
            assert_eq!(fruits[0], Value::String("apple".to_string()));
            assert_eq!(fruits[1], Value::String("banana".to_string()));
            assert_eq!(fruits[2], Value::String("cherry".to_string()));
        } else {
            panic!("Expected fruits array");
        }

        if let Some(Value::Array(first_fruit)) = obj.get("firstFruit") {
            assert_eq!(first_fruit.len(), 3);
            assert_eq!(first_fruit[0], Value::String("apple".to_string()));
        } else {
            panic!("Expected firstFruit array");
        }
    } else {
        panic!("Expected object result");
    }
}

#[test]
fn test_object_variable_assignment() {
    let input = r#"
        config = {
            name: "test-config",
            enabled: true,
            timeout: 30
        }
        {
            appConfig: config,
            backupConfig: config
        }
    "#;

    let document = parse_document(input).unwrap();
    let result = evaluate_document(&document).unwrap();

    if let Value::Object(obj) = result {
        if let Some(Value::Object(app_config)) = obj.get("appConfig") {
            assert_eq!(app_config.get("name"), Some(&Value::String("test-config".to_string())));
            assert_eq!(app_config.get("enabled"), Some(&Value::Bool(true)));
            assert_eq!(app_config.get("timeout"), Some(&Value::Number(30.0)));
        } else {
            panic!("Expected appConfig object");
        }

        if let Some(Value::Object(backup_config)) = obj.get("backupConfig") {
            assert_eq!(backup_config.get("name"), Some(&Value::String("test-config".to_string())));
            assert_eq!(backup_config.get("enabled"), Some(&Value::Bool(true)));
            assert_eq!(backup_config.get("timeout"), Some(&Value::Number(30.0)));
        } else {
            panic!("Expected backupConfig object");
        }
    } else {
        panic!("Expected object result");
    }
}

#[test]
fn test_nested_object_array_variables() {
    let input = r#"
        users = ["alice", "bob", "charlie"]
        defaultSettings = {
            theme: "dark",
            notifications: true
        }
        {
            userManagement: {
                userList: users,
                settings: defaultSettings,
                admin: {
                    privileges: users,
                    config: defaultSettings
                }
            }
        }
    "#;

    let document = parse_document(input).unwrap();
    let result = evaluate_document(&document).unwrap();

    if let Value::Object(obj) = result {
        if let Some(Value::Object(user_mgmt)) = obj.get("userManagement") {
            // Check userList
            if let Some(Value::Array(user_list)) = user_mgmt.get("userList") {
                assert_eq!(user_list.len(), 3);
                assert_eq!(user_list[0], Value::String("alice".to_string()));
            } else {
                panic!("Expected userList array");
            }

            // Check settings
            if let Some(Value::Object(settings)) = user_mgmt.get("settings") {
                assert_eq!(settings.get("theme"), Some(&Value::String("dark".to_string())));
                assert_eq!(settings.get("notifications"), Some(&Value::Bool(true)));
            } else {
                panic!("Expected settings object");
            }

            // Check nested admin section
            if let Some(Value::Object(admin)) = user_mgmt.get("admin") {
                if let Some(Value::Array(privileges)) = admin.get("privileges") {
                    assert_eq!(privileges.len(), 3);
                    assert_eq!(privileges[1], Value::String("bob".to_string()));
                } else {
                    panic!("Expected privileges array");
                }

                if let Some(Value::Object(config)) = admin.get("config") {
                    assert_eq!(config.get("theme"), Some(&Value::String("dark".to_string())));
                } else {
                    panic!("Expected config object");
                }
            } else {
                panic!("Expected admin object");
            }
        } else {
            panic!("Expected userManagement object");
        }
    } else {
        panic!("Expected object result");
    }
}

#[test]
fn test_array_with_variable_references() {
    let input = r#"
        host1 = "server1.example.com"
        host2 = "server2.example.com"
        port = 8080
        {
            servers: [host1, host2],
            endpoints: [
                {
                    host: host1,
                    port: port
                },
                {
                    host: host2,
                    port: port
                }
            ]
        }
    "#;

    let document = parse_document(input).unwrap();
    let result = evaluate_document(&document).unwrap();

    if let Value::Object(obj) = result {
        // Check servers array
        if let Some(Value::Array(servers)) = obj.get("servers") {
            assert_eq!(servers.len(), 2);
            assert_eq!(servers[0], Value::String("server1.example.com".to_string()));
            assert_eq!(servers[1], Value::String("server2.example.com".to_string()));
        } else {
            panic!("Expected servers array");
        }

        // Check endpoints array with objects
        if let Some(Value::Array(endpoints)) = obj.get("endpoints") {
            assert_eq!(endpoints.len(), 2);

            if let Value::Object(endpoint1) = &endpoints[0] {
                assert_eq!(endpoint1.get("host"), Some(&Value::String("server1.example.com".to_string())));
                assert_eq!(endpoint1.get("port"), Some(&Value::Number(8080.0)));
            } else {
                panic!("Expected endpoint1 object");
            }

            if let Value::Object(endpoint2) = &endpoints[1] {
                assert_eq!(endpoint2.get("host"), Some(&Value::String("server2.example.com".to_string())));
                assert_eq!(endpoint2.get("port"), Some(&Value::Number(8080.0)));
            } else {
                panic!("Expected endpoint2 object");
            }
        } else {
            panic!("Expected endpoints array");
        }
    } else {
        panic!("Expected object result");
    }
}