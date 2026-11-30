//! Deterministic document mutations shared by CLI and editor adapters.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use crate::{parse_document, Document};

/// Allowlisted frontmatter fields that can be updated without replacing the body.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct MetadataPatch {
    /// Document semantic version.
    pub version: Option<String>,
    /// Lifecycle status.
    pub status: Option<String>,
    /// Document owner.
    pub owner: Option<String>,
    /// Last update timestamp.
    pub updated_at: Option<String>,
    /// Guideline device applicability; omit the field to leave it unchanged.
    pub device: Option<Vec<String>>,
    /// Directed document dependencies.
    pub depends_on: Option<Vec<String>>,
    /// Related documents.
    pub related_to: Option<Vec<String>>,
    /// Documents superseded by this document.
    pub supersedes: Option<Vec<String>>,
}

impl MetadataPatch {
    /// Returns true when no metadata field was supplied.
    pub fn is_empty(&self) -> bool {
        self.version.is_none()
            && self.status.is_none()
            && self.owner.is_none()
            && self.updated_at.is_none()
            && self.device.is_none()
            && self.depends_on.is_none()
            && self.related_to.is_none()
            && self.supersedes.is_none()
    }
}

/// Applies an allowlisted metadata patch while preserving the Markdown body.
///
/// The returned source is still validated by `parse_document`; callers should
/// reject it when the resulting document contains errors.
pub fn apply_metadata_patch(
    path: &str,
    source: &str,
    patch: &MetadataPatch,
) -> Result<String, String> {
    if patch.is_empty() {
        return Err("metadata patch must contain at least one field".into());
    }
    let before = parse_document(path, source).document;
    if !before.diagnostics.is_empty() {
        let errors = before
            .diagnostics
            .iter()
            .filter(|diagnostic| matches!(diagnostic.severity, crate::DiagnosticSeverity::Error))
            .map(|diagnostic| diagnostic.message.clone())
            .collect::<Vec<_>>();
        if !errors.is_empty() {
            return Err(format!("document is invalid: {}", errors.join("; ")));
        }
    }
    if let (Some(current), Some(next)) = (&before.metadata.version, &patch.version) {
        if compare_semver(next, current)? == std::cmp::Ordering::Less {
            return Err(format!(
                "version cannot move backward from {current} to {next}"
            ));
        }
    }

    let mut fields = BTreeMap::new();
    if let Some(value) = &patch.version {
        validate_scalar("version", value)?;
        fields.insert("version", format_scalar(value));
    }
    if let Some(value) = &patch.status {
        validate_scalar("status", value)?;
        fields.insert("status", format_scalar(value));
    }
    if let Some(value) = &patch.owner {
        validate_scalar("owner", value)?;
        fields.insert("owner", format_scalar(value));
    }
    if let Some(value) = &patch.updated_at {
        validate_scalar("updated_at", value)?;
        fields.insert("updated_at", format_scalar(value));
    }
    if let Some(value) = &patch.device {
        fields.insert("device", format_array(value)?);
    }
    if let Some(value) = &patch.depends_on {
        fields.insert("depends_on", format_array(value)?);
    }
    if let Some(value) = &patch.related_to {
        fields.insert("related_to", format_array(value)?);
    }
    if let Some(value) = &patch.supersedes {
        fields.insert("supersedes", format_array(value)?);
    }

    let lines = source.split_inclusive('\n').collect::<Vec<_>>();
    if lines.first().map(|line| line.trim()) != Some("---") {
        return Err("document has no frontmatter".into());
    }
    let end = lines
        .iter()
        .enumerate()
        .skip(1)
        .find(|(_, line)| matches!(line.trim(), "---" | "..."))
        .map(|(index, _)| index)
        .ok_or_else(|| "frontmatter is not closed".to_string())?;

    let mut output = String::with_capacity(source.len() + 64);
    let mut written = BTreeMap::new();
    let mut index = 0;
    while index < lines.len() {
        if index >= 1 && index < end {
            let line = lines[index];
            let key = line.split_once(':').map(|(key, _)| key.trim());
            if let Some(key) = key {
                if let Some(value) = fields.get(key) {
                    if written.insert(key, ()).is_some() {
                        return Err(format!("duplicate frontmatter key `{key}`"));
                    }
                    output.push_str(key);
                    output.push_str(": ");
                    output.push_str(value);
                    if line.ends_with('\n') {
                        output.push('\n');
                    }
                    // Remove block-list continuation lines for an array we replace.
                    if matches!(key, "depends_on" | "related_to" | "supersedes" | "device") {
                        index += 1;
                        while index < end && lines[index].trim_start().starts_with('-') {
                            index += 1;
                        }
                        continue;
                    }
                    index += 1;
                    continue;
                }
            }
        }
        if index == end {
            for (key, value) in &fields {
                if !written.contains_key(key) {
                    output.push_str(key);
                    output.push_str(": ");
                    output.push_str(value);
                    output.push('\n');
                }
            }
        }
        output.push_str(lines[index]);
        index += 1;
    }
    let after = parse_document(path, &output).document;
    if let Some(error) = after
        .diagnostics
        .iter()
        .find(|diagnostic| matches!(diagnostic.severity, crate::DiagnosticSeverity::Error))
    {
        return Err(format!(
            "metadata patch produced an invalid document: {}",
            error.message
        ));
    }
    Ok(output)
}

fn validate_scalar(name: &str, value: &str) -> Result<(), String> {
    if value.trim().is_empty() {
        return Err(format!("metadata field `{name}` must not be empty"));
    }
    Ok(())
}

fn format_scalar(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
}

fn format_array(values: &[String]) -> Result<String, String> {
    if values.iter().any(|value| value.trim().is_empty()) {
        return Err("metadata arrays must not contain empty values".into());
    }
    Ok(format!(
        "[{}]",
        values
            .iter()
            .map(|value| format_scalar(value))
            .collect::<Vec<_>>()
            .join(", ")
    ))
}

fn compare_semver(left: &str, right: &str) -> Result<std::cmp::Ordering, String> {
    fn parse(value: &str) -> Result<[u64; 3], String> {
        let parts = value.split('.').collect::<Vec<_>>();
        if parts.len() != 3
            || parts
                .iter()
                .any(|part| part.is_empty() || part.starts_with('0') && part.len() > 1)
        {
            return Err(format!("version must be MAJOR.MINOR.PATCH: {value}"));
        }
        Ok([
            parts[0]
                .parse()
                .map_err(|_| format!("invalid version: {value}"))?,
            parts[1]
                .parse()
                .map_err(|_| format!("invalid version: {value}"))?,
            parts[2]
                .parse()
                .map_err(|_| format!("invalid version: {value}"))?,
        ])
    }
    Ok(parse(left)?.cmp(&parse(right)?))
}

/// Returns the first error diagnostic in a parsed document, when present.
pub fn first_document_error(document: &Document) -> Option<String> {
    document
        .diagnostics
        .iter()
        .find(|diagnostic| matches!(diagnostic.severity, crate::DiagnosticSeverity::Error))
        .map(|diagnostic| diagnostic.message.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOURCE: &str = "---\nid: ORD-PRD-001\ntype: prd\ntitle: Order\nversion: 0.0.7\nowner: team\nupdated_at: 2025-01-01\nstatus: draft\n---\n\n# Order\n\nBody stays unchanged.\n";

    #[test]
    fn metadata_write_preserves_the_body_and_updates_selected_fields() {
        let patch = MetadataPatch {
            version: Some("0.0.8".into()),
            status: Some("in-review".into()),
            ..Default::default()
        };

        let updated = apply_metadata_patch("order.md", SOURCE, &patch).expect("valid patch");

        assert!(updated.contains("version: \"0.0.8\""));
        assert!(updated.contains("status: \"in-review\""));
        assert!(updated.ends_with("# Order\n\nBody stays unchanged.\n"));
    }

    #[test]
    fn metadata_write_rejects_a_backward_version() {
        let patch = MetadataPatch {
            version: Some("0.0.6".into()),
            ..Default::default()
        };

        let error = apply_metadata_patch("order.md", SOURCE, &patch).expect_err("backward version");

        assert!(error.contains("version cannot move backward"));
    }
}
