//! Workspace terminology eligibility, uniqueness, lookup, and diagnostics.

use std::collections::{BTreeMap, HashMap, HashSet};

use crate::model::{
    Diagnostic, DiagnosticSeverity, Document, SourceMetadata, TermDeclaration, TermReference,
};
use crate::validation::{normalize, valid_term_id};
use crate::workspace::{source_order, WorkspaceDuplicate, WorkspaceIndex};

impl WorkspaceIndex {
    /// Lists unique active canonical terms in preferred-label, then ID order.
    ///
    /// `path` matches a source path exactly. `owner` matches a complete platform
    /// or platform/domain namespace, never a partial namespace segment.
    pub fn terms(&self, path: Option<&str>, owner: Option<&str>) -> Vec<TermDeclaration> {
        self.term_catalog()
            .into_iter()
            .filter(|declaration| {
                path.is_none_or(|path| declaration.source.path == path)
                    && owner.is_none_or(|owner| {
                        owner.split('.').count() <= 2
                            && declaration
                                .id
                                .strip_prefix(owner)
                                .is_some_and(|suffix| suffix.starts_with('.'))
                    })
            })
            .cloned()
            .collect()
    }

    /// Retrieves a unique, structurally valid, active canonical global term.
    ///
    /// Invalid spellings are not normalized or prefix-matched.
    pub fn term(&self, id: &str) -> Option<TermDeclaration> {
        if !valid_term_id(id) {
            return None;
        }
        self.term_catalog()
            .into_iter()
            .find(|declaration| declaration.id == id)
            .cloned()
    }

    /// Returns eligible authored references to an exact global term identity.
    ///
    /// References remain available when the target is missing or ambiguous;
    /// their `resolved` field communicates whether a canonical target exists.
    pub fn term_references(&self, id: &str) -> Vec<TermReference> {
        let resolved = self
            .term_catalog()
            .iter()
            .any(|declaration| declaration.id == id);
        let mut references = self
            .term_documents()
            .into_iter()
            .flat_map(|document| document.term_references.iter())
            .filter(|reference| reference.id == id)
            .map(|reference| {
                let mut reference = reference.clone();
                reference.resolved = resolved;
                reference
            })
            .collect::<Vec<_>>();
        references.sort_by(|left, right| source_metadata_order(&left.source, &right.source));
        references
    }

    pub(crate) fn term_documents(&self) -> Vec<&Document> {
        if !self.documents.values().any(|document| {
            !document.term_declarations.is_empty() || !document.term_references.is_empty()
        }) {
            return Vec::new();
        }
        let active = self
            .active_documents()
            .into_iter()
            .map(|document| document.path.as_str())
            .collect::<HashSet<_>>();
        self.documents
            .values()
            .filter(|document| {
                (!document.term_declarations.is_empty() || !document.term_references.is_empty())
                    && (!document.is_traceability_document()
                        || active.contains(document.path.as_str()))
            })
            .collect()
    }

    fn term_occurrences(&self) -> BTreeMap<&str, Vec<&TermDeclaration>> {
        let mut groups = BTreeMap::<&str, Vec<&TermDeclaration>>::new();
        for document in self.documents.values() {
            for declaration in &document.term_declarations {
                groups
                    .entry(declaration.id.as_str())
                    .or_default()
                    .push(declaration);
            }
        }
        for declarations in groups.values_mut() {
            declarations.sort_by(|left, right| source_metadata_order(&left.source, &right.source));
        }
        groups
    }

    pub(crate) fn term_catalog(&self) -> Vec<&TermDeclaration> {
        let occurrences = self.term_occurrences();
        if occurrences.is_empty() {
            return Vec::new();
        }
        let active = self
            .term_documents()
            .into_iter()
            .map(|document| document.path.as_str())
            .collect::<HashSet<_>>();
        let mut catalog = occurrences
            .into_values()
            .filter(|declarations| declarations.len() == 1)
            .filter_map(|declarations| declarations.into_iter().next())
            .filter(|declaration| active.contains(declaration.source.path.as_str()))
            .filter(|declaration| {
                let document = &self.documents[&declaration.source.path];
                structurally_valid(document, declaration)
            })
            .collect::<Vec<_>>();
        catalog.sort_by(|left, right| {
            left.preferred_term
                .cmp(&right.preferred_term)
                .then(left.id.cmp(&right.id))
        });
        catalog
    }

    pub(crate) fn resolved_term_references(&self) -> Vec<TermReference> {
        let catalog = self.term_catalog();
        let targets = catalog
            .iter()
            .map(|declaration| declaration.id.as_str())
            .collect::<HashSet<_>>();
        let mut references = self
            .term_documents()
            .into_iter()
            .flat_map(|document| document.term_references.iter())
            .map(|reference| {
                let mut reference = reference.clone();
                reference.resolved = targets.contains(reference.id.as_str());
                reference
            })
            .collect::<Vec<_>>();
        references.sort_by(|left, right| source_metadata_order(&left.source, &right.source));
        references
    }

    pub(crate) fn term_duplicates(&self) -> Vec<WorkspaceDuplicate> {
        self.term_occurrences()
            .into_iter()
            .filter(|(_, declarations)| declarations.len() > 1)
            .map(|(id, declarations)| {
                let mut paths = declarations
                    .iter()
                    .map(|declaration| declaration.source.path.clone())
                    .collect::<Vec<_>>();
                paths.sort();
                paths.dedup();
                WorkspaceDuplicate {
                    kind: "term".into(),
                    identity: id.to_string(),
                    paths,
                }
            })
            .collect()
    }

    pub(crate) fn add_term_diagnostics(&self, diagnostics: &mut HashMap<String, Vec<Diagnostic>>) {
        let occurrences = self.term_occurrences();
        for (id, declarations) in &occurrences {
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
                diagnostics
                    .entry(declaration.source.path.clone())
                    .or_default()
                    .push(Diagnostic {
                        code: "duplicate-term-id".into(),
                        severity: DiagnosticSeverity::Error,
                        message: format!("Term ID `{id}` has multiple declarations: {locations}"),
                        range: declaration.source.range.clone(),
                    });
            }
        }

        let catalog = self.term_catalog();
        let targets = catalog
            .iter()
            .map(|declaration| declaration.id.as_str())
            .collect::<HashSet<_>>();
        for document in self.term_documents() {
            for reference in &document.term_references {
                if !valid_term_id(&reference.id) || targets.contains(reference.id.as_str()) {
                    continue;
                }
                let ambiguous = occurrences
                    .get(reference.id.as_str())
                    .is_some_and(|declarations| declarations.len() > 1);
                diagnostics
                    .entry(document.path.clone())
                    .or_default()
                    .push(Diagnostic {
                        code: if ambiguous {
                            "ambiguous-term-reference"
                        } else {
                            "unknown-term-reference"
                        }
                        .into(),
                        severity: DiagnosticSeverity::Error,
                        message: if ambiguous {
                            format!("Ambiguous term reference `{}`", reference.id)
                        } else {
                            format!(
                                "No unique active canonical term resolves `{}`",
                                reference.id
                            )
                        },
                        range: reference.source.range.clone(),
                    });
            }
        }
    }
}

pub(crate) fn term_source_id(document: &Document) -> String {
    if document.is_traceability_document() {
        if let Some(id) = &document.metadata.id {
            return normalize(id);
        }
    }
    format!("source:{}", document.path.replace('\\', "/"))
}

fn source_metadata_order(left: &SourceMetadata, right: &SourceMetadata) -> std::cmp::Ordering {
    source_order(
        &left.path,
        &left.range.start,
        &right.path,
        &right.range.start,
    )
}

fn structurally_valid(document: &Document, declaration: &TermDeclaration) -> bool {
    !document.diagnostics.iter().any(|diagnostic| {
        diagnostic.severity == DiagnosticSeverity::Error
            && diagnostic.range == declaration.source.range
            && matches!(
                diagnostic.code.as_str(),
                "invalid-term-placement"
                    | "multiple-term-declarations"
                    | "term-reference-in-declaration-heading"
                    | "missing-term-title"
                    | "empty-term-definition"
                    | "nested-term-declaration"
            )
    })
}
