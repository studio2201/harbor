//! theme.rs — colour tokens for harbor output.
pub const RESET: &str = "\x1b[0m";
pub const BOLD: &str = "\x1b[1m";
pub const DIM: &str = "\x1b[2m";
pub const RED: &str = "\x1b[31m";
pub const GREEN: &str = "\x1b[32m";
pub const YELLOW: &str = "\x1b[33m";
pub const CYAN: &str = "\x1b[36m";

pub fn paint(code: &str, text: &str) -> String {
    if std::env::var("NO_COLOR").is_ok() {
        return text.to_string();
    }
    format!("{}{}{}", code, text, RESET)
}

pub fn ok(text: &str) -> String {
    paint(GREEN, text)
}

pub fn warn(text: &str) -> String {
    paint(YELLOW, text)
}

pub fn fail(text: &str) -> String {
    paint(RED, text)
}

pub fn head(text: &str) -> String {
    paint(BOLD, text)
}

pub fn note(text: &str) -> String {
    paint(DIM, text)
}

pub fn key(text: &str) -> String {
    paint(CYAN, text)
}
