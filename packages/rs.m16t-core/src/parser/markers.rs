//! Traceability marker discovery inside visible Markdown text.

use crate::model::MarkerKind;

const MARKERS: [(&str, MarkerKind); 6] = [
    (":rc:", MarkerKind::RequirementDeclaration),
    (":dc:", MarkerKind::DecisionDeclaration),
    (":rr:", MarkerKind::RequirementReference),
    (":dr:", MarkerKind::DecisionReference),
    (":td:", MarkerKind::TermDeclaration),
    (":tr:", MarkerKind::TermReference),
];

pub(super) fn marker_occurrences(text: &str) -> Vec<(&str, MarkerKind, usize, usize)> {
    let mut out = Vec::new();
    let mut cursor = 0;
    while cursor < text.len() {
        let found = MARKERS
            .iter()
            .filter_map(|(marker, kind)| {
                text[cursor..]
                    .find(marker)
                    .map(|at| (cursor + at, *marker, *kind))
            })
            .min_by_key(|x| x.0);
        let Some((at, marker, kind)) = found else {
            break;
        };
        let preceding = text[..at].chars().last();
        if preceding
            .map(|c| c.is_ascii_alphanumeric() || c == '_')
            .unwrap_or(false)
        {
            cursor = at + marker.len();
            continue;
        }
        out.push((marker, kind, at, at + marker.len()));
        cursor = at + marker.len();
    }
    out
}
pub(super) fn take_token(text: &str) -> &str {
    text.split_whitespace().next().unwrap_or("")
}
pub(super) fn trim_trailing_punctuation(mut text: &str) -> &str {
    while let Some(last) = text.chars().last() {
        if !".,:;!?)]}\"'`".contains(last) {
            break;
        }
        text = &text[..text.len() - last.len_utf8()];
    }
    text
}
pub(super) fn snippet(text: &str) -> String {
    text.trim().chars().take(160).collect()
}

/// Replace excluded inline regions with spaces while preserving byte offsets.
pub(super) fn mask_excluded_inline(text: &str) -> String {
    let mut bytes = text.as_bytes().to_vec();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'`' {
            let start = i;
            let mut delimiter_len = 0;
            while i + delimiter_len < bytes.len() && bytes[i + delimiter_len] == b'`' {
                delimiter_len += 1;
            }
            let mut cursor = i + delimiter_len;
            let mut end = bytes.len();
            while cursor < bytes.len() {
                if bytes[cursor] != b'`' {
                    cursor += 1;
                    continue;
                }
                let mut run_len = 0;
                while cursor + run_len < bytes.len() && bytes[cursor + run_len] == b'`' {
                    run_len += 1;
                }
                if run_len >= delimiter_len {
                    end = cursor + delimiter_len;
                    break;
                }
                cursor += run_len;
            }
            for byte in &mut bytes[start..end] {
                if *byte != b'\n' {
                    *byte = b' ';
                }
            }
            i = end;
        } else if bytes[i] == b'<' {
            if let Some(end) = text[i..].find('>') {
                let end = i + end + 1;
                for byte in &mut bytes[i..end] {
                    *byte = b' ';
                }
                i = end;
            } else {
                i += 1;
            }
        } else if bytes[i] == b'[' {
            if let Some(close_offset) = text[i..].find(']') {
                let close = i + close_offset + 1;
                if let Some(open_offset) = text[close..].find('(') {
                    let open = close + open_offset;
                    if text[close..].trim_start().starts_with('(') {
                        let end = text[open..]
                            .find(')')
                            .map(|offset| open + offset + 1)
                            .unwrap_or(bytes.len());
                        for byte in &mut bytes[i..end] {
                            *byte = b' ';
                        }
                        i = end;
                    } else {
                        i += 1;
                    }
                } else {
                    i += 1;
                }
            } else {
                i += 1;
            }
        } else {
            i += 1;
        }
    }
    String::from_utf8(bytes).unwrap_or_else(|_| text.to_string())
}
