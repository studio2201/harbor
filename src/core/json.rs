//! json.rs — a small strict JSON value type for extension metadata.
use std::fmt::Write as _;

use crate::core::json_parse::Parser;

/// A JSON value; objects keep the order they were read in.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Value>),
    Obj(Vec<(String, Value)>),
}

impl Value {
    /// The member with this key, when the value is an object.
    pub fn get(&self, key: &str) -> Option<&Value> {
        match self {
            Value::Obj(items) => items.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    /// The value as a string.
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::Str(text) => Some(text),
            _ => None,
        }
    }

    /// The value as a whole number.
    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Value::Num(n) if n.fract() == 0.0 => Some(*n as i64),
            _ => None,
        }
    }

    /// The value as an array.
    pub fn as_arr(&self) -> Option<&Vec<Value>> {
        match self {
            Value::Arr(items) => Some(items),
            _ => None,
        }
    }

    /// Replace or add a member of an object.
    pub fn set(&mut self, key: &str, value: Value) -> bool {
        match self {
            Value::Obj(items) => {
                for (k, v) in items.iter_mut() {
                    if k == key {
                        *v = value;
                        return true;
                    }
                }
                items.push((key.to_string(), value));
                true
            }
            _ => false,
        }
    }
}

/// Parse a JSON document, failing closed on anything malformed.
pub fn parse(text: &str) -> Result<Value, String> {
    let mut parser = Parser::new(text);
    let value = parse_value(&mut parser)?;
    parser.skip_ws();
    if parser.pos() != text.len() {
        return Err(format!("trailing data at byte {}", parser.pos()));
    }
    Ok(value)
}

/// Read one value from the parser.
fn parse_value(parser: &mut Parser) -> Result<Value, String> {
    let raw = parser.raw_value()?;
    parse_raw(raw)
}

/// Turn the raw text of a value into a value.
fn parse_raw(raw: &str) -> Result<Value, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("empty value".to_string());
    }
    let first = trimmed.as_bytes()[0];
    match first {
        b'{' => {
            let mut parser = Parser::new(trimmed);
            let members = parser.object_members()?;
            let mut items = Vec::new();
            for (key, value) in members {
                items.push((key, parse_raw(value)?));
            }
            Ok(Value::Obj(items))
        }
        b'[' => {
            let mut parser = Parser::new(trimmed);
            let raws = parser.array_items()?;
            let mut items = Vec::new();
            for value in raws {
                items.push(parse_raw(value)?);
            }
            Ok(Value::Arr(items))
        }
        b'"' => {
            let mut parser = Parser::new(trimmed);
            parser.string().map(Value::Str)
        }
        b't' => Ok(Value::Bool(true)),
        b'f' => Ok(Value::Bool(false)),
        b'n' => Ok(Value::Null),
        _ => trimmed
            .parse::<f64>()
            .map(Value::Num)
            .map_err(|e| e.to_string()),
    }
}

/// Write a value as compact JSON text.
pub fn to_compact(value: &Value) -> String {
    let mut out = String::new();
    write_value(&mut out, value, 0, 0);
    out
}

/// Write a value as indented JSON text.
pub fn to_pretty(value: &Value, indent: usize) -> String {
    let mut out = String::new();
    write_value(&mut out, value, indent, 0);
    out
}

/// Write one value as JSON text.
fn write_value(out: &mut String, value: &Value, indent: usize, depth: usize) {
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(true) => out.push_str("true"),
        Value::Bool(false) => out.push_str("false"),
        Value::Num(n) => {
            if n.fract() == 0.0 && n.abs() < 1e15 {
                let _ = write!(out, "{}", *n as i64);
            } else {
                let _ = write!(out, "{}", n);
            }
        }
        Value::Str(text) => write_string(out, text),
        Value::Arr(items) => {
            if items.is_empty() {
                out.push_str("[]");
                return;
            }
            out.push('[');
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                newline(out, indent, depth + 1);
                write_value(out, item, indent, depth + 1);
            }
            newline(out, indent, depth);
            out.push(']');
        }
        Value::Obj(items) => {
            if items.is_empty() {
                out.push_str("{}");
                return;
            }
            out.push('{');
            for (index, (key, val)) in items.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                newline(out, indent, depth + 1);
                write_string(out, key);
                out.push_str(": ");
                write_value(out, val, indent, depth + 1);
            }
            newline(out, indent, depth);
            out.push('}');
        }
    }
}

/// Start a new indented line, when indenting.
fn newline(out: &mut String, indent: usize, depth: usize) {
    if indent == 0 {
        return;
    }
    out.push('\n');
    for _ in 0..(indent * depth) {
        out.push(' ');
    }
}

/// Write a string as a JSON string literal.
fn write_string(out: &mut String, text: &str) {
    out.push('"');
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}
