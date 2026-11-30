//! Reference-only projection of Python-Markdown admonition and details bodies.
//!
//! Remove container indentation, not Markdown code indentation. Declarations and
//! requirement-table structure continue to use the unmodified source scanner.

use std::sync::OnceLock;

use regex::Regex;

use super::markdown::{self, Element};

pub(super) fn reference_elements(lines: &[&str], frontmatter_end: usize) -> Vec<Element> {
    let mut containers = Vec::new();
    let mut fence: Option<(u8, usize)> = None;
    let mut html_block = false;
    let mut projected = Vec::with_capacity(lines.len());
    let mut offsets = Vec::with_capacity(lines.len());

    for (line_no, raw) in lines.iter().enumerate() {
        if line_no < frontmatter_end {
            projected.push(*raw);
            offsets.push(0);
            continue;
        }
        let trimmed = raw.trim_start();
        let indent = raw.len() - trimmed.len();
        if !trimmed.is_empty() {
            while containers.last().is_some_and(|depth| indent < *depth) {
                containers.pop();
            }
        }
        let offset = containers.last().copied().unwrap_or(0).min(indent);
        let content = &raw[offset..];
        projected.push(content);
        offsets.push(offset);

        if let Some((marker, length)) = fence {
            let run = trimmed.bytes().take_while(|byte| *byte == marker).count();
            if run >= length && trimmed[run..].trim().is_empty() {
                fence = None;
            }
            continue;
        }
        if html_block {
            if trimmed.contains("</") || trimmed.contains("-->") {
                html_block = false;
            }
            continue;
        }
        // Extra indentation is a code example, not another container.
        if indent - offset >= 4 {
            continue;
        }
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            let marker = trimmed.as_bytes()[0];
            fence = Some((marker, trimmed.bytes().take_while(|b| *b == marker).count()));
            continue;
        }
        if trimmed.starts_with("<!--") || markdown::is_html_block_start(trimmed) {
            html_block = !trimmed.contains("-->") && !trimmed.contains("</");
            continue;
        }
        if indent == offset && is_admonition(trimmed) {
            containers.push(indent + 4);
        }
    }

    markdown::reference_elements(&projected, frontmatter_end)
        .into_iter()
        .filter_map(|mut element| {
            let offset = offsets[element.line];
            if offset == 0 {
                return None;
            }
            element.start_column += offset;
            Some(element)
        })
        .collect()
}

fn is_admonition(text: &str) -> bool {
    // Match complete opening lines, including title-only details. A malformed
    // opening must not turn a following indented code example into live prose.
    static OPENING: OnceLock<Regex> = OnceLock::new();
    OPENING
        .get_or_init(|| {
            Regex::new(
                r#"^(?:!!! ?[\w-]+(?: +[\w-]+)*(?: +".*?")?|\?\?\?\+? ?(?:(?:[\w-]+(?: +[\w-]+)*)? +".*?"|[\w-]+(?: +[\w-]+)*)) *$"#,
            )
            .expect("valid admonition opening pattern")
        })
        .is_match(text)
}
