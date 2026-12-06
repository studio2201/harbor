//! dconf.rs — the GNOME Shell extension lists.
use std::process::Command;

/// The dconf path of the enabled extensions list.
pub const ENABLED: &str = "/org/gnome/shell/enabled-extensions";

/// The dconf path of the disabled extensions list.
pub const DISABLED: &str = "/org/gnome/shell/disabled-extensions";

/// Read a string list from dconf.
pub fn read_list(path: &str) -> Vec<String> {
    let out = match Command::new("dconf").args(["read", path]).output() {
        Ok(out) => String::from_utf8_lossy(&out.stdout).to_string(),
        Err(_) => return Vec::new(),
    };
    parse_list(&out)
}

/// Write a string list to dconf.
pub fn write_list(path: &str, values: &[String]) -> Result<(), String> {
    let list = format_list(values);
    let out = Command::new("dconf")
        .args(["write", path, &list])
        .output()
        .map_err(|e| format!("dconf write {}: {}", path, e))?;
    if out.status.success() {
        Ok(())
    } else {
        let err = String::from_utf8_lossy(&out.stderr);
        let reason = err
            .lines()
            .find(|line| !line.trim().is_empty())
            .unwrap_or("failed")
            .trim();
        Err(format!("dconf write {} {}: {}", path, list, reason))
    }
}

/// Parse the GVariant list text that dconf prints.
pub fn parse_list(text: &str) -> Vec<String> {
    let start = match text.find('[') {
        Some(index) => index,
        None => return Vec::new(),
    };
    let end = match text.rfind(']') {
        Some(index) => index,
        None => return Vec::new(),
    };
    if end <= start + 1 {
        return Vec::new();
    }
    text[start + 1..end]
        .split(',')
        .filter_map(|part| {
            let value = part.trim().trim_matches('\'').trim_matches('"');
            if value.is_empty() {
                None
            } else {
                Some(value.to_string())
            }
        })
        .collect()
}

/// Format a string list the way dconf expects it.
pub fn format_list(values: &[String]) -> String {
    if values.is_empty() {
        // dconf cannot infer the type of a bare empty list.
        return "@as []".to_string();
    }
    let items: Vec<String> = values.iter().map(|value| format!("'{}'", value)).collect();
    format!("[{}]", items.join(", "))
}
