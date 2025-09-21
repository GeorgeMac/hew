use indexmap::IndexMap;
use serde::{Serialize, Serializer};

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<Value>),
    Object(IndexMap<String, Value>),
    LineComment(String),
    BlockComment(String),
    VariableAssignment(String, Box<Value>), // variable_name = value
    VariableReference(String), // reference to a variable
}

impl Serialize for Value {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self {
            Value::Null => serializer.serialize_none(),
            Value::Bool(b) => serializer.serialize_bool(*b),
            Value::Number(n) => serializer.serialize_f64(*n),
            Value::String(s) => serializer.serialize_str(s),
            Value::Array(arr) => {
                // Filter out comments when serializing
                let filtered: Vec<&Value> = arr.iter()
                    .filter(|v| !matches!(v, Value::LineComment(_) | Value::BlockComment(_)))
                    .collect();
                filtered.serialize(serializer)
            }
            Value::Object(obj) => obj.serialize(serializer),
            // Comments and variables are not serialized directly to JSON
            Value::LineComment(_) | Value::BlockComment(_) => {
                // Skip comments in JSON serialization
                serializer.serialize_none()
            }
            Value::VariableAssignment(_, _) => {
                // Variable assignments don't serialize to JSON directly
                serializer.serialize_none()
            }
            Value::VariableReference(_) => {
                // Variable references should be resolved before serialization
                // This is an error state - references should be resolved
                serializer.serialize_none()
            }
        }
    }
}

impl Value {
    pub fn is_null(&self) -> bool {
        matches!(self, Value::Null)
    }

    pub fn is_bool(&self) -> bool {
        matches!(self, Value::Bool(_))
    }

    pub fn is_number(&self) -> bool {
        matches!(self, Value::Number(_))
    }

    pub fn is_string(&self) -> bool {
        matches!(self, Value::String(_))
    }

    pub fn is_array(&self) -> bool {
        matches!(self, Value::Array(_))
    }

    pub fn is_object(&self) -> bool {
        matches!(self, Value::Object(_))
    }

    pub fn is_comment(&self) -> bool {
        matches!(self, Value::LineComment(_) | Value::BlockComment(_))
    }

    pub fn is_variable_assignment(&self) -> bool {
        matches!(self, Value::VariableAssignment(_, _))
    }

    pub fn is_variable_reference(&self) -> bool {
        matches!(self, Value::VariableReference(_))
    }

    pub fn is_variable(&self) -> bool {
        matches!(self, Value::VariableAssignment(_, _) | Value::VariableReference(_))
    }

    pub fn is_line_comment(&self) -> bool {
        matches!(self, Value::LineComment(_))
    }

    pub fn is_block_comment(&self) -> bool {
        matches!(self, Value::BlockComment(_))
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Value::Bool(b) => Some(*b),
            _ => None,
        }
    }

    pub fn as_number(&self) -> Option<f64> {
        match self {
            Value::Number(n) => Some(*n),
            _ => None,
        }
    }

    pub fn as_string(&self) -> Option<&String> {
        match self {
            Value::String(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_array(&self) -> Option<&Vec<Value>> {
        match self {
            Value::Array(arr) => Some(arr),
            _ => None,
        }
    }

    pub fn as_object(&self) -> Option<&IndexMap<String, Value>> {
        match self {
            Value::Object(obj) => Some(obj),
            _ => None,
        }
    }

    pub fn as_comment(&self) -> Option<&String> {
        match self {
            Value::LineComment(s) | Value::BlockComment(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_variable_assignment(&self) -> Option<(&String, &Value)> {
        match self {
            Value::VariableAssignment(name, value) => Some((name, value)),
            _ => None,
        }
    }

    pub fn as_variable_reference(&self) -> Option<&String> {
        match self {
            Value::VariableReference(name) => Some(name),
            _ => None,
        }
    }
}

/// Represents a document that can contain a main value with interspersed comments
#[derive(Debug, Clone, PartialEq)]
pub struct Document {
    pub items: Vec<Value>,
}

impl Document {
    pub fn new() -> Self {
        Document { items: Vec::new() }
    }

    pub fn with_value(value: Value) -> Self {
        Document { items: vec![value] }
    }

    pub fn add_comment(&mut self, comment: Value) {
        if comment.is_comment() {
            self.items.push(comment);
        }
    }

    pub fn add_value(&mut self, value: Value) {
        if !value.is_comment() {
            self.items.push(value);
        }
    }

    pub fn get_main_value(&self) -> Option<&Value> {
        self.items.iter().find(|v| !v.is_comment())
    }

    pub fn get_main_value_mut(&mut self) -> Option<&mut Value> {
        self.items.iter_mut().find(|v| !v.is_comment())
    }
}

impl Serialize for Document {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        // Serialize only the main value, ignoring comments
        if let Some(main_value) = self.get_main_value() {
            main_value.serialize(serializer)
        } else {
            serializer.serialize_none()
        }
    }
}