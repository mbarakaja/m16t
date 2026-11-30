use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use super::*;

static NEXT_TERMINOLOGY_WORKSPACE: AtomicUsize = AtomicUsize::new(0);

struct TermWorkspace(PathBuf);

impl TermWorkspace {
    fn new() -> Self {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let sequence = NEXT_TERMINOLOGY_WORKSPACE.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!(
            "m16t-terms-{}-{timestamp}-{sequence}",
            std::process::id()
        ));
        fs::create_dir(&root).expect("create isolated terminology workspace");
        Self(root)
    }
}

impl Drop for TermWorkspace {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn typed(status: &str, body: &str) -> String {
    format!(
        "---\nid: ORD-PRD-001\ntype: prd\ntitle: Order\nversion: 1.0.0\nowner: team\nupdated_at: 2025-01-01\nstatus: {status}\n---\n\n{body}"
    )
}

fn slice<'a>(text: &'a str, range: &SourceRange) -> &'a str {
    let offset = |position: Position| {
        text.split_inclusive('\n')
            .take(position.line as usize)
            .map(str::len)
            .sum::<usize>()
            + position.character as usize
    };
    &text[offset(range.start)..offset(range.end)]
}

fn has_code(document: &Document, code: &str) -> bool {
    document
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == code)
}

#[test]
fn ensure_term_ids_follow_the_complete_three_segment_lowercase_grammar() {
    for id in [
        "example.user.account",
        "example.tenant.tenant",
        "example.tenant.membership",
        "example.tenant.member",
        "example.tenant.owner",
        "example.tenant.scoped-data",
        "example.tenant.lifecycle-state",
        "p2.mod3.concept4",
        "a.b.c",
    ] {
        assert!(valid_term_id(id), "{id}");
    }
    for id in [
        "", "a.b", "a.b.c.d", "a..c", "A.b.c", "a.B.c", "a.b.C", "a_b.c.d", "a/b/c", "1.b.c",
        "a.2.c", "a.b.3", "a-.b.c", "a.b.-c", "a.b.c-", "a.b.c--d", "a.b.c\n", " a.b.c", "a.b.c ",
        "a.b.c..",
    ] {
        assert!(!valid_term_id(id), "{id:?}");
    }
}

#[test]
fn ensure_all_six_heading_levels_declare_terms_and_strip_display_formatting() {
    for level in 1..=6 {
        let text = format!(
            "{} :td:example.tenant.member Tenant **member** &amp; `account`\n\nCanonical prose.\n",
            "#".repeat(level)
        );
        let mut index = WorkspaceIndex::default();
        index.update("concepts.md", &text);
        let term = index.term("example.tenant.member").expect("canonical term");
        assert_eq!(term.preferred_term, "Tenant member & account");
        assert_eq!(term.heading_markdown, "Tenant **member** &amp; `account`");
        assert_eq!(term.kind, "term");
        assert_eq!(term.platform, "example");
        assert_eq!(term.domain, "tenant");
        assert!(index.diagnostics("concepts.md").is_empty());
    }
}

#[test]
fn ensure_definition_sections_include_nested_explanation_and_stop_at_siblings() {
    let text = "# Concepts\n\n## :td:example.tenant.member Tenant member\n\nOpening prose.\n\n### Explanation\n\nNested prose.\n\n## :td:example.tenant.owner Owner\n\nOwner prose.";
    let mut index = WorkspaceIndex::default();
    index.update("concepts.md", text);
    let member = index.term("example.tenant.member").expect("member");
    assert_eq!(
        member.definition,
        "\nOpening prose.\n\n### Explanation\n\nNested prose.\n\n"
    );
    assert_eq!(slice(text, &member.definition_range), member.definition);
    assert_eq!(
        slice(text, &member.heading_range),
        "## :td:example.tenant.member Tenant member"
    );
    assert_eq!(
        slice(text, &member.section_range),
        "## :td:example.tenant.member Tenant member\n\nOpening prose.\n\n### Explanation\n\nNested prose.\n\n"
    );
    assert_eq!(
        index
            .term("example.tenant.owner")
            .expect("owner")
            .definition,
        "\nOwner prose."
    );
}

#[test]
fn ensure_crlf_unicode_wrapping_and_eof_ranges_retain_authored_bytes() {
    let text = "## :td:example.tenant.member Tenant **member**\r\n\r\nDéfinition 😀.\r\n\r\nWrapped paragraph 😀\r\ncontinuation 😀 :tr:example.tenant.member";
    let mut index = WorkspaceIndex::default();
    index.update("unicode.md", text);
    let term = index.term("example.tenant.member").expect("term");
    assert_eq!(slice(text, &term.id_range), "example.tenant.member");
    assert_eq!(slice(text, &term.source.range), ":td:example.tenant.member");
    assert_eq!(
        slice(text, &term.heading_range),
        "## :td:example.tenant.member Tenant **member**"
    );
    assert_eq!(
        slice(text, &term.definition_range),
        "\r\nDéfinition 😀.\r\n\r\nWrapped paragraph 😀\r\ncontinuation 😀 :tr:example.tenant.member"
    );
    let references = index.term_references("example.tenant.member");
    assert_eq!(references.len(), 1);
    let reference = &references[0];
    assert_eq!(reference.id_range.start.line, 5);
    assert_eq!(
        reference.id_range.start.character,
        "continuation 😀 :tr:".len() as u32
    );
    assert_eq!(slice(text, &reference.id_range), "example.tenant.member");
    assert_eq!(
        slice(text, &reference.source.range),
        ":tr:example.tenant.member"
    );
    assert!(reference.resolved);
    assert_eq!(reference.id_range.end, term.section_range.end);
}

#[test]
fn ensure_live_reference_placements_resolve_without_absorbing_punctuation() {
    let text = "## :td:example.tenant.member Member\n\nA canonical definition.\n\n# A :tr:example.tenant.member heading\n\nParagraph :tr:example.tenant.member.\n\n- List :tr:example.tenant.member,\n\n| Label | Meaning |\n| --- | --- |\n| Member | :tr:example.tenant.member; |\n";
    let mut index = WorkspaceIndex::default();
    index.update("concepts.md", text);
    let references = index.term_references("example.tenant.member");
    assert_eq!(references.len(), 4);
    assert!(references.iter().all(|reference| reference.resolved));
    for reference in &references {
        assert_eq!(
            slice(text, &reference.source.range),
            ":tr:example.tenant.member"
        );
    }
    assert_eq!(references[0].source.element, ElementKind::Heading);
    assert_eq!(references[1].source.element, ElementKind::Paragraph);
    assert_eq!(references[2].source.element, ElementKind::ListItem);
    assert_eq!(references[3].source.element, ElementKind::TableCell);
}

#[test]
fn ensure_protected_markers_never_create_terms_references_or_diagnostics() {
    let text = r#"# Examples

````markdown
## :td:phantom.code.term Code
:tr:phantom.code.missing
```
still fenced :tr:phantom.code.missing
````

~~~markdown
## :td:phantom.tilde.term Tilde
:tr:phantom.tilde.missing
~~~

    ## :td:phantom.indented.term Indented
    :tr:phantom.indented.missing

` :tr:phantom.inline.missing `

`` :td:phantom.inline.term ``

<!--
## :td:phantom.comment.term Comment
:tr:phantom.comment.missing
-->

<div>
## :td:phantom.html.term HTML
:tr:phantom.html.missing
</div>

> ## :td:phantom.quote.term Quote
>
> :tr:phantom.quote.missing

[ :tr:phantom.link.missing ](target.md)

[ :tr:phantom.reference.missing ][target]

[target]: target.md

Text <span>:tr:phantom.inline-html.missing</span>.

Escaped \:tr:phantom.escaped.missing.
"#;
    let document = parse_document("examples.md", text).document;
    assert!(document.term_declarations.is_empty());
    assert!(document.term_references.is_empty());
    assert!(document.diagnostics.is_empty());
}

#[test]
fn ensure_invalid_extended_ids_never_resolve_a_valid_shorter_prefix() {
    let mut index = WorkspaceIndex::default();
    index.update(
        "concepts.md",
        "## :td:example.tenant.member Member\n\nCanonical prose.\n",
    );
    index.update(
        "consumer.md",
        ":tr:example.tenant.member.extra :tr:example.tenant.member.. :tr:Example.tenant.member :tr:example.tenant.member/REQ-001",
    );
    let snapshot = index.snapshot();
    assert_eq!(snapshot.term_references.len(), 4);
    assert!(snapshot
        .term_references
        .iter()
        .all(|reference| !reference.resolved));
    assert_eq!(
        index
            .diagnostics("consumer.md")
            .iter()
            .filter(|diagnostic| diagnostic.code == "invalid-term-reference")
            .count(),
        4
    );
    assert!(index.term("EXAMPLE.TENANT.MEMBER").is_none());
    assert!(index.term("example.tenant.member.extra").is_none());
}

#[test]
fn ensure_invalid_declaration_shapes_never_enter_the_active_catalog() {
    let cases = [
        (
            "Text :td:example.tenant.member Member\n\nProse.",
            "invalid-term-placement",
        ),
        (
            "- :td:example.tenant.member Member\n\nProse.",
            "invalid-term-placement",
        ),
        (
            "| Marker |\n| --- |\n| :td:example.tenant.member Member |\n\nProse.",
            "invalid-term-placement",
        ),
        (
            "## Prefix :td:example.tenant.member Member\n\nProse.",
            "invalid-term-placement",
        ),
        (
            "## :td:example.tenant.member\n\nProse.",
            "missing-term-title",
        ),
        (
            "## :td:example.tenant.member Member\n\n<!-- comment only -->\n",
            "empty-term-definition",
        ),
        (
            "## :td:example.tenant.member Member\n\n```\nexample only\n```\n",
            "empty-term-definition",
        ),
        (
            "## :td:example.tenant.member Member :td:example.tenant.owner Owner\n\nProse.",
            "multiple-term-declarations",
        ),
        (
            "## :td:example.tenant.member Member :rc:REQ-001\n\nProse.",
            "multiple-term-declarations",
        ),
        (
            "## :td:example.tenant.member Member :dc:D1\n\nProse.",
            "multiple-term-declarations",
        ),
        (
            "## :td:example.tenant.member Member :tr:example.tenant.owner\n\nProse.",
            "term-reference-in-declaration-heading",
        ),
    ];
    for (text, code) in cases {
        let mut index = WorkspaceIndex::default();
        index.update("invalid.md", text);
        let document = index.document("invalid.md").expect("document");
        assert!(has_code(document, code), "{code}: {text}");
        assert!(index.terms(None, None).is_empty(), "{text}");
    }
}

#[test]
fn ensure_nested_declarations_disqualify_both_outer_and_inner_terms() {
    let text = "## :td:example.tenant.member Member\n\nOuter prose.\n\n### :td:example.tenant.owner Owner\n\nInner prose.\n\n## :td:example.tenant.membership Membership\n\nSibling prose.";
    let mut index = WorkspaceIndex::default();
    index.update("concepts.md", text);
    assert!(index.term("example.tenant.member").is_none());
    assert!(index.term("example.tenant.owner").is_none());
    assert!(index.term("example.tenant.membership").is_some());
    assert_eq!(
        index
            .diagnostics("concepts.md")
            .iter()
            .filter(|diagnostic| diagnostic.code == "nested-term-declaration")
            .count(),
        2
    );
}

#[test]
fn ensure_samefile_duplicate_occurrences_are_ambiguous_and_report_every_location() {
    let mut index = WorkspaceIndex::default();
    index.update(
        "concepts.md",
        "## :td:example.tenant.member Member\n\nIdentical prose.\n\n## :td:example.tenant.member Member\n\nIdentical prose.\n\n:tr:example.tenant.member",
    );
    assert!(index.term("example.tenant.member").is_none());
    let snapshot = index.snapshot();
    assert_eq!(snapshot.duplicates.len(), 1);
    assert_eq!(snapshot.duplicates[0].kind, "term");
    assert_eq!(snapshot.duplicates[0].paths, vec!["concepts.md"]);
    assert_eq!(
        index
            .diagnostics("concepts.md")
            .iter()
            .filter(|diagnostic| diagnostic.code == "duplicate-term-id")
            .count(),
        2
    );
    assert!(index
        .diagnostics("concepts.md")
        .iter()
        .any(|diagnostic| diagnostic.code == "ambiguous-term-reference"));
    assert!(!snapshot.term_references[0].resolved);
}

#[test]
fn ensure_inactive_declarations_participate_in_global_uniqueness() {
    let mut index = WorkspaceIndex::default();
    index.update(
        "active.md",
        "## :td:example.tenant.member Member\n\nCanonical prose.",
    );
    index.update(
        "archived.md",
        &typed(
            "superseded",
            "## :td:example.tenant.member Member\n\nArchived prose.",
        ),
    );
    index.update("consumer.md", "Use :tr:example.tenant.member.");
    assert!(index.term("example.tenant.member").is_none());
    assert!(index
        .diagnostics("active.md")
        .iter()
        .any(|diagnostic| diagnostic.code == "duplicate-term-id"));
    assert!(index
        .diagnostics("archived.md")
        .iter()
        .any(|diagnostic| diagnostic.code == "duplicate-term-id"));
    assert!(!index.term_references("example.tenant.member")[0].resolved);
}

#[test]
fn ensure_terminal_typed_sources_do_not_supply_active_terms_or_usages() {
    for status in ["superseded", "deprecated", "rejected"] {
        let mut index = WorkspaceIndex::default();
        index.update(
            "archived.md",
            &typed(
                status,
                "## :td:example.tenant.member Member\n\nProse :tr:example.tenant.owner.",
            ),
        );
        index.update("consumer.md", "Use :tr:example.tenant.member.");
        assert!(index.terms(None, None).is_empty());
        let references = index.snapshot().term_references;
        assert_eq!(references.len(), 1);
        assert_eq!(references[0].source.path, "consumer.md");
        assert!(!references[0].resolved);
    }
}

#[test]
fn ensure_ordinary_sources_need_no_metadata_but_typed_metadata_stays_strict() {
    let mut index = WorkspaceIndex::default();
    index.update(
        "ordinary.md",
        "## :td:example.tenant.member Member\n\nCanonical prose.",
    );
    assert!(index.term("example.tenant.member").is_some());
    assert!(index.diagnostics("ordinary.md").is_empty());
    let invalid_typed = parse_document(
        "typed.md",
        "---\ntype: prd\n---\n\n## :td:example.tenant.owner Owner\n\nProse.",
    )
    .document;
    assert!(has_code(&invalid_typed, "invalid-frontmatter"));
}

#[test]
fn ensure_wrong_kind_term_references_report_errors_without_resolution() {
    let document =
        parse_document("consumer.md", ":tr:REQ-001 :tr:D1 :tr:ORD-PRD-001/REQ-001").document;
    assert_eq!(
        document
            .diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.code == "wrong-kind-reference")
            .count(),
        3
    );
    assert!(document
        .term_references
        .iter()
        .all(|reference| !reference.resolved));

    let document = parse_document(
        "typed.md",
        &typed("draft", "Use :rr:example.tenant.member."),
    )
    .document;
    assert!(has_code(&document, "wrong-kind-reference"));
}

#[test]
fn ensure_catalog_order_and_namespace_filters_are_deterministic() {
    let mut index = WorkspaceIndex::default();
    index.update(
        "z.md",
        "## :td:example.tenant.owner Same name\n\nOwner prose.\n\n## :td:example.tenant.member Same name\n\nMember prose.",
    );
    index.update(
        "a.md",
        "## :td:example.user.account Account\n\nAccount prose.\n\n## :td:example.tenantish.member Other\n\nOther prose.",
    );
    let ids =
        |terms: Vec<TermDeclaration>| terms.into_iter().map(|term| term.id).collect::<Vec<_>>();
    assert_eq!(
        ids(index.terms(None, None)),
        vec![
            "example.user.account",
            "example.tenantish.member",
            "example.tenant.member",
            "example.tenant.owner",
        ]
    );
    assert_eq!(
        ids(index.terms(None, Some("example.tenant"))),
        vec!["example.tenant.member", "example.tenant.owner"]
    );
    assert_eq!(index.terms(None, Some("example")).len(), 4);
    assert!(index.terms(None, Some("sam")).is_empty());
    assert!(index.terms(None, Some("example.ten")).is_empty());
    assert_eq!(index.terms(Some("z.md"), None).len(), 2);
    assert!(index.terms(Some("missing.md"), None).is_empty());
}

#[test]
fn ensure_term_graph_uses_real_source_identity_and_lowercase_global_ids() {
    let mut index = WorkspaceIndex::default();
    index.update(
        "concepts/member.md",
        "## :td:example.tenant.member Member\n\nCanonical prose.",
    );
    index.update("notes.md", "Use :tr:example.tenant.member.");
    index.update("spec.md", &typed("draft", "Use :tr:example.tenant.member."));
    let (nodes, edges) = index.graph();
    assert_eq!(nodes["example.tenant.member"].node_type, NodeType::Term);
    assert_eq!(
        nodes["source:concepts/member.md"].node_type,
        NodeType::SourceFile
    );
    assert_eq!(nodes["source:notes.md"].node_type, NodeType::SourceFile);
    assert_eq!(nodes["ORD-PRD-001"].node_type, NodeType::Document);
    assert!(edges.iter().any(|edge| {
        edge.source == "source:notes.md"
            && edge.target == "example.tenant.member"
            && edge.edge_type == "references"
            && edge.uri.as_deref() == Some("notes.md")
            && edge.range.is_some()
    }));
    assert!(edges.iter().any(|edge| {
        edge.source == "ORD-PRD-001"
            && edge.target == "example.tenant.member"
            && edge.edge_type == "references"
    }));
    assert!(index
        .graph_query("example.tenant.member", 1, 20, "both")
        .is_ok());
    assert!(index
        .graph_query("EXAMPLE.TENANT.MEMBER", 1, 20, "both")
        .is_err());
    assert_eq!(
        index.symbol_at("notes.md", Position::new(0, 12)),
        Some("example.tenant.member".into())
    );
    assert_eq!(
        index.symbol_at("concepts/member.md", Position::new(0, 10)),
        Some("example.tenant.member".into())
    );
}

#[test]
fn ensure_discovery_predicate_supports_unsaved_paths_and_shared_boundaries() {
    let root = Path::new("/workspace");
    let config = WorkspaceConfig {
        workspace: WorkspaceBoundary {
            includes: vec!["docs".into()],
            excludes: vec!["docs/private/**".into()],
        },
    };
    for path in [
        "/workspace/docs/new.MD",
        "docs/new.md",
        "docs/concepts/member.md",
    ] {
        assert!(workspace_path_included(root, Path::new(path), &config));
    }
    for path in [
        "/elsewhere/docs/new.md",
        "notes.md",
        "docs/private/new.md",
        "docs/.hidden/new.md",
        "docs/node_modules/new.md",
        "docs/target/new.md",
        "docs/new.markdown",
        "../docs/new.md",
    ] {
        assert!(!workspace_path_included(root, Path::new(path), &config));
    }
}

#[test]
fn ensure_excluded_canonical_sources_cannot_resolve_discovered_references() {
    let workspace = TermWorkspace::new();
    let root = &workspace.0;
    fs::create_dir_all(root.join("docs/private")).expect("directories");
    fs::write(
        root.join("docs/private/member.md"),
        "## :td:example.tenant.member Member\n\nCanonical prose.",
    )
    .expect("canonical page");
    fs::write(
        root.join("docs/consumer.MD"),
        "Use :tr:example.tenant.member.",
    )
    .expect("consumer");
    let config = WorkspaceConfig {
        workspace: WorkspaceBoundary {
            includes: vec!["docs".into()],
            excludes: vec!["docs/private/**".into()],
        },
    };
    let mut index = WorkspaceIndex::new(config.clone());
    for path in discover_markdown(root, &config) {
        let relative = path.strip_prefix(root).expect("relative path");
        index.update(relative, &fs::read_to_string(&path).expect("source"));
    }
    assert!(index.term("example.tenant.member").is_none());
    let references = index.term_references("example.tenant.member");
    assert_eq!(references.len(), 1);
    assert!(!references[0].resolved);
    assert!(index
        .diagnostics("docs/consumer.MD")
        .iter()
        .any(|diagnostic| diagnostic.code == "unknown-term-reference"));
}

#[test]
fn ensure_shared_semantic_fixture_matches_catalog_references_and_legacy_requirements() {
    let fixture: serde_json::Value =
        serde_json::from_str(include_str!("../../../fixtures/m16t/terminology.json"))
            .expect("shared fixture");
    let documents: Vec<WorkspaceDocumentInput> =
        serde_json::from_value(fixture["documents"].clone()).expect("document inputs");
    let index = WorkspaceIndex::from_documents(&documents).expect("workspace");
    let snapshot = index.snapshot();
    let ids = snapshot
        .term_declarations
        .iter()
        .map(|declaration| declaration.id.clone())
        .collect::<Vec<_>>();
    let expected: Vec<String> =
        serde_json::from_value(fixture["expected_term_ids"].clone()).expect("expected IDs");
    assert_eq!(ids, expected);
    let paths = index
        .term_references("example.tenant.member")
        .iter()
        .map(|reference| reference.source.path.clone())
        .collect::<Vec<_>>();
    let expected_paths: Vec<String> =
        serde_json::from_value(fixture["expected_member_reference_paths"].clone())
            .expect("expected paths");
    assert_eq!(paths, expected_paths);
    assert_eq!(
        index
            .term("example.tenant.member")
            .expect("member")
            .preferred_term,
        "Tenant member"
    );
    assert!(snapshot
        .term_references
        .iter()
        .all(|reference| reference.resolved));
    assert_eq!(snapshot.declarations.len(), 1);
    assert_eq!(snapshot.declarations[0].code, "REQ-001");
    assert!(snapshot.diagnostics.values().all(Vec::is_empty));
}

#[cfg(unix)]
#[test]
fn ensure_discovery_predicate_rejects_existing_symlink_parents() {
    let workspace = TermWorkspace::new();
    let outside = TermWorkspace::new();
    std::os::unix::fs::symlink(&outside.0, workspace.0.join("linked")).expect("symlink fixture");
    assert!(!workspace_path_included(
        &workspace.0,
        &workspace.0.join("linked/new.md"),
        &WorkspaceConfig::default()
    ));
    assert!(discover_markdown(&workspace.0, &WorkspaceConfig::default()).is_empty());
}

#[test]
fn ensure_term_markers_require_an_immediate_id_without_unicode_panics() {
    for gap in [" ", "\t", "\u{2003}\u{2003}"] {
        let declaration = parse_document(
            "bad.md",
            &format!("## :td:{gap}a.b.c Name\n\nDefinition.\n"),
        )
        .document;
        assert!(declaration.term_declarations.is_empty());
        assert!(declaration
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "invalid-term-id"));
        let reference = parse_document("bad.md", &format!("Use :tr:{gap}a.b.c.\n")).document;
        assert!(reference
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "invalid-term-reference"));
        assert!(reference
            .term_references
            .iter()
            .all(|reference| !valid_term_id(&reference.id)));
    }
}

#[test]
fn ensure_empty_headings_end_canonical_definition_sections() {
    let source = "## :td:a.b.c Name\n\n##\n\nUnrelated prose.\n";
    let document = parse_document("concept.md", source).document;
    assert!(document
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "empty-term-definition"));
    assert_eq!(document.term_declarations[0].definition, "\n");
    let mut index = WorkspaceIndex::default();
    index.update("concept.md", source);
    assert!(index.term("a.b.c").is_none());
}

#[test]
fn ensure_undefined_reference_style_links_keep_live_term_references() {
    let source = "## :td:a.b.c Name\n\nDefinition.\n\nSee [:tr:a.b.c].\n\nSee [:tr:a.b.c][].\n\nSee [:tr:a.b.c][missing].\n\nHidden [:tr:a.b.c][safe].\n\n[safe]: /destination\n";
    let mut index = WorkspaceIndex::default();
    index.update("concept.md", source);
    let references = index.term_references("a.b.c");
    assert_eq!(references.len(), 3);
    assert!(references.iter().all(|reference| reference.resolved));
    for reference in &references {
        assert_eq!(slice(source, &reference.source.range), ":tr:a.b.c");
    }
    assert!(index.diagnostics("concept.md").is_empty());
}

#[test]
fn ensure_defined_reference_links_use_unicode_casefolded_labels() {
    let source = "Hidden [:tr:a.b.c][Straße].\n\n[STRASSE]: /destination\n";
    let document = parse_document("links.md", source).document;
    assert!(document.term_references.is_empty());
    assert!(document.diagnostics.is_empty());
}

#[test]
fn ensure_preferred_term_labels_exclude_authored_heading_attributes() {
    let source = "## :td:a.b.c Tenant **member** {#td--a.b.c .term}\n\nDefinition.\n";
    let mut index = WorkspaceIndex::default();
    index.update("concept.md", source);
    let term = index.term("a.b.c").expect("canonical term");
    assert_eq!(term.preferred_term, "Tenant member");
    assert_eq!(
        term.heading_markdown,
        "Tenant **member** {#td--a.b.c .term}"
    );
    assert_eq!(term.heading_level, 2);
}

#[test]
fn ensure_setext_reference_headings_expose_authoritative_presentation_ranges() {
    let source = "## :td:a.b.c Name\n\nDefinition.\n\nWorking with :tr:a.b.c\nand another line\n=====================\n";
    let document = parse_document("concept.md", source).document;
    let heading = document.term_references[0]
        .heading
        .as_ref()
        .expect("reference heading structure");
    assert_eq!(heading.level, 1);
    assert_eq!(
        slice(source, &heading.content_range),
        "Working with :tr:a.b.c\nand another line"
    );
    assert!(slice(source, &heading.range).ends_with("====================="));
}

#[test]
fn ensure_multiline_setext_declarations_preserve_heading_semantics() {
    for (underline, level) in [("=====", 1), ("-----", 2)] {
        let source = format!(":td:a.b.c Tenant\nmember\n{underline}\n\nDefinition.\n");
        let mut index = WorkspaceIndex::default();
        index.update("concept.md", &source);
        let term = index.term("a.b.c").expect("canonical Setext term");
        assert_eq!(term.heading_level, level);
        assert_eq!(term.preferred_term, "Tenant member");
        assert_eq!(term.heading_markdown, "Tenant\nmember");
        assert!(slice(&source, &term.heading_range).ends_with(underline));
    }
}

#[test]
fn ensure_escaped_invalid_ids_are_not_normalized_or_prefix_matched() {
    for reference in [r":tr:a.b.c\_extra", r":tr:a\.b.c", r":tr:a.b.c\/extra"] {
        let document = parse_document("bad.md", reference).document;
        assert!(document
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "invalid-term-reference"));
        assert!(document
            .term_references
            .iter()
            .all(|reference| !valid_term_id(&reference.id)));
    }
    let literal = parse_document("literal.md", r"\:tr:a.b.c").document;
    assert!(literal.term_references.is_empty());
    assert!(literal.diagnostics.is_empty());
}
