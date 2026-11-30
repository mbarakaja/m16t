//! Restricted YAML frontmatter parsing and field assignment.

use std::collections::HashSet;

use crate::model::{Diagnostic, DiagnosticSeverity, DocumentMetadata, SourceRange};
use crate::validation;

pub(super) fn parse_frontmatter(
    lines: &[&str],
    metadata: &mut DocumentMetadata,
    diagnostics: &mut Vec<Diagnostic>,
) -> usize {
    if lines.first().map(|s| s.trim()) != Some("---") {
        return 0;
    }
    let end = lines
        .iter()
        .enumerate()
        .skip(1)
        .find(|(_, line)| line.trim() == "---" || line.trim() == "...")
        .map(|(i, _)| i);
    let parse_end = end.unwrap_or_else(|| {
        diagnostics.push(Diagnostic {
            code: "unclosed-frontmatter".into(),
            severity: DiagnosticSeverity::Error,
            message: "Frontmatter is not closed with `---`".into(),
            range: SourceRange::on_line(0, 0, 3),
        });
        lines.len()
    });
    let mut keys = HashSet::new();
    let mut i = 1;
    while i < parse_end {
        let line = lines[i];
        i += 1;
        if line.trim().is_empty() {
            continue;
        }
        let Some(colon) = line.find(':') else {
            diagnostics.push(validation::frontmatter_error(
                i - 1,
                "Invalid frontmatter entry",
            ));
            continue;
        };
        let raw_value = line[colon + 1..].trim();
        let key = line[..colon].trim();
        let value = raw_value;
        if key == "type" {
            metadata.document_type = Some(unquote(value).to_ascii_lowercase());
        }
        if key == "device" {
            // Preserve presence even when the value cannot be parsed. Only an
            // omitted field may acquire global applicability.
            metadata.device.get_or_insert_with(Vec::new);
        }
        if raw_value.starts_with('&') || raw_value.starts_with('*') || raw_value.starts_with("!!") {
            diagnostics.push(validation::frontmatter_error(
                i - 1,
                "YAML anchors, aliases, and tags are not supported",
            ));
            continue;
        }
        if !keys.insert(key.to_string()) {
            diagnostics.push(validation::frontmatter_error(
                i - 1,
                &format!("Duplicate frontmatter key `{key}`"),
            ));
            continue;
        }
        if is_known_array(key) && value.is_empty() {
            let mut values = Vec::new();
            let mut valid = true;
            while i < parse_end && lines[i].trim_start().starts_with('-') {
                let raw_item = lines[i].trim_start()[1..].trim();
                valid &= yaml_string(raw_item);
                values.push(unquote(raw_item));
                i += 1;
            }
            if values.is_empty() {
                diagnostics.push(validation::frontmatter_error(
                    i - 1,
                    &format!("Empty frontmatter array `{key}` must be written as `[]`"),
                ));
            } else if valid {
                assign_array(metadata, key, values);
            } else {
                diagnostics.push(validation::frontmatter_error(
                    i - 1,
                    &format!("Frontmatter field `{key}` must be an array of strings"),
                ));
            }
            continue;
        }
        if is_known_scalar(key) {
            if !yaml_string(value) {
                diagnostics.push(validation::frontmatter_error(
                    i - 1,
                    &format!("Frontmatter field `{key}` must be a string"),
                ));
            }
            assign_scalar(metadata, key, unquote(value));
        } else if is_known_array(key) {
            match parse_array(value) {
                Some(values)
                    if value == "[]" || value[1..value.len() - 1].split(',').all(yaml_string) =>
                {
                    assign_array(metadata, key, values)
                }
                Some(_) => diagnostics.push(validation::frontmatter_error(
                    i - 1,
                    &format!("Frontmatter field `{key}` must be an array of strings"),
                )),
                None => diagnostics.push(validation::frontmatter_error(
                    i - 1,
                    &format!("Frontmatter field `{key}` must be an array"),
                )),
            }
        } else if value.is_empty() {
            // Unknown metadata is ignored as a whole, including nested maps and
            // block arrays (for example host-owned `tags`). Nested keys must
            // never overwrite the document's top-level identity or type.
            while i < parse_end
                && (lines[i].trim().is_empty()
                    || lines[i].starts_with([' ', '\t'])
                    || lines[i].starts_with('-'))
            {
                i += 1;
            }
        }
    }
    end.map(|line| line + 1).unwrap_or(lines.len())
}
fn is_known_scalar(k: &str) -> bool {
    matches!(
        k,
        "id" | "type" | "title" | "version" | "owner" | "updated_at" | "status"
    )
}
fn is_known_array(k: &str) -> bool {
    matches!(k, "depends_on" | "related_to" | "supersedes" | "device")
}
fn assign_scalar(m: &mut DocumentMetadata, key: &str, value: String) {
    match key {
        "id" => m.id = Some(value),
        "type" => m.document_type = Some(value.to_ascii_lowercase()),
        "title" => m.title = Some(value),
        "version" => m.version = Some(value),
        "owner" => m.owner = Some(value),
        "updated_at" => m.updated_at = Some(value),
        "status" => m.status = Some(value),
        _ => {}
    }
}
fn assign_array(m: &mut DocumentMetadata, key: &str, value: Vec<String>) {
    if key == "device" {
        m.device = Some(value);
        return;
    }
    let mut unique = value;
    unique.sort_by_key(|x| validation::normalize(x));
    unique.dedup_by_key(|x| validation::normalize(x));
    match key {
        "depends_on" => m.depends_on = unique,
        "related_to" => m.related_to = unique,
        "supersedes" => m.supersedes = unique,
        _ => {}
    }
}
fn parse_array(value: &str) -> Option<Vec<String>> {
    let value = value.trim();
    if value == "[]" {
        return Some(Vec::new());
    }
    if !(value.starts_with('[') && value.ends_with(']')) {
        return None;
    }
    Some(
        value[1..value.len() - 1]
            .split(',')
            .map(|x| unquote(x.trim()))
            .filter(|x| !x.is_empty())
            .collect(),
    )
}
fn unquote(value: &str) -> String {
    let value = value.trim();
    if value.len() >= 2
        && ((value.starts_with('"') && value.ends_with('"'))
            || (value.starts_with('\'') && value.ends_with('\'')))
    {
        value[1..value.len() - 1].to_string()
    } else {
        value.to_string()
    }
}
fn yaml_string(value: &str) -> bool {
    let value = value.trim();
    (value.len() >= 2
        && ((value.starts_with('"') && value.ends_with('"'))
            || (value.starts_with('\'') && value.ends_with('\''))))
        || !(value.is_empty()
            || matches!(value, "true" | "false" | "null" | "~")
            || yaml_number(value))
}
fn yaml_number(value: &str) -> bool {
    let value = value
        .strip_prefix('+')
        .or_else(|| value.strip_prefix('-'))
        .unwrap_or(value);
    let mut parts = value.split('.');
    let whole = parts.next().unwrap_or_default();
    let fraction = parts.next();
    !whole.is_empty()
        && whole.bytes().all(|byte| byte.is_ascii_digit())
        && match fraction {
            None => parts.next().is_none(),
            Some(fraction) => {
                !fraction.is_empty()
                    && fraction.bytes().all(|byte| byte.is_ascii_digit())
                    && parts.next().is_none()
            }
        }
}
