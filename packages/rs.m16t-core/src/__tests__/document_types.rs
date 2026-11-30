use crate::*;

/// Given supported document types authored in lower, upper, or mixed case
/// When Core parses and validates them
/// Then type metadata is lowercase without rewriting source or identifier spelling
#[test]
fn ensure_document_types_are_canonicalized_without_changing_identifiers() {
    // Arrange
    for canonical in [
        "prd",
        "brd",
        "trd",
        "adr",
        "amendment",
        "guide-eng",
        "guide-design",
    ] {
        let mixed: String = canonical
            .chars()
            .enumerate()
            .map(|(index, character)| {
                if index % 2 == 0 {
                    character.to_ascii_uppercase()
                } else {
                    character
                }
            })
            .collect();
        for authored in [canonical.to_string(), canonical.to_ascii_uppercase(), mixed] {
            let code = if canonical.starts_with("guide-") {
                "R001"
            } else {
                "REQ-001"
            };
            let text = format!("---\nid: Project-Guide\ntype: {authored}\ntitle: Example\nversion: 0.1.0\nowner: Team\nupdated_at: 2026-10-30\nstatus: draft\n---\n\n## :rc:{code} Example\n\nUseful behavior.\n");
            // Act
            let document = parse_document("example.md", &text).document;
            // Assert
            assert!(
                document.diagnostics.is_empty(),
                "{authored}: {:?}",
                document.diagnostics
            );
            assert_eq!(document.metadata.document_type.as_deref(), Some(canonical));
            assert_eq!(document.metadata.id.as_deref(), Some("Project-Guide"));
            assert_eq!(document.metadata.owner.as_deref(), Some("Team"));
            assert_eq!(document.text, text);
            assert_eq!(document.declarations[0].code, code);
            assert_eq!(
                document.declarations[0].qualified_id,
                format!("PROJECT-GUIDE/{code}")
            );
        }
    }
}

/// Given an unsupported mixed-case document type
/// When Core normalizes its metadata
/// Then the lowercase unknown type is still rejected rather than accepted implicitly
#[test]
fn ensure_lowercase_canonicalization_does_not_expand_supported_types() {
    // Arrange
    let text = "---\nid: project-guide\ntype: GuIdE-UnKnOwN\ntitle: Example\nversion: 0.1.0\nowner: Team\nupdated_at: 2026-10-30\nstatus: draft\n---\n\n# Example\n";
    // Act
    let document = parse_document("example.md", text).document;
    // Assert
    assert_eq!(
        document.metadata.document_type.as_deref(),
        Some("guide-unknown")
    );
    assert!(document
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "invalid-frontmatter"
            && diagnostic.message.contains("Document type must be")));
}
