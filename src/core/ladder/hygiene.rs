//! hygiene.rs — JavaScript hygiene checks for the shape ladder.
use std::collections::HashSet;

struct Tok {
    text: String,
    line: usize,
    start: usize,
    dot: bool,
}

/// Run all hygiene checks on one page using both raw source and masked code.
pub fn check_page(source: &str, masked: &str, label: &str) -> Vec<String> {
    let toks = tokenize(masked);
    let mut out = Vec::new();
    check_multi_statement(&toks, label, &mut out);
    check_single_line_try_catch(&toks, label, &mut out);
    check_bare_empty_catch(source, &toks, label, &mut out);
    check_unused_imports(&toks, label, &mut out);
    check_duplicate_lines(source, label, &mut out);
    out
}

fn is_ident(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '$'
}

fn is_word(text: &str) -> bool {
    text.chars().next().is_some_and(is_ident)
}

fn at(toks: &[Tok], i: usize) -> &str {
    toks.get(i).map_or("", |t| t.text.as_str())
}

fn tok(text: String, line: usize, start: usize, dot: bool) -> Tok {
    Tok {
        text,
        line,
        start,
        dot,
    }
}

fn tokenize(masked: &str) -> Vec<Tok> {
    let chars: Vec<char> = masked.chars().collect();
    let (mut toks, mut line, mut i) = (Vec::new(), 1usize, 0usize);
    while i < chars.len() {
        if chars[i] == '\n' {
            line += 1;
            i += 1;
        } else if chars[i].is_whitespace() {
            i += 1;
        } else if is_ident(chars[i]) {
            let start = i;
            while i < chars.len() && is_ident(chars[i]) {
                i += 1;
            }
            let j = (0..start)
                .rfind(|&k| !chars[k].is_whitespace())
                .map_or(0, |k| k + 1);
            let spread = chars.get(j.wrapping_sub(3)..j) == Some(&['.', '.', '.']);
            let dot = j > 0 && chars[j - 1] == '.' && !spread;
            toks.push(tok(chars[start..i].iter().collect(), line, start, dot));
        } else {
            toks.push(tok(chars[i].into(), line, i, false));
            i += 1;
        }
    }
    toks
}

/// Flag lines with >= 2 non-`for` semicolons or trailing tokens after a semicolon.
fn check_multi_statement(toks: &[Tok], label: &str, out: &mut Vec<String>) {
    let (mut cur, mut semis, mut flagged, mut for_d, mut i) = (0, 0, false, 0i32, 0);
    while i < toks.len() {
        let t = &toks[i];
        if t.line != cur {
            (cur, semis, flagged) = (t.line, 0, false);
        }
        if for_d == 0 && t.text == "for" && !t.dot {
            let k = i + 1 + usize::from(at(toks, i + 1) == "await");
            if at(toks, k) == "(" {
                for_d = 1;
                i = k + 1;
                continue;
            }
        }
        if for_d > 0 {
            for_d += i32::from(t.text == "(") - i32::from(t.text == ")");
            i += 1;
            continue;
        }
        if t.text == ";" {
            semis += 1;
            let next_t = toks
                .get(i + 1)
                .filter(|n| n.line == t.line)
                .map_or("", |n| &n.text);
            let trail = !next_t.is_empty() && !matches!(next_t, "}" | ")" | "]" | ";");
            if !flagged && (semis >= 2 || trail) {
                let ln = t.line;
                out.push(format!("{label}:{ln}: multiple statements on one line"));
                flagged = true;
            }
        }
        i += 1;
    }
}

fn check_single_line_try_catch(toks: &[Tok], label: &str, out: &mut Vec<String>) {
    for row in toks.chunk_by(|a, b| a.line == b.line) {
        let has = |kw| row.iter().any(|t| !t.dot && t.text == kw);
        if has("try") && has("catch") {
            out.push(format!("{label}:{}: single-line try/catch", row[0].line));
        }
    }
}

fn match_tok(toks: &[Tok], open: usize, o: &str, c: &str) -> Option<usize> {
    let mut depth = 0i32;
    for (i, t) in toks.iter().enumerate().skip(open) {
        depth += i32::from(t.text == o) - i32::from(t.text == c);
        if depth == 0 {
            return Some(i);
        }
    }
    None
}

/// Refuse `catch` blocks whose `{ ... }` body has zero non-whitespace chars in raw source.
fn check_bare_empty_catch(source: &str, toks: &[Tok], label: &str, out: &mut Vec<String>) {
    let src: Vec<char> = source.chars().collect();
    for (i, t) in toks.iter().enumerate() {
        if t.text != "catch" || t.dot {
            continue;
        }
        let mut b = i + 1;
        if at(toks, b) == "(" {
            let Some(c) = match_tok(toks, b, "(", ")") else {
                continue;
            };
            b = c + 1;
        }
        if at(toks, b) == "{" {
            let Some(end) = match_tok(toks, b, "{", "}") else {
                continue;
            };
            if src[toks[b].start + 1..toks[end].start]
                .iter()
                .all(|c| c.is_whitespace())
            {
                out.push(format!("{label}:{}: bare empty catch block", t.line));
            }
        }
    }
}

/// Parse ES `import` statements and flag any imported binding with zero uses outside import spans.
fn check_unused_imports(toks: &[Tok], label: &str, out: &mut Vec<String>) {
    let mut skip = vec![false; toks.len()];
    let (mut bindings, mut depth, mut i) = (Vec::new(), 0usize, 0usize);
    while i < toks.len() {
        match toks[i].text.as_str() {
            "{" => depth += 1,
            "}" => depth = depth.saturating_sub(1),
            "import" | "export" if depth == 0 && !toks[i].dot => {
                let imp = toks[i].text == "import";
                let end = if imp {
                    parse_import(toks, i, &mut bindings)
                } else {
                    find_reexport_end(toks, i)
                };
                if let Some(e) = end {
                    skip[i..e].fill(true);
                    i = e;
                    continue;
                }
            }
            _ => {}
        }
        i += 1;
    }
    let used: HashSet<&str> = toks
        .iter()
        .enumerate()
        .filter(|(idx, t)| !skip[*idx] && is_word(&t.text) && !t.dot)
        .map(|(_, t)| t.text.as_str())
        .collect();
    for (name, line) in bindings {
        if !used.contains(name.as_str()) {
            out.push(format!("{label}:{line}: unused import '{name}'"));
        }
    }
}

fn parse_import(toks: &[Tok], start: usize, out: &mut Vec<(String, usize)>) -> Option<usize> {
    if at(toks, start + 1) == ";" {
        return Some(start + 2);
    }
    let (mut j, mut local) = (start + 1, Vec::new());
    if is_word(at(toks, j)) {
        let after = at(toks, j + 1);
        if !matches!(after, "," | "from") {
            return None;
        }
        local.push((toks[j].text.clone(), toks[j].line));
        j += 1 + usize::from(after == ",");
    }
    if at(toks, j) == "*" && at(toks, j + 1) == "as" && is_word(at(toks, j + 2)) {
        local.push((toks[j + 2].text.clone(), toks[j + 2].line));
        j += 3;
    }
    if at(toks, j) == "{" {
        let close = (j + 1..toks.len()).find(|&k| toks[k].text == "}")?;
        for part in toks[j + 1..close].split(|t| t.text == ",") {
            let w: Vec<&Tok> = part.iter().filter(|t| is_word(&t.text)).collect();
            let pick = match w.as_slice() {
                [_] => 0,
                [_, kw, _] if kw.text == "as" => 2,
                _ => continue,
            };
            local.push((w[pick].text.clone(), w[pick].line));
        }
        j = close + 1;
    }
    if at(toks, j) != "from" {
        return None;
    }
    out.extend(local);
    Some(j + 1 + usize::from(at(toks, j + 1) == ";"))
}

fn find_reexport_end(toks: &[Tok], start: usize) -> Option<usize> {
    let j = match at(toks, start + 1) {
        "{" => match_tok(toks, start + 1, "{", "}")? + 1,
        "*" if at(toks, start + 2) == "as" => start + 4,
        "*" => start + 2,
        _ => return None,
    };
    (at(toks, j) == "from").then(|| j + 1 + usize::from(at(toks, j + 1) == ";"))
}

/// Flag consecutive identical trimmed lines when non-trivial.
fn check_duplicate_lines(source: &str, label: &str, out: &mut Vec<String>) {
    let mut prev: Option<&str> = None;
    for (idx, line) in source.lines().enumerate() {
        let t = line.trim();
        let cmt = t.starts_with("//") || t.starts_with("/*") || t.starts_with('*');
        let has_alnum = t.chars().any(|c| c.is_ascii_alphanumeric());
        if t.len() >= 12 && !cmt && prev == Some(t) && has_alnum {
            out.push(format!("{label}:{}: duplicate consecutive line", idx + 1));
        }
        prev = Some(t);
    }
}
