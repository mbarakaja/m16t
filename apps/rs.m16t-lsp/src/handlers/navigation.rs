//! Handlers for locating and inspecting traceability and terminology symbols.

use crate::backend::Backend;
use crate::protocol;
use m16t_core::{normalize, valid_term_id, NodeType, TermDeclaration};
use tower_lsp::lsp_types::*;

pub(crate) async fn goto_definition(
    backend: &Backend,
    params: GotoDefinitionParams,
) -> Result<Option<GotoDefinitionResponse>, tower_lsp::jsonrpc::Error> {
    let Some(id) = backend
        .target_at(&params.text_document_position_params)
        .await
    else {
        return Ok(None);
    };
    Ok(backend
        .node_location(&id)
        .await
        .map(GotoDefinitionResponse::Scalar))
}

pub(crate) async fn references(
    backend: &Backend,
    params: ReferenceParams,
) -> Result<Option<Vec<Location>>, tower_lsp::jsonrpc::Error> {
    let Some(id) = backend.target_at(&params.text_document_position).await else {
        return Ok(None);
    };
    let index = backend.index.read().await;
    let mut locations = Vec::new();
    if valid_term_id(&id) {
        let Some(term) = index.term(&id) else {
            return Ok(None);
        };
        if params.context.include_declaration {
            if let Some(uri) = backend.source_uri(&term.source.path).await {
                locations.push(Location {
                    uri,
                    range: protocol::lsp_range(&term.id_range),
                });
            }
        }
        for reference in index
            .term_references(&id)
            .into_iter()
            .filter(|reference| reference.resolved)
        {
            if let Some(uri) = backend.source_uri(&reference.source.path).await {
                locations.push(Location {
                    uri,
                    range: protocol::lsp_range(&reference.id_range),
                });
            }
        }
    } else {
        for doc in index.documents.values() {
            for reference in &doc.references {
                let target = format!(
                    "{}/{}",
                    reference.document_id.clone().unwrap_or_else(|| {
                        normalize(doc.metadata.id.as_deref().unwrap_or_default())
                    }),
                    reference.code
                );
                if target == id {
                    if let Some(uri) = backend.source_uri(&reference.source.path).await {
                        locations.push(Location {
                            uri,
                            range: protocol::lsp_range(&reference.source.range),
                        });
                    }
                }
            }
        }
    }
    locations.sort_by(|left, right| {
        left.uri.as_str().cmp(right.uri.as_str()).then_with(|| {
            (left.range.start.line, left.range.start.character)
                .cmp(&(right.range.start.line, right.range.start.character))
        })
    });
    Ok(Some(locations))
}

pub(crate) fn term_markdown(term: &TermDeclaration) -> String {
    const MAX_DEFINITION_CHARACTERS: usize = 2048;
    let excerpt = term
        .definition
        .chars()
        .take(MAX_DEFINITION_CHARACTERS)
        .collect::<String>();
    let suffix = if excerpt.len() < term.definition.len() {
        "\n\n_Definition truncated; navigate to the source for the complete definition._"
    } else {
        ""
    };
    format!(
        "**{}**\n\n`{}`\n\nContext: `{}.{}`\n\nSource: `{}`\n\n{}{}",
        term.preferred_term,
        term.id,
        term.platform,
        term.domain,
        term.source.path,
        excerpt.trim(),
        suffix
    )
}

pub(crate) async fn hover(
    backend: &Backend,
    params: HoverParams,
) -> Result<Option<Hover>, tower_lsp::jsonrpc::Error> {
    let position_params = &params.text_document_position_params;
    let Some(id) = backend.target_at(position_params).await else {
        return Ok(None);
    };
    let index = backend.index.read().await;
    if let Some(term) = index.term(&id) {
        let mut range = None;
        if let Some(path) = protocol::path_for_uri(&position_params.text_document.uri) {
            if let Some(key) = backend.source_key(&path).await {
                if let Some(document) = index.document(&key) {
                    range = document
                        .term_declarations
                        .iter()
                        .filter(|declaration| declaration.id == id)
                        .map(|declaration| &declaration.id_range)
                        .chain(
                            document
                                .term_references
                                .iter()
                                .filter(|reference| reference.id == id)
                                .map(|reference| &reference.id_range),
                        )
                        .find(|range| protocol::contains(range, position_params.position))
                        .map(protocol::lsp_range);
                }
            }
        }
        return Ok(Some(Hover {
            contents: HoverContents::Markup(MarkupContent {
                kind: MarkupKind::Markdown,
                value: term_markdown(&term),
            }),
            range,
        }));
    }
    let (nodes, _) = index.graph();
    let Some(node) = nodes.get(&id) else {
        return Ok(None);
    };
    let contents = HoverContents::Markup(MarkupContent {
        kind: MarkupKind::Markdown,
        value: format!(
            "**{}**\n\n`{}`\n\nSource: `{}`",
            match node.node_type {
                NodeType::Document => "Document",
                NodeType::Requirement => "Requirement",
                NodeType::Rule => "Rule",
                NodeType::Decision => "Decision",
                NodeType::Term => "Term",
                NodeType::SourceFile => "Source file",
            },
            id,
            node.uri
        ),
    });
    Ok(Some(Hover {
        contents,
        range: Some(protocol::lsp_range(&node.range)),
    }))
}

#[allow(deprecated)]
pub(crate) async fn symbol(
    backend: &Backend,
    params: WorkspaceSymbolParams,
) -> Result<Option<Vec<SymbolInformation>>, tower_lsp::jsonrpc::Error> {
    let query = params.query.to_ascii_lowercase();
    let index = backend.index.read().await;
    let mut result = Vec::new();
    for term in index.terms(None, None) {
        if !term.id.contains(&query) && !term.preferred_term.to_ascii_lowercase().contains(&query) {
            continue;
        }
        if let Some(uri) = backend.source_uri(&term.source.path).await {
            result.push(SymbolInformation {
                name: format!("{} ({})", term.preferred_term, term.id),
                kind: SymbolKind::STRING,
                tags: None,
                deprecated: None,
                location: Location {
                    uri,
                    range: protocol::lsp_range(&term.id_range),
                },
                container_name: Some(format!("{}.{}", term.platform, term.domain)),
            });
        }
    }
    let (nodes, _) = index.graph();
    for node in nodes.values() {
        let kind = match node.node_type {
            NodeType::Document => SymbolKind::FILE,
            NodeType::Requirement | NodeType::Rule => SymbolKind::STRING,
            NodeType::Decision => SymbolKind::ENUM_MEMBER,
            NodeType::Term | NodeType::SourceFile => continue,
        };
        if !node.id.to_ascii_lowercase().contains(&query) {
            continue;
        }
        if let Some(uri) = backend.source_uri(&node.uri).await {
            result.push(SymbolInformation {
                name: node.id.clone(),
                kind,
                tags: None,
                deprecated: None,
                location: Location {
                    uri,
                    range: protocol::lsp_range(&node.range),
                },
                container_name: None,
            });
        }
    }
    result.sort_by(|left, right| {
        left.name
            .cmp(&right.name)
            .then_with(|| left.location.uri.as_str().cmp(right.location.uri.as_str()))
    });
    Ok(Some(result))
}
