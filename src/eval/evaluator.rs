use crate::ast::{Value, Document};
use crate::error::{Error, Result};
use indexmap::IndexMap;
use std::collections::HashMap;

/// Function signature for builtin functions
pub type BuiltinFunction = fn(&[Value]) -> Result<Value>;

/// Function registry that holds builtin functions
#[derive(Clone)]
pub struct FunctionRegistry {
    functions: HashMap<String, BuiltinFunction>,
}

impl FunctionRegistry {
    pub fn new() -> Self {
        FunctionRegistry {
            functions: HashMap::new(),
        }
    }

    pub fn register(&mut self, name: String, func: BuiltinFunction) {
        self.functions.insert(name, func);
    }

    pub fn call(&self, name: &str, args: &[Value]) -> Result<Value> {
        if let Some(func) = self.functions.get(name) {
            func(args)
        } else {
            Err(Error::ParseError(format!("Unknown function: {}", name)))
        }
    }

    /// Create a registry with default builtin functions
    pub fn with_defaults() -> Self {
        let mut registry = Self::new();

        // Register the format function
        registry.register("format".to_string(), builtin_format);

        // Register string functions
        registry.register("upper".to_string(), super::builtins::builtin_upper);
        registry.register("lower".to_string(), super::builtins::builtin_lower);
        registry.register("trim".to_string(), super::builtins::builtin_trim);
        registry.register("replace".to_string(), super::builtins::builtin_replace);
        registry.register("split".to_string(), super::builtins::builtin_split);
        registry.register("join".to_string(), super::builtins::builtin_join);
        registry.register("length".to_string(), super::builtins::builtin_length);
        registry.register("substring".to_string(), super::builtins::builtin_substring);

        // Register path functions
        registry.register("path_join".to_string(), super::builtins::builtin_path_join);
        registry.register("path_dirname".to_string(), super::builtins::builtin_path_dirname);
        registry.register("path_basename".to_string(), super::builtins::builtin_path_basename);
        registry.register("path_extension".to_string(), super::builtins::builtin_path_extension);

        // Register array functions
        registry.register("first".to_string(), super::builtins::builtin_first);
        registry.register("last".to_string(), super::builtins::builtin_last);
        registry.register("contains".to_string(), super::builtins::builtin_contains);
        registry.register("unique".to_string(), super::builtins::builtin_unique);
        registry.register("sort".to_string(), super::builtins::builtin_sort);
        registry.register("reverse".to_string(), super::builtins::builtin_reverse);

        // Register math functions
        registry.register("min".to_string(), super::builtins::builtin_min);
        registry.register("max".to_string(), super::builtins::builtin_max);
        registry.register("round".to_string(), super::builtins::builtin_round);
        registry.register("abs".to_string(), super::builtins::builtin_abs);
        registry.register("floor".to_string(), super::builtins::builtin_floor);
        registry.register("ceil".to_string(), super::builtins::builtin_ceil);

        // Register date/time functions
        registry.register("now".to_string(), super::builtins::builtin_now);
        registry.register("date_format".to_string(), super::builtins::builtin_date_format);

        // Register encoding functions
        registry.register("base64_encode".to_string(), super::builtins::builtin_base64_encode);
        registry.register("base64_decode".to_string(), super::builtins::builtin_base64_decode);
        registry.register("url_encode".to_string(), super::builtins::builtin_url_encode);

        // Register hash/ID functions
        registry.register("uuid".to_string(), super::builtins::builtin_uuid);
        registry.register("hash".to_string(), super::builtins::builtin_hash);
        registry.register("random_string".to_string(), super::builtins::builtin_random_string);

        registry
    }
}

/// Builtin format function that mimics Rust's format! macro
fn builtin_format(args: &[Value]) -> Result<Value> {
    if args.is_empty() {
        return Err(Error::ParseError("format() requires at least one argument".to_string()));
    }

    let format_string = match &args[0] {
        Value::String(s) => s,
        _ => return Err(Error::ParseError("format() first argument must be a string".to_string())),
    };

    // Simple format string implementation
    // Replace {} placeholders with subsequent arguments
    let mut result = format_string.clone();
    let mut arg_index = 1;

    while result.contains("{}") && arg_index < args.len() {
        let replacement = match &args[arg_index] {
            Value::String(s) => s.clone(),
            Value::Number(n) => {
                if n.fract() == 0.0 {
                    format!("{}", *n as i64)
                } else {
                    n.to_string()
                }
            }
            Value::Bool(b) => b.to_string(),
            Value::Null => "null".to_string(),
            _ => return Err(Error::ParseError(format!("format() argument {} cannot be formatted", arg_index))),
        };

        result = result.replacen("{}", &replacement, 1);
        arg_index += 1;
    }

    // Check if there are unused placeholders
    if result.contains("{}") {
        return Err(Error::ParseError("format() not enough arguments for placeholders".to_string()));
    }

    // Check if there are unused arguments
    if arg_index < args.len() {
        return Err(Error::ParseError("format() too many arguments for placeholders".to_string()));
    }

    Ok(Value::String(result))
}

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
    evaluate_document_with_functions(document, &FunctionRegistry::with_defaults())
}

/// Evaluates a document with a custom function registry
pub fn evaluate_document_with_functions(document: &Document, functions: &FunctionRegistry) -> Result<Value> {
    let mut scope = Scope::new();
    let mut main_value = None;

    // First pass: collect variable assignments and find main value
    for item in &document.items {
        match item {
            Value::VariableAssignment(name, value) => {
                let resolved_value = evaluate_value_with_functions(value, &scope, functions)?;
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
        Some(value) => evaluate_value_with_functions(&value, &scope, functions),
        None => Err(Error::ParseError("No main value found".to_string())),
    }
}

/// Evaluates a single value by resolving variable references
pub fn evaluate_value(value: &Value, scope: &Scope) -> Result<Value> {
    evaluate_value_with_functions(value, scope, &FunctionRegistry::with_defaults())
}

/// Evaluates a single value with a custom function registry
pub fn evaluate_value_with_functions(value: &Value, scope: &Scope, functions: &FunctionRegistry) -> Result<Value> {
    match value {
        Value::VariableReference(name) => {
            match scope.lookup(name) {
                Some(resolved_value) => Ok(resolved_value.clone()),
                None => Err(Error::ParseError(format!("Undefined variable: {}", name))),
            }
        }
        Value::FunctionCall(name, args) => {
            // First evaluate all arguments
            let mut resolved_args = Vec::new();
            for arg in args {
                resolved_args.push(evaluate_value_with_functions(arg, scope, functions)?);
            }
            // Then call the function
            functions.call(name, &resolved_args)
        }
        Value::Array(arr) => {
            let mut resolved_array = Vec::new();
            for item in arr {
                // Skip comments and variable assignments in arrays
                if !item.is_comment() && !item.is_variable_assignment() {
                    resolved_array.push(evaluate_value_with_functions(item, scope, functions)?);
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
                    let resolved_var = evaluate_value_with_functions(var_value, scope, functions)?; // Use parent scope for evaluation
                    nested_scope.define(var_name.clone(), resolved_var);
                }
            }

            // Then resolve all other values with the nested scope
            let mut final_object = IndexMap::new();
            for (key, val) in obj {
                if !val.is_comment() && !val.is_variable_assignment() {
                    final_object.insert(key.clone(), evaluate_value_with_functions(val, &nested_scope, functions)?);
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