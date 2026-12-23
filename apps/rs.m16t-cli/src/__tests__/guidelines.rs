use super::*;

const ENGINEERING: &str = include_str!("../../../../fixtures/guidelines/engineering.md");
const WEB: &str = include_str!("../../../../fixtures/guidelines/web.md");
const PHONE: &str = include_str!("../../../../fixtures/guidelines/phone.md");

fn workspace() -> TempWorkspace {
    let workspace = TempWorkspace::new();
    workspace.write("docs/engineering.md", ENGINEERING);
    workspace.write("docs/web.md", WEB);
    workspace.write("docs/phone.md", PHONE);
    workspace
}

fn rules(workspace: &TempWorkspace, arguments: &[&str]) -> Output {
    Command::new(cli_executable())
        .arg("rules")
        .args(arguments)
        .arg("--workspace")
        .arg(workspace.path())
        .arg("--json")
        .output()
        .unwrap()
}

/// Given mixed-case type metadata and case-insensitive document-list filters
/// When CLI discovery queries the workspace
/// Then response types are lowercase while document IDs preserve authored case
#[test]
fn ensure_document_discovery_returns_lowercase_types() {
    // Arrange
    let workspace = TempWorkspace::new();
    workspace.write(
        "docs/engineering.md",
        &ENGINEERING.replace("type: guide-eng", "type: GuIdE-EnG"),
    );
    // Act / Assert
    for filter in ["guide-eng", "GUIDE-ENG", "GuIdE-EnG"] {
        let output = run_query(&workspace, &["documents", "--type", filter]);
        let response = parse_json(&output);
        assert!(output.status.success(), "{response}");
        assert_eq!(response["type"], "guide-eng");
        assert_eq!(response["documents"][0]["type"], "guide-eng");
        assert_eq!(response["documents"][0]["id"], "team_python_style");
    }
}

/// Given a real CLI workspace with project-owned guideline IDs
/// When validation, collection, document discovery, and graph queries run
/// Then all adapters agree on rule identities and device/global applicability
#[test]
fn ensure_guidelines_validate_collect_and_resolve_through_the_cli() {
    // Arrange
    let workspace = workspace();
    // Act
    let validation = run_validate(&workspace);
    let collection = rules(&workspace, &["--device", "phone"]);
    let listing = run_query(&workspace, &["documents", "--type", "guide-design"]);
    let graph = run_query(&workspace, &["guide-ux-web-001/R001"]);
    let document = run_query(
        &workspace,
        &["document", "team_python_style", "--kind", "rule"],
    );
    // Assert
    assert!(validation.status.success(), "{:?}", parse_json(&validation));
    assert!(collection.status.success());
    assert_eq!(
        parse_json(&collection)["rules"].as_array().unwrap().len(),
        3
    );
    assert_eq!(
        parse_json(&listing)["documents"].as_array().unwrap().len(),
        2
    );
    assert!(parse_json(&graph)["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .any(|node| node["node_type"] == "Rule"));
    assert!(document.status.success());
    assert!(!rules(&workspace, &["--device", "mobile"]).status.success());
    assert!(!rules(&workspace, &["--type", "prd"]).status.success());
}

/// Given concurrent writes to one guideline and existing code gaps
/// When the CLI allocator appends rules under its document lock
/// Then codes are unique, no existing rule is lost, and output validates
#[test]
fn ensure_concurrent_rule_allocation_is_atomic_and_preserves_gaps() {
    // Arrange
    let workspace = workspace();
    let path = workspace.path().to_path_buf();
    // Act
    let handles: Vec<_> = (0..4).map(|number| {
        let path = path.clone();
        std::thread::spawn(move || {
            let request = serde_json::json!({"target":{"path":"docs/engineering.md","scope":"guide-eng"},"rule":{"title":format!("Rule {number}"),"body":"Preserve useful behavior."}});
            let output = Command::new(cli_executable()).args(["write", "rule", "--workspace"]).arg(path)
                .arg("--request").arg(request.to_string()).output().unwrap();
            assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stdout));
            parse_json(&output)["code"].as_str().unwrap().to_string()
        })
    }).collect();
    let mut codes: Vec<_> = handles
        .into_iter()
        .map(|handle| handle.join().unwrap())
        .collect();
    codes.sort();
    // Assert
    assert_eq!(codes, ["R005", "R006", "R007", "R008"]);
    let updated = fs::read_to_string(workspace.path().join("docs/engineering.md")).unwrap();
    assert!(updated.starts_with(ENGINEERING.trim_end()));
    assert!(run_validate(&workspace).status.success());
}

/// Given an invalid rule request, scope mismatch, or path escape
/// When the CLI writer validates the request
/// Then it rejects the mutation and leaves the source untouched
#[test]
fn ensure_invalid_rule_writes_leave_the_source_unchanged() {
    // Arrange
    let workspace = workspace();
    let requests = [
        serde_json::json!({"target":{"path":"docs/engineering.md","scope":"guide-design"},"rule":{"title":"New","body":"Body"}}),
        serde_json::json!({"target":{"path":"docs/engineering.md","scope":"guide-eng"},"rule":{"title":"New","body":":rc:R006 Hidden"}}),
        serde_json::json!({"target":{"path":"../outside.md","scope":"guide-eng"},"rule":{"title":"New","body":"Body"}}),
        serde_json::json!({"target":{"path":"docs/engineering.md","scope":"guide-eng","sectionPrefix":"1"},"rule":{"title":"New","body":"Body"}}),
    ];
    // Act / Assert
    for request in requests {
        assert!(!run_write(&workspace, "rule", &request.to_string())
            .status
            .success());
        assert_eq!(
            fs::read_to_string(workspace.path().join("docs/engineering.md")).unwrap(),
            ENGINEERING
        );
    }
}

/// Given guideline device metadata in an existing block array
/// When a validated metadata patch changes its device
/// Then the old block entries are replaced and invalid devices are rejected
#[test]
fn ensure_guideline_device_metadata_patch_is_validated() {
    // Arrange
    let workspace = workspace();
    let request = serde_json::json!({"targets":[{"path":"docs/phone.md","scope":"guide-design"}],"metadata":{"device":["web"]}});
    // Act
    let response = run_write(&workspace, "meta", &request.to_string());
    let after = fs::read_to_string(workspace.path().join("docs/phone.md")).unwrap();
    let invalid = run_write(
        &workspace,
        "meta",
        &request.to_string().replace("[\"web\"]", "[]"),
    );
    // Assert
    assert!(response.status.success(), "{:?}", parse_json(&response));
    assert!(after.contains("device: [\"web\"]"));
    assert!(!after.contains("  - phone"));
    assert!(!invalid.status.success());
    assert_eq!(
        fs::read_to_string(workspace.path().join("docs/phone.md")).unwrap(),
        after
    );
}

/// Given a symlink to a guideline outside the CLI workspace
/// When the rule writer resolves the target
/// Then it rejects the escape before modifying either file
#[cfg(unix)]
#[test]
fn ensure_rule_writer_rejects_symlink_escape() {
    // Arrange
    let workspace = workspace();
    let outside = TempWorkspace::new();
    outside.write("guide.md", ENGINEERING);
    std::os::unix::fs::symlink(
        outside.path().join("guide.md"),
        workspace.path().join("escape.md"),
    )
    .unwrap();
    let request = serde_json::json!({"target":{"path":"escape.md","scope":"guide-eng"},"rule":{"title":"New","body":"Body"}});
    // Act
    let response = run_write(&workspace, "rule", &request.to_string());
    // Assert
    assert!(!response.status.success());
    assert_eq!(
        fs::read_to_string(outside.path().join("guide.md")).unwrap(),
        ENGINEERING
    );
}
