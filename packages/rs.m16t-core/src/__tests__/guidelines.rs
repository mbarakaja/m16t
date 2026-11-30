use crate::*;

fn source(kind: &str, id: &str, extra: &str, body: &str) -> String {
    format!("---\nid: {id}\ntype: {kind}\ntitle: Test guide\nversion: 0.1.0\nowner: team\nupdated_at: 2026-10-30\nstatus: draft\n{extra}---\n\n{body}")
}

fn fixture_index() -> WorkspaceIndex {
    let mut index = WorkspaceIndex::default();
    for (path, text) in [
        (
            "engineering.md",
            include_str!("../../../../fixtures/guidelines/engineering.md"),
        ),
        (
            "web.md",
            include_str!("../../../../fixtures/guidelines/web.md"),
        ),
        (
            "phone.md",
            include_str!("../../../../fixtures/guidelines/phone.md"),
        ),
    ] {
        index.update(path, text);
    }
    index.update(
        "adoption.md",
        &source(
            "prd",
            "consumer-prd-custom",
            "",
            "# Adoption\n\nFollow :rr:guide-ux-web-001/R001 and :rr:team_python_style/R004.",
        ),
    );
    index
}

/// Given different project ID conventions and typed rules
/// When Core parses the shared integration workspace
/// Then declarations, references, and Rule graph nodes resolve without diagnostics
#[test]
fn ensure_project_owned_ids_and_cross_type_rule_references_resolve() {
    // Arrange
    let index = fixture_index();
    // Act
    let snapshot = index.snapshot();
    let (nodes, _) = index.graph();
    // Assert
    assert!(
        snapshot.diagnostics.values().all(Vec::is_empty),
        "{:?}",
        snapshot.diagnostics
    );
    assert_eq!(snapshot.declarations.len(), 4);
    assert_eq!(snapshot.references.len(), 2);
    assert_eq!(nodes["GUIDE-UX-WEB-001/R001"].node_type, NodeType::Rule);
    assert_eq!(
        snapshot
            .documents
            .iter()
            .find(|doc| doc.path == "web.md")
            .unwrap()
            .metadata
            .id
            .as_deref(),
        Some("guide-ux-web-001")
    );
}

/// Given globals, web-only, and phone/tablet guidelines
/// When collection is filtered by each supported device and optional type
/// Then globals and matching guidelines are included exactly once
#[test]
fn ensure_device_collection_composes_with_type_and_global_rules() {
    // Arrange
    let index = fixture_index();
    // Act / Assert
    for (device, expected) in [
        (None, 4),
        (Some("web"), 3),
        (Some("phone"), 3),
        (Some("tablet"), 3),
    ] {
        assert_eq!(index.collect_rules(None, device).unwrap().len(), expected);
    }
    assert_eq!(
        index
            .collect_rules(Some("guide-design"), Some("web"))
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        index
            .collect_rules(Some("guide-eng"), Some("phone"))
            .unwrap()
            .len(),
        2
    );
    assert!(index.collect_rules(None, Some("mobile")).is_err());
    assert!(index.collect_rules(Some("prd"), None).is_err());
}

/// Given a rule with an example containing a heading
/// When rules are collected
/// Then the full example remains attached and the next rule is excluded
#[test]
fn ensure_collected_markdown_preserves_fenced_examples() {
    // Arrange
    let index = fixture_index();
    // Act
    let rules = index.collect_rules(Some("guide-eng"), None).unwrap();
    // Assert
    assert!(rules[0].markdown.contains("## :rc:R999 Example only"));
    assert!(!rules[0].markdown.contains(":rc:R004"));
    assert_eq!(rules[0].declaration.code, "R001");
}

/// Given malformed, empty, null, duplicate, or unknown devices
/// When guideline metadata is parsed
/// Then invalid applicability never silently becomes global policy
#[test]
fn ensure_invalid_device_metadata_is_rejected() {
    // Arrange
    let cases = [
        "device: []\n",
        "device: null\n",
        "device: phone\n",
        "device: [web, web]\n",
        "device: [mobile]\n",
        "device: [Phone]\n",
        "device:\n",
    ];
    // Act / Assert
    for extra in cases {
        let mut index = WorkspaceIndex::default();
        index.update(
            "guide.md",
            &source(
                "guide-eng",
                "guide-py-001",
                extra,
                "## :rc:R001 Name things\n\nUse names.",
            ),
        );
        assert!(!index.diagnostics("guide.md").is_empty(), "{extra}");
        assert!(index.collect_rules(None, None).is_err(), "{extra}");
    }
}

/// Given guideline and PRD declaration markers
/// When contextual code validation runs
/// Then rules use explicit uppercase RNNN while requirements keep their existing grammar
#[test]
fn ensure_rule_codes_are_type_aware_and_explicit() {
    // Arrange
    let codes = [
        ("R001", true),
        ("R1000", true),
        ("R000", false),
        ("R01", false),
        ("r001", false),
        ("REQ-001", false),
    ];
    // Act / Assert
    for (code, valid) in codes {
        let document = parse_document(
            "guide.md",
            &source(
                "guide-eng",
                "custom-style",
                "",
                &format!("## :rc:{code} Rule\n\nBody."),
            ),
        )
        .document;
        assert_eq!(document.declarations.len(), usize::from(valid), "{code}");
        assert_eq!(document.diagnostics.is_empty(), valid, "{code}");
    }
    let prd = parse_document(
        "prd.md",
        &source("prd", "project-prd", "", "## :rc:R001 Wrong family"),
    )
    .document;
    assert!(prd.declarations.is_empty());
    let table_body = "## Requirements\n\n| :rt:Code | Requirement | Reasoning |\n|---|---|---|\n| R001 | Wrong family | Rationale |";
    let prd_table =
        parse_document("prd.md", &source("prd", "project-prd", "", table_body)).document;
    assert!(prd_table.declarations.is_empty());
    assert!(!prd_table.diagnostics.is_empty());
    let explicit_table = parse_document(
        "guide.md",
        &source(
            "guide-eng",
            "project-style",
            "",
            &table_body.replace("| R001 |", "| :rc:R001 |"),
        ),
    )
    .document;
    assert_eq!(explicit_table.declarations.len(), 1);
    assert!(
        explicit_table.diagnostics.is_empty(),
        "{:?}",
        explicit_table.diagnostics
    );
    let implicit = parse_document("guide.md", &source("guide-eng", "guide-py-001", "", "## Requirements\n\n| :rt:Code | Requirement | Reasoning |\n|---|---|---|\n| R001 | Rule | Rationale |")).document;
    assert!(implicit.declarations.is_empty());
    assert!(implicit
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "missing-rule-marker"));
}

/// Given duplicate rules or case-colliding documents
/// When collection runs
/// Then ambiguity fails closed and terminal guides do not supply rules
#[test]
fn ensure_duplicate_and_terminal_guidelines_are_not_collected() {
    // Arrange
    let mut index = fixture_index();
    let text = index.document("web.md").unwrap().text.clone();
    // Act
    index.update(
        "web.md",
        &text.replace("status: draft", "status: deprecated"),
    );
    // Assert
    assert_eq!(index.collect_rules(None, Some("web")).unwrap().len(), 2);
    // Act
    index.update(
        "web.md",
        &format!("{text}\n## :rc:R001 Duplicate\n\nDuplicate."),
    );
    // Assert
    assert!(index.collect_rules(None, None).is_err());
    // Act
    index.update("web.md", &text);
    index.update(
        "copy.md",
        &text.replace("guide-ux-web-001", "GUIDE-UX-WEB-001"),
    );
    // Assert
    assert!(index.collect_rules(None, None).is_err());
}

/// Given stable non-contiguous codes and a heading in a fenced example
/// When the allocator appends a rule
/// Then it allocates above the real maximum without reusing gaps
#[test]
fn ensure_rule_allocation_preserves_gaps_and_rejects_extra_declarations() {
    // Arrange
    let text = include_str!("../../../../fixtures/guidelines/engineering.md");
    // Act
    let (code, updated) =
        append_rule("guide.md", text, "New rule", "A useful obligation.").unwrap();
    // Assert
    assert_eq!(code, "R005");
    assert!(updated.starts_with(text.trim_end()));
    assert!(append_rule("guide.md", text, "New rule", ":rc:R006 Injected").is_err());
    assert!(append_rule("guide.md", text, "Title\nInjected", "Body").is_err());
    assert!(append_rule(
        "guide.md",
        &text.replace("R004", "R18446744073709551615"),
        "Title",
        "Body"
    )
    .is_err());
}

/// Given project-specific IDs and reserved syntax
/// When IDs are validated
/// Then project naming is flexible while paths, terms, and reference delimiters are rejected
#[test]
fn ensure_document_ids_do_not_encode_type_or_project_policy() {
    // Arrange
    let valid = [
        "guide-py-001",
        "guide-ux-mob-001",
        "TEAM_style_v2",
        "SCOPE-PRD-001",
        "custom",
    ];
    let invalid = [
        "",
        "a/b",
        "../guide",
        "term.domain.concept",
        "with space",
        "a--b",
        "-a",
        "a_",
        "a#b",
    ];
    // Act / Assert
    for id in valid {
        assert!(valid_document_id(id), "{id}");
    }
    for id in invalid {
        assert!(!valid_document_id(id), "{id}");
    }
}

/// Given invalid allocator payloads, rule overflow, and a non-guideline source
/// When rule allocation runs
/// Then it rejects invalid inputs rather than mutating unrelated document families
#[test]
fn ensure_rule_allocator_rejects_invalid_sources_and_payloads() {
    // Arrange
    let guide = include_str!("../../../../fixtures/guidelines/web.md");
    let prd = source("prd", "custom", "", "# Requirements");
    // Act / Assert
    assert!(append_rule("prd.md", &prd, "Title", "Body").is_err());
    assert!(append_rule(
        "guide.md",
        &guide.replace("version: 0.1.0", "version: invalid"),
        "Title",
        "Body"
    )
    .is_err());
    assert!(append_rule("guide.md", guide, "", "Body").is_err());
    assert!(append_rule("guide.md", guide, "Title", "").is_err());
    assert!(append_rule(
        "guide.md",
        &guide.replace("R001", "R18446744073709551616"),
        "Title",
        "Body"
    )
    .is_err());
    let (_, updated) = append_rule("guide.md", guide, "Title", "Body").unwrap();
    assert!(updated.contains("## :rc:R002 Title"));
    let with_device = parse_document(
        "prd.md",
        &source("prd", "custom", "device: [web]\n", "# Requirements"),
    )
    .document;
    assert!(!with_device.diagnostics.is_empty());
}

/// Given host-owned block metadata containing nested keys
/// When Core parses a guideline
/// Then unknown subtrees are ignored without overriding the document identity
#[test]
fn ensure_host_metadata_blocks_do_not_override_typed_identity() {
    // Arrange
    let extra = "tags:\n  - UX\ncustom:\n  id: hidden-id\n  type: prd\n  nested:\n    owner: hidden-owner\ndevice: [web, phone]\n";
    let text = source(
        "GUIDE-DESIGN",
        "guide-ux-web-001",
        extra,
        "## :rc:R001 Useful rule\n\nBody.",
    );
    let mut index = WorkspaceIndex::default();
    // Act
    index.update("guide.md", &text);
    let document = index.document("guide.md").unwrap();
    let rules = index
        .collect_rules(Some("guide-design"), Some("phone"))
        .unwrap();
    // Assert
    assert!(
        document.diagnostics.is_empty(),
        "{:?}",
        document.diagnostics
    );
    assert_eq!(document.metadata.id.as_deref(), Some("guide-ux-web-001"));
    assert_eq!(document.metadata.owner.as_deref(), Some("team"));
    assert_eq!(rules.len(), 1);
}
