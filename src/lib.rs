pub mod ast;
pub mod error;
pub mod parser;

pub use ast::{Value, Document};
pub use error::{Error, Result};
pub use parser::{parse_json, parse_document};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_json() {
        let input = r#"{"hello": "world"}"#;
        let result = parse_json(input);
        assert!(result.is_ok());
    }
}