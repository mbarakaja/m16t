//! Guideline section ownership using the shared live Markdown element scanner.

use std::collections::HashSet;

use crate::{
    Diagnostic, DiagnosticSeverity, Document, ElementKind, Position, RuleSection, SourceMetadata,
    SourceRange,
};

pub(super) fn assign_rule_sections(document: &mut Document, frontmatter_end: usize) {
    let lines: Vec<_> = document
        .text
        .split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
        .collect();
    let headings: Vec<_> = super::markdown::markdown_elements(&lines, frontmatter_end)
        .into_iter()
        .filter(|element| element.kind == ElementKind::Heading)
        .collect();
    let mut sections: Vec<RuleSection> = Vec::new();
    let mut stack: Vec<usize> = Vec::new();
    let mut codes = HashSet::new();
    for (index, heading) in headings.iter().enumerate() {
        let raw = heading.text.trim_start();
        let level = raw.bytes().take_while(|byte| *byte == b'#').count();
        while stack
            .last()
            .is_some_and(|previous| sections[*previous].heading_level as usize >= level)
        {
            stack.pop();
        }
        let content = raw[level..].trim();
        if !content.starts_with(":rcs:") {
            continue;
        }
        // CommonMark closing hashes are presentation delimiters, not title text.
        let content = content
            .rsplit_once(char::is_whitespace)
            .filter(|(_, tail)| !tail.is_empty() && tail.bytes().all(|byte| byte == b'#'))
            .map_or(content, |(title, _)| title.trim_end());
        let range = SourceRange::on_line(heading.line, 0, lines[heading.line].len());
        let (code, title) = match super::parse_rcs_heading(content) {
            Ok(section) => section,
            Err(message) => {
                document.diagnostics.push(Diagnostic {
                    code: "invalid-rule-section".into(),
                    severity: DiagnosticSeverity::Error,
                    message: message.replace("Requirement", "Rule"),
                    range,
                });
                continue;
            }
        };
        if !super::terms::has_visible_heading_title(&title) {
            document.diagnostics.push(Diagnostic {
                code: "invalid-rule-section".into(),
                severity: DiagnosticSeverity::Error,
                message: "Rule Code Sections require a visible title".into(),
                range: range.clone(),
            });
            continue;
        }
        if !codes.insert(code.clone()) {
            document.diagnostics.push(Diagnostic {
                code: "duplicate-rule-section-code".into(),
                severity: DiagnosticSeverity::Error,
                message: format!("Rule Code Section `{code}` is declared more than once"),
                range: range.clone(),
            });
        }
        if document
            .declarations
            .iter()
            .any(|declaration| declaration.source.range.start.line as usize == heading.line)
        {
            document.diagnostics.push(Diagnostic {
                code: "mixed-rule-section-declaration".into(),
                severity: DiagnosticSeverity::Error,
                message: "A Rule Code Section heading cannot also declare a rule or decision"
                    .into(),
                range: range.clone(),
            });
        }
        let end_heading = headings.iter().skip(index + 1).find(|next| {
            next.text
                .trim_start()
                .bytes()
                .take_while(|byte| *byte == b'#')
                .count()
                <= level
        });
        let end = end_heading.map_or_else(
            || {
                Position::new(
                    (lines.len() - 1) as u32,
                    lines.last().unwrap_or(&"").len() as u32,
                )
            },
            |next| Position::new(next.line as u32, 0),
        );
        let intro_end = headings
            .get(index + 1)
            .map(|next| next.line)
            .unwrap_or(lines.len())
            .min(
                document
                    .declarations
                    .iter()
                    .filter(|declaration| {
                        declaration.source.range.start.line as usize > heading.line
                    })
                    .map(|declaration| declaration.source.range.start.line as usize)
                    .min()
                    .unwrap_or(lines.len()),
            );
        let introduction = lines[heading.line + 1..intro_end]
            .join("\n")
            .trim_matches('\n')
            .to_string();
        let parent_code = stack.last().map(|parent| sections[*parent].code.clone());
        stack.push(sections.len());
        let marker_start = lines[heading.line]
            .find(":rcs:")
            .expect("section marker is present");
        let marker_range =
            SourceRange::on_line(heading.line, marker_start, marker_start + 5 + code.len());
        sections.push(RuleSection {
            code,
            title,
            parent_code,
            heading_level: level as u8,
            source: SourceMetadata {
                path: document.path.clone(),
                range: range.clone(),
                element: ElementKind::Heading,
                snippet: heading.text.clone(),
            },
            marker_range,
            section_range: SourceRange {
                start: range.start,
                end,
            },
            introduction,
        });
    }
    for declaration in document
        .declarations
        .iter_mut()
        .filter(|declaration| declaration.requirement)
    {
        let start = &declaration.source.range.start;
        declaration.rule_section = sections
            .iter()
            .filter(|section| {
                section.source.range.start.line < start.line
                    && (start.line, start.character)
                        < (
                            section.section_range.end.line,
                            section.section_range.end.character,
                        )
            })
            .max_by_key(|section| section.heading_level)
            .map(|section| section.code.clone());
    }
    document.rule_sections = sections;
}
