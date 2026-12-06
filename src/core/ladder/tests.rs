//! tests.rs — the ladder rules must refuse what breaks them, and accept what does not.
use std::fs;
use std::path::{Path, PathBuf};

use super::links;
use super::shape;

fn temp_dir(name: &str) -> PathBuf {
    let base = std::env::temp_dir().join(format!("harbor-ladder-{}-{}", name, std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).expect("create temp dir");
    base
}

fn write(path: &Path, text: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create parent");
    }
    fs::write(path, text).expect("write fixture");
}

/// A page with `count` tiny top-level functions.
fn page_with_functions(count: usize) -> String {
    let mut page = String::from("// SPDX-License-Identifier: GPL-3.0-or-later\n// A page.\n\n");
    for index in 0..count {
        page.push_str(&format!(
            "export function helper_{}() {{\n    return {};\n}}\n\n",
            index, index
        ));
    }
    page
}

/// A page with one function of `lines` code lines.
fn page_with_long_function(lines: usize) -> String {
    let mut page = String::from(
        "// SPDX-License-Identifier: GPL-3.0-or-later\n// A page.\n\nexport function long_one() {\n",
    );
    for index in 0..lines {
        page.push_str(&format!("    const value_{} = {};\n", index, index));
    }
    page.push_str("}\n");
    page
}

#[test]
fn a_page_with_too_many_functions_is_refused() {
    let problems = shape::check_page(&page_with_functions(20), "page.js");
    assert!(
        problems.iter().any(|p| p.contains("functions (max 16)")),
        "twenty functions must be refused: {problems:?}"
    );
}

#[test]
fn a_page_with_sixteen_functions_is_accepted() {
    let problems = shape::check_page(&page_with_functions(16), "page.js");
    assert!(
        problems.is_empty(),
        "sixteen functions must pass: {problems:?}"
    );
}

#[test]
fn a_long_function_is_refused() {
    let problems = shape::check_page(&page_with_long_function(70), "page.js");
    assert!(
        problems.iter().any(|p| p.contains("code lines (max 64)")),
        "a seventy line function must be refused: {problems:?}"
    );
}

#[test]
fn a_wide_parameter_list_is_refused() {
    let page = "// SPDX-License-Identifier: GPL-3.0-or-later\n// A page.\n\nexport function wide(a, b, c, d, e, f, g, h, i) {\n    return a;\n}\n";
    let problems = shape::check_page(page, "page.js");
    assert!(
        problems.iter().any(|p| p.contains("parameters (max 8)")),
        "nine parameters must be refused: {problems:?}"
    );
}

#[test]
fn a_long_identifier_is_refused() {
    let page = "// SPDX-License-Identifier: GPL-3.0-or-later\n// A page.\n\nexport function a_verification_name_that_is_too_long() {\n    return 1;\n}\n";
    let problems = shape::check_page(page, "page.js");
    assert!(
        problems.iter().any(|p| p.contains("characters (max 32)")),
        "a long identifier must be refused: {problems:?}"
    );
}

#[test]
fn a_long_string_is_not_an_identifier() {
    let page = "// SPDX-License-Identifier: GPL-3.0-or-later\n// A page.\n\nexport function short_one() {\n    return 'a_long_string_that_is_not_an_identifier';\n}\n";
    let problems = shape::check_page(page, "page.js");
    assert!(
        problems.is_empty(),
        "a string is not an identifier: {problems:?}"
    );
}

#[test]
fn a_symlink_is_refused() {
    let dir = temp_dir("symlink");
    write(
        &dir.join("core/page.js"),
        "// SPDX-License-Identifier: GPL-3.0-or-later\n// A page.\n",
    );
    std::os::unix::fs::symlink("core/page.js", dir.join("core/link.js")).expect("make symlink");
    let problems = links::check(&dir);
    assert!(
        problems.iter().any(|p| p.contains("symlink")),
        "a symlink must be refused: {problems:?}"
    );
}

#[test]
fn a_hardlink_is_refused() {
    let dir = temp_dir("hardlink");
    let target = dir.join("core/page.js");
    write(
        &target,
        "// SPDX-License-Identifier: GPL-3.0-or-later\n// A page.\n",
    );
    fs::hard_link(&target, dir.join("core/copy.js")).expect("make hardlink");
    let problems = links::check(&dir);
    assert!(
        problems.iter().any(|p| p.contains("hard link")),
        "a hardlink must be refused: {problems:?}"
    );
}

#[test]
fn a_regex_literal_does_not_hide_the_function_after_it() {
    let mut page = String::from(
        "// SPDX-License-Identifier: GPL-3.0-or-later\n// A page.\n\nexport function finder() {\n    const re = /['\"]/g;\n    return re;\n}\n\n",
    );
    page.push_str(&page_with_long_function(70));
    let problems = shape::check_page(&page, "page.js");
    assert!(
        problems.iter().any(|p| p.contains("code lines (max 64)")),
        "a regex must not swallow the rest of the page: {problems:?}"
    );
}

#[test]
fn a_regex_after_a_keyword_is_masked() {
    let mut page = String::from(
        "// SPDX-License-Identifier: GPL-3.0-or-later\n// A page.\n\nexport function tester(text) {\n    return /a\\/b/.test(text);\n}\n\n",
    );
    page.push_str(&page_with_long_function(70));
    let problems = shape::check_page(&page, "page.js");
    assert!(
        problems.iter().any(|p| p.contains("code lines (max 64)")),
        "a regex after a keyword must be masked: {problems:?}"
    );
}

#[test]
fn a_division_is_not_read_as_a_regex() {
    let page = "// SPDX-License-Identifier: GPL-3.0-or-later\n// A page.\n\nexport function half(a, b) {\n    return a / b;\n}\n";
    let problems = shape::check_page(page, "page.js");
    assert!(
        problems.is_empty(),
        "a division must not be read as a regex: {problems:?}"
    );
}

#[test]
fn a_clean_tree_has_no_problems() {
    let dir = temp_dir("clean");
    write(
        &dir.join("core/page.js"),
        "// SPDX-License-Identifier: GPL-3.0-or-later\n// A page.\n\nexport function one() {\n    return 1;\n}\n",
    );
    let problems = links::check(&dir);
    assert!(problems.is_empty(), "a clean tree must pass: {problems:?}");
}
