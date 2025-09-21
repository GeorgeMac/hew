use crate::ast::Value;
use crate::error::{Error, Result};
use base64::{Engine as _, engine::general_purpose};
use chrono::{DateTime, Utc};
use rand::{distributions::Alphanumeric, Rng};
use sha2::{Sha256, Digest};
use std::collections::HashSet;
use std::path::Path;
use uuid::Uuid;

// String manipulation functions

pub fn builtin_upper(args: &[Value]) -> Result<Value> {
    if args.len() != 1 {
        return Err(Error::ParseError("upper() requires exactly one argument".to_string()));
    }
    match &args[0] {
        Value::String(s) => Ok(Value::String(s.to_uppercase())),
        _ => Err(Error::ParseError("upper() argument must be a string".to_string())),
    }
}

pub fn builtin_lower(args: &[Value]) -> Result<Value> {
    if args.len() != 1 {
        return Err(Error::ParseError("lower() requires exactly one argument".to_string()));
    }
    match &args[0] {
        Value::String(s) => Ok(Value::String(s.to_lowercase())),
        _ => Err(Error::ParseError("lower() argument must be a string".to_string())),
    }
}

pub fn builtin_trim(args: &[Value]) -> Result<Value> {
    if args.len() != 1 {
        return Err(Error::ParseError("trim() requires exactly one argument".to_string()));
    }
    match &args[0] {
        Value::String(s) => Ok(Value::String(s.trim().to_string())),
        _ => Err(Error::ParseError("trim() argument must be a string".to_string())),
    }
}

pub fn builtin_replace(args: &[Value]) -> Result<Value> {
    if args.len() != 3 {
        return Err(Error::ParseError("replace() requires exactly three arguments (string, old, new)".to_string()));
    }
    let (string, old, new) = match (&args[0], &args[1], &args[2]) {
        (Value::String(s), Value::String(o), Value::String(n)) => (s, o, n),
        _ => return Err(Error::ParseError("replace() arguments must all be strings".to_string())),
    };
    Ok(Value::String(string.replace(old, new)))
}

pub fn builtin_split(args: &[Value]) -> Result<Value> {
    if args.len() != 2 {
        return Err(Error::ParseError("split() requires exactly two arguments (string, delimiter)".to_string()));
    }
    let (string, delimiter) = match (&args[0], &args[1]) {
        (Value::String(s), Value::String(d)) => (s, d),
        _ => return Err(Error::ParseError("split() arguments must be strings".to_string())),
    };
    let parts: Vec<Value> = string
        .split(delimiter)
        .map(|s| Value::String(s.to_string()))
        .collect();
    Ok(Value::Array(parts))
}

pub fn builtin_join(args: &[Value]) -> Result<Value> {
    if args.len() != 2 {
        return Err(Error::ParseError("join() requires exactly two arguments (array, delimiter)".to_string()));
    }
    let (array, delimiter) = match (&args[0], &args[1]) {
        (Value::Array(a), Value::String(d)) => (a, d),
        _ => return Err(Error::ParseError("join() requires an array and a string delimiter".to_string())),
    };

    let strings: Result<Vec<String>> = array
        .iter()
        .map(|v| match v {
            Value::String(s) => Ok(s.clone()),
            Value::Number(n) => Ok(if n.fract() == 0.0 { format!("{}", *n as i64) } else { n.to_string() }),
            Value::Bool(b) => Ok(b.to_string()),
            Value::Null => Ok("null".to_string()),
            _ => Err(Error::ParseError("join() array elements must be strings, numbers, booleans, or null".to_string())),
        })
        .collect();

    match strings {
        Ok(strs) => Ok(Value::String(strs.join(delimiter))),
        Err(e) => Err(e),
    }
}

pub fn builtin_length(args: &[Value]) -> Result<Value> {
    if args.len() != 1 {
        return Err(Error::ParseError("length() requires exactly one argument".to_string()));
    }
    match &args[0] {
        Value::String(s) => Ok(Value::Number(s.chars().count() as f64)),
        Value::Array(arr) => Ok(Value::Number(arr.len() as f64)),
        _ => Err(Error::ParseError("length() argument must be a string or array".to_string())),
    }
}

pub fn builtin_substring(args: &[Value]) -> Result<Value> {
    if args.len() != 3 {
        return Err(Error::ParseError("substring() requires exactly three arguments (string, start, end)".to_string()));
    }
    let (string, start, end) = match (&args[0], &args[1], &args[2]) {
        (Value::String(s), Value::Number(start), Value::Number(end)) => (s, *start as usize, *end as usize),
        _ => return Err(Error::ParseError("substring() requires a string and two numbers".to_string())),
    };

    let chars: Vec<char> = string.chars().collect();
    if start > chars.len() || end > chars.len() || start > end {
        return Err(Error::ParseError("substring() indices out of bounds".to_string()));
    }

    let substring: String = chars[start..end].iter().collect();
    Ok(Value::String(substring))
}

// Path manipulation functions

pub fn builtin_path_join(args: &[Value]) -> Result<Value> {
    if args.is_empty() {
        return Err(Error::ParseError("path_join() requires at least one argument".to_string()));
    }

    let mut path_parts = Vec::new();
    for arg in args {
        match arg {
            Value::String(s) => path_parts.push(s.as_str()),
            _ => return Err(Error::ParseError("path_join() arguments must be strings".to_string())),
        }
    }

    let mut path = std::path::PathBuf::new();
    for part in path_parts {
        path.push(part);
    }

    Ok(Value::String(path.to_string_lossy().to_string()))
}

pub fn builtin_path_dirname(args: &[Value]) -> Result<Value> {
    if args.len() != 1 {
        return Err(Error::ParseError("path_dirname() requires exactly one argument".to_string()));
    }
    match &args[0] {
        Value::String(s) => {
            let path = Path::new(s);
            match path.parent() {
                Some(parent) => Ok(Value::String(parent.to_string_lossy().to_string())),
                None => Ok(Value::String("".to_string())),
            }
        }
        _ => Err(Error::ParseError("path_dirname() argument must be a string".to_string())),
    }
}

pub fn builtin_path_basename(args: &[Value]) -> Result<Value> {
    if args.len() != 1 {
        return Err(Error::ParseError("path_basename() requires exactly one argument".to_string()));
    }
    match &args[0] {
        Value::String(s) => {
            let path = Path::new(s);
            match path.file_name() {
                Some(name) => Ok(Value::String(name.to_string_lossy().to_string())),
                None => Ok(Value::String("".to_string())),
            }
        }
        _ => Err(Error::ParseError("path_basename() argument must be a string".to_string())),
    }
}

pub fn builtin_path_extension(args: &[Value]) -> Result<Value> {
    if args.len() != 1 {
        return Err(Error::ParseError("path_extension() requires exactly one argument".to_string()));
    }
    match &args[0] {
        Value::String(s) => {
            let path = Path::new(s);
            match path.extension() {
                Some(ext) => Ok(Value::String(ext.to_string_lossy().to_string())),
                None => Ok(Value::String("".to_string())),
            }
        }
        _ => Err(Error::ParseError("path_extension() argument must be a string".to_string())),
    }
}

// Array functions

pub fn builtin_first(args: &[Value]) -> Result<Value> {
    if args.len() != 1 {
        return Err(Error::ParseError("first() requires exactly one argument".to_string()));
    }
    match &args[0] {
        Value::Array(arr) => {
            if arr.is_empty() {
                Ok(Value::Null)
            } else {
                Ok(arr[0].clone())
            }
        }
        _ => Err(Error::ParseError("first() argument must be an array".to_string())),
    }
}

pub fn builtin_last(args: &[Value]) -> Result<Value> {
    if args.len() != 1 {
        return Err(Error::ParseError("last() requires exactly one argument".to_string()));
    }
    match &args[0] {
        Value::Array(arr) => {
            if arr.is_empty() {
                Ok(Value::Null)
            } else {
                Ok(arr[arr.len() - 1].clone())
            }
        }
        _ => Err(Error::ParseError("last() argument must be an array".to_string())),
    }
}

pub fn builtin_contains(args: &[Value]) -> Result<Value> {
    if args.len() != 2 {
        return Err(Error::ParseError("contains() requires exactly two arguments (array, value)".to_string()));
    }
    match &args[0] {
        Value::Array(arr) => {
            let target = &args[1];
            Ok(Value::Bool(arr.contains(target)))
        }
        _ => Err(Error::ParseError("contains() first argument must be an array".to_string())),
    }
}

pub fn builtin_unique(args: &[Value]) -> Result<Value> {
    if args.len() != 1 {
        return Err(Error::ParseError("unique() requires exactly one argument".to_string()));
    }
    match &args[0] {
        Value::Array(arr) => {
            let mut seen = HashSet::new();
            let mut unique_items = Vec::new();

            for item in arr {
                // Create a string representation for comparison
                let key = match item {
                    Value::String(s) => format!("s:{}", s),
                    Value::Number(n) => format!("n:{}", n),
                    Value::Bool(b) => format!("b:{}", b),
                    Value::Null => "null".to_string(),
                    _ => return Err(Error::ParseError("unique() only supports arrays of strings, numbers, booleans, and null".to_string())),
                };

                if seen.insert(key) {
                    unique_items.push(item.clone());
                }
            }

            Ok(Value::Array(unique_items))
        }
        _ => Err(Error::ParseError("unique() argument must be an array".to_string())),
    }
}

pub fn builtin_sort(args: &[Value]) -> Result<Value> {
    if args.len() != 1 {
        return Err(Error::ParseError("sort() requires exactly one argument".to_string()));
    }
    match &args[0] {
        Value::Array(arr) => {
            let mut sorted_items = arr.clone();

            // Sort by type first, then by value
            sorted_items.sort_by(|a, b| {
                match (a, b) {
                    (Value::String(s1), Value::String(s2)) => s1.cmp(s2),
                    (Value::Number(n1), Value::Number(n2)) => n1.partial_cmp(n2).unwrap_or(std::cmp::Ordering::Equal),
                    (Value::Bool(b1), Value::Bool(b2)) => b1.cmp(b2),
                    (Value::Null, Value::Null) => std::cmp::Ordering::Equal,
                    // Type ordering: null < bool < number < string
                    (Value::Null, _) => std::cmp::Ordering::Less,
                    (_, Value::Null) => std::cmp::Ordering::Greater,
                    (Value::Bool(_), Value::Number(_)) => std::cmp::Ordering::Less,
                    (Value::Bool(_), Value::String(_)) => std::cmp::Ordering::Less,
                    (Value::Number(_), Value::Bool(_)) => std::cmp::Ordering::Greater,
                    (Value::Number(_), Value::String(_)) => std::cmp::Ordering::Less,
                    (Value::String(_), Value::Bool(_)) => std::cmp::Ordering::Greater,
                    (Value::String(_), Value::Number(_)) => std::cmp::Ordering::Greater,
                    _ => std::cmp::Ordering::Equal,
                }
            });

            Ok(Value::Array(sorted_items))
        }
        _ => Err(Error::ParseError("sort() argument must be an array".to_string())),
    }
}

pub fn builtin_reverse(args: &[Value]) -> Result<Value> {
    if args.len() != 1 {
        return Err(Error::ParseError("reverse() requires exactly one argument".to_string()));
    }
    match &args[0] {
        Value::Array(arr) => {
            let mut reversed = arr.clone();
            reversed.reverse();
            Ok(Value::Array(reversed))
        }
        _ => Err(Error::ParseError("reverse() argument must be an array".to_string())),
    }
}

// Math functions

pub fn builtin_min(args: &[Value]) -> Result<Value> {
    if args.is_empty() {
        return Err(Error::ParseError("min() requires at least one argument".to_string()));
    }

    let mut min_val = match &args[0] {
        Value::Number(n) => *n,
        _ => return Err(Error::ParseError("min() arguments must be numbers".to_string())),
    };

    for arg in &args[1..] {
        match arg {
            Value::Number(n) => {
                if *n < min_val {
                    min_val = *n;
                }
            }
            _ => return Err(Error::ParseError("min() arguments must be numbers".to_string())),
        }
    }

    Ok(Value::Number(min_val))
}

pub fn builtin_max(args: &[Value]) -> Result<Value> {
    if args.is_empty() {
        return Err(Error::ParseError("max() requires at least one argument".to_string()));
    }

    let mut max_val = match &args[0] {
        Value::Number(n) => *n,
        _ => return Err(Error::ParseError("max() arguments must be numbers".to_string())),
    };

    for arg in &args[1..] {
        match arg {
            Value::Number(n) => {
                if *n > max_val {
                    max_val = *n;
                }
            }
            _ => return Err(Error::ParseError("max() arguments must be numbers".to_string())),
        }
    }

    Ok(Value::Number(max_val))
}

pub fn builtin_round(args: &[Value]) -> Result<Value> {
    if args.len() < 1 || args.len() > 2 {
        return Err(Error::ParseError("round() requires one or two arguments (number, optional decimals)".to_string()));
    }

    let number = match &args[0] {
        Value::Number(n) => *n,
        _ => return Err(Error::ParseError("round() first argument must be a number".to_string())),
    };

    let decimals = if args.len() == 2 {
        match &args[1] {
            Value::Number(n) => *n as i32,
            _ => return Err(Error::ParseError("round() second argument must be a number".to_string())),
        }
    } else {
        0
    };

    let multiplier = 10.0_f64.powi(decimals);
    let rounded = (number * multiplier).round() / multiplier;

    Ok(Value::Number(rounded))
}

pub fn builtin_abs(args: &[Value]) -> Result<Value> {
    if args.len() != 1 {
        return Err(Error::ParseError("abs() requires exactly one argument".to_string()));
    }
    match &args[0] {
        Value::Number(n) => Ok(Value::Number(n.abs())),
        _ => Err(Error::ParseError("abs() argument must be a number".to_string())),
    }
}

pub fn builtin_floor(args: &[Value]) -> Result<Value> {
    if args.len() != 1 {
        return Err(Error::ParseError("floor() requires exactly one argument".to_string()));
    }
    match &args[0] {
        Value::Number(n) => Ok(Value::Number(n.floor())),
        _ => Err(Error::ParseError("floor() argument must be a number".to_string())),
    }
}

pub fn builtin_ceil(args: &[Value]) -> Result<Value> {
    if args.len() != 1 {
        return Err(Error::ParseError("ceil() requires exactly one argument".to_string()));
    }
    match &args[0] {
        Value::Number(n) => Ok(Value::Number(n.ceil())),
        _ => Err(Error::ParseError("ceil() argument must be a number".to_string())),
    }
}

// Date/time functions

pub fn builtin_now(args: &[Value]) -> Result<Value> {
    if !args.is_empty() {
        return Err(Error::ParseError("now() takes no arguments".to_string()));
    }
    let now = Utc::now();
    Ok(Value::String(now.to_rfc3339()))
}

pub fn builtin_date_format(args: &[Value]) -> Result<Value> {
    if args.len() != 2 {
        return Err(Error::ParseError("date_format() requires exactly two arguments (timestamp, format)".to_string()));
    }

    let (timestamp, format_str) = match (&args[0], &args[1]) {
        (Value::String(ts), Value::String(fmt)) => (ts, fmt),
        _ => return Err(Error::ParseError("date_format() arguments must be strings".to_string())),
    };

    // Parse the timestamp
    let datetime = DateTime::parse_from_rfc3339(timestamp)
        .map_err(|_| Error::ParseError("date_format() invalid timestamp format, expected RFC3339".to_string()))?;

    // Format using chrono format string
    let formatted = datetime.format(format_str).to_string();
    Ok(Value::String(formatted))
}

// Encoding functions

pub fn builtin_base64_encode(args: &[Value]) -> Result<Value> {
    if args.len() != 1 {
        return Err(Error::ParseError("base64_encode() requires exactly one argument".to_string()));
    }
    match &args[0] {
        Value::String(s) => {
            let encoded = general_purpose::STANDARD.encode(s.as_bytes());
            Ok(Value::String(encoded))
        }
        _ => Err(Error::ParseError("base64_encode() argument must be a string".to_string())),
    }
}

pub fn builtin_base64_decode(args: &[Value]) -> Result<Value> {
    if args.len() != 1 {
        return Err(Error::ParseError("base64_decode() requires exactly one argument".to_string()));
    }
    match &args[0] {
        Value::String(s) => {
            match general_purpose::STANDARD.decode(s) {
                Ok(bytes) => {
                    match String::from_utf8(bytes) {
                        Ok(decoded) => Ok(Value::String(decoded)),
                        Err(_) => Err(Error::ParseError("base64_decode() decoded bytes are not valid UTF-8".to_string())),
                    }
                }
                Err(_) => Err(Error::ParseError("base64_decode() invalid base64 input".to_string())),
            }
        }
        _ => Err(Error::ParseError("base64_decode() argument must be a string".to_string())),
    }
}

pub fn builtin_url_encode(args: &[Value]) -> Result<Value> {
    if args.len() != 1 {
        return Err(Error::ParseError("url_encode() requires exactly one argument".to_string()));
    }
    match &args[0] {
        Value::String(s) => {
            let encoded = urlencoding::encode(s);
            Ok(Value::String(encoded.to_string()))
        }
        _ => Err(Error::ParseError("url_encode() argument must be a string".to_string())),
    }
}

// Hash/ID functions

pub fn builtin_uuid(args: &[Value]) -> Result<Value> {
    if !args.is_empty() {
        return Err(Error::ParseError("uuid() takes no arguments".to_string()));
    }
    let uuid = Uuid::new_v4();
    Ok(Value::String(uuid.to_string()))
}

pub fn builtin_hash(args: &[Value]) -> Result<Value> {
    if args.len() != 2 {
        return Err(Error::ParseError("hash() requires exactly two arguments (string, algorithm)".to_string()));
    }

    let (input, algorithm) = match (&args[0], &args[1]) {
        (Value::String(s), Value::String(alg)) => (s, alg),
        _ => return Err(Error::ParseError("hash() arguments must be strings".to_string())),
    };

    match algorithm.as_str() {
        "sha256" => {
            let mut hasher = Sha256::new();
            hasher.update(input.as_bytes());
            let result = hasher.finalize();
            Ok(Value::String(format!("{:x}", result)))
        }
        "md5" => {
            let digest = md5::compute(input.as_bytes());
            Ok(Value::String(format!("{:x}", digest)))
        }
        _ => Err(Error::ParseError("hash() unsupported algorithm, supported: sha256, md5".to_string())),
    }
}

pub fn builtin_random_string(args: &[Value]) -> Result<Value> {
    if args.len() != 1 {
        return Err(Error::ParseError("random_string() requires exactly one argument".to_string()));
    }

    let length = match &args[0] {
        Value::Number(n) => *n as usize,
        _ => return Err(Error::ParseError("random_string() argument must be a number".to_string())),
    };

    if length > 1000 {
        return Err(Error::ParseError("random_string() length cannot exceed 1000 characters".to_string()));
    }

    let random_string: String = rand::thread_rng()
        .sample_iter(&Alphanumeric)
        .take(length)
        .map(char::from)
        .collect();

    Ok(Value::String(random_string))
}