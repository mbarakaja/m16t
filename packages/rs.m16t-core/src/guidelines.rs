//! Guideline collection and rule allocation, independent of project ID conventions.

use serde::Serialize;

use crate::{
    first_document_error, parse_document, Declaration, Document, DocumentMetadata, RuleSection,
    WorkspaceIndex,
};

/// A rule with the owning metadata and its original Markdown section.
#[derive(Clone, Debug, Serialize)]
pub struct CollectedRule {
    /// Author-provided owning document metadata.
    pub metadata: DocumentMetadata,
    /// Qualified rule identity and source range.
    pub declaration: Declaration,
    /// Original rule Markdown, including its heading, rationale, and examples.
    pub markdown: String,
    /// Coded section ancestry, outermost first, including inherited introduction Markdown.
    pub sections: Vec<RuleSection>,
}

impl WorkspaceIndex {
    /// Collect active guideline rules, including globals when filtering by device.
    /// Invalid selected sources fail closed instead of silently supplying policy.
    pub fn collect_rules(
        &self,
        kind: Option<&str>,
        device: Option<&str>,
    ) -> Result<Vec<CollectedRule>, String> {
        if kind.is_some_and(|kind| !matches!(kind, "guide-eng" | "guide-design")) {
            return Err("guideline type must be guide-eng or guide-design".into());
        }
        if device.is_some_and(|device| !matches!(device, "web" | "phone" | "tablet")) {
            return Err("device must be web, phone, or tablet".into());
        }
        let mut documents: Vec<_> = self
            .documents
            .values()
            .filter(|document| {
                document.metadata.is_guideline()
                    && !document.is_terminal()
                    && kind.is_none_or(|kind| {
                        document
                            .metadata
                            .document_type
                            .as_deref()
                            .is_some_and(|value| value.eq_ignore_ascii_case(kind))
                    })
            })
            .collect();
        documents.sort_by(|left, right| left.path.cmp(&right.path));
        let diagnostics = self.all_diagnostics();
        let mut rules = Vec::new();
        for document in documents {
            if let Some(error) =
                diagnostics
                    .get(&document.path)
                    .into_iter()
                    .flatten()
                    .find(|diagnostic| {
                        matches!(diagnostic.severity, crate::DiagnosticSeverity::Error)
                            || diagnostic.code == "duplicate-document-id"
                    })
            {
                return Err(format!("{}: {}", document.path, error.message));
            }
            if device.is_some_and(|device| {
                document
                    .metadata
                    .device
                    .as_ref()
                    .is_some_and(|devices| !devices.iter().any(|value| value == device))
            }) {
                continue;
            }
            for declaration in document
                .declarations
                .iter()
                .filter(|declaration| declaration.requirement)
            {
                rules.push(CollectedRule {
                    metadata: document.metadata.clone(),
                    declaration: declaration.clone(),
                    markdown: rule_markdown(document, declaration),
                    sections: document
                        .rule_sections
                        .iter()
                        .filter(|section| {
                            let start = &declaration.source.range.start;
                            section.source.range.start.line < start.line
                                && (start.line, start.character)
                                    < (
                                        section.section_range.end.line,
                                        section.section_range.end.character,
                                    )
                        })
                        .cloned()
                        .collect(),
                });
            }
        }
        Ok(rules)
    }
}

fn rule_markdown(document: &Document, declaration: &Declaration) -> String {
    let lines: Vec<_> = document.text.lines().collect();
    let start = declaration.source.range.start.line as usize;
    if declaration.source.element != crate::ElementKind::Heading {
        return lines.get(start).unwrap_or(&"").to_string();
    }
    let level = lines[start]
        .bytes()
        .take_while(|byte| *byte == b'#')
        .count();
    // Core's Markdown scanner excludes fenced examples and quotes from headings.
    let end = crate::parser::heading_lines(&document.text)
        .into_iter()
        .filter(|(line, depth)| *line > start && *depth <= level)
        .map(|(line, _)| line)
        .chain(
            document
                .declarations
                .iter()
                .filter(|next| next.requirement)
                .map(|next| next.source.range.start.line as usize)
                .filter(|line| *line > start),
        )
        .min()
        .unwrap_or(lines.len());
    lines[start..end].join("\n").trim_end().to_string()
}

/// Append one explicitly marked rule, allocating above the greatest existing code.
/// The filesystem adapter must hold its document lock across read, allocation, and write.
pub fn append_rule(
    path: &str,
    source: &str,
    title: &str,
    body: &str,
) -> Result<(String, String), String> {
    append_rule_in_section(path, source, title, body, None)
}

/// Allocate and insert a rule into an explicitly selected coded guideline section.
/// A single section is selected automatically; multiple sections require a code.
pub fn append_rule_in_section(
    path: &str,
    source: &str,
    title: &str,
    body: &str,
    section_code: Option<&str>,
) -> Result<(String, String), String> {
    let document = parse_document(path, source).document;
    if !document.metadata.is_guideline() {
        return Err("rule allocation requires a guideline document".into());
    }
    if let Some(error) = first_document_error(&document) {
        return Err(error);
    }
    let section = match (section_code, document.rule_sections.as_slice()) {
        (Some(code), _) => Some(
            document
                .rule_sections
                .iter()
                .find(|section| section.code == code)
                .ok_or_else(|| format!("Unknown Rule Code Section `{code}`"))?,
        ),
        (None, []) => None,
        (None, [section]) => Some(section),
        (None, _) => {
            return Err(
                "Select a sectionPrefix when the guideline has multiple Rule Code Sections".into(),
            )
        }
    };
    if section.is_some_and(|section| section.heading_level == 6) {
        return Err("Cannot insert a rule heading below an H6 section".into());
    }
    if section.is_some_and(|section| {
        crate::parser::heading_lines(body)
            .iter()
            .any(|(_, level)| *level <= section.heading_level as usize)
    }) {
        return Err("Rule body headings must stay within the selected section".into());
    }
    if title.trim().is_empty() || title.contains(['\n', '\r']) || body.trim().is_empty() {
        return Err("a single-line rule title and non-empty body are required".into());
    }
    let max = document
        .declarations
        .iter()
        .filter(|declaration| declaration.requirement)
        .map(|declaration| {
            declaration.code[1..]
                .parse::<u64>()
                .map_err(|_| "rule code exceeds allocator capacity".to_string())
        })
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .max()
        .unwrap_or(0);
    let next = max
        .checked_add(1)
        .ok_or("rule code exceeds allocator capacity")?;
    let code = format!("R{next:03}");
    let offset = section.map_or(source.len(), |section| {
        source
            .split_inclusive('\n')
            .take(section.section_range.end.line as usize)
            .map(str::len)
            .sum::<usize>()
            + section.section_range.end.character as usize
    });
    let level = section.map_or(2, |section| section.heading_level as usize + 1);
    let newline = if source.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    let prefix = &source[..offset];
    let gap = format!("{newline}{newline}");
    let separator = if prefix.is_empty() || prefix.ends_with(&gap) {
        ""
    } else if prefix.ends_with(newline) {
        newline
    } else {
        &gap
    };
    let body = body.trim().replace("\r\n", "\n").replace('\n', newline);
    let updated = format!(
        "{prefix}{separator}{} :rc:{code} {}{newline}{newline}{body}{newline}{newline}{}",
        "#".repeat(level),
        title.trim(),
        &source[offset..]
    );
    let candidate = parse_document(path, &updated).document;
    if let Some(error) = first_document_error(&candidate) {
        return Err(error);
    }
    if candidate.rule_sections.len() != document.rule_sections.len() {
        return Err("Rule payload cannot introduce coded sections".into());
    }
    if candidate.declarations.len() != document.declarations.len() + 1 {
        return Err("rule payload must introduce exactly one declaration".into());
    }
    Ok((code, updated))
}
