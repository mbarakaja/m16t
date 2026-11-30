//! Identifier, metadata, and document-local validation rules.

use std::sync::{LazyLock, OnceLock};

use regex::Regex;

use crate::model::{Diagnostic, DiagnosticSeverity, DocumentMetadata, SourceRange};

pub(crate) fn frontmatter_error(line: usize, message: &str) -> Diagnostic {
    Diagnostic {
        code: "invalid-frontmatter".into(),
        severity: DiagnosticSeverity::Error,
        message: message.into(),
        range: SourceRange::on_line(line, 0, 1),
    }
}
pub(crate) fn validate_metadata(metadata: &DocumentMetadata, diagnostics: &mut Vec<Diagnostic>) {
    for (name, value) in [
        ("id", &metadata.id),
        ("type", &metadata.document_type),
        ("title", &metadata.title),
        ("version", &metadata.version),
        ("owner", &metadata.owner),
        ("updated_at", &metadata.updated_at),
        ("status", &metadata.status),
    ] {
        if value.as_ref().map(|v| v.trim().is_empty()).unwrap_or(true) {
            diagnostics.push(frontmatter_error(
                0,
                &format!("Missing mandatory frontmatter field `{name}`"),
            ));
        }
    }
    if let Some(id) = &metadata.id {
        if !valid_document_id(id) {
            diagnostics.push(frontmatter_error(
                0,
                "Document ID must contain ASCII letters or digits separated by hyphens or underscores",
            ));
        }
    }
    if let Some(kind) = &metadata.document_type {
        if !matches!(
            kind.to_ascii_lowercase().as_str(),
            "prd" | "brd" | "trd" | "adr" | "amendment" | "guide-eng" | "guide-design"
        ) {
            diagnostics.push(frontmatter_error(
                0,
                "Document type must be `prd`, `brd`, `trd`, `adr`, `amendment`, `guide-eng`, or `guide-design`",
            ));
        }
    }
    if let Some(devices) = &metadata.device {
        if !metadata.is_guideline() {
            diagnostics.push(frontmatter_error(
                0,
                "`device` is only supported on guidelines",
            ));
        }
        if devices.is_empty() {
            diagnostics.push(frontmatter_error(
                0,
                "Omit `device` for global applicability; an empty device array is invalid",
            ));
        }
        let mut seen = std::collections::HashSet::new();
        for device in devices {
            if !matches!(device.as_str(), "tablet" | "web" | "phone") {
                diagnostics.push(frontmatter_error(
                    0,
                    &format!(
                        "Unsupported guideline device `{device}`; expected tablet, web, or phone"
                    ),
                ));
            }
            if !seen.insert(device) {
                diagnostics.push(frontmatter_error(
                    0,
                    &format!("Duplicate guideline device `{device}`"),
                ));
            }
        }
    }
    if let Some(status) = &metadata.status {
        if !matches!(
            status.as_str(),
            "draft"
                | "in-review"
                | "approved"
                | "superseded"
                | "deprecated"
                | "rejected"
                | "interview"
                | "drafting"
                | "review"
                | "ready"
                | "published"
        ) {
            diagnostics.push(frontmatter_error(0, "Unsupported document status"));
        }
    }
    if let Some(version) = &metadata.version {
        if !valid_semver(version) {
            diagnostics.push(frontmatter_error(
                0,
                "Version must be MAJOR.MINOR.PATCH without prerelease or build metadata",
            ));
        }
    }
    if let Some(date) = &metadata.updated_at {
        if normalize_timestamp(date).is_none() {
            diagnostics.push(frontmatter_error(
                0,
                "updated_at must be a valid ISO 8601 date or date-time",
            ));
        }
    }
    for (name, ids) in [
        ("depends_on", &metadata.depends_on),
        ("related_to", &metadata.related_to),
        ("supersedes", &metadata.supersedes),
    ] {
        for id in ids {
            if !valid_document_id(id) {
                diagnostics.push(frontmatter_error(
                    0,
                    &format!("Invalid document ID `{id}` in `{name}`"),
                ));
            }
            if metadata
                .id
                .as_ref()
                .map(|self_id| normalize(self_id) == normalize(id))
                .unwrap_or(false)
            {
                diagnostics.push(frontmatter_error(
                    0,
                    &format!("A document cannot list itself in `{name}`"),
                ));
            }
        }
    }
}

/// Normalizes a case-insensitive identifier for graph lookup.
pub fn normalize(value: &str) -> String {
    value.to_ascii_uppercase()
}
/// Returns the numeric suffix when a requirement uses the requested section prefix.
pub(crate) fn namespaced_requirement_suffix(code: &str, prefix: &str) -> Option<u32> {
    let value = normalize(code);
    let expected = format!("REQ-{}-", normalize(prefix));
    let suffix = value.strip_prefix(&expected)?;
    (suffix.len() >= 3 && suffix.bytes().all(|byte| byte.is_ascii_digit()))
        .then(|| suffix.parse().ok())
        .flatten()
}

/// Validates a requirement or decision code against the traceability syntax.
pub fn valid_code(requirement: bool, code: &str) -> bool {
    if requirement {
        if valid_rule_code(code) {
            return true;
        }
        static REQUIREMENT_CODE: OnceLock<Regex> = OnceLock::new();
        REQUIREMENT_CODE
            .get_or_init(|| {
                Regex::new(
                    r"^(?:REQ-\d+(?:\.\d+)+-\d{3,}|CTIA-\d+\.\d+-\d{3,}[A-Z]?|L[1-6]-\d{2,}|RC-\d{2,}|FR-[A-Z][A-Z0-9]*-[A-Z][A-Z0-9]*-\d{3,}|(?:BR|FR)-[A-Z]{1,2}-\d+\.\d+|HORI-PRS-\d{4}|[A-Z][A-Z0-9]*-\d{3,})$",
                )
                .expect("requirement grammar is valid")
            })
            .is_match(&normalize(code))
    } else {
        code.len() > 1
            && (code.starts_with('D') || code.starts_with('d'))
            && code[1..].bytes().all(|c| c.is_ascii_digit())
    }
}
/// Validates a project-owned, URL-safe document identity, without inferring its type.
/// Existing case-insensitive lookup remains unchanged; projects choose their spelling.
pub fn valid_document_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .split(['-', '_'])
            .all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_alphanumeric()))
}

/// Validates an explicit guideline Rule Code (`R001` and beyond).
pub fn valid_rule_code(code: &str) -> bool {
    code.strip_prefix('R').is_some_and(|suffix| {
        suffix.len() >= 3
            && suffix.bytes().all(|byte| byte.is_ascii_digit())
            && suffix.bytes().any(|byte| byte != b'0')
    })
}
pub(crate) fn valid_reference(requirement: bool, value: &str) -> bool {
    let (doc, code) = split_reference(value);
    valid_code(requirement, code)
        && doc.map(valid_document_id).unwrap_or(true)
        && value.matches('/').count() <= 1
}
pub(crate) fn split_reference(value: &str) -> (Option<&str>, &str) {
    if let Some((doc, code)) = value.split_once('/') {
        (Some(doc), code)
    } else {
        (None, value)
    }
}
fn valid_semver(value: &str) -> bool {
    let parts: Vec<&str> = value.split('.').collect();
    parts.len() == 3
        && parts.iter().all(|p| {
            !p.is_empty()
                && p.bytes().all(|c| c.is_ascii_digit())
                && (*p == "0" || !p.starts_with('0'))
        })
}
fn normalize_timestamp(value: &str) -> Option<String> {
    let (date, time) = value
        .split_once('T')
        .map_or((value, None), |(a, b)| (a, Some(b)));
    let date_parts: Vec<&str> = date.split('-').collect();
    if date_parts.len() != 3
        || date_parts[0].len() != 4
        || date_parts[1].len() != 2
        || date_parts[2].len() != 2
        || date_parts
            .iter()
            .any(|part| !part.bytes().all(|c| c.is_ascii_digit()))
    {
        return None;
    }
    let d: Vec<u32> = date_parts
        .iter()
        .map(|x| x.parse().ok())
        .collect::<Option<_>>()?;
    if d[0] < 1 || d[1] == 0 || d[1] > 12 || d[2] == 0 || d[2] > days_in_month(d[0], d[1]) {
        return None;
    }
    let suffix = if let Some(time) = time {
        let time = time.strip_suffix('Z').unwrap_or(time);
        let (clock, fraction) = time
            .split_once('.')
            .map_or((time, None), |(clock, fraction)| (clock, Some(fraction)));
        if fraction
            .is_some_and(|value| value.is_empty() || !value.bytes().all(|c| c.is_ascii_digit()))
        {
            return None;
        }
        let time_parts: Vec<&str> = clock.split(':').collect();
        if time_parts.len() != 3
            || time_parts
                .iter()
                .any(|part| part.len() != 2 || !part.bytes().all(|c| c.is_ascii_digit()))
        {
            return None;
        }
        let parts: Vec<u32> = time_parts
            .iter()
            .map(|x| x.parse().ok())
            .collect::<Option<_>>()?;
        if parts[0] > 23 || parts[1] > 59 || parts[2] > 59 {
            return None;
        }
        format!("T{clock}Z")
    } else {
        "T00:00:00Z".to_string()
    };
    Some(format!("{:04}-{:02}-{:02}{suffix}", d[0], d[1], d[2]))
}
fn days_in_month(year: u32, month: u32) -> u32 {
    match month {
        2 if year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400)) => {
            29
        }
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Validates a complete lowercase three-segment global terminology identity.
pub fn valid_term_id(value: &str) -> bool {
    static TERM_ID: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(concat!(
            r"\A[a-z][a-z0-9]*(?:-[a-z0-9]+)*",
            r"\.[a-z][a-z0-9]*(?:-[a-z0-9]+)*",
            r"\.[a-z][a-z0-9]*(?:-[a-z0-9]+)*\z"
        ))
        .expect("terminology ID grammar is valid")
    });
    TERM_ID.is_match(value)
}
