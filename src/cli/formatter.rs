use crate::ast::{Value, Document};
use indexmap::IndexMap;

// ANSI color codes
const RESET: &str = "\x1b[0m";
const GREEN: &str = "\x1b[32m";
const YELLOW: &str = "\x1b[33m";
const BLUE: &str = "\x1b[34m";
const MAGENTA: &str = "\x1b[35m";
const CYAN: &str = "\x1b[36m";
const GRAY: &str = "\x1b[90m";

pub fn format_document_pretty(document: &Document, color: bool) -> String {
    let mut result = String::new();

    for item in &document.items {
        match item {
            Value::LineComment(content) => {
                if color {
                    result.push_str(&format!("{}// {}{}\n", GRAY, content, RESET));
                } else {
                    result.push_str(&format!("// {}\n", content));
                }
            }
            Value::BlockComment(content) => {
                if color {
                    result.push_str(&format!("{}/* {} */{}\n", GRAY, content, RESET));
                } else {
                    result.push_str(&format!("/* {} */\n", content));
                }
            }
            _ => {
                result.push_str(&format_value(item, 0, false, color));
                result.push('\n');
            }
        }
    }

    // Remove trailing newline if present
    if result.ends_with('\n') {
        result.pop();
    }

    result
}

pub fn format_hew_compact(value: &Value, color: bool) -> String {
    format_value(value, 0, true, color)
}

pub fn format_value(value: &Value, indent_level: usize, compact: bool, color: bool) -> String {
    match value {
        Value::Null => {
            if color {
                format!("{MAGENTA}null{RESET}")
            } else {
                "null".to_string()
            }
        }
        Value::Bool(b) => {
            if color {
                format!("{YELLOW}{}{RESET}", b)
            } else {
                b.to_string()
            }
        }
        Value::Number(n) => {
            let formatted = if n.fract() == 0.0 {
                format!("{}", *n as i64)
            } else {
                n.to_string()
            };
            if color {
                format!("{CYAN}{}{RESET}", formatted)
            } else {
                formatted
            }
        }
        Value::String(s) => {
            let escaped = escape_string(s);
            if color {
                format!("{GREEN}\"{}\"{RESET}", escaped)
            } else {
                format!("\"{}\"", escaped)
            }
        }
        Value::Array(arr) => format_array(arr, indent_level, compact, color),
        Value::Object(obj) => format_object(obj, indent_level, compact, color),
        Value::LineComment(content) => {
            if compact {
                String::new() // Strip comments in compact mode
            } else if color {
                format!("{GRAY}// {}{RESET}", content)
            } else {
                format!("// {}", content)
            }
        }
        Value::BlockComment(content) => {
            if compact {
                String::new() // Strip comments in compact mode
            } else if color {
                format!("{GRAY}/* {} */{RESET}", content)
            } else {
                format!("/* {} */", content)
            }
        }
        Value::VariableAssignment(name, value) => {
            if compact {
                format!("{}={}", name, format_value(value, indent_level, compact, color))
            } else if color {
                format!("{MAGENTA}{}{RESET} = {}", name, format_value(value, indent_level, compact, color))
            } else {
                format!("{} = {}", name, format_value(value, indent_level, compact, color))
            }
        }
        Value::VariableReference(name) => {
            if color {
                format!("{MAGENTA}{}{RESET}", name)
            } else {
                name.clone()
            }
        }
        Value::FunctionCall(name, args) => {
            let formatted_args: Vec<String> = args.iter()
                .map(|arg| format_value(arg, indent_level, compact, color))
                .collect();
            if color {
                format!("{MAGENTA}{}{RESET}({})", name, formatted_args.join(", "))
            } else {
                format!("{}({})", name, formatted_args.join(", "))
            }
        }
    }
}

fn format_array(arr: &[Value], indent_level: usize, compact: bool, color: bool) -> String {
    if arr.is_empty() {
        return "[]".to_string();
    }

    if compact {
        let items: Vec<String> = arr.iter()
            .map(|v| format_value(v, indent_level + 1, compact, color))
            .collect();
        if color {
            format!("[{}]", items.join(","))
        } else {
            format!("[{}]", items.join(","))
        }
    } else {
        let indent = "    ".repeat(indent_level);
        let item_indent = "    ".repeat(indent_level + 1);
        let items: Vec<String> = arr.iter()
            .map(|v| format!("{}{}", item_indent, format_value(v, indent_level + 1, compact, color)))
            .collect();
        if color {
            format!("[\n{}\n{}]", items.join(",\n"), indent)
        } else {
            format!("[\n{}\n{}]", items.join(",\n"), indent)
        }
    }
}

fn format_object(obj: &IndexMap<String, Value>, indent_level: usize, compact: bool, color: bool) -> String {
    if obj.is_empty() {
        return "{}".to_string();
    }

    if compact {
        let pairs: Vec<String> = obj.iter()
            .map(|(k, v)| {
                if v.is_variable_assignment() {
                    format_value(v, indent_level + 1, compact, color) // Variable assignments format themselves
                } else {
                    format!("{}:{}", format_key(k, color), format_value(v, indent_level + 1, compact, color))
                }
            })
            .collect();
        if color {
            format!("{{{}}}", pairs.join(","))
        } else {
            format!("{{{}}}", pairs.join(","))
        }
    } else {
        let indent = "    ".repeat(indent_level);
        let item_indent = "    ".repeat(indent_level + 1);
        let pairs: Vec<String> = obj.iter()
            .map(|(k, v)| {
                if v.is_variable_assignment() {
                    format!("{}{}", item_indent, format_value(v, indent_level + 1, compact, color)) // Variable assignments format themselves
                } else {
                    format!("{}{}: {}", item_indent, format_key(k, color), format_value(v, indent_level + 1, compact, color))
                }
            })
            .collect();
        if color {
            format!("{{\n{}\n{}}}", pairs.join(",\n"), indent)
        } else {
            format!("{{\n{}\n{}}}", pairs.join(",\n"), indent)
        }
    }
}

fn format_key(key: &str, color: bool) -> String {
    // Check if key needs quotes (if it's not a valid identifier)
    if is_valid_unquoted_key(key) {
        if color {
            format!("{BLUE}{}{RESET}", key)
        } else {
            key.to_string()
        }
    } else {
        let escaped = escape_string(key);
        if color {
            format!("{BLUE}\"{}\"{RESET}", escaped)
        } else {
            format!("\"{}\"", escaped)
        }
    }
}

fn is_valid_unquoted_key(key: &str) -> bool {
    if key.is_empty() {
        return false;
    }

    let first_char = key.chars().next().unwrap();
    if !(first_char.is_alphabetic() || first_char == '_' || first_char == '$') {
        return false;
    }

    key.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '$')
}

fn escape_string(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '"' => "\\\"".to_string(),
            '\\' => "\\\\".to_string(),
            '\n' => "\\n".to_string(),
            '\r' => "\\r".to_string(),
            '\t' => "\\t".to_string(),
            '\u{08}' => "\\b".to_string(),
            '\u{0C}' => "\\f".to_string(),
            c if c.is_control() => format!("\\u{:04x}", c as u32),
            c => c.to_string(),
        })
        .collect()
}