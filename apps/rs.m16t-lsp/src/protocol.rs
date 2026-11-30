//! Conversions between core traceability values and LSP protocol values.

use std::path::{Component, Path, PathBuf};

use m16t_core::SourceRange;
use tower_lsp::lsp_types::{Position, Range};
use url::Url;

pub(crate) fn path_for_uri(uri: &Url) -> Option<PathBuf> {
    uri.to_file_path().ok()
}

pub(crate) fn workspace_path(root: &Path, path: &Path) -> Option<String> {
    let relative = path.strip_prefix(root).ok()?;
    if relative.as_os_str().is_empty()
        || relative
            .components()
            .any(|part| !matches!(part, Component::Normal(_)))
    {
        return None;
    }
    Some(relative.to_string_lossy().replace('\\', "/"))
}

pub(crate) fn uri_for_source(root: Option<&Path>, path: &str) -> Option<Url> {
    let path = Path::new(path);
    if path.is_absolute() {
        Url::from_file_path(path).ok()
    } else {
        Url::from_file_path(root?.join(path)).ok()
    }
}

pub(crate) fn lsp_range(range: &SourceRange) -> Range {
    Range {
        start: Position {
            line: range.start.line,
            character: range.start.character,
        },
        end: Position {
            line: range.end.line,
            character: range.end.character,
        },
    }
}

pub(crate) fn contains(range: &SourceRange, position: Position) -> bool {
    let position = (position.line, position.character);
    (range.start.line, range.start.character) <= position
        && position < (range.end.line, range.end.character)
}

pub(crate) fn apply_change(text: &mut String, range: Range, replacement: &str) {
    let Some(start) = offset_at(text, range.start) else {
        return;
    };
    let Some(end) = offset_at(text, range.end) else {
        return;
    };
    if start <= end {
        text.replace_range(start..end, replacement);
    }
}

// Positions use the advertised UTF-8 bytes, not scalar indices. Reject invalid
// byte boundaries rather than panicking inside replace_range.
pub(crate) fn offset_at(text: &str, position: Position) -> Option<usize> {
    let mut offset = 0;
    let mut line = 0;
    for value in text.split_inclusive('\n') {
        if line == position.line {
            let content = value.strip_suffix('\n').unwrap_or(value);
            let content = content.strip_suffix('\r').unwrap_or(content);
            let column = position.character as usize;
            return (column <= content.len() && content.is_char_boundary(column))
                .then_some(offset + column);
        }
        offset += value.len();
        line += 1;
    }
    (position.line == line && position.character == 0 && (text.is_empty() || text.ends_with('\n')))
        .then_some(text.len())
}
