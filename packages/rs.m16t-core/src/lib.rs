#![warn(missing_docs)]

//! Markdown traceability graph and validation engine.
//!
//! The core deliberately has no IO or LSP transport dependencies. It accepts text,
//! keeps source ranges in the same zero-based coordinate system as LSP, and exposes
//! a workspace index that an editor adapter can update atomically.

mod diagnostics;
mod graph;
mod guidelines;
mod model;
mod mutation;
mod parser;
mod terminology;
mod validation;
mod workspace;

pub use guidelines::{append_rule, append_rule_in_section, CollectedRule};
pub use model::*;
pub use mutation::{apply_metadata_patch, first_document_error, MetadataPatch};
pub use parser::parse_document;
pub use validation::{normalize, valid_code, valid_document_id, valid_rule_code, valid_term_id};
pub use workspace::{
    build_workspace_index, build_workspace_index_from_documents, discover_markdown,
    load_workspace_config, normalize_workspace_path, workspace_path_included, WorkspaceBoundary,
    WorkspaceConfig, WorkspaceDocumentInput, WorkspaceDuplicate, WorkspaceIndex,
    WorkspaceIndexResult,
};

#[cfg(test)]
#[path = "__tests__/document_types.rs"]
mod document_type_tests;

#[cfg(test)]
#[path = "__tests__/guidelines.rs"]
mod guideline_tests;

#[cfg(test)]
#[path = "__tests__/rule_sections.rs"]
mod rule_section_tests;

#[cfg(test)]
mod terminology_tests;

#[cfg(test)]
mod admonition_tests;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declarations_are_scoped_and_exclusions_are_ignored() {
        let text = "---\nid: ORD-PRD-001\ntype: prd\ntitle: Test\nversion: 1.0.0\nowner: team\nupdated_at: 2025-01-01\nstatus: draft\n---\n# One :rc:req-001\n\n` :rc:REQ-999 `\n\n> :rc:REQ-998\n\nText :rr:REQ-001.";
        let doc = parse_document("a.md", text).document;
        assert_eq!(doc.declarations.len(), 1);
        assert_eq!(doc.references[0].code, "REQ-001");
        assert!(doc
            .diagnostics
            .iter()
            .all(|d| d.code != "unknown-reference"));
    }
    /// Given a Markdown file without traceability frontmatter
    /// When the file is parsed
    /// Then no traceability declarations or diagnostics are produced
    #[test]
    fn ensure_plain_markdown_is_not_traceability_validated() {
        // Arrange
        let text = "# README\n\nA regular document with :rc:REQ-001 text.";

        // Act
        let doc = parse_document("README.md", text).document;

        // Assert
        assert!(!doc.is_traceability_document());
        assert!(doc.declarations.is_empty());
        assert!(doc.references.is_empty());
        assert!(doc.diagnostics.is_empty());
    }

    /// Given a Markdown file with frontmatter but no `type` field
    /// When it is added to the workspace index
    /// Then it is excluded from graph nodes and cross-document diagnostics
    #[test]
    fn ensure_frontmatter_without_type_is_not_indexed() {
        // Arrange
        let mut index = WorkspaceIndex::default();
        let text = "---\nid: ORD-PRD-001\ntitle: Notes\n---\n\n# Notes :rc:REQ-001";

        // Act
        index.update("notes.md", text);
        let (nodes, _) = index.graph();
        let diagnostics = index.diagnostics("notes.md");

        // Assert
        assert!(nodes.is_empty());
        assert!(diagnostics.is_empty());
    }

    /// Given a Markdown file with a `type` field in frontmatter
    /// When the file is parsed
    /// Then traceability validation is activated
    #[test]
    fn ensure_type_frontmatter_activates_traceability_validation() {
        // Arrange
        let text = "---\ntype: prd\n---\n\n# Requirement :rc:REQ-001";

        // Act
        let doc = parse_document("spec.md", text).document;

        // Assert
        assert!(doc.is_traceability_document());
        assert!(doc
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "invalid-frontmatter"));
        assert_eq!(doc.declarations.len(), 1);
    }

    /// Given an ADR with an explicit decision declaration
    /// When the document is parsed
    /// Then the decision is accepted by the shared core
    #[test]
    fn ensure_adr_decision_declarations_are_supported() {
        // Arrange
        let text = "---\nid: ENG-ADR-001\ntype: adr\ntitle: Checkout\nversion: 1.0.0\nowner: team\nupdated_at: 2025-01-01\nstatus: draft\n---\n\n### :dc:D1: Use exports";

        // Act
        let document = parse_document("decision.md", text).document;

        // Assert
        assert!(document.diagnostics.is_empty());
        assert_eq!(document.declarations.len(), 1);
        assert!(!document.declarations[0].requirement);
    }

    /// Given a typed document with interview lifecycle metadata
    /// When the core parses the document
    /// Then the shared traceability contract accepts the generated metadata
    #[test]
    fn ensure_interview_lifecycle_metadata_is_supported() {
        // Arrange
        let text = "---\nid: M16T-TRD-001\ntype: trd\ntitle: Checkout\nversion: 1.0.0\nowner: m16t\nupdated_at: 2025-01-01T00:00:00.123Z\nstatus: interview\n---\n\n# Checkout";

        // Act
        let document = parse_document("docs/trds/001-checkout/index.md", text).document;

        // Assert
        assert!(document.diagnostics.is_empty());
        assert!(document.is_traceability_document());
    }

    /// Given a requirements table with a plain requirement code cell
    /// When the Markdown document is parsed
    /// Then the table code becomes a traceability requirement declaration
    #[test]
    fn ensure_requirement_table_codes_are_indexed() {
        // Arrange
        let text = "---\nid: ORD-PRD-001\ntype: prd\ntitle: Order\nversion: 1.0.0\nowner: team\nupdated_at: 2025-01-01\nstatus: draft\n---\n\n## Requirements\n\n| :rt:Code | Requirement |\n| --- | --- |\n| REQ-001 | Export orders |\n";

        // Act
        let document = parse_document("requirements.md", text).document;

        // Assert
        assert_eq!(document.declarations.len(), 1);
        assert_eq!(document.declarations[0].code, "REQ-001");
        assert_eq!(
            document.declarations[0].source.element,
            ElementKind::TableCell
        );
    }

    /// Given a PRD with two explicitly prefixed requirement sections
    /// When the Markdown document is parsed
    /// Then each section exposes its prefix and allocates an independent code namespace
    #[test]
    fn ensure_requirement_sections_use_local_namespaces() {
        // Arrange
        let text = "---\nid: TEN-PRD-001\ntype: prd\ntitle: Tenant\nversion: 1.0.0\nowner: team\nupdated_at: 2025-01-01\nstatus: draft\n---\n\n## :rcs:7.1 - Foundation\n\n| :rt:Code | Requirement | Reasoning |\n| --- | --- | --- |\n| REQ-7.1-001 | Create tenant | Identity is required |\n| REQ-7.1-002 | Rename tenant | Owners need control |\n\n## :rcs:7.2 - Membership\n\n| :rt:Code | Requirement | Reasoning |\n| --- | --- | --- |\n| REQ-7.2-001 | Add member | Membership is required |\n";

        // Act
        let document = parse_document("tenant.md", text).document;

        // Assert
        assert!(document.diagnostics.is_empty());
        assert_eq!(document.requirement_sections.len(), 2);
        assert_eq!(document.requirement_sections[0].prefix, "7.1");
        assert_eq!(document.requirement_sections[1].prefix, "7.2");
        assert_eq!(document.requirement_tables.len(), 2);
        assert_eq!(
            document.declarations[0].section_prefix.as_deref(),
            Some("7.1")
        );
        assert_eq!(
            document.declarations[2].section_prefix.as_deref(),
            Some("7.2")
        );
    }

    /// Given a namespaced requirement uses the wrong section prefix
    /// When the Markdown document is parsed
    /// Then Core reports a prefix-mismatch diagnostic
    #[test]
    fn ensure_requirement_sections_reject_prefix_mismatches() {
        // Arrange
        let text = "---\nid: TEN-PRD-001\ntype: prd\ntitle: Tenant\nversion: 1.0.0\nowner: team\nupdated_at: 2025-01-01\nstatus: draft\n---\n\n## :rcs:7.1 - Foundation\n\n| :rt:Code | Requirement | Reasoning |\n| --- | --- | --- |\n| REQ-7.2-001 | Create tenant | Identity is required |\n";

        // Act
        let document = parse_document("tenant.md", text).document;

        // Assert
        assert!(document
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "requirement-code-prefix-mismatch"));
    }

    /// Given a namespaced requirement sequence has a gap
    /// When the Markdown document is parsed
    /// Then Core reports a per-prefix continuity diagnostic
    #[test]
    fn ensure_requirement_sections_reject_non_contiguous_codes() {
        // Arrange
        let text = "---\nid: TEN-PRD-001\ntype: prd\ntitle: Tenant\nversion: 1.0.0\nowner: team\nupdated_at: 2025-01-01\nstatus: draft\n---\n\n## :rcs:7.1 - Foundation\n\n| :rt:Code | Requirement | Reasoning |\n| --- | --- | --- |\n| REQ-7.1-001 | Create tenant | Identity is required |\n| REQ-7.1-003 | Rename tenant | Owners need control |\n";

        // Act
        let document = parse_document("tenant.md", text).document;

        // Assert
        assert!(document
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "non-contiguous-requirement-code"));
    }

    /// Given a single legacy requirements table without an rcs heading
    /// When the Markdown document is parsed
    /// Then ordinary REQ-### codes remain valid
    #[test]
    fn ensure_single_requirement_tables_keep_legacy_codes() {
        // Arrange
        let text = "---\nid: TEN-PRD-001\ntype: prd\ntitle: Tenant\nversion: 1.0.0\nowner: team\nupdated_at: 2025-01-01\nstatus: draft\n---\n\n## Requirements\n\n| :rt:Code | Requirement | Reasoning |\n| --- | --- | --- |\n| REQ-001 | Create tenant | Identity is required |\n";

        // Act
        let document = parse_document("tenant.md", text).document;

        // Assert
        assert!(document.diagnostics.is_empty());
        assert!(document.requirement_sections.is_empty());
        assert_eq!(document.declarations[0].display_code, "REQ-001");
    }

    /// Given a requirement section has no requirements table
    /// When the Markdown document is parsed
    /// Then Core reports a missing-table diagnostic
    #[test]
    fn ensure_requirement_sections_require_a_table() {
        // Arrange
        let text = "---\nid: TEN-PRD-001\ntype: prd\ntitle: Tenant\nversion: 1.0.0\nowner: team\nupdated_at: 2025-01-01\nstatus: draft\n---\n\n## :rcs:7.1 - Foundation\n";

        // Act
        let document = parse_document("tenant.md", text).document;

        // Assert
        assert!(document
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "missing-requirement-table"));
    }

    /// Given a requirements table row without a code
    /// When the Markdown document is parsed
    /// Then the parser reports a table-code diagnostic
    #[test]
    fn ensure_requirement_tables_require_codes() {
        // Arrange
        let text = "---\nid: ORD-PRD-001\ntype: prd\ntitle: Order\nversion: 1.0.0\nowner: team\nupdated_at: 2025-01-01\nstatus: draft\n---\n\n## Requirements\n\n| :rt:Code | Requirement | Reasoning | Priority | Acceptance criteria | Status |\n| --- | --- | --- | --- | --- | --- |\n|  | Export orders | Users need exports | must | Export downloads | draft |\n";

        // Act
        let document = parse_document("requirements.md", text).document;

        // Assert
        assert!(document
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "missing-requirement-code"));
    }

    /// Given a requirements table row without reasoning
    /// When the Markdown document is parsed
    /// Then the parser reports a missing-reasoning diagnostic
    #[test]
    fn ensure_requirement_tables_require_reasoning() {
        // Arrange
        let text = "---\nid: ORD-PRD-001\ntype: prd\ntitle: Order\nversion: 1.0.0\nowner: team\nupdated_at: 2025-01-01\nstatus: draft\n---\n\n## Requirements\n\n| :rt:Code | Requirement | Reasoning | Priority | Acceptance criteria | Status |\n| --- | --- | --- | --- | --- | --- |\n| REQ-001 | Export orders |  | must | Export downloads | draft |\n";

        // Act
        let document = parse_document("requirements.md", text).document;

        // Assert
        assert!(document
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "missing-requirement-reasoning"));
    }

    /// Given a requirements table has no Reasoning column
    /// When the Markdown document is parsed
    /// Then the parser reports a missing-reasoning-column diagnostic
    #[test]
    fn ensure_requirement_tables_require_the_reasoning_column() {
        // Arrange
        let text = "---\nid: ORD-PRD-001\ntype: prd\ntitle: Order\nversion: 1.0.0\nowner: team\nupdated_at: 2025-01-01\nstatus: draft\n---\n\n## Requirements\n\n| :rt:Code | Requirement | Priority | Acceptance criteria | Status |\n| --- | --- | --- | --- | --- |\n| REQ-001 | Export orders | must | Export downloads | draft |\n";

        // Act
        let document = parse_document("requirements.md", text).document;

        // Assert
        assert!(document
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "missing-requirement-reasoning-column"));
    }

    /// Given a table marker is placed outside the first header cell
    /// When the Markdown document is parsed
    /// Then the parser reports a marker-location diagnostic
    #[test]
    fn ensure_table_markers_must_be_in_the_first_header_cell() {
        // Arrange
        let text = "---\nid: ORD-PRD-001\ntype: prd\ntitle: Order\nversion: 1.0.0\nowner: team\nupdated_at: 2025-01-01\nstatus: draft\n---\n\n## Requirements\n\n| Code | :rt:Code | Requirement |\n| --- | --- | --- |\n| REQ-001 | Export orders | Users need exports |\n";

        // Act
        let document = parse_document("requirements.md", text).document;

        // Assert
        assert!(document
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "invalid-table-marker-location"));
    }

    /// Given a decision table with a decision table marker
    /// When the Markdown document is parsed
    /// Then plain decision codes are indexed as decisions
    #[test]
    fn ensure_decision_table_codes_are_indexed_as_decisions() {
        // Arrange
        let text = "---\nid: ORD-PRD-001\ntype: prd\ntitle: Order\nversion: 1.0.0\nowner: team\nupdated_at: 2025-01-01\nstatus: draft\n---\n\n## Decisions\n\n| :dt:Code | Decision |\n| --- | --- |\n| D1 | Use exports |\n";

        // Act
        let document = parse_document("decisions.md", text).document;

        // Assert
        assert_eq!(document.declarations.len(), 1);
        assert!(!document.declarations[0].requirement);
        assert_eq!(document.declarations[0].code, "D1");
    }

    /// Given two documents use the same local requirement code
    /// When Core builds a workspace snapshot
    /// Then their qualified identities remain distinct and local references resolve to the current document
    #[test]
    fn ensure_workspace_snapshot_qualifies_local_references() {
        // Arrange
        let documents = vec![
            WorkspaceDocumentInput {
                path: "z.md".into(),
                text: "---\nid: B-PRD-001\ntype: prd\n---\n:rc:REQ-001\nSee :rr:REQ-001.".into(),
            },
            WorkspaceDocumentInput {
                path: "a.md".into(),
                text: "---\nid: A-PRD-001\ntype: prd\n---\n:rc:REQ-001".into(),
            },
        ];

        // Act
        let result = build_workspace_index_from_documents(&documents).unwrap();

        // Assert
        assert_eq!(result.documents[0].path, "a.md");
        assert_eq!(
            result
                .declarations
                .iter()
                .map(|declaration| declaration.qualified_id.as_str())
                .collect::<Vec<_>>(),
            vec!["A-PRD-001/REQ-001", "B-PRD-001/REQ-001"]
        );
        assert_eq!(
            result.references[0].target_id.as_deref(),
            Some("B-PRD-001/REQ-001")
        );
        assert!(result.duplicates.is_empty());
    }

    /// Given two files declare the same document ID
    /// When Core builds a workspace snapshot
    /// Then both files are diagnosed and excluded from active declarations
    #[test]
    fn ensure_duplicate_document_ids_are_quarantined() {
        // Arrange
        let documents = vec![
            WorkspaceDocumentInput {
                path: "one.md".into(),
                text: "---\nid: A-PRD-001\ntype: prd\n---\n:rc:REQ-001".into(),
            },
            WorkspaceDocumentInput {
                path: "two.md".into(),
                text: "---\nid: a-prd-001\ntype: prd\n---\n:rc:REQ-002".into(),
            },
        ];

        // Act
        let result = build_workspace_index_from_documents(&documents).unwrap();

        // Assert
        assert!(result.declarations.is_empty());
        assert!(
            result
                .diagnostics
                .values()
                .flatten()
                .filter(|diagnostic| diagnostic.code == "duplicate-document-id")
                .count()
                == 2
        );
        assert!(result
            .duplicates
            .iter()
            .any(|duplicate| duplicate.kind == "document" && duplicate.identity == "A-PRD-001"));
    }

    /// Given an absolute or escaping document path
    /// When Core validates an in-memory workspace input
    /// Then it rejects the API argument
    #[test]
    fn ensure_workspace_paths_are_relative_and_normalized() {
        // Arrange
        let absolute = vec![WorkspaceDocumentInput {
            path: "/outside.md".into(),
            text: String::new(),
        }];
        let escaping = vec![WorkspaceDocumentInput {
            path: "../outside.md".into(),
            text: String::new(),
        }];

        // Act
        let absolute_result = build_workspace_index_from_documents(&absolute);
        let escaping_result = build_workspace_index_from_documents(&escaping);

        // Assert
        assert!(absolute_result.is_err());
        assert!(escaping_result.is_err());
    }

    #[test]
    fn strict_values_are_checked() {
        let text = "---\nid: bad\ntype: nope\ntitle: x\nversion: 01.0.0\nowner: x\nupdated_at: 2025-99-99\nstatus: nope\n---\n";
        let doc = parse_document("a.md", text).document;
        assert!(doc.diagnostics.len() >= 4);
    }
}
