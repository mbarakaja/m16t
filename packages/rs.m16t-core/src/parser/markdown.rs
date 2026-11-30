//! Markdown block scanning and excluded-region handling.

use crate::model::ElementKind;

#[derive(Clone)]
pub(super) struct Element {
    pub(super) line: usize,
    pub(super) start_column: usize,
    pub(super) text: String,
    pub(super) kind: ElementKind,
}

pub(super) fn markdown_elements(lines: &[&str], frontmatter_end: usize) -> Vec<Element> {
    scan_elements(lines, frontmatter_end, true)
}

pub(super) fn reference_elements(lines: &[&str], frontmatter_end: usize) -> Vec<Element> {
    // Keep each line's coordinates when projecting container content.
    scan_elements(lines, frontmatter_end, false)
}

fn scan_elements(lines: &[&str], frontmatter_end: usize, join_paragraphs: bool) -> Vec<Element> {
    let mut result = Vec::new();
    let mut fenced = false;
    let mut html_block = false;
    let mut paragraph: Option<Element> = None;
    let flush = |paragraph: &mut Option<Element>, result: &mut Vec<Element>| {
        if let Some(item) = paragraph.take() {
            result.push(item);
        }
    };
    for (line_no, raw) in lines.iter().enumerate().skip(frontmatter_end) {
        let trimmed = raw.trim_start();
        let indent = raw.len() - trimmed.len();
        let fence = trimmed.starts_with("```") || trimmed.starts_with("~~~");
        if fence {
            flush(&mut paragraph, &mut result);
            fenced = !fenced;
            continue;
        }
        if fenced {
            continue;
        }
        if html_block {
            if trimmed.contains("</") || trimmed.contains("-->") {
                html_block = false;
            }
            continue;
        }
        if trimmed.starts_with("<!--") || is_html_block_start(trimmed) {
            flush(&mut paragraph, &mut result);
            if !trimmed.contains("-->") && !trimmed.contains("</") {
                html_block = true;
            }
            continue;
        }
        if indent >= 4 || trimmed.starts_with('>') {
            flush(&mut paragraph, &mut result);
            continue;
        }
        if trimmed.is_empty() {
            flush(&mut paragraph, &mut result);
            continue;
        }
        if lines
            .get(line_no + 1)
            .map(|next| next.trim_start().starts_with(": "))
            .unwrap_or(false)
        {
            flush(&mut paragraph, &mut result);
            continue;
        }
        if is_heading(trimmed) {
            flush(&mut paragraph, &mut result);
            result.extend(table_or_single(line_no, indent, raw, ElementKind::Heading));
            continue;
        }
        if is_list_item(trimmed) {
            flush(&mut paragraph, &mut result);
            result.extend(table_or_single(line_no, indent, raw, ElementKind::ListItem));
            continue;
        }
        if raw.contains('|') && looks_like_table_row(raw) {
            flush(&mut paragraph, &mut result);
            result.extend(table_cells(line_no, raw));
            continue;
        }
        if !join_paragraphs {
            flush(&mut paragraph, &mut result);
        }
        match &mut paragraph {
            Some(item) => {
                item.text.push(' ');
                item.text.push_str(trimmed);
            }
            None => {
                paragraph = Some(Element {
                    line: line_no,
                    start_column: indent,
                    text: trimmed.to_string(),
                    kind: ElementKind::Paragraph,
                })
            }
        }
    }
    flush(&mut paragraph, &mut result);
    result
}

fn table_or_single(line: usize, indent: usize, raw: &str, kind: ElementKind) -> Vec<Element> {
    vec![Element {
        line,
        start_column: indent,
        text: raw.trim().to_string(),
        kind,
    }]
}
fn table_cells(line: usize, raw: &str) -> Vec<Element> {
    raw.split('|')
        .enumerate()
        .filter_map(|(i, cell)| {
            let text = cell.trim();
            if text.is_empty() || text.chars().all(|c| c == '-' || c == ':' || c == ' ') {
                return None;
            }
            Some(Element {
                line,
                start_column: raw.find(cell).unwrap_or(i) + cell.len() - cell.trim_start().len(),
                text: text.to_string(),
                kind: ElementKind::TableCell,
            })
        })
        .collect()
}
fn is_heading(s: &str) -> bool {
    s.starts_with('#')
        && s.chars().take_while(|c| *c == '#').count() <= 6
        && s.chars()
            .nth(1)
            .map(|c| c == ' ' || c == '#')
            .unwrap_or(false)
}
fn is_list_item(s: &str) -> bool {
    s.starts_with("- ")
        || s.starts_with("* ")
        || s.starts_with("+ ")
        || s.chars().take(3).all(|c| c.is_ascii_digit() || c == '.') && s.contains(' ')
}
fn looks_like_table_row(s: &str) -> bool {
    s.matches('|').count() >= 1
}
pub(super) fn is_html_block_start(s: &str) -> bool {
    [
        "<div", "<table", "<section", "<article", "<details", "<script", "<style", "<ul", "<ol",
    ]
    .iter()
    .any(|p| s.starts_with(p))
}
