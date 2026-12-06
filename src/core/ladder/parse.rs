//! shape.rs — the JavaScript shape rules of the Power-of-2 ladder.
//!
//! Ported from the openOODA card `openOODA/openOODA/cards/rules.md`:
//!   rung 8  — at most 8 parameters per function
//!   rung 16 — at most 16 functions per page
//!   rung 32 — at most 32 characters per identifier
//!   rung 64 — at most 64 code lines per function
//!
//! A *function* is a top-level function declaration or a top-level function
//! expression bound to a const or let. The .oo model has no methods, so the
//! faithful reading of "functions per page" counts top-level functions only.

/// One function found in a page.
pub struct FnInfo {
    pub name: String,
    pub line: usize,
    pub params: usize,
    pub code_lines: usize,
}

/// Every function of a page, in source order.
pub fn functions(masked: &str) -> Vec<FnInfo> {
    let chars: Vec<char> = masked.chars().collect();
    let lines: Vec<&str> = masked.lines().collect();
    let mut starts: Vec<usize> = vec![0];
    for (index, c) in chars.iter().enumerate() {
        if *c == '\n' {
            starts.push(index + 1);
        }
    }
    let mut out: Vec<FnInfo> = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        let (name, paren) = match start_of(line) {
            Some(found) => found,
            None => continue,
        };
        let open = starts[index] + paren;
        let (params, after) = match match_close(&chars, open) {
            Some(close) => (count_params(&chars, open, close), close + 1),
            None => (0, open),
        };
        let code_lines = match find_body(&chars, after) {
            Some(body) => match match_close(&chars, body) {
                Some(end) => count_code_lines(&lines, index, line_of(&starts, end)),
                None => 1,
            },
            None => 1,
        };
        out.push(FnInfo {
            name,
            line: index + 1,
            params,
            code_lines,
        });
    }
    out
}

/// The name and the column of the parameter list of a top-level function.
fn start_of(line: &str) -> Option<(String, usize)> {
    let trimmed = line.trim_start();
    if line.len() != trimmed.len() {
        return None;
    }
    let mut rest = trimmed;
    if let Some(tail) = rest.strip_prefix("export ") {
        rest = tail;
    }
    if let Some(tail) = rest.strip_prefix("async ") {
        rest = tail;
    }
    if let Some(tail) = rest.strip_prefix("function ") {
        let name = take_name(tail);
        if name.is_empty() {
            return None;
        }
        let paren = tail.find('(')?;
        return Some((name, trimmed.len() - tail.len() + paren));
    }
    for keyword in ["const ", "let "] {
        if let Some(tail) = rest.strip_prefix(keyword) {
            let name = take_name(tail);
            if name.is_empty() {
                continue;
            }
            let equals = match tail.find('=') {
                Some(p) => p,
                None => continue,
            };
            let value = tail[equals + 1..].trim_start();
            let is_function = value.starts_with("function")
                || value.starts_with("async")
                || value.starts_with('(');
            if !is_function {
                continue;
            }
            let paren = match value.find('(') {
                Some(p) => p,
                None => continue,
            };
            let lead = tail[equals + 1..].len() - value.len();
            return Some((name, trimmed.len() - tail.len() + equals + 1 + lead + paren));
        }
    }
    None
}

/// The leading identifier of a fragment.
fn take_name(text: &str) -> String {
    text.chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '$')
        .collect()
}

/// The index of the bracket that closes the one at `open`.
fn match_close(chars: &[char], open: usize) -> Option<usize> {
    let mut depth = 0i32;
    let mut i = open;
    while i < chars.len() {
        match chars[i] {
            '(' | '{' | '[' => depth += 1,
            ')' | '}' | ']' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

/// The index of the brace that opens a function body.
fn find_body(chars: &[char], from: usize) -> Option<usize> {
    let mut depth = 0i32;
    let mut i = from;
    while i < chars.len() {
        match chars[i] {
            '(' | '[' => depth += 1,
            ')' | ']' => {
                if depth == 0 {
                    return None;
                }
                depth -= 1;
            }
            '{' => {
                if depth == 0 {
                    return Some(i);
                }
                depth += 1;
            }
            '}' => {
                if depth == 0 {
                    return None;
                }
                depth -= 1;
            }
            ';' if depth == 0 => return None,
            _ => {}
        }
        i += 1;
    }
    None
}

/// The number of parameters in a parameter list.
fn count_params(chars: &[char], open: usize, close: usize) -> usize {
    let inner: String = chars[open + 1..close].iter().collect();
    let text = inner.trim();
    if text.is_empty() {
        return 0;
    }
    let mut depth = 0i32;
    let mut count = 1;
    for ch in text.chars() {
        match ch {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            ',' if depth == 0 => count += 1,
            _ => {}
        }
    }
    count
}

/// The line that holds a global offset.
fn line_of(starts: &[usize], index: usize) -> usize {
    match starts.binary_search(&index) {
        Ok(n) => n,
        Err(n) => n.saturating_sub(1),
    }
}

/// The code lines between two lines, blanks excluded.
fn count_code_lines(lines: &[&str], from: usize, to: usize) -> usize {
    let last = lines.len().saturating_sub(1);
    let to = to.min(last);
    if from > to {
        return 0;
    }
    lines[from..=to]
        .iter()
        .filter(|l| !l.trim().is_empty())
        .count()
}
