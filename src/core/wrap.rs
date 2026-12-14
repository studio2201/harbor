//! wrap.rs — re-wrap long JavaScript lines at safe break points.

/// The width a line must fit into.
pub const LIMIT: usize = 128;

/// The lexical state of the scanner.
#[derive(Clone, Copy, PartialEq)]
enum State {
    Code,
    LineComment,
    BlockComment,
    Str(char),
    Template,
    Regex,
}

/// Tracks the lexical state across a whole file.
struct Scan {
    state: State,
    saved: Vec<State>,
    depth: i32,
    prev: char,
    pending: Option<char>,
    escapes: bool,
    in_class: bool,
}

impl Scan {
    fn new() -> Self {
        Scan {
            state: State::Code,
            saved: Vec::new(),
            depth: 0,
            prev: ' ',
            pending: None,
            escapes: false,
            in_class: false,
        }
    }

    /// Whether a slash starts a regular expression rather than a division.
    fn slash_is_regex(&self) -> bool {
        let prev = self.prev;
        prev.is_alphanumeric() || prev == '_' || prev == ')' || prev == ']'
    }

    /// Feed one character; report whether it ends a safe break.
    fn feed(&mut self, ch: char) -> bool {
        let mut brk = false;
        if let Some(first) = self.pending.take() {
            if ch == first && self.state == State::Code {
                brk = true;
            }
        }
        match self.state {
            State::LineComment => {
                if ch == '\n' {
                    self.state = State::Code;
                }
            }
            State::BlockComment => {
                if self.prev == '*' && ch == '/' {
                    self.state = State::Code;
                }
            }
            State::Str(quote) => {
                if self.escapes {
                    self.escapes = false;
                } else if ch == '\\' {
                    self.escapes = true;
                } else if ch == quote {
                    self.state = State::Code;
                }
            }
            State::Regex => {
                if self.escapes {
                    self.escapes = false;
                } else if ch == '\\' {
                    self.escapes = true;
                } else if ch == '[' {
                    self.in_class = true;
                } else if ch == ']' {
                    self.in_class = false;
                } else if ch == '/' && !self.in_class {
                    self.state = State::Code;
                }
            }
            State::Template => {
                if self.escapes {
                    self.escapes = false;
                } else if ch == '\\' {
                    self.escapes = true;
                } else if ch == '{' && self.prev == '$' {
                    self.saved.push(State::Template);
                    self.state = State::Code;
                } else if ch == '`' {
                    self.state = State::Code;
                }
            }
            State::Code => match ch {
                '/' => {
                    if self.prev == '/' {
                        self.state = State::LineComment;
                    } else if self.prev == '*' {
                        self.state = State::BlockComment;
                    } else if !self.slash_is_regex() {
                        self.state = State::Regex;
                        self.in_class = false;
                    }
                }
                '\'' | '"' => self.state = State::Str(ch),
                '`' => self.state = State::Template,
                '{' | '[' | '(' => self.depth += 1,
                '}' | ']' | ')' => {
                    if ch == '}' && self.saved.last() == Some(&State::Template) {
                        self.saved.pop();
                        self.state = State::Template;
                    } else {
                        self.depth = (self.depth - 1).max(0);
                    }
                }
                ',' => brk = self.depth > 0,
                '&' | '|' => self.pending = Some(ch),
                _ => {}
            },
        }
        if !ch.is_whitespace() {
            self.prev = ch;
        }
        brk
    }
}

/// Re-wrap the source so that no line is longer than the limit.
pub fn wrap_text(text: &str, limit: usize) -> String {
    let mut scan = Scan::new();
    let mut out = String::new();
    for line in text.split_inclusive('\n') {
        let body = line.trim_end_matches('\n');
        let ends_nl = line.ends_with('\n');
        let mut breaks: Vec<usize> = Vec::new();
        for (offset, ch) in body.char_indices() {
            if scan.feed(ch) {
                breaks.push(offset + ch.len_utf8());
            }
        }
        if ends_nl {
            // The newline ends a line comment and closes the line for the scanner.
            scan.feed('\n');
        }
        if body.chars().count() <= limit {
            out.push_str(line);
            continue;
        }
        let indent = body.len() - body.trim_start().len();
        let mut start = 0usize;
        let mut first = true;
        for brk in breaks {
            if brk <= start || brk > body.len() {
                continue;
            }
            let head = &body[start..brk];
            if first {
                out.push_str(head);
                first = false;
            } else {
                out.push('\n');
                out.push_str(&" ".repeat(indent + 4));
                out.push_str(head.trim_start());
            }
            start = brk;
            if body[start..].chars().count() <= limit {
                break;
            }
        }
        if start < body.len() {
            let tail = &body[start..];
            if !first {
                out.push('\n');
                out.push_str(&" ".repeat(indent + 4));
                out.push_str(tail.trim_start());
            } else {
                out.push_str(tail);
            }
        }
        if ends_nl {
            out.push('\n');
        }
    }
    out
}
