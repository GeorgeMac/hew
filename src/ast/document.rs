use crate::ast::Value;
use serde::{Serialize, Serializer};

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