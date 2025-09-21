pub mod evaluator;
pub mod builtins;

pub use evaluator::{evaluate_document, evaluate_value, Scope, FunctionRegistry, BuiltinFunction, evaluate_document_with_functions};

#[cfg(test)]
mod function_tests;

#[cfg(test)]
mod builtin_tests;