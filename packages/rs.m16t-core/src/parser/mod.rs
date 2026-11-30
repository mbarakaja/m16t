//! Markdown-to-model parsing pipeline.
//!
//! The parser coordinates frontmatter, Markdown block scanning, and traceability
//! marker extraction while preserving source ranges for editor integrations.

use std::collections::HashMap;
use std::path::Path;

use crate::model::*;
use crate::validation;

mod admonitions;
mod frontmatter;
mod markdown;
mod markers;
mod rule_sections;
mod terms;

/// Parse one Markdown document.  The block scanner intentionally performs the
/// exclusion pass before marker validation, so code and quote content can never
/// produce false invalid-marker or duplicate diagnostics.
pub fn parse_document(path: impl AsRef<Path>, text: &str) -> ParseResult {
    let path = path.as_ref().to_string_lossy().to_string();
    let mut document = Document {
        path: path.clone(),
        metadata: DocumentMetadata::default(),
        rule_sections: Vec::new(),
        requirement_sections: Vec::new(),
        requirement_tables: Vec::new(),
        declarations: Vec::new(),
        references: Vec::new(),
        term_declarations: Vec::new(),
        term_references: Vec::new(),
        diagnostics: Vec::new(),
        text: text.to_string(),
    };
    let lines: Vec<&str> = text
        .split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
        .collect();
    let frontmatter_end =
        frontmatter::parse_frontmatter(&lines, &mut document.metadata, &mut document.diagnostics);
    if !document.is_traceability_document() {
        document.diagnostics.clear();
        terms::parse_terms(&mut document, frontmatter_end);
        return ParseResult { document };
    }
    terms::parse_terms(&mut document, frontmatter_end);
    let elements = markdown::markdown_elements(&lines, frontmatter_end);
    let (table_contexts, table_diagnostics, sections, tables) = table_contexts(
        &lines,
        frontmatter_end,
        &elements,
        document.metadata.is_guideline(),
    );
    document.requirement_sections = sections;
    document.requirement_tables = tables;
    document.diagnostics.extend(table_diagnostics);
    let document_id = document.metadata.id.clone().unwrap_or_default();

    let mut elements: Vec<_> = elements
        .into_iter()
        .map(|element| (element, true))
        .chain(
            admonitions::reference_elements(&lines, frontmatter_end)
                .into_iter()
                .map(|element| (element, false)),
        )
        .collect();
    elements.sort_by_key(|(element, _)| (element.line, element.start_column));

    for (element, declarations_allowed) in elements {
        let visible = markers::mask_excluded_inline(&element.text);
        let mut found_in_element = 0usize;
        for occurrence in markers::marker_occurrences(&visible) {
            let (marker, kind, marker_start_in_text, token_start) = occurrence;
            if kind.is_term() || (kind.is_declaration() && !declarations_allowed) {
                continue;
            }
            let raw_token = markers::take_token(&visible[token_start..]);
            if raw_token.is_empty() {
                continue;
            }
            let token = markers::trim_trailing_punctuation(raw_token);
            let marker_start = element.start_column + marker_start_in_text;
            let marker_end = marker_start + marker.len() + token.len();
            let range = SourceRange::on_line(element.line, marker_start, marker_end);
            let source = SourceMetadata {
                path: path.clone(),
                range: range.clone(),
                element: element.kind.clone(),
                snippet: markers::snippet(&element.text),
            };
            found_in_element += usize::from(kind.is_declaration());
            if kind.is_declaration() {
                if !validation::valid_code(kind.is_requirement(), token)
                    || (kind.is_requirement()
                        && document.metadata.is_guideline() != validation::valid_rule_code(token))
                {
                    document.diagnostics.push(Diagnostic {
                        code: "invalid-marker".into(),
                        severity: DiagnosticSeverity::Error,
                        message: format!(
                            "Invalid {} code `{token}`",
                            if kind.is_requirement() && document.metadata.is_guideline() {
                                "rule"
                            } else if kind.is_requirement() {
                                "requirement"
                            } else {
                                "decision"
                            }
                        ),
                        range,
                    });
                    continue;
                }
                let display = token.to_string();
                let normalized = validation::normalize(token);
                let qualified = format!("{}/{}", validation::normalize(&document_id), normalized);
                let table = table_contexts.get(&element.line);
                document.declarations.push(Declaration {
                    code: normalized,
                    display_code: display,
                    qualified_id: qualified,
                    requirement: kind.is_requirement(),
                    rule_section: None,
                    section_prefix: table
                        .filter(|context| {
                            kind.is_requirement() && context.kind == TableKind::Requirement
                        })
                        .and_then(|context| context.section_prefix.clone()),
                    table_ordinal: table
                        .filter(|context| {
                            kind.is_requirement() && context.kind == TableKind::Requirement
                        })
                        .map(|context| context.table_ordinal),
                    source,
                });
            } else {
                if !validation::valid_reference(kind.is_requirement(), token) {
                    document.diagnostics.push(Diagnostic {
                        code: if validation::valid_term_id(token) {
                            "wrong-kind-reference"
                        } else {
                            "invalid-reference"
                        }
                        .into(),
                        severity: DiagnosticSeverity::Error,
                        message: format!(
                            "Invalid {} reference `{token}`",
                            if kind.is_requirement() {
                                "requirement"
                            } else {
                                "decision"
                            }
                        ),
                        range,
                    });
                    continue;
                }
                let (doc_id, code) = validation::split_reference(token);
                let normalized_code = validation::normalize(code);
                let normalized_document_id = doc_id.map(validation::normalize).or_else(|| {
                    (!document_id.is_empty()).then(|| validation::normalize(&document_id))
                });
                let target_id = normalized_document_id
                    .as_ref()
                    .map(|document_id| format!("{document_id}/{normalized_code}"));
                document.references.push(Reference {
                    raw: token.to_string(),
                    code: normalized_code,
                    document_id: doc_id.map(validation::normalize),
                    target_id,
                    requirement: kind.is_requirement(),
                    source,
                });
            }
        }
        if declarations_allowed
            && found_in_element == 0
            && matches!(element.kind, ElementKind::TableCell)
            && table_contexts
                .get(&element.line)
                .map(|context| context.first_cell_start == element.start_column)
                .unwrap_or(false)
        {
            let context = table_contexts.get(&element.line).unwrap();
            let is_requirement = context.kind == TableKind::Requirement;
            let code = element.text.trim();
            if document.metadata.is_guideline() && validation::valid_rule_code(code) {
                document.diagnostics.push(Diagnostic {
                    code: "missing-rule-marker".into(),
                    severity: DiagnosticSeverity::Error,
                    message: format!("Rule `{code}` requires an explicit :rc: declaration"),
                    range: SourceRange::on_line(
                        element.line,
                        element.start_column,
                        element.start_column + element.text.len(),
                    ),
                });
            }
            if (!document.metadata.is_guideline() || !is_requirement)
                && validation::valid_code(is_requirement, code)
                && !(is_requirement && validation::valid_rule_code(code))
            {
                let display = code.to_string();
                let normalized = validation::normalize(&display);
                let qualified = format!("{}/{}", validation::normalize(&document_id), normalized);
                let range = SourceRange::on_line(
                    element.line,
                    element.start_column,
                    element.start_column + element.text.len(),
                );
                document.declarations.push(Declaration {
                    code: normalized,
                    display_code: display,
                    qualified_id: qualified,
                    requirement: is_requirement,
                    rule_section: None,
                    section_prefix: is_requirement
                        .then(|| context.section_prefix.clone())
                        .flatten(),
                    table_ordinal: is_requirement.then_some(context.table_ordinal),
                    source: SourceMetadata {
                        path: path.clone(),
                        range,
                        element: element.kind.clone(),
                        snippet: markers::snippet(&element.text),
                    },
                });
                found_in_element += 1;
            }
        }
        if found_in_element > 1 {
            document.diagnostics.push(Diagnostic {
                code: "multiple-declarations".into(),
                severity: DiagnosticSeverity::Error,
                message: "A Markdown element may contain at most one declaration".into(),
                range: SourceRange::on_line(
                    element.line,
                    element.start_column,
                    element.start_column + element.text.len(),
                ),
            });
        }
    }

    let mut seen = HashMap::<(bool, String), SourceRange>::new();
    for declaration in &document.declarations {
        let key = (declaration.requirement, declaration.code.clone());
        if seen.insert(key, declaration.source.range.clone()).is_some() {
            document.diagnostics.push(Diagnostic {
                code: "duplicate-declaration".into(),
                severity: DiagnosticSeverity::Error,
                message: format!(
                    "Duplicate declaration `{}` in this document",
                    declaration.display_code
                ),
                range: declaration.source.range.clone(),
            });
        }
    }
    if document.metadata.is_guideline() {
        rule_sections::assign_rule_sections(&mut document, frontmatter_end);
    } else {
        let mut namespaced_diagnostics = Vec::new();
        validate_namespaced_requirements(&document, &mut namespaced_diagnostics);
        document.diagnostics.extend(namespaced_diagnostics);
    }
    validation::validate_metadata(&document.metadata, &mut document.diagnostics);
    ParseResult { document }
}

pub(crate) fn heading_lines(text: &str) -> Vec<(usize, usize)> {
    let lines: Vec<_> = text.lines().collect();
    markdown::markdown_elements(&lines, 0)
        .into_iter()
        .filter(|element| element.kind == ElementKind::Heading)
        .map(|element| {
            (
                element.line,
                element
                    .text
                    .trim_start()
                    .bytes()
                    .take_while(|byte| *byte == b'#')
                    .count(),
            )
        })
        .collect()
}

fn validate_namespaced_requirements(document: &Document, diagnostics: &mut Vec<Diagnostic>) {
    let mut expected = HashMap::<String, u32>::new();
    for declaration in document
        .declarations
        .iter()
        .filter(|declaration| declaration.requirement)
    {
        let Some(prefix) = declaration.section_prefix.as_deref() else {
            continue;
        };
        let Some(suffix) =
            validation::namespaced_requirement_suffix(&declaration.display_code, prefix)
        else {
            diagnostics.push(Diagnostic {
                code: "requirement-code-prefix-mismatch".into(),
                severity: DiagnosticSeverity::Error,
                message: format!(
                    "Requirement code {} does not match section prefix {}",
                    declaration.display_code, prefix
                ),
                range: declaration.source.range.clone(),
            });
            continue;
        };
        let next = expected.entry(prefix.to_string()).or_insert(1);
        if suffix != *next {
            diagnostics.push(Diagnostic {
                code: "non-contiguous-requirement-code".into(),
                severity: DiagnosticSeverity::Error,
                message: format!(
                    "Section {} must continue with REQ-{}-{:03}; found {}",
                    prefix, prefix, *next, declaration.display_code
                ),
                range: declaration.source.range.clone(),
            });
        }
        *next = suffix.saturating_add(1);
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum TableKind {
    Requirement,
    Decision,
}

#[derive(Clone, Debug)]
struct TableContext {
    kind: TableKind,
    first_cell_start: usize,
    section_prefix: Option<String>,
    table_ordinal: u32,
}

fn table_contexts(
    lines: &[&str],
    frontmatter_end: usize,
    elements: &[markdown::Element],
    guideline: bool,
) -> (
    HashMap<usize, TableContext>,
    Vec<Diagnostic>,
    Vec<RequirementSection>,
    Vec<RequirementTable>,
) {
    let mut contexts = HashMap::new();
    let mut diagnostics = Vec::new();
    let mut sections = Vec::new();
    let mut tables = Vec::new();
    let mut active_section: Option<usize> = None;
    let mut in_legacy_requirements = false;
    let mut line_no = frontmatter_end;
    let mut table_ordinal = 0_u32;
    let mut section_depth = None;
    let visible_lines: std::collections::HashSet<usize> =
        elements.iter().map(|element| element.line).collect();

    while line_no < lines.len() {
        if !visible_lines.contains(&line_no) {
            line_no += 1;
            continue;
        }
        let trimmed = lines[line_no].trim();
        let depth = trimmed.bytes().take_while(|byte| *byte == b'#').count();
        let heading = (1..=6)
            .contains(&depth)
            .then(|| trimmed[depth..].strip_prefix(' '))
            .flatten();
        if let Some(heading) = heading {
            let heading = heading.trim();
            // Tables belong directly to a heading. Even a deeper explanatory
            // heading ends direct ownership; nested requirement tables are invalid.
            active_section = None;
            in_legacy_requirements = false;
            if !guideline && heading.starts_with(":rcs:") {
                match parse_rcs_heading(heading) {
                    Ok((prefix, title)) => {
                        if section_depth.is_some_and(|expected| expected != depth) {
                            diagnostics.push(Diagnostic {
                                code: "mixed-requirement-section-depth".into(),
                                severity: DiagnosticSeverity::Error,
                                message: format!("All :rcs: headings must use heading level {} (the first section's level)", section_depth.unwrap()),
                                range: SourceRange::on_line(line_no, 0, lines[line_no].len()),
                            });
                        }
                        section_depth.get_or_insert(depth);
                        let ordinal = sections.len() as u32 + 1;
                        sections.push(RequirementSection {
                            ordinal,
                            prefix,
                            title,
                            heading_range: SourceRange::on_line(line_no, 0, lines[line_no].len()),
                            table_ordinal: None,
                        });
                        active_section = Some(sections.len() - 1);
                    }
                    Err(message) => diagnostics.push(Diagnostic {
                        code: "invalid-requirement-section".into(),
                        severity: DiagnosticSeverity::Error,
                        message,
                        range: SourceRange::on_line(line_no, 0, lines[line_no].len()),
                    }),
                }
            } else {
                in_legacy_requirements = heading.trim().eq_ignore_ascii_case("requirements");
            }
            line_no += 1;
            continue;
        }
        if !trimmed.contains('|') {
            line_no += 1;
            continue;
        }

        let table_start = line_no;
        let mut table_end = line_no;
        while table_end < lines.len() && lines[table_end].trim().contains('|') {
            table_end += 1;
        }
        let header = table_cells(lines[table_start]);
        let header_marker = header.first().and_then(|(_, _, text)| table_marker(text));
        let mut markers = Vec::new();
        for (current_line, line) in lines.iter().enumerate().take(table_end).skip(table_start) {
            for (column, start, text) in table_cells(line) {
                if let Some((kind, valid)) = table_marker(text) {
                    markers.push((current_line, column, start, kind, valid));
                }
            }
        }

        let in_requirements = active_section.is_some() || in_legacy_requirements;
        let valid_header_marker = header_marker
            .filter(|(_, valid)| *valid)
            .map(|(kind, _)| kind);
        if let Some(kind) = valid_header_marker {
            if in_requirements && kind != TableKind::Requirement {
                diagnostics.push(Diagnostic {
                    code: "invalid-requirement-table-marker".into(),
                    severity: DiagnosticSeverity::Error,
                    message: "Requirement sections must use :rt:Code in the first column of the header row".into(),
                    range: SourceRange::on_line(table_start, header[0].1, header[0].1 + 4),
                });
            }
            for (marker_line, column, start, marker_kind, valid) in &markers {
                let is_header_first_cell = *marker_line == table_start && *column == 0;
                if !is_header_first_cell || !*valid || *marker_kind != kind {
                    diagnostics.push(Diagnostic {
                        code: "invalid-table-marker-location".into(),
                        severity: DiagnosticSeverity::Error,
                        message: "Table markers must be a single :rt:Code or :dt:Code marker in the first column of the header row".into(),
                        range: SourceRange::on_line(*marker_line, *start, *start + 4),
                    });
                }
            }
            if kind == TableKind::Requirement {
                if !in_requirements && !guideline {
                    diagnostics.push(Diagnostic {
                        code: "unowned-requirement-table".into(),
                        severity: DiagnosticSeverity::Error,
                        message: "Place the requirement table directly under Requirements or a :rcs: heading, without intervening subheadings".into(),
                        range: SourceRange::on_line(table_start, 0, lines[table_start].len()),
                    });
                }
                table_ordinal += 1;
                let (section_prefix, section_title) = active_section
                    .map(|index| {
                        (
                            Some(sections[index].prefix.clone()),
                            Some(sections[index].title.clone()),
                        )
                    })
                    .unwrap_or((None, None));
                if let Some(index) = active_section {
                    if sections[index].table_ordinal.is_some() {
                        diagnostics.push(Diagnostic {
                            code: "multiple-requirement-tables".into(),
                            severity: DiagnosticSeverity::Error,
                            message: format!(
                                "Requirement section `{}` must contain exactly one requirements table",
                                sections[index].prefix
                            ),
                            range: SourceRange::on_line(table_start, 0, lines[table_start].len()),
                        });
                    } else {
                        sections[index].table_ordinal = Some(table_ordinal);
                    }
                }
                tables.push(RequirementTable {
                    ordinal: table_ordinal,
                    section_prefix: section_prefix.clone(),
                    section_title,
                    header_range: SourceRange::on_line(table_start, 0, lines[table_start].len()),
                    table_range: SourceRange::on_line(
                        table_start,
                        0,
                        lines[table_end.saturating_sub(1)].len(),
                    ),
                    first_data_line: (table_start + 2) as u32,
                    last_data_line: table_end.saturating_sub(1) as u32,
                });
                for (current_line, line) in
                    lines.iter().enumerate().take(table_end).skip(table_start)
                {
                    if let Some((_, start, _)) = table_cells(line).first() {
                        contexts.insert(
                            current_line,
                            TableContext {
                                kind,
                                first_cell_start: *start,
                                section_prefix: section_prefix.clone(),
                                table_ordinal,
                            },
                        );
                    }
                }
                requirement_row_diagnostics(
                    lines,
                    table_start,
                    table_end,
                    guideline,
                    &mut diagnostics,
                );
            } else {
                for (current_line, line) in
                    lines.iter().enumerate().take(table_end).skip(table_start)
                {
                    if let Some((_, start, _)) = table_cells(line).first() {
                        contexts.insert(
                            current_line,
                            TableContext {
                                kind,
                                first_cell_start: *start,
                                section_prefix: None,
                                table_ordinal,
                            },
                        );
                    }
                }
            }
        } else {
            if in_requirements {
                let range = SourceRange::on_line(table_start, 0, lines[table_start].len());
                diagnostics.push(Diagnostic {
                    code: "missing-requirement-table-marker".into(),
                    severity: DiagnosticSeverity::Error,
                    message: "Requirement tables must start with :rt:Code in the first column of the header row".into(),
                    range,
                });
            }
            for (marker_line, column, start, _, valid) in &markers {
                diagnostics.push(Diagnostic {
                    code: if *valid {
                        "invalid-table-marker-location"
                    } else {
                        "invalid-table-marker"
                    }
                    .into(),
                    severity: DiagnosticSeverity::Error,
                    message: "Table markers must be a single :rt:Code or :dt:Code marker in the first column of the header row".into(),
                    range: SourceRange::on_line(*marker_line, *start, *start + 4),
                });
                if *column == 0 && *marker_line == table_start && !*valid {
                    diagnostics.push(Diagnostic {
                        code: "invalid-table-marker".into(),
                        severity: DiagnosticSeverity::Error,
                        message: "Table markers must use exactly :rt:Code or :dt:Code".into(),
                        range: SourceRange::on_line(*marker_line, *start, *start + 4),
                    });
                }
            }
        }
        line_no = table_end;
    }

    if guideline {
        return (contexts, diagnostics, sections, tables);
    }
    let unscoped: Vec<_> = tables
        .iter()
        .filter(|table| table.section_prefix.is_none())
        .collect();
    if !sections.is_empty() && !unscoped.is_empty() {
        diagnostics.push(Diagnostic {
            code: "mixed-requirement-modes".into(),
            severity: DiagnosticSeverity::Error,
            message: "Use either one unscoped requirement table or scoped :rcs: tables; do not mix both modes".into(),
            range: unscoped[0].header_range.clone(),
        });
    } else if unscoped.len() > 1 {
        diagnostics.push(Diagnostic {
            code: "multiple-unscoped-requirement-tables".into(),
            severity: DiagnosticSeverity::Error,
            message: "Use one unscoped requirement table, or give each table its own :rcs: section"
                .into(),
            range: unscoped[1].header_range.clone(),
        });
    }
    let mut seen_prefixes = HashMap::<String, SourceRange>::new();
    for section in &sections {
        if seen_prefixes
            .insert(
                section.prefix.to_ascii_lowercase(),
                section.heading_range.clone(),
            )
            .is_some()
        {
            diagnostics.push(Diagnostic {
                code: "duplicate-requirement-section-prefix".into(),
                severity: DiagnosticSeverity::Error,
                message: format!(
                    "Requirement section prefix `{}` is duplicated",
                    section.prefix
                ),
                range: section.heading_range.clone(),
            });
        }
        if section.table_ordinal.is_none() {
            diagnostics.push(Diagnostic {
                code: "missing-requirement-table".into(),
                severity: DiagnosticSeverity::Error,
                message: format!(
                    "Requirement section `{}` must contain one requirements table",
                    section.prefix
                ),
                range: section.heading_range.clone(),
            });
        }
    }
    (contexts, diagnostics, sections, tables)
}

fn parse_rcs_heading(heading: &str) -> Result<(String, String), String> {
    let value = heading
        .strip_prefix(":rcs:")
        .ok_or_else(|| "Requirement section headings must use the `:rcs:` marker".to_string())?;
    let (prefix, title) = value.split_once(" - ").ok_or_else(|| {
        "Requirement section headings must use `:rcs:<prefix> - <title>`".to_string()
    })?;
    let prefix = prefix.trim();
    let title = title.trim();
    if prefix.is_empty()
        || !prefix
            .split('.')
            .all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()))
    {
        return Err(
            "Requirement section prefix must be a dotted numeric value such as `7.1`".into(),
        );
    }
    if title.is_empty() {
        return Err("Requirement section title must not be empty".into());
    }
    Ok((prefix.to_string(), title.to_string()))
}

fn requirement_row_diagnostics(
    lines: &[&str],
    table_start: usize,
    table_end: usize,
    guideline: bool,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let header = table_cells(lines[table_start]);
    let reasoning_column = header
        .iter()
        .position(|(_, _, text)| text.eq_ignore_ascii_case("reasoning"));
    if reasoning_column.is_none() {
        diagnostics.push(Diagnostic {
            code: "missing-requirement-reasoning-column".into(),
            severity: DiagnosticSeverity::Error,
            message: "Requirement tables must contain a Reasoning column".into(),
            range: SourceRange::on_line(table_start, 0, lines[table_start].len()),
        });
    }
    for (line_no, line) in lines
        .iter()
        .enumerate()
        .take(table_end)
        .skip(table_start + 2)
    {
        let cells = table_cells(line);
        let first_cell = cells.first().map(|(_, _, text)| *text).unwrap_or("");
        let range = SourceRange::on_line(line_no, 0, line.len());
        if first_cell.is_empty() {
            diagnostics.push(Diagnostic {
                code: "missing-requirement-code".into(),
                severity: DiagnosticSeverity::Error,
                message: "Requirement table rows must contain a requirement code".into(),
                range: range.clone(),
            });
        } else if !validation::valid_code(
            true,
            first_cell.strip_prefix(":rc:").unwrap_or(first_cell),
        ) || guideline
            != validation::valid_rule_code(first_cell.strip_prefix(":rc:").unwrap_or(first_cell))
        {
            diagnostics.push(Diagnostic {
                code: "invalid-requirement-code".into(),
                severity: DiagnosticSeverity::Error,
                message: format!("Invalid requirement table code `{first_cell}`"),
                range: range.clone(),
            });
        }
        if let Some(reasoning_column) = reasoning_column {
            let missing_reasoning = cells
                .get(reasoning_column)
                .map(|(_, _, text)| text.is_empty())
                .unwrap_or(true);
            if missing_reasoning {
                diagnostics.push(Diagnostic {
                    code: "missing-requirement-reasoning".into(),
                    severity: DiagnosticSeverity::Error,
                    message: "Requirement table rows must explain why the requirement exists"
                        .into(),
                    range,
                });
            }
        }
    }
}

fn table_cells(line: &str) -> Vec<(usize, usize, &str)> {
    let mut raw_cells = Vec::new();
    let mut offset = 0;
    for part in line.split('|') {
        let text = part.trim();
        let start = offset + part.len() - part.trim_start().len();
        raw_cells.push((start, text));
        offset += part.len() + 1;
    }
    if raw_cells
        .first()
        .map(|(_, text)| text.is_empty())
        .unwrap_or(false)
    {
        raw_cells.remove(0);
    }
    if raw_cells
        .last()
        .map(|(_, text)| text.is_empty())
        .unwrap_or(false)
    {
        raw_cells.pop();
    }
    raw_cells
        .into_iter()
        .enumerate()
        .map(|(column, (start, text))| (column, start, text))
        .collect()
}

fn table_marker(text: &str) -> Option<(TableKind, bool)> {
    [
        (":rt:", TableKind::Requirement),
        (":dt:", TableKind::Decision),
    ]
    .into_iter()
    .find_map(|(marker, kind)| {
        text.find(marker)
            .map(|_| (kind, text.trim() == format!("{marker}Code")))
    })
}
