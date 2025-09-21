use crate::ast::{Value, Document};
use crate::error::{Error, Result};
use indexmap::IndexMap;
use std::collections::HashMap;

/// Represents a variable scope with parent scope reference
#[derive(Debug, Clone)]
pub struct Scope {
    variables: HashMap<String, Value>,
    parent: Option<Box<Scope>>,
}

impl Scope {
    pub fn new() -> Self {
        Scope {
            variables: HashMap::new(),
            parent: None,
        }
    }

    pub fn with_parent(parent: Scope) -> Self {
        Scope {
            variables: HashMap::new(),
            parent: Some(Box::new(parent)),
        }
    }

    pub fn define(&mut self, name: String, value: Value) {
        self.variables.insert(name, value);
    }

    pub fn lookup(&self, name: &str) -> Option<&Value> {
        if let Some(value) = self.variables.get(name) {
            Some(value)
        } else if let Some(parent) = &self.parent {
            parent.lookup(name)
        } else {
            None
        }
    }
}

/// Evaluates a document by resolving all variable assignments and references
pub fn evaluate_document(document: &Document) -> Result<Value> {
    let mut scope = Scope::new();
    let mut main_value = None;

    // First pass: collect variable assignments and find main value
    for item in &document.items {
        match item {
            Value::VariableAssignment(name, value) => {
                let resolved_value = evaluate_value(value, &scope)?;
                scope.define(name.clone(), resolved_value);
            }
            value if !value.is_comment() && !value.is_variable() => {
                if main_value.is_none() {
                    main_value = Some(value.clone());
                } else {
                    return Err(Error::ParseError("Multiple main values found".to_string()));
                }
            }
            _ => {} // Skip comments and other variable nodes
        }
    }

    // Resolve the main value
    match main_value {
        Some(value) => evaluate_value(&value, &scope),
        None => Err(Error::ParseError("No main value found".to_string())),
    }
}

/// Evaluates a single value by resolving variable references
pub fn evaluate_value(value: &Value, scope: &Scope) -> Result<Value> {
    match value {
        Value::VariableReference(name) => {
            match scope.lookup(name) {
                Some(resolved_value) => Ok(resolved_value.clone()),
                None => Err(Error::ParseError(format!("Undefined variable: {}", name))),
            }
        }
        Value::Array(arr) => {
            let mut resolved_array = Vec::new();
            for item in arr {
                // Skip comments and variable assignments in arrays
                if !item.is_comment() && !item.is_variable_assignment() {
                    resolved_array.push(evaluate_value(item, scope)?);
                }
            }
            Ok(Value::Array(resolved_array))
        }
        Value::Object(obj) => {
            // Handle variable assignments within object scope
            let mut nested_scope = Scope::with_parent(scope.clone());

            // First collect variable assignments in this object
            // We need to evaluate them with the parent scope, then add to nested scope
            for (_, val) in obj {
                if let Some((var_name, var_value)) = val.as_variable_assignment() {
                    let resolved_var = evaluate_value(var_value, scope)?; // Use parent scope for evaluation
                    nested_scope.define(var_name.clone(), resolved_var);
                }
            }

            // Then resolve all other values with the nested scope
            let mut final_object = IndexMap::new();
            for (key, val) in obj {
                if !val.is_comment() && !val.is_variable_assignment() {
                    final_object.insert(key.clone(), evaluate_value(val, &nested_scope)?);
                }
            }

            Ok(Value::Object(final_object))
        }
        // For all other value types, return as-is
        Value::Null => Ok(Value::Null),
        Value::Bool(b) => Ok(Value::Bool(*b)),
        Value::Number(n) => Ok(Value::Number(*n)),
        Value::String(s) => Ok(Value::String(s.clone())),
        Value::LineComment(s) => Ok(Value::LineComment(s.clone())),
        Value::BlockComment(s) => Ok(Value::BlockComment(s.clone())),
        Value::VariableAssignment(_, _) => {
            // Variable assignments shouldn't be evaluated directly
            Err(Error::ParseError("Variable assignment cannot be evaluated as value".to_string()))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_variable_resolution() {
        let mut document = Document::new();
        document.items.push(Value::VariableAssignment("x".to_string(), Box::new(Value::Number(42.0))));
        document.items.push(Value::Object({
            let mut obj = IndexMap::new();
            obj.insert("value".to_string(), Value::VariableReference("x".to_string()));
            obj
        }));

        let result = evaluate_document(&document).unwrap();
        if let Value::Object(obj) = result {
            assert_eq!(obj.get("value"), Some(&Value::Number(42.0)));
        } else {
            panic!("Expected object result");
        }
    }

    #[test]
    fn test_undefined_variable() {
        let mut document = Document::new();
        document.items.push(Value::VariableReference("undefined".to_string()));

        let result = evaluate_document(&document);
        assert!(result.is_err());
    }

    #[test]
    fn test_nested_scope() {
        let mut document = Document::new();
        document.items.push(Value::VariableAssignment("x".to_string(), Box::new(Value::Number(1.0))));
        document.items.push(Value::Object({
            let mut obj = IndexMap::new();
            obj.insert("x".to_string(), Value::VariableAssignment("y".to_string(), Box::new(Value::Number(2.0))));
            obj.insert("result".to_string(), Value::VariableReference("y".to_string()));
            obj
        }));

        let result = evaluate_document(&document).unwrap();
        if let Value::Object(obj) = result {
            assert_eq!(obj.get("result"), Some(&Value::Number(2.0)));
        } else {
            panic!("Expected object result");
        }
    }
}