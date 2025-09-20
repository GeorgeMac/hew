use std::fmt;
use nom::error::{VerboseError, VerboseErrorKind};

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    ParseError(String),
    TypeError(String),
    InvalidSyntax(String),
    FriendlyParseError {
        message: String,
        line: usize,
        column: usize,
        context: String,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::ParseError(msg) => write!(f, "Parse error: {}", msg),
            Error::TypeError(msg) => write!(f, "Type error: {}", msg),
            Error::InvalidSyntax(msg) => write!(f, "Invalid syntax: {}", msg),
            Error::FriendlyParseError {
                message,
                line,
                column,
                context,
            } => {
                write!(f, "Parse error at line {}, column {}: {}", line, column, message)?;
                if !context.trim().is_empty() {
                    write!(f, "\n\nNear: {}", context.trim())?;
                }
                Ok(())
            }
        }
    }
}

impl std::error::Error for Error {}

impl From<nom::Err<nom::error::Error<&str>>> for Error {
    fn from(err: nom::Err<nom::error::Error<&str>>) -> Self {
        Error::ParseError(format!("Nom parsing error: {:?}", err))
    }
}

impl From<nom::Err<nom::error::VerboseError<&str>>> for Error {
    fn from(err: nom::Err<nom::error::VerboseError<&str>>) -> Self {
        match err {
            nom::Err::Error(ve) | nom::Err::Failure(ve) => {
                convert_verbose_error_to_friendly(ve)
            }
            nom::Err::Incomplete(_) => {
                Error::ParseError("Incomplete input".to_string())
            }
        }
    }
}

fn convert_verbose_error_to_friendly(verbose_error: VerboseError<&str>) -> Error {
    if verbose_error.errors.is_empty() {
        return Error::ParseError("Unknown parsing error".to_string());
    }

    // Get the first (most relevant) error
    let (error_input, error_kind) = &verbose_error.errors[0];

    // Calculate line and column position
    let (line, column) = calculate_position(error_input);

    let message = match error_kind {
        VerboseErrorKind::Context(ctx) => {
            match *ctx {
                "object" => "Expected valid object syntax",
                "array" => "Expected valid array syntax",
                "string" => "Unterminated string literal",
                "number" => "Invalid number format",
                "boolean" => "Expected 'true' or 'false'",
                "null" => "Expected 'null'",
                "value" => "Expected a valid JSON value",
                "identifier" => "Invalid identifier for unquoted key",
                _ => "Invalid syntax",
            }
        }
        VerboseErrorKind::Char(ch) => {
            match ch {
                '"' => "Expected closing quote for string",
                '}' => "Expected closing brace '}'",
                ']' => "Expected closing bracket ']'",
                ':' => "Expected colon ':' after key",
                ',' => "Expected comma ',' between values",
                _ => "Unexpected character",
            }
        }
        VerboseErrorKind::Nom(_) => "Syntax error",
    };

    // Get context around the error (up to 50 characters)
    let context = if error_input.len() > 50 {
        format!("{}...", &error_input[..50])
    } else {
        error_input.to_string()
    };

    Error::FriendlyParseError {
        message: message.to_string(),
        line,
        column,
        context,
    }
}

fn calculate_position(remaining_input: &str) -> (usize, usize) {
    // For now, we can't accurately calculate position without the original input
    // We'll use line breaks in the remaining input as a hint
    let _lines_in_remaining = remaining_input.matches('\n').count();
    let last_newline = remaining_input.rfind('\n');

    let column = if let Some(pos) = last_newline {
        remaining_input.len() - pos
    } else {
        remaining_input.len()
    };

    // This is a rough estimate - in a real implementation you'd want to track
    // position throughout the parsing process
    (1, column.max(1))
}

pub fn create_friendly_parse_error(
    original_input: &str,
    error_input: &str,
    message: &str,
) -> Error {
    let (line, column) = calculate_position_accurate(original_input, error_input);
    let context = get_error_context(original_input, error_input);

    Error::FriendlyParseError {
        message: message.to_string(),
        line,
        column,
        context,
    }
}

pub fn calculate_position_accurate(original_input: &str, error_input: &str) -> (usize, usize) {
    // Calculate how many characters were consumed before the error
    let consumed = original_input.len() - error_input.len();
    let before_error = &original_input[..consumed];

    // Count lines and calculate column
    let line = before_error.matches('\n').count() + 1;
    let column = if let Some(last_newline) = before_error.rfind('\n') {
        consumed - last_newline
    } else {
        consumed + 1
    };

    (line, column)
}

fn get_error_context(original_input: &str, error_input: &str) -> String {
    let consumed = original_input.len() - error_input.len();
    let before_error = &original_input[..consumed];

    // Get the current line around the error
    let line_start = before_error.rfind('\n').map(|pos| pos + 1).unwrap_or(0);
    let line_end = error_input.find('\n').unwrap_or(error_input.len().min(50));

    let context_start = consumed.saturating_sub(20).max(line_start);
    let context_end = (consumed + line_end).min(original_input.len());

    original_input[context_start..context_end].to_string()
}