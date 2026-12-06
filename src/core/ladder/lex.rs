//! lex.rs — the lexical layer of the JavaScript shape rules.
//!
//! Strings, comments and regular-expression literals carry no structure, so
//! they are masked out before anything is measured. Masking keeps every byte
//! offset, so a masked line still maps back to the line it came from.

/// The keywords after which a slash opens a regular expression, not a division.
const REGEX_KEYWORDS: [&str; 14] = [
    "return",
    "typeof",
    "instanceof",
    "in",
    "of",
    "new",
    "delete",
    "void",
    "case",
    "do",
    "else",
    "yield",
    "await",
    "throw",
];

/// The last significant token, enough to tell a regex from a division.
#[derive(Clone, Copy, PartialEq)]
enum Last {
    Nothing,
    Word,
    Number,
    CloseParen,
    CloseBracket,
    Other,
}

/// Replace every string literal, comment and regular expression with spaces.
///
/// The offsets are kept: the masked text is the same length as the source.
pub fn mask(source: &str) -> String {
    let chars: Vec<char> = source.chars().collect();
    let mut out: String = String::with_capacity(source.len());
    let mut i = 0;
    let mut last: Last = Last::Nothing;
    let mut last_word = String::new();
    while i < chars.len() {
        let c = chars[i];
        let next = if i + 1 < chars.len() {
            chars[i + 1]
        } else {
            '\0'
        };
        if c == '/' && next == '/' {
            while i < chars.len() && chars[i] != '\n' {
                out.push(' ');
                i += 1;
            }
            continue;
        }
        if c == '/' && next == '*' {
            out.push(' ');
            out.push(' ');
            i += 2;
            while i < chars.len() {
                if chars[i] == '*' && i + 1 < chars.len() && chars[i + 1] == '/' {
                    out.push(' ');
                    out.push(' ');
                    i += 2;
                    break;
                }
                out.push(if chars[i] == '\n' { '\n' } else { ' ' });
                i += 1;
            }
            continue;
        }
        if c == '"' || c == '\'' || c == '`' {
            let quote = c;
            out.push(' ');
            i += 1;
            while i < chars.len() {
                if chars[i] == '\\' && i + 1 < chars.len() {
                    out.push(' ');
                    out.push(' ');
                    i += 2;
                    continue;
                }
                if chars[i] == quote {
                    out.push(' ');
                    i += 1;
                    break;
                }
                out.push(if chars[i] == '\n' { '\n' } else { ' ' });
                i += 1;
            }
            last = Last::Other;
            last_word.clear();
            continue;
        }
        if c == '/' && opens_regex(last, &last_word) {
            if let Some(end) = scan_regex(&chars, i) {
                for _ in i..=end {
                    out.push(' ');
                }
                i = end + 1;
                last = Last::Other;
                last_word.clear();
                continue;
            }
        }
        if c.is_alphanumeric() || c == '_' || c == '$' {
            let start = i;
            while i < chars.len()
                && (chars[i].is_alphanumeric() || chars[i] == '_' || chars[i] == '$')
            {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            out.push_str(&word);
            let numeric = word.chars().next().is_some_and(|f| f.is_ascii_digit());
            last = if numeric { Last::Number } else { Last::Word };
            last_word = word;
            continue;
        }
        out.push(c);
        i += 1;
        last_word.clear();
        last = match c {
            ')' => Last::CloseParen,
            ']' => Last::CloseBracket,
            _ => Last::Other,
        };
    }
    out
}

/// Whether a slash at this point opens a regular expression.
fn opens_regex(last: Last, last_word: &str) -> bool {
    match last {
        Last::Nothing => true,
        Last::Number => false,
        Last::CloseParen => false,
        Last::CloseBracket => false,
        Last::Word => !REGEX_KEYWORDS.contains(&last_word),
        Last::Other => true,
    }
}

/// The index of the slash that closes the regular expression at `start`.
///
/// A slash that is not closed before the end of the line is a division.
fn scan_regex(chars: &[char], start: usize) -> Option<usize> {
    let mut i = start + 1;
    let mut in_class = false;
    while i < chars.len() {
        let c = chars[i];
        if c == '\\' {
            i += 2;
            continue;
        }
        if c == '\n' {
            return None;
        }
        if in_class {
            if c == ']' {
                in_class = false;
            }
            i += 1;
            continue;
        }
        if c == '[' {
            in_class = true;
            i += 1;
            continue;
        }
        if c == '/' {
            return Some(i);
        }
        i += 1;
    }
    None
}

/// One identifier that is longer than the ladder allows.
pub struct LongIdent {
    pub name: String,
    pub line: usize,
}

/// Every identifier in the source that is longer than `limit`.
pub fn long_identifiers(masked: &str, limit: usize) -> Vec<LongIdent> {
    let chars: Vec<char> = masked.chars().collect();
    let mut out: Vec<LongIdent> = Vec::new();
    let mut line = 1usize;
    let mut i = 0usize;
    while i < chars.len() {
        let c = chars[i];
        if c == '\n' {
            line += 1;
            i += 1;
            continue;
        }
        if c.is_ascii_alphabetic() || c == '_' || c == '$' {
            let start = i;
            while i < chars.len()
                && (chars[i].is_ascii_alphanumeric() || chars[i] == '_' || chars[i] == '$')
            {
                i += 1;
            }
            let name: String = chars[start..i].iter().collect();
            if name.len() > limit {
                out.push(LongIdent { name, line });
            }
            continue;
        }
        i += 1;
    }
    out
}
