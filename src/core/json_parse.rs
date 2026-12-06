//! json_parse.rs — the byte-level JSON reader used by the metadata parser.
use std::str;

/// A recursive descent JSON reader over the bytes of a document.
pub struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    pub fn new(text: &'a str) -> Self {
        Parser {
            bytes: text.as_bytes(),
            pos: 0,
        }
    }

    /// The byte offset reached so far.
    pub fn pos(&self) -> usize {
        self.pos
    }

    pub fn skip_ws(&mut self) {
        while let Some(b) = self.peek() {
            if b.is_ascii_whitespace() {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn take(&mut self, want: u8) -> Result<(), String> {
        if self.peek() == Some(want) {
            self.pos += 1;
            return Ok(());
        }
        Err(format!("expected {} at byte {}", want as char, self.pos))
    }

    fn literal(&mut self, word: &[u8]) -> Result<(), String> {
        if self.bytes[self.pos..].starts_with(word) {
            self.pos += word.len();
            return Ok(());
        }
        Err(format!("bad literal at byte {}", self.pos))
    }

    /// Read a JSON number.
    pub fn number(&mut self) -> Result<f64, String> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        while let Some(b) = self.peek() {
            if b.is_ascii_digit() || b == b'.' || b == b'e' || b == b'E' || b == b'+' || b == b'-' {
                self.pos += 1;
            } else {
                break;
            }
        }
        let text = str::from_utf8(&self.bytes[start..self.pos]).map_err(|e| e.to_string())?;
        text.parse::<f64>()
            .map_err(|_| format!("bad number at byte {}", start))
    }

    /// Read a JSON string.
    pub fn string(&mut self) -> Result<String, String> {
        self.take(b'"')?;
        let mut out = String::new();
        loop {
            let byte = self
                .peek()
                .ok_or_else(|| "unterminated string".to_string())?;
            self.pos += 1;
            match byte {
                b'"' => return Ok(out),
                b'\\' => {
                    let esc = self
                        .peek()
                        .ok_or_else(|| "unterminated escape".to_string())?;
                    self.pos += 1;
                    match esc {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{8}'),
                        b'f' => out.push('\u{c}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => out.push(self.unicode()?),
                        _ => return Err(format!("bad escape at byte {}", self.pos)),
                    }
                }
                _ => {
                    let start = self.pos - 1;
                    let width = utf8_width(byte);
                    self.pos = start + width;
                    let slice = self
                        .bytes
                        .get(start..self.pos)
                        .ok_or_else(|| "truncated utf-8".to_string())?;
                    out.push_str(str::from_utf8(slice).map_err(|e| e.to_string())?);
                }
            }
        }
    }

    fn unicode(&mut self) -> Result<char, String> {
        let hex = self
            .bytes
            .get(self.pos..self.pos + 4)
            .ok_or_else(|| "short unicode escape".to_string())?;
        self.pos += 4;
        let text = str::from_utf8(hex).map_err(|e| e.to_string())?;
        let code = u32::from_str_radix(text, 16).map_err(|_| "bad unicode escape".to_string())?;
        char::from_u32(code).ok_or_else(|| "bad code point".to_string())
    }

    /// Read the items of a JSON array.
    pub fn array_items(&mut self) -> Result<Vec<&'a str>, String> {
        self.take(b'[')?;
        let mut items = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return Ok(items);
        }
        loop {
            items.push(self.raw_value()?);
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b']') => {
                    self.pos += 1;
                    return Ok(items);
                }
                _ => return Err(format!("expected , or ] at byte {}", self.pos)),
            }
        }
    }

    /// Read the members of a JSON object.
    pub fn object_members(&mut self) -> Result<Vec<(String, &'a str)>, String> {
        self.take(b'{')?;
        let mut members = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Ok(members);
        }
        loop {
            self.skip_ws();
            let key = self.string()?;
            self.skip_ws();
            self.take(b':')?;
            let raw = self.raw_value()?;
            members.push((key, raw));
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    return Ok(members);
                }
                _ => return Err(format!("expected , or }} at byte {}", self.pos)),
            }
        }
    }

    /// Read one value and return its raw text.
    pub fn raw_value(&mut self) -> Result<&'a str, String> {
        self.skip_ws();
        let start = self.pos;
        match self.peek() {
            None => return Err("unexpected end of json".to_string()),
            Some(b'"') => {
                self.string()?;
            }
            Some(b'{') => {
                self.object_members()?;
            }
            Some(b'[') => {
                self.array_items()?;
            }
            Some(b't') => self.literal(b"true")?,
            Some(b'f') => self.literal(b"false")?,
            Some(b'n') => self.literal(b"null")?,
            Some(_) => {
                self.number()?;
            }
        }
        str::from_utf8(&self.bytes[start..self.pos]).map_err(|e| e.to_string())
    }
}

/// The width of the utf-8 sequence that starts with a byte.
pub fn utf8_width(first: u8) -> usize {
    if first < 0x80 {
        1
    } else if first >> 5 == 0b110 {
        2
    } else if first >> 4 == 0b1110 {
        3
    } else if first >> 3 == 0b11110 {
        4
    } else {
        1
    }
}
