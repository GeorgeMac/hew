use crate::ast::{Value, Document};
use crate::error::{Error, Result};
use nom::{
    branch::alt,
    bytes::complete::{tag, take_until, take_while, take_while_m_n, take_while1},
    character::complete::{char, multispace0},
    combinator::{cut, map, map_opt, map_res, recognize, value},
    error::{context, ParseError, VerboseError},
    multi::separated_list0,
    number::complete::double,
    sequence::{delimited, preceded, separated_pair, terminated, tuple},
    IResult,
};
use indexmap::IndexMap;

type Res<T, U> = IResult<T, U, VerboseError<T>>;

fn parse_line_comment(input: &str) -> Res<&str, ()> {
    value(
        (),
        tuple((
            tag("//"),
            take_while(|c| c != '\n' && c != '\r'),
        )),
    )(input)
}

fn parse_block_comment(input: &str) -> Res<&str, ()> {
    context(
        "block_comment",
        value(
            (),
            delimited(
                tag("/*"),
                take_until("*/"),
                tag("*/"),
            ),
        ),
    )(input)
}

fn parse_comment(input: &str) -> Res<&str, ()> {
    alt((parse_line_comment, parse_block_comment))(input)
}

fn parse_whitespace_and_comments(input: &str) -> Res<&str, ()> {
    let mut remaining = input;

    loop {
        let start_pos = remaining;

        // Try to consume whitespace
        if let Ok((new_remaining, _)) = multispace0::<&str, VerboseError<&str>>(remaining) {
            remaining = new_remaining;
        }

        // Try to consume a comment
        if let Ok((new_remaining, _)) = parse_comment(remaining) {
            remaining = new_remaining;
            // After consuming a comment, consume any trailing whitespace
            if let Ok((new_remaining, _)) = multispace0::<&str, VerboseError<&str>>(remaining) {
                remaining = new_remaining;
            }
        } else if remaining == start_pos {
            // No progress made, exit the loop
            break;
        }
    }

    Ok((remaining, ()))
}

fn ws<'a, F: 'a, O>(inner: F) -> impl FnMut(&'a str) -> Res<&'a str, O>
where
    F: Fn(&'a str) -> Res<&'a str, O>,
{
    delimited(parse_whitespace_and_comments, inner, parse_whitespace_and_comments)
}

fn parse_null(input: &str) -> Res<&str, Value> {
    value(Value::Null, tag("null"))(input)
}

fn parse_bool(input: &str) -> Res<&str, Value> {
    let parse_true = value(Value::Bool(true), tag("true"));
    let parse_false = value(Value::Bool(false), tag("false"));
    alt((parse_true, parse_false))(input)
}

fn parse_number(input: &str) -> Res<&str, Value> {
    map(double, Value::Number)(input)
}

fn parse_unicode(input: &str) -> Res<&str, char> {
    let parse_hex = take_while_m_n(4, 4, |c: char| c.is_ascii_hexdigit());
    let parse_delimited_hex = preceded(char('u'), parse_hex);
    let parse_u32 = map_res(parse_delimited_hex, move |hex| u32::from_str_radix(hex, 16));
    map_opt(parse_u32, |value| char::from_u32(value))(input)
}

fn parse_escaped_char(input: &str) -> Res<&str, char> {
    preceded(
        char('\\'),
        alt((
            parse_unicode,
            value('\n', char('n')),
            value('\r', char('r')),
            value('\t', char('t')),
            value('\u{08}', char('b')),
            value('\u{0C}', char('f')),
            value('\\', char('\\')),
            value('/', char('/')),
            value('"', char('"')),
        )),
    )(input)
}

fn parse_identifier(input: &str) -> Res<&str, String> {
    let is_identifier_start = |c: char| c.is_alphabetic() || c == '_' || c == '$';
    let is_identifier_continue = |c: char| c.is_alphanumeric() || c == '_' || c == '$';

    map(
        recognize(tuple((
            take_while1(is_identifier_start),
            take_while_m_n(0, usize::MAX, is_identifier_continue),
        ))),
        |s: &str| s.to_string(),
    )(input)
}

fn parse_string_inner(input: &str) -> Res<&str, String> {
    let mut result = String::new();
    let mut remaining = input;

    loop {
        match remaining.chars().next() {
            Some('"') => break,
            Some('\\') => {
                let (new_remaining, escaped_char) = parse_escaped_char(remaining)?;
                result.push(escaped_char);
                remaining = new_remaining;
            }
            Some(c) if c == '\n' || c == '\r' => {
                // JSON strings cannot contain unescaped newlines
                return Err(nom::Err::Error(VerboseError::from_error_kind(remaining, nom::error::ErrorKind::Char)));
            }
            Some(c) => {
                result.push(c);
                remaining = &remaining[c.len_utf8()..];
            }
            None => return Err(nom::Err::Error(VerboseError::from_error_kind(remaining, nom::error::ErrorKind::Eof))),
        }
    }

    Ok((remaining, result))
}

fn parse_string(input: &str) -> Res<&str, Value> {
    context(
        "string",
        preceded(char('"'), cut(terminated(parse_string_inner, char('"')))),
    )(input)
    .map(|(next_input, res)| (next_input, Value::String(res)))
}

fn parse_array(input: &str) -> Res<&str, Value> {
    context(
        "array",
        preceded(
            char('['),
            cut(terminated(
                map(separated_list0(ws(char(',')), ws(parse_value)), Value::Array),
                ws(char(']')),
            )),
        ),
    )(input)
}

fn parse_quoted_key(input: &str) -> Res<&str, String> {
    preceded(char('"'), cut(terminated(parse_string_inner, char('"'))))(input)
}

fn parse_key(input: &str) -> Res<&str, String> {
    alt((parse_quoted_key, parse_identifier))(input)
}

fn parse_key_value(input: &str) -> Res<&str, (String, Value)> {
    alt((parse_variable_assignment, parse_regular_key_value))(input)
}

fn parse_regular_key_value(input: &str) -> Res<&str, (String, Value)> {
    separated_pair(
        parse_key,
        ws(char(':')),
        ws(parse_value),
    )(input)
}

fn parse_variable_assignment(input: &str) -> Res<&str, (String, Value)> {
    let (input, key) = parse_identifier(input)?;
    let (input, _) = ws(char('='))(input)?;
    let (input, value) = ws(parse_value)(input)?;

    // Return the key as-is, the Value contains the assignment info
    Ok((input, (key.clone(), Value::VariableAssignment(key, Box::new(value)))))
}

fn parse_variable_reference(input: &str) -> Res<&str, Value> {
    map(parse_identifier, |name| Value::VariableReference(name))(input)
}

fn parse_function_call(input: &str) -> Res<&str, Value> {
    let (input, name) = parse_identifier(input)?;
    let (input, _) = char('(')(input)?;
    let (input, args) = separated_list0(ws(char(',')), ws(parse_value))(input)?;
    let (input, _) = char(')')(input)?;
    Ok((input, Value::FunctionCall(name, args)))
}

fn parse_document_variable_assignment(input: &str) -> Res<&str, Value> {
    let (input, name) = parse_identifier(input)?;
    let (input, _) = ws(char('='))(input)?;
    let (input, value) = ws(parse_value)(input)?;
    Ok((input, Value::VariableAssignment(name, Box::new(value))))
}

fn parse_object(input: &str) -> Res<&str, Value> {
    context(
        "object",
        preceded(
            char('{'),
            cut(terminated(
                map(
                    separated_list0(ws(char(',')), ws(parse_key_value)),
                    |tuple_vec| Value::Object(tuple_vec.into_iter().collect::<IndexMap<_, _>>()),
                ),
                ws(char('}')),
            )),
        ),
    )(input)
}

fn parse_value(input: &str) -> Res<&str, Value> {
    preceded(
        parse_whitespace_and_comments,
        alt((parse_null, parse_bool, parse_number, parse_string, parse_array, parse_object, parse_function_call, parse_variable_reference)),
    )(input)
}

pub fn parse_json(input: &str) -> Result<Value> {
    let original_input = input;
    let result = preceded(parse_whitespace_and_comments, parse_value)(input);
    match result {
        Ok((remaining, value)) => {
            let (remaining, _) = parse_whitespace_and_comments(remaining).unwrap_or((remaining, ()));
            if remaining.is_empty() {
                Ok(value)
            } else {
                let (_line, _column) = crate::error::calculate_position_accurate(original_input, remaining);
                Err(crate::error::create_friendly_parse_error(
                    original_input,
                    remaining,
                    "Unexpected trailing characters"
                ))
            }
        }
        Err(e) => {
            // Convert nom error to friendly error format
            match e {
                nom::Err::Error(ve) | nom::Err::Failure(ve) => {
                    Err(convert_nom_error_to_friendly(original_input, ve))
                }
                nom::Err::Incomplete(_) => {
                    Err(Error::ParseError("Incomplete input".to_string()))
                }
            }
        }
    }
}

fn convert_nom_error_to_friendly(original_input: &str, verbose_error: VerboseError<&str>) -> Error {
    if verbose_error.errors.is_empty() {
        return Error::ParseError("Unknown parsing error".to_string());
    }

    // Debug: print all errors to understand the chain (uncomment for debugging)
    // #[cfg(debug_assertions)]
    // {
    //     eprintln!("Error chain:");
    //     for (i, (input, kind)) in verbose_error.errors.iter().enumerate() {
    //         eprintln!("  {}: {:?} at '{}'", i, kind, &input[..input.len().min(20)]);
    //     }
    // }

    // Find the most specific error with better prioritization
    let (error_input, error_kind) = select_best_error(&verbose_error.errors);

    let message = match error_kind {
        nom::error::VerboseErrorKind::Context(ctx) => {
            match *ctx {
                "object" => "Invalid object structure - check for missing braces, commas, or colons",
                "array" => "Invalid array structure - check for missing brackets or commas",
                "string" => "Unterminated string literal - missing closing quote",
                "number" => "Invalid number format",
                "boolean" => "Expected 'true' or 'false'",
                "null" => "Expected 'null'",
                "value" => "Expected a valid JSON value (string, number, boolean, null, array, or object)",
                "identifier" => "Invalid unquoted key - keys must start with letter, underscore, or $ and contain only letters, numbers, underscores, or $",
                "block_comment" => "Unterminated block comment - missing closing '*/'",
                _ => "Invalid syntax",
            }
        }
        nom::error::VerboseErrorKind::Char(ch) => {
            match ch {
                '"' => "Missing closing quote for string",
                '}' => "Missing closing brace '}' - check for unclosed objects or missing commas",
                ']' => "Missing closing bracket ']' - check for unclosed arrays or missing commas",
                ':' => "Missing colon ':' after object key",
                ',' => "Missing comma ',' between array elements or object properties",
                _ => &format!("Unexpected character, expected '{}'", ch),
            }
        }
        nom::error::VerboseErrorKind::Nom(_) => "Syntax error",
    };

    crate::error::create_friendly_parse_error(original_input, error_input, message)
}

// Parse line comment as Value
fn parse_line_comment_value(input: &str) -> Res<&str, Value> {
    let (input, _) = tag("//")(input)?;
    let (input, content) = take_while(|c| c != '\n')(input)?;
    let (input, _) = alt((tag("\n"), tag("")))(input)?; // consume newline if present
    Ok((input, Value::LineComment(content.trim().to_string())))
}

// Parse block comment as Value
fn parse_block_comment_value(input: &str) -> Res<&str, Value> {
    let (input, _) = tag("/*")(input)?;
    let (input, content) = take_until("*/")(input)?;
    let (input, _) = tag("*/")(input)?;
    Ok((input, Value::BlockComment(content.trim().to_string())))
}

// Parse any comment as Value
fn parse_comment_value(input: &str) -> Res<&str, Value> {
    alt((parse_line_comment_value, parse_block_comment_value))(input)
}


// Parse a complete document with comments
pub fn parse_document(input: &str) -> Result<Document> {
    let mut remaining = input;
    let mut document = Document::new();
    let mut found_main_value = false;

    // Parse leading comments and whitespace
    loop {
        // Skip whitespace
        if let Ok((new_remaining, _)) = multispace0::<&str, VerboseError<&str>>(remaining) {
            remaining = new_remaining;
        }

        if remaining.is_empty() {
            break;
        }

        // Try to parse a comment
        if let Ok((new_remaining, comment)) = parse_comment_value(remaining) {
            document.items.push(comment);
            remaining = new_remaining;
            continue;
        }

        // Try to parse a variable assignment
        if let Ok((new_remaining, var_assignment)) = parse_document_variable_assignment(remaining) {
            document.items.push(var_assignment);
            remaining = new_remaining;
            continue;
        }

        // Try to parse the main value
        if !found_main_value {
            if let Ok((new_remaining, value)) = parse_value(remaining) {
                document.items.push(value);
                remaining = new_remaining;
                found_main_value = true;
                continue;
            }
        }

        // If we can't parse anything, break
        break;
    }

    // Parse any trailing comments
    loop {
        // Skip whitespace
        if let Ok((new_remaining, _)) = multispace0::<&str, VerboseError<&str>>(remaining) {
            remaining = new_remaining;
        }

        if remaining.is_empty() {
            break;
        }

        // Try to parse trailing comments
        if let Ok((new_remaining, comment)) = parse_comment_value(remaining) {
            document.items.push(comment);
            remaining = new_remaining;
            continue;
        }

        break;
    }

    // Check if we have unparsed content
    if let Ok((new_remaining, _)) = multispace0::<&str, VerboseError<&str>>(remaining) {
        remaining = new_remaining;
    }
    if !remaining.is_empty() {
        return Err(crate::error::create_friendly_parse_error(
            input,
            remaining,
            "Unexpected trailing characters"
        ));
    }

    // Ensure we have at least one main value
    if !found_main_value {
        return Err(Error::ParseError("No valid JSON value found".to_string()));
    }

    Ok(document)
}

fn select_best_error<'a>(
    errors: &'a [(&'a str, nom::error::VerboseErrorKind)],
) -> (&'a str, &'a nom::error::VerboseErrorKind) {
    // Priority order for error selection:
    // 1. Specific character errors (Char)
    // 2. Context errors for specific constructs (string, array before object)
    // 3. Generic context errors (object, value)
    // 4. Other nom errors

    // First, try to find character errors
    if let Some(error) = errors.iter().rev().find(|(_, kind)| {
        matches!(kind, nom::error::VerboseErrorKind::Char(_))
    }) {
        return (error.0, &error.1);
    }

    // Next, look for specific context errors that are more meaningful
    let specific_contexts = ["string", "array", "number", "boolean", "null", "identifier", "block_comment"];
    if let Some(error) = errors.iter().rev().find(|(_, kind)| {
        if let nom::error::VerboseErrorKind::Context(ctx) = kind {
            specific_contexts.contains(ctx)
        } else {
            false
        }
    }) {
        return (error.0, &error.1);
    }

    // Fall back to the last error
    let last_error = errors.last().unwrap();
    (last_error.0, &last_error.1)
}