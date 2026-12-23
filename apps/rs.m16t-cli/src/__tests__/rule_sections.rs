use super::*;

const SECTIONS: &str = include_str!("../../../../fixtures/guidelines/sections.md");

/// Given nested guideline sections in a real CLI workspace
/// When validation, document queries, and filtered collection run
/// Then they agree on independent rule identities, section ancestry, and introductions
#[test]
fn ensure_cli_exposes_section_catalog_and_collected_rule_context() {
    // Arrange
    let workspace = TempWorkspace::new();
    workspace.write("docs/sections.md", SECTIONS);
    // Act
    let validation = run_validate(&workspace);
    let document = run_query(
        &workspace,
        &["document", "guide-sections-sample", "--kind", "rule"],
    );
    let collection = Command::new(cli_executable())
        .args([
            "rules",
            "--type",
            "guide-eng",
            "--device",
            "phone",
            "--workspace",
        ])
        .arg(workspace.path())
        .output()
        .unwrap();
    let document = parse_json(&document);
    let collection = parse_json(&collection);
    // Assert
    assert!(validation.status.success(), "{:?}", parse_json(&validation));
    assert_eq!(document["rule_sections"].as_array().unwrap().len(), 5);
    assert_eq!(
        document["declarations"][0]["qualified_id"],
        "GUIDE-SECTIONS-SAMPLE/R001"
    );
    assert_eq!(document["declarations"][0]["rule_section"], "1.1");
    assert_eq!(collection["rules"].as_array().unwrap().len(), 4);
    assert_eq!(
        collection["rules"][0]["sections"][0]["introduction"],
        "Applies to all automated tests."
    );
    assert_eq!(collection["rules"][0]["sections"][1]["code"], "1.1");
}

/// Given concurrent insertions targeting different sections in one file
/// When the CLI allocator takes its document lock
/// Then codes are allocated globally and each rule remains in its requested section
#[test]
fn ensure_concurrent_section_insertions_keep_global_rule_codes() {
    // Arrange
    let workspace = TempWorkspace::new();
    workspace.write("docs/sections.md", SECTIONS);
    let path = workspace.path().to_path_buf();
    // Act
    let handles: Vec<_> = ["1.1", "1.2", "2", "1.1"].into_iter().map(|section| {
        let path = path.clone();
        std::thread::spawn(move || {
            let request = serde_json::json!({"target":{"path":"docs/sections.md","scope":"guide-eng","sectionPrefix":section},"rule":{"title":"New obligation","body":"Preserve the expected behavior."}});
            let output = Command::new(cli_executable()).args(["write", "rule", "--workspace"]).arg(path).arg("--request").arg(request.to_string()).output().unwrap();
            assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stdout));
            (parse_json(&output)["code"].as_str().unwrap().to_string(), section)
        })
    }).collect();
    let allocated: Vec<_> = handles
        .into_iter()
        .map(|handle| handle.join().unwrap())
        .collect();
    let updated = fs::read_to_string(workspace.path().join("docs/sections.md")).unwrap();
    let parsed = m16t_core::parse_document("docs/sections.md", &updated).document;
    // Assert
    let mut codes: Vec<_> = allocated.iter().map(|(code, _)| code.as_str()).collect();
    codes.sort();
    assert_eq!(codes, ["R007", "R008", "R009", "R010"]);
    for (code, section) in allocated {
        assert_eq!(
            parsed
                .declarations
                .iter()
                .find(|rule| rule.code == code)
                .unwrap()
                .rule_section
                .as_deref(),
            Some(section)
        );
    }
    assert!(run_validate(&workspace).status.success());
}

/// Given a sectioned guideline and ambiguous or nonexistent section selections
/// When the CLI writer receives a rule request
/// Then it fails without changing the guideline or inserting an unscoped rule
#[test]
fn ensure_invalid_section_targets_leave_guidelines_unchanged() {
    // Arrange
    let workspace = TempWorkspace::new();
    workspace.write("docs/sections.md", SECTIONS);
    let requests = [
        serde_json::json!({"target":{"path":"docs/sections.md","scope":"guide-eng"},"rule":{"title":"New","body":"Body"}}),
        serde_json::json!({"target":{"path":"docs/sections.md","scope":"guide-eng","sectionPrefix":"99"},"rule":{"title":"New","body":"Body"}}),
        serde_json::json!({"target":{"path":"docs/sections.md","scope":"guide-eng","sectionPrefix":"1.1"},"rule":{"title":"New","body":"## Outside the selected section"}}),
    ];
    // Act / Assert
    for request in requests {
        assert!(!run_write(&workspace, "rule", &request.to_string())
            .status
            .success());
        assert_eq!(
            fs::read_to_string(workspace.path().join("docs/sections.md")).unwrap(),
            SECTIONS
        );
    }
}
