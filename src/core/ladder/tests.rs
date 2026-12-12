//! tests.rs — the ladder rules must refuse what breaks them, and accept what does not.
use std::fs;
use std::path::{Path, PathBuf};

use super::{lex, links, parse, repo_meta, shape};

const HDR: &str = "// SPDX-License-Identifier: GPL-3.0-or-later\n// A page.\n\n";

fn temp_dir(name: &str) -> PathBuf {
    let base = std::env::temp_dir().join(format!("harbor-ladder-{name}-{}", std::process::id()));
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

fn check(body: &str) -> Vec<String> {
    shape::check_page(&format!("{HDR}{body}"), "page.js")
}

fn page_with_functions(count: usize) -> String {
    let mut page = String::from(HDR);
    for i in 0..count {
        page.push_str(&format!(
            "export function helper_{i}() {{\n    return {i};\n}}\n\n"
        ));
    }
    page
}

fn page_with_long_function(lines: usize) -> String {
    let mut page = format!("{HDR}export function long_one() {{\n");
    for i in 0..lines {
        page.push_str(&format!("    const value_{i} = {i};\n"));
    }
    page.push_str("}\n");
    page
}

#[test]
fn a_page_with_too_many_functions_is_refused() {
    let p = shape::check_page(&page_with_functions(20), "page.js");
    assert!(p.iter().any(|m| m.contains("functions (max 16)")), "{p:?}");
}

#[test]
fn a_page_with_sixteen_functions_is_accepted() {
    let p = shape::check_page(&page_with_functions(16), "page.js");
    assert!(p.is_empty(), "sixteen functions must pass: {p:?}");
}

#[test]
fn a_long_function_is_refused() {
    let p = shape::check_page(&page_with_long_function(70), "page.js");
    assert!(p.iter().any(|m| m.contains("code lines (max 64)")), "{p:?}");
}

#[test]
fn a_wide_parameter_list_is_refused() {
    let p = check("export function wide(a, b, c, d, e, f, g, h, i) {\n    return a;\n}\n");
    assert!(p.iter().any(|m| m.contains("parameters (max 8)")), "{p:?}");
}

#[test]
fn a_long_identifier_and_hex_literal() {
    let p = check("export function a_verification_name_that_is_too_long() {\n    return 1;\n}\n");
    assert!(p.iter().any(|m| m.contains("characters (max 32)")), "{p:?}");
    assert!(check("const h = 0x0123456789abcdef0123456789abcdef0123;\n").is_empty());
}

#[test]
fn a_long_string_is_not_an_identifier() {
    assert!(check(
        "export function s() {\n    return 'a_long_string_that_is_not_an_identifier';\n}\n"
    )
    .is_empty());
}

#[test]
fn a_symlink_is_refused() {
    let dir = temp_dir("symlink");
    write(&dir.join("core/page.js"), HDR);
    std::os::unix::fs::symlink("core/page.js", dir.join("core/link.js")).expect("symlink");
    assert!(links::check(&dir).iter().any(|p| p.contains("symlink")));
}

#[test]
fn a_hardlink_is_refused() {
    let dir = temp_dir("hardlink");
    let target = dir.join("core/page.js");
    write(&target, HDR);
    fs::hard_link(&target, dir.join("core/copy.js")).expect("hardlink");
    assert!(links::check(&dir).iter().any(|p| p.contains("hard link")));
}

#[test]
fn a_regex_literal_does_not_hide_the_function_after_it() {
    let page = format!(
        "{HDR}export function finder() {{\n    const re = /['\"]/g;\n    return re;\n}}\n\n{}",
        page_with_long_function(70)
    );
    let p = shape::check_page(&page, "page.js");
    assert!(p.iter().any(|m| m.contains("code lines (max 64)")), "{p:?}");
}

#[test]
fn a_regex_after_a_keyword_is_masked() {
    let page = format!(
        "{HDR}export function tester(text) {{\n    return /['\"]/.test(text);\n}}\n\n{}",
        page_with_long_function(70)
    );
    let p = shape::check_page(&page, "page.js");
    assert!(p.iter().any(|m| m.contains("code lines (max 64)")), "{p:?}");
}

#[test]
fn a_division_is_not_read_as_a_regex() {
    let p = check("export function half(a, b, c) {\n    return (a / b) / c;\n}\n");
    assert!(p.is_empty(), "division must not be regex: {p:?}");
    assert_eq!(lex::mask("return (a / b) / c;"), "return (a / b) / c;");
    let masked = lex::mask("return /['\"]/;");
    assert!(!masked.contains('\'') && !masked.contains('"'), "{masked}");
}

#[test]
fn a_clean_tree_has_no_problems() {
    let dir = temp_dir("clean");
    write(
        &dir.join("core/page.js"),
        &format!("{HDR}export function one() {{\n    return 1;\n}}\n"),
    );
    assert!(links::check(&dir).is_empty());
}

#[test]
fn template_interpolations_keep_identifiers_visible() {
    let p = check("import { alpha } from './a.js';\nexport function greet(x) {\n    return `hi ${alpha} ${`nest ${x}`}`;\n}\n");
    assert!(
        p.is_empty(),
        "template interpolation must count as use: {p:?}"
    );
}

#[test]
fn multi_statement_and_try_catch_hygiene() {
    for bad in ["a(); b();\n", "a(); b()\n", "if (x) { a(); b(); }\n"] {
        assert!(
            check(bad).iter().any(|m| m.contains("multiple statements")),
            "{bad}"
        );
    }
    assert!(check("for (let info; (info = f()) !== null;) {\n    log(info);\n}\n").is_empty());
    assert!(check("try {\n    await p.catch(() => null);\n}\n").is_empty());
    let tc = check("try {\n    work();\n} catch (_e) {\n    /* ok */\n}\n");
    assert!(tc.is_empty(), "{tc:?}");
    let single = check("try { a(); } catch (_e) { b(); }\n");
    assert!(single.iter().any(|m| m.contains("try/catch")), "{single:?}");
    for empty in [
        "try {\n    work();\n} catch {}\n",
        "try {\n    work();\n} catch (_e) {\n}\n",
    ] {
        assert!(
            check(empty).iter().any(|m| m.contains("empty catch")),
            "{empty}"
        );
    }
}

#[test]
fn unused_imports_and_duplicate_lines() {
    let p = check("import {\n    used,\n    unused as alias,\n} from './m.js';\nimport { reexp } from './r.js';\nimport './side.js';\nconst url = import.meta.url;\nconst mod = import('./dyn.js');\nexport { reexp };\nexport function f(o) {\n    return o.alias + used + url + mod;\n}\n");
    assert_eq!(p.len(), 1, "only 'alias' is unused: {p:?}");
    assert!(p[0].contains("unused import 'alias'"), "{p:?}");
    let dp = check(
        "const alpha_value = 1;\nconst alpha_value = 1;\nconst arr = [\n    0,\n    0,\n];\n",
    );
    assert_eq!(dp.len(), 1, "only non-trivial duplicate flagged: {dp:?}");
    assert!(dp[0].contains("duplicate consecutive line"), "{dp:?}");
}

#[test]
fn class_methods_arrow_expr_and_single_line_class() {
    let mut page = page_with_functions(16);
    page.push_str("const calc = (a + b) * c;\nexport class Widget {\n");
    page.push_str("    constructor(a, b, c, d, e, f, g, h, i) {\n        this.x = a;\n    }\n    long_m() {\n");
    for i in 0..65 {
        page.push_str(&format!("        const v_{i} = {i};\n"));
    }
    page.push_str("    }\n    ok_a() { return 1; }\n    ok_b() { return 2; }\n}\n");
    let p = shape::check_page(&page, "page.js");
    assert!(!p.iter().any(|m| m.contains("functions (max 16)")), "{p:?}");
    assert!(
        p.iter()
            .any(|m| m.contains("constructor takes 9 parameters")),
        "{p:?}"
    );
    assert!(p.iter().any(|m| m.contains("long_m spans")), "{p:?}");

    let sl = check("class Foo { constructor(a,b,c,d,e,f,g,h,i) {} }\n");
    assert!(
        sl.iter()
            .any(|m| m.contains("constructor takes 9 parameters")),
        "{sl:?}"
    );
    let ml = check("class Foo { ok_a() {} bad_b(a,b,c,d,e,f,g,h,i) {} }\n");
    assert!(
        ml.iter().any(|m| m.contains("bad_b takes 9 parameters")),
        "{ml:?}"
    );

    let fns = parse::functions("const f = (a) => a + 1\nexport function g() { return 1; }\n");
    assert_eq!(fns.len(), 2);
    assert_eq!((fns[0].name.as_str(), fns[0].code_lines), ("f", 1));
    assert_eq!((fns[1].name.as_str(), fns[1].code_lines), ("g", 1));
}

#[test]
fn repo_meta_checks_versions_bounds_and_color() {
    let dir = temp_dir("meta");
    write(
        &dir.join("metadata.json"),
        r#"{"version-name": "1.2.0", "version": 120}"#,
    );
    write(&dir.join("README.md"), "Download `v1.1.0` today.\n");
    write(
        &dir.join("tests/test_refusal.js"),
        "assert(raw.length <= 200);\n",
    );
    let p = repo_meta::check(&dir);
    assert!(
        p.iter().any(|m| m.contains("does not match v1.2.0")),
        "{p:?}"
    );
    assert!(p.iter().any(|m| m.contains("exceeds max 128")), "{p:?}");

    let (r1, r2) = (dir.join("r1"), dir.join("r2"));
    write(&r1.join("shell/ui/settings/color.js"), "// same\n");
    write(&r2.join("shell/ui/settings/color.js"), "// diff\n");
    assert_eq!(repo_meta::check_suite_color_identity(&[r1, r2]).len(), 1);
}
