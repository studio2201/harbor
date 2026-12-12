//! parse.rs — the JavaScript parser for the shape ladder.
//!
//! Enforces rungs 8, 16, 32, and 64 on top-level functions and class methods.

const CONTROL_KW: [&str; 9] = [
    "if", "for", "while", "switch", "catch", "else", "do", "try", "finally",
];

/// One top-level function or class method found in a page.
pub struct FnInfo {
    pub name: String,
    pub line: usize,
    pub params: usize,
    pub code_lines: usize,
    pub is_top_level: bool,
}

type Page<'a> = (&'a [char], &'a [&'a str], &'a [usize]);
type St = (usize, Vec<usize>, Option<usize>);
type Built = (FnInfo, Option<usize>, Option<usize>);

/// Every top-level function and class method of a page, in source order.
pub fn functions(masked: &str) -> Vec<FnInfo> {
    let chars: Vec<char> = masked.chars().collect();
    let lines: Vec<&str> = masked.lines().collect();
    let mut starts = vec![0];
    for (i, c) in chars.iter().enumerate() {
        if *c == '\n' {
            starts.push(i + 1);
        }
    }
    let page = (&chars[..], &lines[..], &starts[..]);
    let (mut out, mut st) = (Vec::new(), (0usize, Vec::new(), None));
    for idx in 0..lines.len() {
        scan_line(page, idx, &mut out, &mut st);
    }
    out
}

fn scan_line(p: Page<'_>, idx: usize, out: &mut Vec<FnInfo>, st: &mut St) {
    let (line, ls) = (p.1[idx], p.2[idx]);
    if st.0 == 0 && st.1.is_empty() && st.2.is_none() {
        if let Some((n, c, a)) = start_of(line) {
            if let Some((info, _, _)) = build_fn(p, idx, (n, c, a, true)) {
                out.push(info);
            }
        } else if let Some(col) = class_kw_char(line) {
            st.2 = find_body(p.0, ls + col);
        }
    }
    let line_end = ls + line.chars().count();
    let mut b = 0usize;
    while b < line.len() {
        if st.1.last() == Some(&st.0) {
            if let Some((name, rel)) = method_of(&line[b..]) {
                let col = line[..b].chars().count() + rel;
                if let Some((info, body, end_opt)) = build_fn(p, idx, (name, col, false, false)) {
                    out.push(info);
                    let next = end_opt.filter(|&e| e < line_end).map(|e| (e, 0));
                    let next = next.or_else(|| body.filter(|&o| o < line_end).map(|o| (o, 1)));
                    if let Some((pos, d)) = next {
                        st.0 += d;
                        b = byte_at(line, pos - ls + 1);
                        continue;
                    }
                    break;
                }
                b = byte_at(line, col + 1);
                continue;
            }
        }
        let ch = line[b..].chars().next().unwrap_or('\0');
        let ci = ls + line[..b].chars().count();
        if ch == '{' {
            st.0 += 1;
            if st.2 == Some(ci) {
                st.1.push(st.0);
                st.2 = None;
            }
        } else if ch == '}' {
            st.0 = st.0.saturating_sub(1);
            st.1.retain(|&d| d <= st.0);
        }
        b += ch.len_utf8();
    }
}

fn byte_at(line: &str, col: usize) -> usize {
    line.char_indices().nth(col).map_or(line.len(), |(o, _)| o)
}

fn build_fn(p: Page<'_>, idx: usize, spec: (String, usize, bool, bool)) -> Option<Built> {
    let (chars, lines, starts) = p;
    let (name, paren, arrow, top) = spec;
    let open = starts[idx] + paren;
    let (params, after) =
        match_close(chars, open).map_or((0, open), |c| (count_params(chars, open, c), c + 1));
    let body = if arrow {
        let k = (after..chars.len()).find(|&i| !chars[i].is_whitespace())?;
        (chars[k] == '=' && chars.get(k + 1) == Some(&'>')).then_some(())?;
        let b = (k + 2..chars.len()).find(|&i| !chars[i].is_whitespace());
        b.filter(|&i| chars[i] == '{')
    } else {
        find_body(chars, after)
    };
    if !top && !chars[after..body?].iter().all(|c| c.is_whitespace()) {
        return None;
    }
    let end_opt = body.and_then(|b| match_close(chars, b));
    let code_lines = end_opt.map_or(1, |end| {
        let to = starts
            .binary_search(&end)
            .unwrap_or_else(|n| n.saturating_sub(1));
        let slice = lines.get(idx..=to.min(lines.len().saturating_sub(1)));
        slice.map_or(0, |s| s.iter().filter(|l| !l.trim().is_empty()).count())
    });
    let (line, is_top_level) = (idx + 1, top);
    let info = FnInfo {
        name,
        line,
        params,
        code_lines,
        is_top_level,
    };
    Some((info, body, end_opt))
}

fn col_of(line: &str, tail: &str, offset: usize) -> usize {
    line[..(line.len() - tail.len() + offset)].chars().count()
}

fn start_of(line: &str) -> Option<(String, usize, bool)> {
    if line.starts_with(char::is_whitespace) {
        return None;
    }
    let rest = line
        .strip_prefix("export ")
        .map_or(line, |t| t.strip_prefix("default ").unwrap_or(t));
    let rest = rest.strip_prefix("async ").unwrap_or(rest);
    if let Some(t) = rest.strip_prefix("function") {
        let tail = t.strip_prefix('*').unwrap_or(t);
        if !tail.starts_with(char::is_whitespace) {
            return None;
        }
        let tt = tail.trim_start();
        let name = take_name(tt);
        let paren = (!name.is_empty()).then(|| tt.find('('))??;
        return Some((name, col_of(line, tt, paren), false));
    }
    let tail = ["const ", "let "]
        .iter()
        .find_map(|k| rest.strip_prefix(k))?;
    let name = take_name(tail);
    let eq = (!name.is_empty()).then(|| tail.find('='))??;
    let val = tail[eq + 1..].trim_start();
    let (is_fn, arrow) = classify_rhs(val);
    let p = is_fn.then(|| val.find('(')).flatten()?;
    Some((name, col_of(line, val, p), arrow))
}

fn classify_rhs(val: &str) -> (bool, bool) {
    if val.starts_with('(') {
        return (true, true);
    }
    if let Some(a) = val.strip_prefix("function") {
        return (!a.starts_with(is_ident), false);
    }
    if let Some(a) = val.strip_prefix("async") {
        return (!a.starts_with(is_ident), a.trim_start().starts_with('('));
    }
    (false, false)
}

fn method_of(line: &str) -> Option<(String, usize)> {
    let mut rest = line.trim_start();
    let prefixes = ["static ", "async ", "get ", "set ", "*"];
    while let Some(t) = prefixes.iter().find_map(|p| rest.strip_prefix(p)) {
        rest = t.trim_start();
    }
    let off = usize::from(rest.starts_with('#'));
    let name = format!("{}{}", &rest[..off], take_name(&rest[off..]));
    if name.is_empty() || name == "#" || CONTROL_KW.contains(&name.as_str()) {
        return None;
    }
    let after = rest[name.len()..].trim_start();
    let col = col_of(line, after, 0);
    after.starts_with('(').then_some((name, col))
}

fn is_ident(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '$'
}

fn delta(ch: char) -> i32 {
    i32::from(matches!(ch, '(' | '{' | '[')) - i32::from(matches!(ch, ')' | '}' | ']'))
}

fn class_kw_char(line: &str) -> Option<usize> {
    for (pos, _) in line.match_indices("class") {
        let ok = !line[..pos].chars().next_back().is_some_and(is_ident)
            && !line[pos + 5..].chars().next().is_some_and(is_ident);
        let pns = line[..pos].trim_end().chars().next_back();
        let nns = line[pos + 5..].trim_start().chars().next();
        if ok && pns != Some('.') && nns.is_some_and(|c| !matches!(c, ':' | ',' | ';')) {
            return Some(line[..pos].chars().count());
        }
    }
    None
}

fn take_name(text: &str) -> String {
    text.chars().take_while(|c| is_ident(*c)).collect()
}

fn match_close(chars: &[char], open: usize) -> Option<usize> {
    let mut depth = 0i32;
    for (i, &ch) in chars.iter().enumerate().skip(open) {
        depth += delta(ch);
        if depth == 0 {
            return Some(i);
        }
    }
    None
}

fn find_body(chars: &[char], from: usize) -> Option<usize> {
    let mut depth = 0i32;
    for (i, &ch) in chars.iter().enumerate().skip(from) {
        if depth == 0 && ch == '{' {
            return Some(i);
        }
        if depth == 0 && matches!(ch, ')' | ']' | '}' | ';') {
            return None;
        }
        depth += delta(ch);
    }
    None
}

fn count_params(chars: &[char], open: usize, close: usize) -> usize {
    let slice = &chars[open + 1..close];
    if slice.iter().all(|c| c.is_whitespace()) {
        return 0;
    }
    let (mut depth, mut count) = (0i32, 1usize);
    for &ch in slice {
        depth += delta(ch);
        count += usize::from(ch == ',' && depth == 0);
    }
    count
}
