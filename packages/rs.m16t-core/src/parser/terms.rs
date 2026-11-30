//! Structural Markdown terminology parsing with exact authored-byte locations.

use std::borrow::Cow;
use std::collections::{BTreeMap, HashSet};

use unicase::UniCase;

use tree_sitter::{Node, Parser};

use crate::model::*;
use crate::validation;

use super::markers;

struct SourceMap {
    starts: Vec<usize>,
}

impl SourceMap {
    fn new(text: &str) -> Self {
        let mut starts = vec![0];
        starts.extend(
            text.bytes()
                .enumerate()
                .filter_map(|(index, byte)| (byte == b'\n').then_some(index + 1)),
        );
        Self { starts }
    }

    fn position(&self, byte: usize) -> Position {
        let line = self.starts.partition_point(|start| *start <= byte) - 1;
        Position::new(line as u32, (byte - self.starts[line]) as u32)
    }

    fn range(&self, start: usize, end: usize) -> SourceRange {
        SourceRange {
            start: self.position(start),
            end: self.position(end),
        }
    }

    fn line_start(&self, byte: usize) -> usize {
        self.starts[self.starts.partition_point(|start| *start <= byte) - 1]
    }
}

struct Heading {
    level: u8,
    start: usize,
    content_start: usize,
    content_end: usize,
    heading_end: usize,
    body_start: usize,
    section_end: usize,
}

struct Span {
    start: usize,
    end: usize,
    kind: ElementKind,
    heading: Option<usize>,
}

struct ScannedSpan {
    span: Span,
    visible: String,
    plain: String,
}

/// Reuse the inline Markdown grammar and label projection for coded headings.
pub(super) fn has_visible_heading_title(raw: &str) -> bool {
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_md::INLINE_LANGUAGE.into())
        .expect("Markdown inline grammar is available");
    let tree = parser
        .parse(raw, None)
        .expect("uncancelled inline parsing completes");
    let mut plain = String::new();
    plain_text(tree.root_node(), raw, &mut plain, &LinkLabels::new());
    // Leading whitespace also lets the shared attribute stripping recognize an
    // attributes-only title, without treating an inline-code title as attributes.
    let plain = format!(" {plain}");
    let raw = format!(" {raw}");
    !html_escape::decode_html_entities(preferred_heading_label(&plain, &raw))
        .trim()
        .is_empty()
}

pub(super) fn parse_terms(document: &mut Document, frontmatter_end: usize) {
    if !document.text.contains(":td:") && !document.text.contains(":tr:") {
        return;
    }

    let text = document.text.as_str();
    let map = SourceMap::new(text);
    let frontmatter_byte = map
        .starts
        .get(frontmatter_end)
        .copied()
        .unwrap_or(text.len());

    let masked_frontmatter = (frontmatter_byte > 0).then(|| {
        let mut bytes = text.as_bytes().to_vec();
        blank(&mut bytes, 0, frontmatter_byte);
        bytes
    });
    let input = masked_frontmatter.as_deref().unwrap_or(text.as_bytes());

    let mut block_parser = Parser::new();
    block_parser
        .set_language(&tree_sitter_md::LANGUAGE.into())
        .expect("Markdown block grammar is available");
    let tree = block_parser
        .parse(input, None)
        .expect("uncancelled Markdown block parsing completes");

    let mut link_definitions = LinkLabels::new();
    collect_link_definitions(tree.root_node(), text, &mut link_definitions);

    let mut headings = Vec::new();
    let mut spans = Vec::new();
    collect_blocks(
        tree.root_node(),
        text,
        &map,
        ElementKind::Paragraph,
        None,
        &mut headings,
        &mut spans,
    );

    let mut heading_stack: Vec<usize> = Vec::new();
    for index in 0..headings.len() {
        while heading_stack
            .last()
            .is_some_and(|previous| headings[*previous].level >= headings[index].level)
        {
            let previous = heading_stack.pop().expect("heading stack is not empty");
            headings[previous].section_end = headings[index].start;
        }
        heading_stack.push(index);
    }

    let mut inline_parser = Parser::new();
    inline_parser
        .set_language(&tree_sitter_md::INLINE_LANGUAGE.into())
        .expect("Markdown inline grammar is available");

    let mut scanned = Vec::with_capacity(spans.len());
    for mut span in spans {
        if let Some(index) = span.heading {
            span.start = span.start.max(headings[index].content_start);
            span.end = span.end.min(headings[index].content_end);
        }
        if span.start >= span.end {
            continue;
        }
        let raw = &text[span.start..span.end];
        let inline_tree = inline_parser
            .parse(raw, None)
            .expect("uncancelled Markdown inline parsing completes");
        let mut visible = raw.as_bytes().to_vec();
        let mut tags = Vec::new();
        protect_inline(
            inline_tree.root_node(),
            raw,
            &mut visible,
            &mut tags,
            &link_definitions,
        );
        protect_html_contents(raw, &mut visible, &tags);

        let mut plain = String::new();
        plain_text(inline_tree.root_node(), raw, &mut plain, &link_definitions);
        let decoded = html_escape::decode_html_entities(&plain);
        let plain = decoded.split_whitespace().collect::<Vec<_>>().join(" ");

        scanned.push(ScannedSpan {
            span,
            visible: String::from_utf8(visible)
                .expect("masking complete syntax nodes preserves UTF-8"),
            plain,
        });
    }

    let mut declaration_counts = vec![0usize; headings.len()];
    let mut heading_has_reference = vec![false; headings.len()];
    let mut term_heading_ranges = vec![Vec::<SourceRange>::new(); headings.len()];

    for scanned_span in &scanned {
        let Some(heading) = scanned_span.span.heading else {
            continue;
        };
        for (marker, kind, start, token_start) in markers::marker_occurrences(&scanned_span.visible)
        {
            declaration_counts[heading] += usize::from(kind.is_declaration());
            if kind == MarkerKind::TermReference {
                heading_has_reference[heading] = true;
            }
            if kind == MarkerKind::TermDeclaration {
                let token = immediate_token(&scanned_span.visible[token_start..]);
                let start = scanned_span.span.start + start;
                term_heading_ranges[heading]
                    .push(map.range(start, start + marker.len() + token.len()));
            }
        }
    }

    for scanned_span in &scanned {
        let span = &scanned_span.span;
        let raw = &text[span.start..span.end];
        for (marker, kind, start, token_start) in markers::marker_occurrences(&scanned_span.visible)
        {
            if !kind.is_term() {
                continue;
            }
            let raw_token = immediate_token(if kind == MarkerKind::TermDeclaration {
                &raw[token_start..]
            } else {
                &scanned_span.visible[token_start..]
            });
            let token = if kind == MarkerKind::TermReference {
                reference_token(raw_token)
            } else {
                raw_token
            };
            let marker_start = span.start + start;
            let id_start = span.start + token_start;
            let marker_end = id_start + token.len();
            let range = map.range(marker_start, marker_end);
            let id_range = map.range(id_start, marker_end);
            let source = SourceMetadata {
                path: document.path.clone(),
                range: range.clone(),
                element: span.kind.clone(),
                snippet: markers::snippet(raw),
            };

            if kind == MarkerKind::TermReference {
                if span
                    .heading
                    .is_some_and(|heading| !term_heading_ranges[heading].is_empty())
                {
                    error(
                        &mut document.diagnostics,
                        "term-reference-in-declaration-heading",
                        "Term references are not permitted in a term declaration heading",
                        range,
                    );
                    continue;
                }
                if !validation::valid_term_id(token) {
                    let wrong_kind = validation::valid_reference(true, token)
                        || validation::valid_reference(false, token);
                    error(
                        &mut document.diagnostics,
                        if wrong_kind {
                            "wrong-kind-reference"
                        } else {
                            "invalid-term-reference"
                        },
                        &format!(
                            "Invalid term target `{token}`; :tr: requires a complete lowercase global term ID"
                        ),
                        id_range.clone(),
                    );
                }
                document.term_references.push(TermReference {
                    id: token.to_string(),
                    source,
                    id_range,
                    resolved: false,
                    heading: span.heading.map(|index| {
                        let heading = &headings[index];
                        TermHeading {
                            level: heading.level,
                            range: map.range(heading.start, heading.heading_end),
                            content_range: map.range(heading.content_start, heading.content_end),
                        }
                    }),
                });
                continue;
            }

            if !validation::valid_term_id(token) {
                error(
                    &mut document.diagnostics,
                    "invalid-term-id",
                    &format!("Invalid global term ID `{token}`"),
                    id_range,
                );
                continue;
            }

            let heading = span.heading.map(|index| &headings[index]);
            let at_heading_start =
                heading.is_some_and(|heading| marker_start == heading.content_start);

            if !at_heading_start {
                error(
                    &mut document.diagnostics,
                    "invalid-term-placement",
                    "A term declaration must start a Markdown heading's content",
                    range.clone(),
                );
            }

            let (
                heading_markdown,
                preferred_term,
                heading_range,
                definition_range,
                section_range,
                definition,
            ) = if let Some(heading) = heading {
                let label = text[marker_end.min(heading.content_end)..heading.content_end].trim();
                let prefix = format!("{marker}{token}");
                let preferred = if at_heading_start {
                    let plain = scanned_span
                        .plain
                        .strip_prefix(&prefix)
                        .unwrap_or_default()
                        .trim();
                    preferred_heading_label(plain, label).to_string()
                } else {
                    String::new()
                };
                (
                    label.to_string(),
                    preferred,
                    map.range(heading.start, heading.heading_end),
                    map.range(heading.body_start, heading.section_end),
                    map.range(heading.start, heading.section_end),
                    text[heading.body_start..heading.section_end].to_string(),
                )
            } else {
                (
                    String::new(),
                    String::new(),
                    map.range(span.start, span.end),
                    map.range(span.end, span.end),
                    map.range(span.start, span.end),
                    String::new(),
                )
            };

            if let Some(heading_index) = span.heading {
                if declaration_counts[heading_index] > 1 {
                    error(
                        &mut document.diagnostics,
                        "multiple-term-declarations",
                        "A term declaration heading cannot contain another term, requirement, or decision declaration",
                        range.clone(),
                    );
                }
                if heading_has_reference[heading_index] {
                    error(
                        &mut document.diagnostics,
                        "term-reference-in-declaration-heading",
                        "A term declaration heading cannot contain a term reference",
                        range.clone(),
                    );
                }
                if at_heading_start && preferred_term.is_empty() {
                    error(
                        &mut document.diagnostics,
                        "missing-term-title",
                        "A term declaration requires a non-empty preferred title",
                        range.clone(),
                    );
                }
                let heading = &headings[heading_index];
                let has_prose = scanned.iter().any(|candidate| {
                    candidate.span.heading.is_none()
                        && candidate.span.start >= heading.body_start
                        && candidate.span.end <= heading.section_end
                        && !candidate.plain.trim().is_empty()
                });
                if !has_prose {
                    error(
                        &mut document.diagnostics,
                        "empty-term-definition",
                        "A term declaration requires non-empty definition prose",
                        range.clone(),
                    );
                }
            }

            let mut namespace = token.split('.');
            let platform = namespace
                .next()
                .expect("valid term has platform")
                .to_string();
            let domain = namespace.next().expect("valid term has domain").to_string();
            document.term_declarations.push(TermDeclaration {
                id: token.to_string(),
                kind: "term".into(),
                preferred_term,
                heading_markdown,
                heading_level: heading.map_or(0, |heading| heading.level),
                platform,
                domain,
                source,
                id_range,
                heading_range,
                definition_range,
                section_range,
                definition,
            });
        }
    }

    // Heading structure, not authored indentation or the requirement-table
    // context scanner, determines whether a declaration is nested.
    let mut enclosing: Vec<usize> = Vec::new();
    let mut nested = vec![false; headings.len()];
    for index in 0..headings.len() {
        while enclosing
            .last()
            .is_some_and(|previous| headings[*previous].level >= headings[index].level)
        {
            enclosing.pop();
        }
        if term_heading_ranges[index].is_empty() {
            continue;
        }
        if !enclosing.is_empty() {
            nested[index] = true;
            for previous in &enclosing {
                nested[*previous] = true;
            }
        }
        enclosing.push(index);
    }
    for (index, ranges) in term_heading_ranges.iter().enumerate() {
        if nested[index] {
            for range in ranges {
                error(
                    &mut document.diagnostics,
                    "nested-term-declaration",
                    "Canonical term declarations must be siblings, not nested definition sections",
                    range.clone(),
                );
            }
        }
    }

    let mut occurrences = BTreeMap::<&str, Vec<&TermDeclaration>>::new();
    for declaration in &document.term_declarations {
        occurrences
            .entry(&declaration.id)
            .or_default()
            .push(declaration);
    }
    for (id, declarations) in occurrences {
        if declarations.len() < 2 {
            continue;
        }
        let locations = declarations
            .iter()
            .map(|declaration| {
                format!(
                    "{}:{}:{}",
                    declaration.source.path,
                    declaration.id_range.start.line + 1,
                    declaration.id_range.start.character + 1
                )
            })
            .collect::<Vec<_>>()
            .join(", ");
        for declaration in declarations {
            error(
                &mut document.diagnostics,
                "duplicate-term-id",
                &format!("Term ID `{id}` has multiple declarations: {locations}"),
                declaration.source.range.clone(),
            );
        }
    }
}

fn collect_blocks(
    node: Node<'_>,
    text: &str,
    map: &SourceMap,
    kind: ElementKind,
    heading: Option<usize>,
    headings: &mut Vec<Heading>,
    spans: &mut Vec<Span>,
) {
    if matches!(
        node.kind(),
        "fenced_code_block"
            | "indented_code_block"
            | "block_quote"
            | "html_block"
            | "link_reference_definition"
            | "minus_metadata"
            | "plus_metadata"
    ) {
        return;
    }

    let mut kind = kind;
    let mut heading = heading;
    if matches!(node.kind(), "atx_heading" | "setext_heading") {
        let content = node.child_by_field_name("heading_content");
        let mut level = 0;
        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            level = match child.kind() {
                "atx_h1_marker" | "setext_h1_underline" => 1,
                "atx_h2_marker" | "setext_h2_underline" => 2,
                "atx_h3_marker" => 3,
                "atx_h4_marker" => 4,
                "atx_h5_marker" => 5,
                "atx_h6_marker" => 6,
                _ => continue,
            };
            break;
        }
        let (content_start, mut content_end) =
            content.map_or((node.end_byte(), node.end_byte()), |content| {
                let raw = &text[content.start_byte()..content.end_byte()];
                (
                    content.start_byte() + raw.len() - raw.trim_start().len(),
                    content.start_byte() + raw.trim_end().len(),
                )
            });
        if node.kind() == "atx_heading" {
            let content = &text[content_start..content_end];
            let hashes = content
                .bytes()
                .rev()
                .take_while(|byte| *byte == b'#')
                .count();
            if hashes > 0
                && content.len() > hashes
                && content.as_bytes()[content.len() - hashes - 1].is_ascii_whitespace()
            {
                content_end -= hashes;
                content_end = content_start + text[content_start..content_end].trim_end().len();
            }
        }
        let heading_end = node.start_byte()
            + text[node.start_byte()..node.end_byte()]
                .trim_end_matches(['\r', '\n'])
                .len();
        let index = headings.len();
        headings.push(Heading {
            level,
            start: map.line_start(node.start_byte()),
            content_start,
            content_end,
            heading_end,
            body_start: node.end_byte(),
            section_end: text.len(),
        });
        heading = Some(index);
        kind = ElementKind::Heading;
    } else if heading.is_none() && node.kind() == "list_item" {
        kind = ElementKind::ListItem;
    } else if heading.is_none() && node.kind() == "pipe_table_cell" {
        kind = ElementKind::TableCell;
    }

    if matches!(node.kind(), "inline" | "pipe_table_cell") {
        spans.push(Span {
            start: node.start_byte(),
            end: node.end_byte(),
            kind,
            heading,
        });
        return;
    }
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        collect_blocks(child, text, map, kind.clone(), heading, headings, spans);
    }
}

fn blank(bytes: &mut [u8], start: usize, end: usize) {
    for byte in &mut bytes[start..end] {
        if !matches!(*byte, b'\r' | b'\n') {
            *byte = b' ';
        }
    }
}

fn protect_inline(
    node: Node<'_>,
    raw: &str,
    visible: &mut [u8],
    tags: &mut Vec<(usize, usize)>,
    references: &LinkLabels<'_>,
) {
    match node.kind() {
        "html_tag" => {
            tags.push((node.start_byte(), node.end_byte()));
            blank(visible, node.start_byte(), node.end_byte());
            return;
        }
        "full_reference_link" | "collapsed_reference_link" | "shortcut_link" => {
            if reference_link_is_defined(node, raw, references) {
                blank(visible, node.start_byte(), node.end_byte());
                return;
            }
            // Undefined reference syntax is visible bracketed prose. Brackets
            // delimit its text rather than becoming part of a term ID.
            for byte in &mut visible[node.start_byte()..node.end_byte()] {
                if matches!(*byte, b'[' | b']') {
                    *byte = b' ';
                }
            }
        }
        "backslash_escape" => {
            // An escaped marker-leading colon is literal. Escapes inside an ID
            // must remain in the candidate so invalid spellings cannot truncate.
            if raw.as_bytes()[node.end_byte() - 1] == b':' {
                blank(visible, node.start_byte(), node.end_byte());
            }
            return;
        }
        "code_span"
        | "inline_link"
        | "image"
        | "uri_autolink"
        | "email_autolink"
        | "emphasis_delimiter"
        | "code_span_delimiter"
        | "latex_block" => {
            blank(visible, node.start_byte(), node.end_byte());
            return;
        }
        _ => {}
    }
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        protect_inline(child, raw, visible, tags, references);
    }
}

fn protect_html_contents(raw: &str, visible: &mut [u8], tags: &[(usize, usize)]) {
    let mut open = Vec::<(String, usize)>::new();
    for &(start, end) in tags {
        let tag = &raw[start..end];
        let Some(interior) = tag.strip_prefix('<') else {
            continue;
        };
        if interior.starts_with(['!', '?']) {
            continue;
        }
        let closing = interior.starts_with('/');
        let interior = interior.strip_prefix('/').unwrap_or(interior);
        let name_end = interior
            .bytes()
            .take_while(|byte| byte.is_ascii_alphanumeric() || *byte == b'-')
            .count();
        if name_end == 0 {
            continue;
        }
        let name = interior[..name_end].to_ascii_lowercase();
        if closing {
            if let Some(index) = open.iter().rposition(|(candidate, _)| *candidate == name) {
                let opening = open[index].1;
                blank(visible, opening, end);
                open.truncate(index);
            }
        } else if !tag.ends_with("/>")
            && !matches!(
                name.as_str(),
                "area"
                    | "base"
                    | "br"
                    | "col"
                    | "embed"
                    | "hr"
                    | "img"
                    | "input"
                    | "link"
                    | "meta"
                    | "param"
                    | "source"
                    | "track"
                    | "wbr"
            )
        {
            open.push((name, start));
        }
    }
    let end = visible.len();
    for (_, start) in open {
        blank(visible, start, end);
    }
}

fn plain_text(node: Node<'_>, raw: &str, output: &mut String, references: &LinkLabels<'_>) {
    match node.kind() {
        "html_tag" | "emphasis_delimiter" | "code_span_delimiter" => return,
        "backslash_escape" => {
            output.push_str(&raw[node.start_byte() + 1..node.end_byte()]);
            return;
        }
        "hard_line_break" => {
            output.push(' ');
            return;
        }
        "inline_link" | "image" => {
            append_link_text(node, raw, output, references);
            return;
        }
        "full_reference_link" | "collapsed_reference_link" | "shortcut_link"
            if reference_link_is_defined(node, raw, references) =>
        {
            let mut cursor = node.walk();
            for child in node.named_children(&mut cursor) {
                if matches!(child.kind(), "link_text" | "image_description") {
                    plain_text(child, raw, output, references);
                }
            }
            return;
        }
        _ => {}
    }
    if node.child_count() == 0 {
        output.push_str(&raw[node.start_byte()..node.end_byte()]);
        return;
    }
    let mut previous = node.start_byte();
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        output.push_str(&raw[previous..child.start_byte()]);
        plain_text(child, raw, output, references);
        previous = child.end_byte();
    }
    output.push_str(&raw[previous..node.end_byte()]);
}

fn reference_token(raw: &str) -> &str {
    let trimmed = raw.trim_end_matches([',', ':', ';', '!', '?', ')', ']', '}', '"', '\'']);
    // A single sentence-final full stop is punctuation. Repeated dots remain
    // part of a malformed extended identity and must never prefix-resolve.
    if trimmed.ends_with('.') && !trimmed.ends_with("..") {
        trimmed[..trimmed.len() - 1]
            .trim_end_matches([',', ':', ';', '!', '?', ')', ']', '}', '"', '\''])
    } else {
        trimmed
    }
}

fn error(diagnostics: &mut Vec<Diagnostic>, code: &str, message: &str, range: SourceRange) {
    diagnostics.push(Diagnostic {
        code: code.into(),
        severity: DiagnosticSeverity::Error,
        message: message.into(),
        range,
    });
}

fn immediate_token(text: &str) -> &str {
    text.split(char::is_whitespace).next().unwrap_or("")
}

fn preferred_heading_label<'a>(plain: &'a str, markdown: &str) -> &'a str {
    let Some((_, attributes)) = markdown.rsplit_once(" {") else {
        return plain;
    };
    if attributes.ends_with('}')
        && attributes[..attributes.len() - 1]
            .split_ascii_whitespace()
            .any(|attribute| attribute.starts_with('#') || attribute.starts_with('.'))
    {
        return plain
            .rsplit_once(" {")
            .map_or(plain, |(label, _)| label.trim_end());
    }
    plain
}

type LinkLabels<'a> = HashSet<UniCase<Cow<'a, str>>>;

fn normalize_link_label(label: &str) -> UniCase<Cow<'_, str>> {
    let label = label.trim();
    let value = if label.contains("  ")
        || label
            .chars()
            .any(|character| character.is_whitespace() && character != ' ')
    {
        let mut normalized = String::with_capacity(label.len());
        for word in label.split_whitespace() {
            if !normalized.is_empty() {
                normalized.push(' ');
            }
            normalized.push_str(word);
        }
        Cow::Owned(normalized)
    } else {
        Cow::Borrowed(label)
    };
    UniCase::new(value)
}

fn collect_link_definitions<'a>(node: Node<'_>, text: &'a str, labels: &mut LinkLabels<'a>) {
    if node.kind() == "link_reference_definition" {
        let mut cursor = node.walk();
        for label in node
            .named_children(&mut cursor)
            .filter(|child| child.kind() == "link_label")
        {
            let raw = &text[label.start_byte() + 1..label.end_byte() - 1];
            labels.insert(normalize_link_label(raw));
        }
        return;
    }
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        collect_link_definitions(child, text, labels);
    }
}

fn reference_link_is_defined(node: Node<'_>, raw: &str, labels: &LinkLabels<'_>) -> bool {
    if labels.is_empty() {
        return false;
    }
    let kind = if node.kind() == "full_reference_link" {
        "link_label"
    } else {
        "link_text"
    };
    let mut cursor = node.walk();
    let Some(label) = node
        .named_children(&mut cursor)
        .find(|child| child.kind() == kind)
    else {
        return false;
    };
    let value = if kind == "link_label" {
        &raw[label.start_byte() + 1..label.end_byte() - 1]
    } else {
        &raw[label.start_byte()..label.end_byte()]
    };
    labels.contains(&normalize_link_label(value))
}

fn append_link_text(node: Node<'_>, raw: &str, output: &mut String, references: &LinkLabels<'_>) {
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        if matches!(child.kind(), "link_text" | "image_description") {
            plain_text(child, raw, output, references);
        }
    }
}
