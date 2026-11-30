//! Cross-document diagnostics for the workspace index.

use std::collections::{HashMap, HashSet};

use crate::model::{Diagnostic, DiagnosticSeverity, Document, SourceRange};
use crate::validation::{frontmatter_error, normalize};
use crate::workspace::WorkspaceIndex;

impl WorkspaceIndex {
    /// Resolves and returns all diagnostics affecting one document.
    pub fn diagnostics(&self, path: &str) -> Vec<Diagnostic> {
        self.all_diagnostics().remove(path).unwrap_or_default()
    }
    /// Recomputes diagnostics for every indexed document, including cross-file errors.
    pub fn all_diagnostics(&self) -> HashMap<String, Vec<Diagnostic>> {
        let mut out: HashMap<String, Vec<Diagnostic>> = self
            .documents
            .values()
            .map(|document| {
                (
                    document.path.clone(),
                    document
                        .diagnostics
                        .iter()
                        .filter(|diagnostic| diagnostic.code != "duplicate-term-id")
                        .cloned()
                        .collect(),
                )
            })
            .collect();
        let mut ids: HashMap<String, Vec<&Document>> = HashMap::new();
        for doc in self
            .documents
            .values()
            .filter(|doc| doc.is_traceability_document())
        {
            if let Some(id) = &doc.metadata.id {
                ids.entry(normalize(id)).or_default().push(doc);
            }
        }
        for docs in ids.values() {
            if docs.len() > 1 {
                for doc in docs {
                    out.entry(doc.path.clone()).or_default().push(Diagnostic {
                        code: "duplicate-document-id".into(),
                        severity: DiagnosticSeverity::Warning,
                        message: format!(
                            "Document ID `{}` is declared by multiple files",
                            doc.metadata.id.as_deref().unwrap_or_default()
                        ),
                        range: SourceRange::on_line(
                            0,
                            0,
                            doc.metadata.id.as_ref().map(|x| x.len()).unwrap_or(1),
                        ),
                    });
                }
            }
        }
        for doc in self.active_documents() {
            for (field, targets) in [
                ("depends_on", &doc.metadata.depends_on),
                ("related_to", &doc.metadata.related_to),
                ("supersedes", &doc.metadata.supersedes),
            ] {
                for target in targets {
                    match ids.get(&normalize(target)).map(Vec::len) {
                        None => out
                            .entry(doc.path.clone())
                            .or_default()
                            .push(frontmatter_error(
                                0,
                                &format!("Unknown document ID `{target}` in `{field}`"),
                            )),
                        Some(count) if count > 1 => {
                            out.entry(doc.path.clone())
                                .or_default()
                                .push(frontmatter_error(
                                    0,
                                    &format!("Ambiguous document ID `{target}` in `{field}`"),
                                ))
                        }
                        _ => {}
                    }
                }
            }
            let declarations: HashSet<String> = doc
                .declarations
                .iter()
                .map(|d| d.qualified_id.clone())
                .collect();
            for reference in &doc.references {
                let Some(target) = reference.target_id.as_deref() else {
                    continue;
                };
                let count = self.declaration_count(target);
                if !declarations.contains(target) && count == 0 {
                    out.entry(doc.path.clone()).or_default().push(Diagnostic {
                        code: "unknown-reference".into(),
                        severity: DiagnosticSeverity::Error,
                        message: format!("Unknown reference `{}`", reference.raw),
                        range: reference.source.range.clone(),
                    });
                } else if !declarations.contains(target) && count > 1 {
                    out.entry(doc.path.clone()).or_default().push(Diagnostic {
                        code: "ambiguous-reference".into(),
                        severity: DiagnosticSeverity::Error,
                        message: format!("Ambiguous reference `{}`", reference.raw),
                        range: reference.source.range.clone(),
                    });
                }
            }
        }
        let mut dependency_edges: HashMap<String, Vec<String>> = HashMap::new();
        for doc in self.active_documents() {
            let Some(source) = doc.metadata.id.as_ref().map(|id| normalize(id)) else {
                continue;
            };
            for target in doc
                .metadata
                .depends_on
                .iter()
                .chain(doc.metadata.supersedes.iter())
            {
                dependency_edges
                    .entry(source.clone())
                    .or_default()
                    .push(normalize(target));
            }
        }
        for source in dependency_edges.keys() {
            if reaches_cycle(source, source, &dependency_edges, &mut HashSet::new()) {
                if let Some(doc) = self.active_documents().into_iter().find(|doc| {
                    doc.metadata.id.as_ref().map(|id| normalize(id)) == Some(source.clone())
                }) {
                    out.entry(doc.path.clone()).or_default().push(Diagnostic {
                        code: "cyclic-dependency".into(),
                        severity: DiagnosticSeverity::Warning,
                        message: "Document dependency relationships contain a cycle".into(),
                        range: SourceRange::on_line(0, 0, source.len()),
                    });
                }
            }
        }
        self.add_term_diagnostics(&mut out);
        for diagnostics in out.values_mut() {
            diagnostics.sort_by(|left, right| {
                left.range
                    .start
                    .line
                    .cmp(&right.range.start.line)
                    .then(left.range.start.character.cmp(&right.range.start.character))
                    .then(left.code.cmp(&right.code))
                    .then(left.message.cmp(&right.message))
            });
        }
        out
    }
    fn declaration_count(&self, id: &str) -> usize {
        self.active_documents()
            .into_iter()
            .flat_map(|d| d.declarations.iter())
            .filter(|decl| decl.qualified_id == id)
            .count()
    }
}

fn reaches_cycle(
    current: &str,
    target: &str,
    edges: &HashMap<String, Vec<String>>,
    visited: &mut HashSet<String>,
) -> bool {
    let Some(next_nodes) = edges.get(current) else {
        return false;
    };
    for next in next_nodes {
        if next == target {
            return true;
        }
        if visited.insert(next.clone()) && reaches_cycle(next, target, edges, visited) {
            return true;
        }
    }
    false
}
