use crate::ast::Value;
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
use std::collections::HashMap;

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
    value(
        (),
        delimited(
            tag("/*"),
            take_until("*/"),
            tag("*/"),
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
    separated_pair(
        parse_key,
        ws(char(':')),
        ws(parse_value),
    )(input)
}

fn parse_object(input: &str) -> Res<&str, Value> {
    context(
        "object",
        preceded(
            char('{'),
            cut(terminated(
                map(
                    separated_list0(ws(char(',')), ws(parse_key_value)),
                    |tuple_vec| Value::Object(tuple_vec.into_iter().collect::<HashMap<_, _>>()),
                ),
                ws(char('}')),
            )),
        ),
    )(input)
}

fn parse_value(input: &str) -> Res<&str, Value> {
    preceded(
        parse_whitespace_and_comments,
        alt((parse_null, parse_bool, parse_number, parse_string, parse_array, parse_object)),
    )(input)
}

pub fn parse_json(input: &str) -> Result<Value> {
    let result = preceded(parse_whitespace_and_comments, parse_value)(input);
    match result {
        Ok((remaining, value)) => {
            let (remaining, _) = parse_whitespace_and_comments(remaining).unwrap_or((remaining, ()));
            if remaining.is_empty() {
                Ok(value)
            } else {
                Err(Error::ParseError(format!(
                    "Unexpected trailing characters: '{}'",
                    remaining
                )))
            }
        }
        Err(e) => Err(Error::from(e)),
    }
}