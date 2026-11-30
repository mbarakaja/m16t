//! Traceability graph materialization, traversal, and symbol lookup.

use std::collections::{HashMap, HashSet, VecDeque};

use crate::model::{GraphEdge, GraphNode, GraphQueryResult, NodeType, Position, SourceRange};
use crate::terminology::term_source_id;
use crate::validation::{normalize, valid_term_id};
use crate::workspace::WorkspaceIndex;

impl WorkspaceIndex {
    /// Materializes the current traceability graph as nodes and directed edges.
    pub fn graph(&self) -> (HashMap<String, GraphNode>, Vec<GraphEdge>) {
        let mut nodes = HashMap::new();
        let mut edges = Vec::new();
        for doc in self.active_documents() {
            let Some(id) = doc.metadata.id.as_ref().map(|x| normalize(x)) else {
                continue;
            };
            let doc_range = SourceRange::on_line(0, 0, id.len());
            nodes.insert(
                id.clone(),
                GraphNode {
                    id: id.clone(),
                    node_type: NodeType::Document,
                    uri: doc.path.clone(),
                    range: doc_range,
                },
            );
            for decl in &doc.declarations {
                let node_id = decl.qualified_id.clone();
                nodes.insert(
                    node_id.clone(),
                    GraphNode {
                        id: node_id.clone(),
                        node_type: if decl.requirement && doc.metadata.is_guideline() {
                            NodeType::Rule
                        } else if decl.requirement {
                            NodeType::Requirement
                        } else {
                            NodeType::Decision
                        },
                        uri: doc.path.clone(),
                        range: decl.source.range.clone(),
                    },
                );
                edges.push(GraphEdge {
                    source: id.clone(),
                    target: node_id,
                    edge_type: "contains".into(),
                    uri: Some(decl.source.path.clone()),
                    range: Some(decl.source.range.clone()),
                });
            }
            for target in &doc.metadata.depends_on {
                edges.push(GraphEdge {
                    source: id.clone(),
                    target: normalize(target),
                    edge_type: "depends_on".into(),
                    uri: Some(doc.path.clone()),
                    range: None,
                });
            }
            for target in &doc.metadata.related_to {
                let target = normalize(target);
                edges.push(GraphEdge {
                    source: id.clone(),
                    target: target.clone(),
                    edge_type: "related_to".into(),
                    uri: Some(doc.path.clone()),
                    range: None,
                });
                edges.push(GraphEdge {
                    source: target,
                    target: id.clone(),
                    edge_type: "related_to".into(),
                    uri: Some(doc.path.clone()),
                    range: None,
                });
            }
            for target in &doc.metadata.supersedes {
                edges.push(GraphEdge {
                    source: id.clone(),
                    target: normalize(target),
                    edge_type: "supersedes".into(),
                    uri: Some(doc.path.clone()),
                    range: None,
                });
            }
            for reference in &doc.references {
                let Some(target) = reference.target_id.clone() else {
                    continue;
                };
                edges.push(GraphEdge {
                    source: id.clone(),
                    target,
                    edge_type: "references".into(),
                    uri: Some(reference.source.path.clone()),
                    range: Some(reference.source.range.clone()),
                });
            }
        }
        let term_documents = self.term_documents();
        for document in &term_documents {
            if document.is_traceability_document()
                || (document.term_declarations.is_empty() && document.term_references.is_empty())
            {
                continue;
            }
            let id = term_source_id(document);
            nodes.insert(
                id.clone(),
                GraphNode {
                    id,
                    node_type: NodeType::SourceFile,
                    uri: document.path.clone(),
                    range: SourceRange::on_line(0, 0, 0),
                },
            );
        }
        let term_catalog = self.term_catalog();
        for declaration in &term_catalog {
            nodes.insert(
                declaration.id.clone(),
                GraphNode {
                    id: declaration.id.clone(),
                    node_type: NodeType::Term,
                    uri: declaration.source.path.clone(),
                    range: declaration.source.range.clone(),
                },
            );
            let document = &self.documents[&declaration.source.path];
            edges.push(GraphEdge {
                source: term_source_id(document),
                target: declaration.id.clone(),
                edge_type: "contains".into(),
                uri: Some(declaration.source.path.clone()),
                range: Some(declaration.source.range.clone()),
            });
        }
        let targets = term_catalog
            .iter()
            .map(|term| term.id.as_str())
            .collect::<HashSet<_>>();
        for document in term_documents {
            for reference in &document.term_references {
                if targets.contains(reference.id.as_str()) {
                    edges.push(GraphEdge {
                        source: term_source_id(document),
                        target: reference.id.clone(),
                        edge_type: "references".into(),
                        uri: Some(reference.source.path.clone()),
                        range: Some(reference.source.range.clone()),
                    });
                }
            }
        }
        edges.sort_by(edge_order);
        (nodes, edges)
    }
    /// Traverses the graph from a fully-qualified target within the requested bounds.
    pub fn graph_query(
        &self,
        target: &str,
        depth: i32,
        limit: usize,
        direction: &str,
    ) -> Result<GraphQueryResult, String> {
        let target = if valid_term_id(target) || target.starts_with("source:") {
            target.to_string()
        } else {
            normalize(target)
        };
        let (all_nodes, all_edges) = self.graph();
        if !(target.contains('/') || valid_term_id(&target) || target.starts_with("source:"))
            || !all_nodes.contains_key(&target)
        {
            return Err("Target must be a fully-qualified existing graph ID".into());
        }
        if depth < -1 || limit == 0 {
            return Err(
                "depth must be -1 or non-negative and limit must be greater than zero".into(),
            );
        }
        if !matches!(direction, "upstream" | "downstream" | "both") {
            return Err("direction must be upstream, downstream, or both".into());
        }
        let mut seen = HashSet::new();
        let mut queue = VecDeque::from([(target.to_string(), 0i32)]);
        while let Some((id, current_depth)) = queue.pop_front() {
            if !seen.insert(id.clone()) {
                continue;
            }
            if seen.len() > limit {
                return Err("graph query node limit exhausted".into());
            }
            if depth != -1 && current_depth >= depth {
                continue;
            }
            for edge in &all_edges {
                let next = if (direction == "downstream" || direction == "both")
                    && edge.source == id
                {
                    Some(edge.target.clone())
                } else if (direction == "upstream" || direction == "both") && edge.target == id {
                    Some(edge.source.clone())
                } else {
                    None
                };
                if let Some(next) = next {
                    if all_nodes.contains_key(&next) {
                        queue.push_back((next, current_depth + 1));
                    }
                }
            }
        }
        let mut nodes = seen
            .iter()
            .filter_map(|id| all_nodes.get(id).cloned())
            .collect::<Vec<_>>();
        nodes.sort_by(|left, right| left.id.cmp(&right.id));
        let edges = all_edges
            .into_iter()
            .filter(|e| seen.contains(&e.source) && seen.contains(&e.target))
            .collect();
        Ok(GraphQueryResult { nodes, edges })
    }
    /// Resolves the graph identity under an editor position.
    pub fn symbol_at(&self, path: &str, position: Position) -> Option<String> {
        let doc = self.documents.get(path)?;
        let term_id = doc
            .term_declarations
            .iter()
            .find(|declaration| contains_position(&declaration.source.range, position))
            .map(|declaration| &declaration.id)
            .or_else(|| {
                doc.term_references
                    .iter()
                    .find(|reference| contains_position(&reference.source.range, position))
                    .map(|reference| &reference.id)
            });
        if let Some(id) = term_id {
            return self
                .term_catalog()
                .iter()
                .any(|declaration| declaration.id == *id)
                .then(|| id.clone());
        }
        if !doc.is_traceability_document() {
            return None;
        }
        let line = doc.text.lines().nth(position.line as usize)?;
        let col = position.character as usize;
        let mut candidates = Vec::new();
        for declaration in &doc.declarations {
            if declaration.source.range.start.line == position.line
                && col >= declaration.source.range.start.character as usize
                && col <= declaration.source.range.end.character as usize
            {
                candidates.push(declaration.qualified_id.clone());
            }
        }
        for reference in &doc.references {
            if reference.source.range.start.line == position.line
                && col >= reference.source.range.start.character as usize
                && col <= reference.source.range.end.character as usize
            {
                if let Some(target_id) = &reference.target_id {
                    candidates.push(target_id.clone());
                }
            }
        }
        if let Some(document_id) = &doc.metadata.id {
            let normalized = normalize(document_id);
            if line.to_ascii_uppercase().contains(&normalized)
                && line
                    .to_ascii_uppercase()
                    .find(&normalized)
                    .is_some_and(|start| col >= start && col <= start + document_id.len())
            {
                candidates.push(normalized.clone());
            }
            for relation in doc
                .metadata
                .depends_on
                .iter()
                .chain(doc.metadata.related_to.iter())
                .chain(doc.metadata.supersedes.iter())
            {
                let relation_upper = relation.to_ascii_uppercase();
                if line.to_ascii_uppercase().contains(&relation_upper)
                    && line
                        .to_ascii_uppercase()
                        .find(&relation_upper)
                        .is_some_and(|start| col >= start && col <= start + relation.len())
                {
                    candidates.push(normalize(relation));
                }
            }
        }
        if candidates.is_empty() {
            None
        } else {
            candidates.into_iter().next()
        }
    }
}

fn contains_position(range: &SourceRange, position: Position) -> bool {
    let position = (position.line, position.character);
    position >= (range.start.line, range.start.character)
        && position < (range.end.line, range.end.character)
}

fn edge_order(left: &GraphEdge, right: &GraphEdge) -> std::cmp::Ordering {
    left.source
        .cmp(&right.source)
        .then(left.target.cmp(&right.target))
        .then(left.edge_type.cmp(&right.edge_type))
        .then(left.uri.cmp(&right.uri))
        .then_with(|| {
            let position = |edge: &GraphEdge| {
                edge.range.as_ref().map(|range| {
                    (
                        range.start.line,
                        range.start.character,
                        range.end.line,
                        range.end.character,
                    )
                })
            };
            position(left).cmp(&position(right))
        })
}
