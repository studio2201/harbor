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
//! The parsing lives in `parse.rs`.
use super::lex;
use super::parse::{self, FnInfo};
use super::{MAX_FN_LINES, MAX_FUNCTIONS, MAX_IDENT, MAX_PARAMS};

/// Every violation of the JavaScript shape rules in one page.
pub fn check_page(source: &str, label: &str) -> Vec<String> {
    let masked = lex::mask(source);
    let mut problems: Vec<String> = Vec::new();
    let fns: Vec<FnInfo> = parse::functions(&masked);
    if fns.len() > MAX_FUNCTIONS {
        problems.push(format!(
            "{}: {} functions (max {})",
            label,
            fns.len(),
            MAX_FUNCTIONS
        ));
    }
    for f in &fns {
        if f.params > MAX_PARAMS {
            problems.push(format!(
                "{}:{}: {} takes {} parameters (max {})",
                label, f.line, f.name, f.params, MAX_PARAMS
            ));
        }
        if f.code_lines > MAX_FN_LINES {
            problems.push(format!(
                "{}:{}: {} spans {} code lines (max {})",
                label, f.line, f.name, f.code_lines, MAX_FN_LINES
            ));
        }
    }
    for ident in lex::long_identifiers(&masked, MAX_IDENT) {
        problems.push(format!(
            "{}:{}: identifier {} is {} characters (max {})",
            label,
            ident.line,
            ident.name,
            ident.name.len(),
            MAX_IDENT
        ));
    }
    problems
}
