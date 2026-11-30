use super::*;

fn metadata() -> &'static str {
    "---\nid: TEN-PRD-001\ntype: prd\ntitle: Tenant\nversion: 1.0.0\nowner: team\nupdated_at: 2025-01-01\nstatus: draft\n---\n"
}

fn table(code: &str) -> String {
    format!("| :rt:Code | Requirement | Reasoning | Priority | Acceptance criteria | Status |\n| --- | --- | --- | --- | --- | --- |\n| {code} | Keep an owner | Accountability | must | Owner remains | proposed |\n")
}

/// Given sibling scoped tables at any supported uniform heading depth
/// And excluded examples and unrelated tables precede the selected table
/// When validation, discovery, graph queries and insertion run
/// Then they agree on scope and only the selected table changes
#[test]
fn ensure_uniform_depths_share_ownership_and_preserve_source() {
    // Arrange
    for depth in 1..=6 {
        for container in [false, true] {
            if container && depth <= 2 {
                continue;
            }
            let workspace = TempWorkspace::new();
            let heading = "#".repeat(depth);
            let first = table("REQ-3.1-001");
            let second = table("REQ-3.2-001");
            let source = format!(
                "{}\n```markdown\n## :rcs:99 - Example\n{}\n```\n\n| Label | Value |\n| --- | --- |\n| unrelated | untouched |\n\n{}\n{heading} :rcs:3.1 - Tenant Foundation\n\n{first}\n{heading} :rcs:3.2 - Membership\n\n{second}\n{heading} Other\n\nUnrelated trailing content.\n",
                metadata(), table("REQ-99-001"), if container { "## Requirements" } else { "" }
            );
            workspace.write("docs/tenant.md", &source);
            let request = r#"{"target":{"path":"docs/tenant.md","scope":"prd","sectionPrefix":"3.1"},"requirement":{"text":"Rename tenant","reasoning":"Owners need control"}}"#;

            // Act
            let validation = run_validate(&workspace);
            let listing = parse_json(&run_requirements(&workspace, &["list", "docs/tenant.md"]));
            let graph = run_query(&workspace, &["TEN-PRD-001/REQ-3.1-001"]);
            let output = run_write(&workspace, "requirement", request);
            let response = parse_json(&output);
            let second_request =
                request.replace("\"sectionPrefix\":\"3.1\"", "\"sectionPrefix\":\"3.2\"");
            let second_output = run_write(&workspace, "requirement", &second_request);
            let updated = fs::read_to_string(workspace.path().join("docs/tenant.md")).unwrap();

            // Assert
            assert!(
                validation.status.success(),
                "{}",
                String::from_utf8_lossy(&validation.stdout)
            );
            assert_eq!(listing["sections"].as_array().unwrap().len(), 2);
            assert_eq!(listing["sections"][0]["prefix"], "3.1");
            assert_eq!(listing["sections"][0]["title"], "Tenant Foundation");
            assert_eq!(listing["requirements"][0]["section_prefix"], "3.1");
            assert_eq!(listing["tables"][1]["section_prefix"], "3.2");
            assert!(graph.status.success());
            let graph = parse_json(&graph);
            assert!(graph["nodes"]
                .as_array()
                .unwrap()
                .iter()
                .any(|node| node["id"] == "TEN-PRD-001/REQ-3.1-001"));
            assert!(graph["edges"]
                .as_array()
                .unwrap()
                .iter()
                .any(|edge| edge["edge_type"] == "contains"
                    && edge["target"] == "TEN-PRD-001/REQ-3.1-001"));
            assert!(output.status.success(), "{response}");
            assert_eq!(response["code"], "REQ-3.1-002");
            let row = "| REQ-3.1-002 | Rename tenant | Owners need control | should |  | draft |\n";
            assert!(second_output.status.success());
            assert_eq!(parse_json(&second_output)["code"], "REQ-3.2-002");
            let expected = source
                .replacen(&first, &format!("{first}{row}"), 1)
                .replacen(
                    &second,
                    &format!("{second}{}", row.replace("3.1-002", "3.2-002")),
                    1,
                );
            assert_eq!(updated, expected);
            assert!(run_validate(&workspace).status.success());
        }
    }
}

/// Given mixed depths, mixed modes, duplicate prefixes or an intervening heading
/// When validation and insertion run
/// Then actionable diagnostics reject the layout without changing its contents
#[test]
fn ensure_invalid_layouts_block_writes_without_changes() {
    // Arrange
    let first = table("REQ-3.1-001");
    let second = table("REQ-3.2-001");
    let cases = [
        (
            format!("### :rcs:3.1 - Foundation\n\n{first}\n## :rcs:3.2 - Membership\n\n{second}"),
            "mixed-requirement-section-depth",
        ),
        (
            format!(
                "## Requirements\n\n{}\n### :rcs:3.1 - Foundation\n\n{first}",
                table("REQ-001")
            ),
            "mixed-requirement-modes",
        ),
        (
            format!("### :rcs:3.1 - Foundation\n\n#### Details\n\n{first}"),
            "unowned-requirement-table",
        ),
        (
            format!("### :rcs:3.1 - Foundation\n\n{first}\n### :rcs:3.1 - Duplicate\n\n{first}"),
            "duplicate-requirement-section-prefix",
        ),
        (
            format!("### :rcs:3.1 - Foundation\n\n{first}\n{second}"),
            "multiple-requirement-tables",
        ),
        (
            format!("### :rcs:3.1 - Foundation\n\n{}", table("REQ-3.2-001")),
            "requirement-code-prefix-mismatch",
        ),
        (
            format!("### :rcs:3.1 - Foundation\n\n{first}\n### Other\n\n{second}"),
            "unowned-requirement-table",
        ),
    ];
    for (body, diagnostic) in cases {
        let workspace = TempWorkspace::new();
        let source = format!("{}\n{body}", metadata());
        workspace.write("docs/tenant.md", &source);
        let request = r#"{"target":{"path":"docs/tenant.md","scope":"prd","sectionPrefix":"3.1"},"requirement":{"text":"Rename tenant","reasoning":"Owners need control"}}"#;

        // Act
        let validation = run_validate(&workspace);
        let output = run_write(&workspace, "requirement", request);

        // Assert
        assert!(!validation.status.success());
        assert!(
            String::from_utf8_lossy(&validation.stdout).contains(diagnostic),
            "{}",
            String::from_utf8_lossy(&validation.stdout)
        );
        assert!(!output.status.success());
        assert_eq!(parse_json(&output)["error"]["code"], "document-validation");
        assert_eq!(
            fs::read_to_string(workspace.path().join("docs/tenant.md")).unwrap(),
            source
        );
    }
}

/// Given a scoped section with an empty table and no final newline
/// When insertion selects its table ordinal without a prefix
/// Then the allocator inserts into the parsed table and preserves CRLF content
#[test]
fn ensure_empty_tables_support_ordinal_selection_and_crlf() {
    // Arrange
    let workspace = TempWorkspace::new();
    let source = format!("{}\n### :rcs:3.1 - Foundation\n\n| :rt:Code | Requirement | Reasoning |\n| --- | --- | --- |", metadata()).replace('\n', "\r\n");
    workspace.write("docs/tenant.md", &source);
    let request = r#"{"target":{"path":"docs/tenant.md","scope":"prd","tableOrdinal":1},"requirement":{"text":"Rename tenant","reasoning":"Owners need control"}}"#;

    // Act
    let output = run_write(&workspace, "requirement", request);
    let updated = fs::read_to_string(workspace.path().join("docs/tenant.md")).unwrap();

    // Assert
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    assert_eq!(parse_json(&output)["code"], "REQ-3.1-001");
    assert!(updated.starts_with(&source));
    assert!(!updated.replace("\r\n", "").contains('\n'));
    assert!(run_validate(&workspace).status.success());
}
