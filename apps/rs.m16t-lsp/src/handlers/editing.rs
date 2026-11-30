//! Handlers for completion, rename, and code actions.

use std::collections::HashMap;

use crate::backend::Backend;
use crate::handlers::navigation::term_markdown;
use crate::protocol;
use m16t_core::{parse_document, valid_term_id, Document};
use tower_lsp::lsp_types::*;
use url::Url;

// Probe the core parser with a complete ID. The LSP only recognizes a completion
// prefix; protected-content and marker placement decisions remain in the core.
fn term_completion_context(document: &Document, position: Position) -> Option<(&str, Range)> {
    const PROBE_ID: &str = "m16t.completion.placeholder";
    let offset = protocol::offset_at(&document.text, position)?;
    let line_start = document.text[..offset]
        .rfind('\n')
        .map_or(0, |index| index + 1);
    let marker = document.text[line_start..offset].rfind(":tr:")?;
    let start = line_start + marker + 4;
    let prefix = &document.text[start..offset];
    if !prefix.bytes().all(|byte| {
        byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'.' | b'-')
    }) {
        return None;
    }
    let start_position = Position::new(position.line, (start - line_start) as u32);
    // A parsed ID's end excludes sentence punctuation. Preserve that boundary
    // when completing inside an existing token; incomplete namespaces use a probe.
    let parsed_end = document
        .term_references
        .iter()
        .find(|reference| {
            reference.id_range.start.line == start_position.line
                && reference.id_range.start.character == start_position.character
                && reference.id_range.end.line == position.line
                && reference.id_range.end.character >= position.character
        })
        .map(|reference| line_start + reference.id_range.end.character as usize);
    let end = parsed_end.unwrap_or_else(|| {
        offset
            + document.text[offset..]
                .bytes()
                .take_while(|byte| {
                    byte.is_ascii_alphanumeric() || matches!(*byte, b'.' | b'-' | b'_' | b'/')
                })
                .count()
    });
    let mut probe = document.text.clone();
    probe.replace_range(start..end, PROBE_ID);
    let parsed = parse_document(&document.path, &probe).document;
    if !parsed.term_references.iter().any(|reference| {
        reference.id == PROBE_ID
            && reference.id_range.start.line == start_position.line
            && reference.id_range.start.character == start_position.character
    }) {
        return None;
    }
    Some((
        prefix,
        Range::new(
            start_position,
            Position::new(position.line, (end - line_start) as u32),
        ),
    ))
}

pub(crate) async fn completion(
    backend: &Backend,
    params: CompletionParams,
) -> Result<Option<CompletionResponse>, tower_lsp::jsonrpc::Error> {
    let Some(path) = protocol::path_for_uri(&params.text_document_position.text_document.uri)
    else {
        return Ok(None);
    };
    let Some(key) = backend.source_key(&path).await else {
        return Ok(None);
    };
    let index = backend.index.read().await;
    let Some(doc) = index.document(&key) else {
        return Ok(None);
    };
    if let Some((prefix, range)) =
        term_completion_context(doc, params.text_document_position.position)
    {
        let items = index
            .terms(None, None)
            .into_iter()
            .filter(|term| term.id.starts_with(prefix))
            .map(|term| CompletionItem {
                label: term.id.clone(),
                kind: Some(CompletionItemKind::REFERENCE),
                detail: Some(format!(
                    "{} — {}.{}",
                    term.preferred_term, term.platform, term.domain
                )),
                documentation: Some(Documentation::MarkupContent(MarkupContent {
                    kind: MarkupKind::Markdown,
                    value: term_markdown(&term),
                })),
                text_edit: Some(CompletionTextEdit::Edit(TextEdit {
                    range,
                    new_text: term.id,
                })),
                ..Default::default()
            })
            .collect();
        return Ok(Some(CompletionResponse::Array(items)));
    }
    if !doc.is_traceability_document() {
        return Ok(None);
    }
    let mut items = Vec::new();
    for declaration in &doc.declarations {
        items.push(CompletionItem {
            label: declaration.display_code.clone(),
            kind: Some(CompletionItemKind::REFERENCE),
            detail: Some(if declaration.requirement && doc.metadata.is_guideline() {
                "Rule".into()
            } else if declaration.requirement {
                "Requirement".into()
            } else {
                "Decision".into()
            }),
            ..Default::default()
        });
    }
    for document in index
        .documents
        .values()
        .filter(|document| document.is_traceability_document())
    {
        if let Some(id) = &document.metadata.id {
            items.push(CompletionItem {
                label: m16t_core::normalize(id),
                kind: Some(CompletionItemKind::CLASS),
                detail: Some(document.metadata.title.clone().unwrap_or_default()),
                ..Default::default()
            });
        }
    }
    items.extend(
        [
            "prd",
            "brd",
            "trd",
            "guide-eng",
            "guide-design",
            "draft",
            "in-review",
            "approved",
            "superseded",
            "interview",
            "drafting",
            "review",
            "ready",
            "published",
        ]
        .into_iter()
        .map(|label| CompletionItem {
            label: label.into(),
            kind: Some(CompletionItemKind::VALUE),
            ..Default::default()
        }),
    );
    Ok(Some(CompletionResponse::Array(items)))
}

fn rename_error(message: &'static str) -> tower_lsp::jsonrpc::Error {
    tower_lsp::jsonrpc::Error {
        code: tower_lsp::jsonrpc::ErrorCode::InvalidParams,
        message: message.into(),
        data: None,
    }
}

pub(crate) async fn rename(
    backend: &Backend,
    params: RenameParams,
) -> Result<Option<WorkspaceEdit>, tower_lsp::jsonrpc::Error> {
    let Some(old_id) = backend.target_at(&params.text_document_position).await else {
        return Ok(None);
    };
    let index = backend.index.read().await;
    let mut changes: HashMap<Url, Vec<TextEdit>> = HashMap::new();
    if valid_term_id(&old_id) {
        if !valid_term_id(&params.new_name) {
            return Err(rename_error(
                "The new term ID must have three valid lowercase namespace segments",
            ));
        }
        if index.term(&old_id).is_none() {
            return Err(rename_error(
                "The term does not have a unique active declaration",
            ));
        }
        if params.new_name != old_id
            && index.documents.values().any(|document| {
                document
                    .term_declarations
                    .iter()
                    .any(|term| term.id == params.new_name)
            })
        {
            return Err(rename_error(
                "Rename would collide with an existing term ID",
            ));
        }
        if params.new_name != old_id {
            for document in index.documents.values() {
                let ranges = document
                    .term_declarations
                    .iter()
                    .filter(|term| term.id == old_id)
                    .map(|term| &term.id_range)
                    .chain(
                        document
                            .term_references
                            .iter()
                            .filter(|reference| reference.id == old_id)
                            .map(|reference| &reference.id_range),
                    );
                for range in ranges {
                    if let Some(uri) = backend.source_uri(&document.path).await {
                        changes.entry(uri).or_default().push(TextEdit {
                            range: protocol::lsp_range(range),
                            new_text: params.new_name.clone(),
                        });
                    }
                }
            }
        }
    } else {
        let Some((old_doc, old_code)) = old_id.split_once('/') else {
            return Ok(None);
        };
        let is_rule = m16t_core::valid_rule_code(old_code);
        if (is_rule && !m16t_core::valid_rule_code(&params.new_name))
            || (!is_rule
                && (!m16t_core::valid_code(
                    old_code.starts_with("REQ") || old_code.contains('-'),
                    &params.new_name,
                ) || m16t_core::valid_rule_code(&params.new_name)))
        {
            return Err(rename_error(
                "The new code does not match the required code format",
            ));
        }
        let new_id = format!("{}/{}", old_doc, m16t_core::normalize(&params.new_name));
        if index.graph().0.contains_key(&new_id) {
            return Err(rename_error(
                "Rename would collide with an existing graph ID",
            ));
        }
        for doc in index.documents.values() {
            for declaration in &doc.declarations {
                if declaration.qualified_id == old_id {
                    if let Some(uri) = backend.source_uri(&doc.path).await {
                        changes.entry(uri).or_default().push(TextEdit {
                            range: protocol::lsp_range(&declaration.source.range),
                            new_text: format!(
                                ":{}:{}",
                                if declaration.requirement { "rc" } else { "dc" },
                                params.new_name
                            ),
                        });
                    }
                }
            }
            for reference in &doc.references {
                let target = format!(
                    "{}/{}",
                    reference.document_id.clone().unwrap_or_else(|| {
                        m16t_core::normalize(doc.metadata.id.as_deref().unwrap_or_default())
                    }),
                    reference.code
                );
                if target == old_id {
                    if let Some(uri) = backend.source_uri(&doc.path).await {
                        changes.entry(uri).or_default().push(TextEdit {
                            range: protocol::lsp_range(&reference.source.range),
                            new_text: format!(
                                ":{}:{}{}",
                                if reference.requirement { "rr" } else { "dr" },
                                reference
                                    .document_id
                                    .as_ref()
                                    .map(|doc| format!("{doc}/"))
                                    .unwrap_or_default(),
                                params.new_name
                            ),
                        });
                    }
                }
            }
        }
    }
    Ok(Some(WorkspaceEdit {
        changes: Some(changes),
        document_changes: None,
        change_annotations: None,
    }))
}

pub(crate) async fn code_action(
    _: &Backend,
    _: CodeActionParams,
) -> Result<Option<CodeActionResponse>, tower_lsp::jsonrpc::Error> {
    Ok(Some(Vec::new()))
}
