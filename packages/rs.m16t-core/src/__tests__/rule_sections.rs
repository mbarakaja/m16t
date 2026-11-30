use crate::*;

const FIXTURE: &str = include_str!("../../../../fixtures/guidelines/sections.md");

fn source(kind: &str, body: &str) -> String {
    format!("---\nid: project-guide\ntype: {kind}\ntitle: Sections\nversion: 0.1.0\nowner: team\nupdated_at: 2026-10-30\nstatus: draft\n---\n\n{body}")
}

/// Given nested coded sections, context, protected examples, and unsectioned rules
/// When Core parses and collects the guideline
/// Then it retains structural ancestry and context without tables or rule-prefix coupling
#[test]
fn ensure_rule_sections_preserve_hierarchy_and_collection_context() {
    // Arrange
    let mut index = WorkspaceIndex::default();
    // Act
    index.update("guide.md", FIXTURE);
    let document = index.document("guide.md").unwrap();
    let rules = index.collect_rules(None, None).unwrap();
    // Assert
    assert!(
        document.diagnostics.is_empty(),
        "{:?}",
        document.diagnostics
    );
    assert!(document.requirement_sections.is_empty());
    assert!(document.requirement_tables.is_empty());
    assert_eq!(
        document
            .rule_sections
            .iter()
            .map(|section| section.code.as_str())
            .collect::<Vec<_>>(),
        ["1", "1.1", "1.2", "2", "11"]
    );
    assert_eq!(document.rule_sections[1].parent_code.as_deref(), Some("1"));
    assert_eq!(document.rule_sections[1].heading_level, 3);
    assert_eq!(
        rules[0].declaration.qualified_id,
        "GUIDE-SECTIONS-SAMPLE/R001"
    );
    assert_eq!(rules[0].declaration.rule_section.as_deref(), Some("1.1"));
    assert!(rules[0].declaration.section_prefix.is_none());
    assert_eq!(
        rules[0]
            .sections
            .iter()
            .map(|section| section.code.as_str())
            .collect::<Vec<_>>(),
        ["1", "1.1"]
    );
    assert_eq!(
        rules[0].sections[0].introduction,
        "Applies to all automated tests."
    );
    assert_eq!(
        rules[0].sections[1].introduction,
        "Use concise behavioral descriptions."
    );
    assert!(rules[0].markdown.contains(":rcs:99 - Example only"));
    assert!(!rules[0].markdown.contains(":rc:R004"));
    assert_eq!(rules.len(), 4);
    assert!(rules[3].declaration.rule_section.is_none());
    assert!(rules[3].sections.is_empty());
}

/// Given a rule moved between coded sections and a section title renamed
/// When the guideline is reparsed
/// Then rule identities remain stable while section membership follows Markdown structure
#[test]
fn ensure_section_moves_do_not_renumber_rules_or_infer_numeric_parents() {
    // Arrange
    let block = "### :rc:R005 Exercise the real client\n\nIntercept external requests at the network boundary.\n\n";
    let moved = FIXTURE
        .replace(block, "")
        .replace(
            "### :rcs:1.2 - Structure",
            &format!(
                "{}### :rcs:1.2 - Structure",
                block.replacen("###", "####", 1)
            ),
        )
        .replace(":rcs:1.1 - Descriptions", ":rcs:7 - Renamed descriptions");
    // Act
    let document = parse_document("guide.md", &moved).document;
    // Assert
    assert!(
        document.diagnostics.is_empty(),
        "{:?}",
        document.diagnostics
    );
    let rule = document
        .declarations
        .iter()
        .find(|rule| rule.code == "R005")
        .unwrap();
    assert_eq!(rule.qualified_id, "GUIDE-SECTIONS-SAMPLE/R005");
    assert_eq!(rule.rule_section.as_deref(), Some("7"));
    assert_eq!(document.rule_sections[1].parent_code.as_deref(), Some("1"));
    assert_eq!(document.declarations.len(), 4);
}

/// Given any supported heading level and a paragraph rule at EOF without a newline
/// When either guideline type is parsed
/// Then section ownership and source positions remain valid without mandatory tables
#[test]
fn ensure_sections_support_all_heading_levels_and_both_guideline_types() {
    // Arrange
    for kind in ["guide-eng", "guide-design"] {
        for level in 1..=6 {
            let body = format!("{} :rcs:4 - Context ###\n\nScoped to café users.\n\n:rc:R1000 A useful obligation.", "#".repeat(level));
            // Act
            let document = parse_document("guide.md", &source(kind, &body)).document;
            // Assert
            assert!(
                document.diagnostics.is_empty(),
                "{:?}",
                document.diagnostics
            );
            assert_eq!(document.rule_sections[0].title, "Context");
            assert_eq!(document.rule_sections[0].heading_level as usize, level);
            assert_eq!(
                document.rule_sections[0].introduction,
                "Scoped to café users."
            );
            assert_eq!(document.declarations[0].rule_section.as_deref(), Some("4"));
        }
    }
}

/// Given malformed, duplicate, or mixed section declarations
/// When Core validates the source
/// Then deterministic errors block collection without applying PRD table constraints
#[test]
fn ensure_invalid_rule_sections_block_collection() {
    // Arrange
    let cases = [
        ("## :rcs:x - Title", "invalid-rule-section"),
        ("## :rcs:1..2 - Title", "invalid-rule-section"),
        ("## :rcs:1 Title", "invalid-rule-section"),
        ("## :rcs:1 - ", "invalid-rule-section"),
        ("## :rcs:1 - <!-- No title -->", "invalid-rule-section"),
        ("## :rcs:1 - {#rcs-1}", "invalid-rule-section"),
        (
            "## :rcs:1 - First\n\n### :rcs:1 - Duplicate",
            "duplicate-rule-section-code",
        ),
        (
            "## :rcs:1 - Title :rc:R001",
            "mixed-rule-section-declaration",
        ),
    ];
    // Act / Assert
    for (body, expected) in cases {
        let mut index = WorkspaceIndex::default();
        index.update("guide.md", &source("guide-eng", body));
        assert!(
            index
                .diagnostics("guide.md")
                .iter()
                .any(|diagnostic| diagnostic.code == expected),
            "{body}"
        );
        assert!(index.collect_rules(None, None).is_err(), "{body}");
        assert!(!index
            .diagnostics("guide.md")
            .iter()
            .any(|diagnostic| diagnostic.code == "missing-requirement-table"));
    }
}

/// Given explicit rule tables under sibling coded sections
/// When guideline validation runs
/// Then sections do not require tables but allow multiple explicitly marked rule tables
#[test]
fn ensure_guideline_sections_allow_explicit_rule_tables_without_req_prefixes() {
    // Arrange
    let table = "| :rt:Code | Rule | Reasoning |\n|---|---|---|\n| :rc:R001 | Keep behavior | Consistency |\n";
    let body = format!(
        "## :rcs:1 - First\n\n{table}\n## :rcs:9 - Second\n\n{}",
        table.replace("R001", "R004")
    );
    // Act
    let document = parse_document("guide.md", &source("guide-design", &body)).document;
    // Assert
    assert!(
        document.diagnostics.is_empty(),
        "{:?}",
        document.diagnostics
    );
    assert_eq!(document.declarations[0].rule_section.as_deref(), Some("1"));
    assert_eq!(document.declarations[1].rule_section.as_deref(), Some("9"));
    assert!(document
        .declarations
        .iter()
        .all(|rule| rule.section_prefix.is_none()));
}

/// Given protected and nonleading section-like text
/// When the shared Markdown scanner runs
/// Then examples and links never become coded sections
#[test]
fn ensure_section_examples_stay_protected() {
    // Arrange
    let body = "```markdown\n## :rcs:1 - Example\n```\n\n> ## :rcs:2 - Quote\n\n## Before :rcs:3 - Literal\n\n## `:rcs:4 - Code`\n\n## [:rcs:5 - Link](https://example.com)\n\n<!--\n## :rcs:6 - Comment\n-->\n";
    // Act
    let document = parse_document("guide.md", &source("guide-eng", body)).document;
    // Assert
    assert!(
        document.diagnostics.is_empty(),
        "{:?}",
        document.diagnostics
    );
    assert!(document.rule_sections.is_empty());
}

/// Given legacy PRD sections and guideline prose sections using the same marker
/// When both document types are validated
/// Then PRDs retain mandatory tables and prefix validation while guidelines do not
#[test]
fn ensure_prd_section_contract_is_unchanged() {
    // Arrange
    let body = "## :rcs:1 - Context\n\n### :rc:R001 Rule\n\nBody.";
    // Act
    let guide = parse_document("guide.md", &source("guide-eng", body)).document;
    let prd = parse_document("prd.md", &source("prd", body)).document;
    // Assert
    assert!(guide.diagnostics.is_empty());
    assert!(prd.rule_sections.is_empty());
    assert!(prd
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "missing-requirement-table"));
}

/// Given multiple coded sections and gaps in the global rule sequence
/// When a rule is inserted into a selected nested section
/// Then the next global code is allocated and unrelated source remains intact
#[test]
fn ensure_allocator_inserts_into_selected_section_and_preserves_identity() {
    // Arrange
    let boundary = FIXTURE.find("### :rcs:1.2").unwrap();
    // Act
    let (code, updated) = append_rule_in_section(
        "guide.md",
        FIXTURE,
        "New rule",
        "Preserve useful behavior.",
        Some("1.1"),
    )
    .unwrap();
    let document = parse_document("guide.md", &updated).document;
    // Assert
    assert_eq!(code, "R007");
    assert!(updated.starts_with(&FIXTURE[..boundary]));
    assert!(updated.ends_with(&FIXTURE[boundary..]));
    assert!(updated.contains("#### :rc:R007 New rule"));
    assert_eq!(
        document
            .declarations
            .iter()
            .find(|rule| rule.code == "R007")
            .unwrap()
            .rule_section
            .as_deref(),
        Some("1.1")
    );
    assert!(append_rule("guide.md", FIXTURE, "Title", "Body").is_err());
    assert!(append_rule_in_section("guide.md", FIXTURE, "Title", "Body", Some("99")).is_err());
    assert!(append_rule_in_section(
        "guide.md",
        FIXTURE,
        "Title",
        "## Escape\n\nBody",
        Some("1.1")
    )
    .is_err());
    assert!(append_rule_in_section(
        "guide.md",
        FIXTURE,
        "Title",
        "##### :rcs:99 - Injected\n\nBody",
        Some("1.1")
    )
    .is_err());
}

/// Given explanatory coded subsections beneath a rule heading
/// When collection extracts the rule Markdown
/// Then its examples remain attached but another rule is never copied into it
#[test]
fn ensure_coded_explanatory_sections_remain_in_rule_markdown() {
    // Arrange
    let text = source("guide-eng", "## :rcs:1 - Testing\n\n### :rc:R001 Use the client\n\nUse real code.\n\n#### :rcs:1.1 - API examples\n\n```ts\nclient.get();\n```\n\n### :rc:R004 Another rule\n\nOther behavior.");
    let mut index = WorkspaceIndex::default();
    // Act
    index.update("guide.md", &text);
    let rules = index.collect_rules(None, None).unwrap();
    // Assert
    assert_eq!(rules.len(), 2);
    assert!(rules[0].markdown.contains(":rcs:1.1 - API examples"));
    assert!(rules[0].markdown.contains("client.get();"));
    assert!(!rules[0].markdown.contains(":rc:R004"));
    assert_eq!(rules[0].declaration.rule_section.as_deref(), Some("1"));
    assert_eq!(rules[1].declaration.rule_section.as_deref(), Some("1"));
}

/// Given a single section, CRLF input, and Unicode content at EOF
/// When allocation selects the sole section automatically
/// Then it preserves newline style and inserts within the same scope
#[test]
fn ensure_single_section_allocation_handles_crlf_and_h6_limits() {
    // Arrange
    let text = source(
        "guide-eng",
        "## :rcs:1 - Café\n\n### :rc:R004 Existing\n\nCafé users.",
    )
    .replace('\n', "\r\n");
    // Act
    let (code, updated) = append_rule("guide.md", &text, "New", "More useful behavior.").unwrap();
    let document = parse_document("guide.md", &updated).document;
    // Assert
    assert_eq!(code, "R005");
    assert!(!updated.replace("\r\n", "").contains('\n'));
    assert!(updated.starts_with(&text));
    assert_eq!(document.declarations[1].rule_section.as_deref(), Some("1"));
    assert!(append_rule(
        "guide.md",
        &source("guide-eng", "###### :rcs:1 - Last level"),
        "Title",
        "Body"
    )
    .is_err());
}
