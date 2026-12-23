use serde_json::Value;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

#[path = "../src/__tests__/guidelines.rs"]
mod guidelines;

#[path = "../src/__tests__/rule_sections.rs"]
mod rule_sections;

#[path = "../src/__tests__/scoped_requirements.rs"]
mod scoped_requirements;

static NEXT_WORKSPACE_ID: AtomicUsize = AtomicUsize::new(0);

struct TempWorkspace {
    root: PathBuf,
}

impl TempWorkspace {
    fn new() -> Self {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock")
            .as_nanos();
        let sequence = NEXT_WORKSPACE_ID.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!(
            "m16t-cli-e2e-{}-{timestamp}-{sequence}",
            std::process::id()
        ));
        fs::create_dir_all(&root).expect("create temporary workspace");
        Self { root }
    }

    fn write(&self, relative_path: &str, content: &str) {
        let path = self.root.join(relative_path);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("create document directory");
        }
        fs::write(path, content).expect("write document");
    }

    fn path(&self) -> &Path {
        &self.root
    }
}

impl Drop for TempWorkspace {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn cli_executable() -> PathBuf {
    std::env::var_os("M16T_TEST_CLI_PATH")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_BIN_EXE_m16t")))
}

fn run_query(workspace: &TempWorkspace, arguments: &[&str]) -> Output {
    Command::new(cli_executable())
        .args(["query"])
        .args(arguments)
        .args(["--workspace"])
        .arg(workspace.path())
        .arg("--json")
        .output()
        .expect("run m16t query")
}

fn run_validate_with_args(workspace: &TempWorkspace, arguments: &[&str]) -> Output {
    Command::new(cli_executable())
        .args(["validate"])
        .args(arguments)
        .args(["--workspace"])
        .arg(workspace.path())
        .arg("--json")
        .output()
        .expect("run m16t validate")
}

fn run_validate(workspace: &TempWorkspace) -> Output {
    run_validate_with_args(workspace, &[])
}

fn run_requirements(workspace: &TempWorkspace, arguments: &[&str]) -> Output {
    Command::new(cli_executable())
        .args(["requirements", "--workspace"])
        .arg(workspace.path())
        .args(arguments)
        .arg("--json")
        .output()
        .expect("run m16t requirements")
}

fn run_validate_stdin(workspace: &TempWorkspace, path: &str, content: &str) -> Output {
    let mut child = Command::new(cli_executable())
        .args(["validate", "document", path, "--stdin", "--workspace"])
        .arg(workspace.path())
        .arg("--json")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("spawn m16t validate");
    child
        .stdin
        .take()
        .expect("stdin pipe")
        .write_all(content.as_bytes())
        .expect("write candidate document");
    child.wait_with_output().expect("wait for m16t validate")
}

fn parse_json(output: &Output) -> Value {
    serde_json::from_slice(&output.stdout).expect("parse CLI JSON output")
}

#[test]
fn workspace_selection_supports_absolute_relative_and_default_directories() {
    let projects = TempWorkspace::new();
    projects.write("a/only-a.md", "# Project A\n");
    projects.write("b/only-b.md", "# Project B\n");
    let a = projects.path().join("a");
    let b = projects.path().join("b");

    let validate = |cwd: &Path, args: &[&std::ffi::OsStr]| {
        let output = Command::new(cli_executable())
            .current_dir(cwd)
            .args(args)
            .output()
            .expect("run m16t validate");
        assert!(output.status.success(), "{output:?}");
        parse_json(&output)
    };
    let flag = std::ffi::OsStr::new("--workspace");
    let subcommand = std::ffi::OsStr::new("validate");

    let from_a = validate(&a, &[subcommand]);
    let from_b = validate(&b, &[subcommand]);
    assert_eq!(from_a["summary"]["files"], 1);
    assert_eq!(from_a["files"][0]["path"], "only-a.md");
    assert_eq!(from_b["summary"]["files"], 1);
    assert_eq!(from_b["files"][0]["path"], "only-b.md");
    assert_eq!(validate(&a, &[flag, b.as_os_str(), subcommand]), from_b);
    assert_eq!(
        validate(&a, &[subcommand, flag, std::ffi::OsStr::new("../b")]),
        from_b
    );
}

#[test]
fn workspace_selection_uses_selected_settings_and_document_paths() {
    let projects = TempWorkspace::new();
    projects.write("a/m16t.toml", "[workspace]\nexcludes = [\"spec.md\"]\n");
    projects.write("a/spec.md", "---\ntype: prd\n---\n");
    projects.write("b/m16t.toml", "[workspace]\nincludes = [\"spec.md\"]\n");
    projects.write("b/spec.md", "# Selected document\n");
    projects.write("b/excluded.md", "---\ntype: prd\n---\n");

    let validate = |args: &[&str]| {
        Command::new(cli_executable())
            .current_dir(projects.path().join("a"))
            .args(["--workspace", "../b", "validate"])
            .args(args)
            .output()
            .expect("run m16t validate")
    };
    let output = validate(&[]);
    assert!(output.status.success(), "{output:?}");
    let response = parse_json(&output);
    assert_eq!(response["summary"]["files"], 1);
    assert_eq!(response["files"][0]["path"], "spec.md");

    let output = validate(&["document", "spec.md"]);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(parse_json(&output)["scope"], "document");

    projects.write("b/m16t.toml", "[workspace\n");
    let output = validate(&[]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(parse_json(&output)["error"]["code"], "workspace-config");
}

#[test]
fn workspace_selection_rejects_missing_directories_and_regular_files() {
    let workspace = TempWorkspace::new();
    workspace.write("file.md", "# Not a directory\n");

    for invalid in ["missing", "file.md"] {
        let output = Command::new(cli_executable())
            .current_dir(workspace.path())
            .args(["validate", "--workspace", invalid])
            .output()
            .expect("run m16t validate");
        assert_eq!(output.status.code(), Some(2), "{output:?}");
        assert_eq!(parse_json(&output)["error"]["code"], "invalid-workspace");
    }
}

#[test]
fn workspace_selection_rejects_document_targets_outside_the_selected_directory() {
    let projects = TempWorkspace::new();
    projects.write("a/spec.md", "# Outside document\n");
    projects.write("b/spec.md", "# Inside document\n");

    for outside in [
        PathBuf::from("../a/spec.md"),
        projects.path().join("a/spec.md"),
    ] {
        let output = Command::new(cli_executable())
            .current_dir(projects.path().join("a"))
            .args(["--workspace", "../b", "validate", "document"])
            .arg(outside)
            .output()
            .expect("run m16t validate");
        assert_eq!(output.status.code(), Some(2), "{output:?}");
        assert_eq!(parse_json(&output)["error"]["code"], "invalid-path");
    }
}

fn order_document() -> &'static str {
    "---\nid: ORD-PRD-001\ntype: prd\ntitle: Order\nversion: 1.0.0\nowner: team\nupdated_at: 2025-01-01\nstatus: draft\n---\n\n# Checkout :rc:REQ-001\n\nThe team will use an external provider. :dc:D1\n"
}

/// Given a workspace with a requirement and a referencing document
/// When the graph query is executed for the requirement
/// Then the CLI returns the target and its complete bounded relationships
#[test]
fn ensure_graph_query_returns_target_relationships() {
    // Arrange
    let workspace = TempWorkspace::new();
    workspace.write("docs/order.md", order_document());
    workspace.write(
        "docs/business.md",
        "---\nid: ORD-BRD-001\ntype: brd\ntitle: Business\nversion: 1.0.0\nowner: team\nupdated_at: 2025-01-01\nstatus: draft\ndepends_on: [ORD-PRD-001]\n---\n\nThis implements :rr:ORD-PRD-001/REQ-001.\n",
    );

    // Act
    let output = run_query(
        &workspace,
        &["ORD-PRD-001/REQ-001", "--direction", "both", "--depth", "1"],
    );
    let response = parse_json(&output);

    // Assert
    assert!(output.status.success());
    assert_eq!(response["ok"], true);
    assert_eq!(response["target_id"], "ORD-PRD-001/REQ-001");
    assert!(response["nodes"]
        .as_array()
        .expect("nodes array")
        .iter()
        .any(|node| node["id"] == "ORD-PRD-001/REQ-001"));
    assert!(response["edges"]
        .as_array()
        .expect("edges array")
        .iter()
        .any(|edge| edge["edge_type"] == "references"));
}

/// Given a workspace with documents of multiple traceability types
/// And one matching document has incomplete metadata
/// When the document listing query filters for PRDs
/// Then every discovered PRD is returned with metadata and validity
#[test]
fn ensure_document_listing_returns_all_matching_documents() {
    // Arrange
    let workspace = TempWorkspace::new();
    workspace.write("docs/product/order.md", order_document());
    workspace.write(
        "docs/product/incomplete.md",
        "---\ntype: prd\ntitle: Incomplete\n---\n\n# Incomplete\n",
    );
    workspace.write(
        "docs/product/technical.md",
        "---\nid: ORD-TRD-001\ntype: trd\ntitle: Technical\nversion: 1.0.0\nowner: team\nupdated_at: 2025-01-01\nstatus: draft\n---\n\n# Technical\n",
    );

    // Act
    let output = run_query(&workspace, &["documents", "--type", "prd"]);
    let response = parse_json(&output);

    // Assert
    assert!(output.status.success());
    assert_eq!(response["ok"], true);
    assert_eq!(response["type"], "prd");
    let documents = response["documents"].as_array().expect("documents array");
    assert_eq!(documents.len(), 2);
    let complete = documents
        .iter()
        .find(|document| document["path"] == "docs/product/order.md")
        .expect("complete PRD");
    assert_eq!(complete["id"], "ORD-PRD-001");
    assert_eq!(complete["title"], "Order");
    assert_eq!(complete["valid"], true);
    let incomplete = documents
        .iter()
        .find(|document| document["path"] == "docs/product/incomplete.md")
        .expect("incomplete PRD");
    assert_eq!(incomplete["valid"], false);
}

/// Given a document containing both requirements and decisions
/// When the document query filters for decisions
/// Then only decision declarations are returned with source information
#[test]
fn ensure_document_query_filters_decisions() {
    // Arrange
    let workspace = TempWorkspace::new();
    workspace.write("docs/order.md", order_document());

    // Act
    let output = run_query(
        &workspace,
        &["document", "ORD-PRD-001", "--kind", "decision"],
    );
    let response = parse_json(&output);

    // Assert
    assert!(output.status.success());
    assert_eq!(response["ok"], true);
    assert_eq!(response["kind"], "decision");
    let declarations = response["declarations"]
        .as_array()
        .expect("declarations array");
    assert_eq!(declarations.len(), 1);
    assert_eq!(declarations[0]["code"], "D1");
    assert_eq!(declarations[0]["qualified_id"], "ORD-PRD-001/D1");
    assert_eq!(declarations[0]["source"]["path"], "docs/order.md");
}

/// Given a workspace containing only an ordinary README
/// When a graph query is executed for a traceability target
/// Then the CLI returns an invalid-query error instead of indexing the README
#[test]
fn ensure_graph_query_ignores_plain_markdown() {
    // Arrange
    let workspace = TempWorkspace::new();
    workspace.write(
        "README.md",
        "# README\n\nThis is not a traceability document.\n",
    );

    // Act
    let output = run_query(&workspace, &["README/REQ-001"]);
    let response = parse_json(&output);

    // Assert
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(response["ok"], false);
    assert_eq!(response["error"]["code"], "invalid-query");
}

/// Given a workspace containing a valid traceability document
/// When the validate command is executed
/// Then it returns a successful machine-readable validation report
#[test]
fn ensure_validate_returns_a_successful_report() {
    // Arrange
    let workspace = TempWorkspace::new();
    workspace.write("docs/order.md", order_document());

    // Act
    let output = run_validate(&workspace);
    let response = parse_json(&output);

    // Assert
    assert!(output.status.success());
    assert_eq!(response["ok"], true);
    assert_eq!(response["valid"], true);
    assert_eq!(response["summary"]["errors"], 0);
}

/// Given a workspace containing an unknown traceability reference
/// When the validate command is executed
/// Then the CLI reports the diagnostic and exits unsuccessfully
#[test]
fn ensure_validate_reports_traceability_diagnostics() {
    // Arrange
    let workspace = TempWorkspace::new();
    workspace.write(
        "docs/order.md",
        "---\nid: ORD-PRD-001\ntype: prd\ntitle: Order\nversion: 1.0.0\nowner: team\nupdated_at: 2025-01-01\nstatus: draft\n---\n\nCheckout :rc:REQ-001\n\nBroken :rr:REQ-999.\n",
    );

    // Act
    let output = run_validate(&workspace);
    let response = parse_json(&output);

    // Assert
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(response["ok"], true);
    assert_eq!(response["valid"], false);
    assert_eq!(response["summary"]["errors"], 1);
    assert_eq!(
        response["files"][0]["diagnostics"][0]["code"],
        "unknown-reference"
    );
}

/// Given a PRD with a requirement table marker in the wrong column
/// When the document is validated through the CLI
/// Then the CLI reports a table-marker location error
#[test]
fn ensure_validate_rejects_misplaced_table_markers() {
    // Arrange
    let workspace = TempWorkspace::new();
    workspace.write(
        "docs/order.md",
        "---\nid: ORD-PRD-001\ntype: prd\ntitle: Order\nversion: 1.0.0\nowner: team\nupdated_at: 2025-01-01\nstatus: draft\n---\n\n## Requirements\n\n| Code | :rt:Code | Requirement |\n| --- | --- | --- |\n| REQ-001 | Export orders | Users need exports |\n",
    );

    // Act
    let output = run_validate(&workspace);
    let response = parse_json(&output);

    // Assert
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(response["valid"], false);
    assert_eq!(
        response["files"][0]["diagnostics"][0]["code"],
        "missing-requirement-table-marker"
    );
    assert_eq!(
        response["files"][0]["diagnostics"][1]["code"],
        "invalid-table-marker-location"
    );
}

/// Given a PRD requirements table without a Reasoning column
/// When the document is validated through the CLI
/// Then the CLI reports the missing column
#[test]
fn ensure_validate_rejects_missing_reasoning_column() {
    // Arrange
    let workspace = TempWorkspace::new();
    workspace.write(
        "docs/order.md",
        "---\nid: ORD-PRD-001\ntype: prd\ntitle: Order\nversion: 1.0.0\nowner: team\nupdated_at: 2025-01-01\nstatus: draft\n---\n\n## Requirements\n\n| :rt:Code | Requirement | Priority | Acceptance criteria | Status |\n| --- | --- | --- | --- | --- |\n| REQ-001 | Export orders | must | Users can export orders | draft |\n",
    );

    // Act
    let output = run_validate(&workspace);
    let response = parse_json(&output);

    // Assert
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(response["valid"], false);
    assert_eq!(
        response["files"][0]["diagnostics"][0]["code"],
        "missing-requirement-reasoning-column"
    );
}

/// Given a PRD with an existing requirement table row
/// When a new requirement is added through the CLI
/// Then the CLI allocates the next code and writes a new row atomically
#[test]
fn ensure_requirements_add_allocates_codes_and_updates_tables() {
    // Arrange
    let workspace = TempWorkspace::new();
    workspace.write(
        "docs/order.md",
        "---\nid: ORD-PRD-001\ntype: prd\ntitle: Order\nversion: 1.0.0\nowner: team\nupdated_at: 2025-01-01\nstatus: draft\n---\n\n## Requirements\n\n| :rt:Code | Requirement | Reasoning | Priority | Acceptance criteria | Status |
| --- | --- | --- | --- | --- | --- |
| REQ-001 | List orders | Users need visibility into orders | must | Users can see orders | draft |\n",
    );

    // Act
    let output = run_requirements(
        &workspace,
        &[
            "add",
            "docs/order.md",
            "--type",
            "prd",
            "--text",
            "Export orders",
            "--reasoning",
            "Admins need portability for audits",
            "--priority",
            "should",
            "--acceptance",
            "The export contains all orders",
        ],
    );
    let response = parse_json(&output);
    let updated =
        fs::read_to_string(workspace.path().join("docs/order.md")).expect("read updated document");

    // Assert
    assert!(output.status.success());
    assert_eq!(response["code"], "REQ-002");
    assert!(updated.contains(
        "| REQ-002 | Export orders | Admins need portability for audits | should | The export contains all orders | draft |"
    ));

    // Arrange
    let list_output = run_requirements(&workspace, &["list", "docs/order.md"]);

    // Act
    let list = parse_json(&list_output);

    // Assert
    assert_eq!(
        list["requirements"]
            .as_array()
            .expect("requirements array")
            .len(),
        2
    );
}

/// Given a workspace document path
/// When document-scoped validation is executed
/// Then only that document is returned in the validation response
#[test]
fn ensure_validate_supports_document_scope() {
    // Arrange
    let workspace = TempWorkspace::new();
    workspace.write("docs/order.md", order_document());
    workspace.write("docs/notes.md", "# Notes\n");

    // Act
    let output = run_validate_with_args(&workspace, &["document", "docs/order.md"]);
    let response = parse_json(&output);

    // Assert
    assert!(output.status.success());
    assert_eq!(response["scope"], "document");
    assert_eq!(response["files"].as_array().expect("files array").len(), 1);
    assert_eq!(response["files"][0]["path"], "docs/order.md");
}

/// Given candidate Markdown content that is not persisted in the workspace
/// When document validation reads the candidate from stdin
/// Then it validates the candidate using its logical workspace path
#[test]
fn ensure_validate_supports_stdin_candidates() {
    // Arrange
    let workspace = TempWorkspace::new();

    // Act
    let output = run_validate_stdin(&workspace, "docs/candidate.md", order_document());
    let response = parse_json(&output);

    // Assert
    assert!(output.status.success());
    assert_eq!(response["scope"], "document");
    assert_eq!(response["valid"], true);
    assert_eq!(response["files"][0]["path"], "docs/candidate.md");
}

fn run_write(workspace: &TempWorkspace, operation: &str, request: &str) -> Output {
    Command::new(cli_executable())
        .args(["write", operation, "--request", request, "--workspace"])
        .arg(workspace.path())
        .arg("--json")
        .output()
        .expect("run m16t write")
}

/// Given a workspace path and a complete valid PRD payload
/// When the document write operation executes
/// Then CLI/Core validates and writes the complete document
#[test]
fn ensure_write_document_validates_and_writes_content() {
    // Arrange
    let workspace = TempWorkspace::new();
    workspace.write("docs/placeholder.md", "placeholder");
    let request = r#"{"path":"docs/placeholder.md","scope":"prd","content":"---\nid: TEN-PRD-001\ntype: prd\ntitle: Tenant\nversion: 1.0.0\nowner: team\nupdated_at: 2025-01-01\nstatus: draft\n---\n\n# Tenant\n"}"#;

    // Act
    let output = run_write(&workspace, "document", request);
    let response = parse_json(&output);
    let content =
        fs::read_to_string(workspace.path().join("docs/placeholder.md")).expect("read document");

    // Assert
    assert!(output.status.success());
    assert_eq!(response["action"], "document");
    assert!(content.contains("# Tenant"));
}

/// Given a valid PRD with version 0.0.7
/// When metadata is written with a newer version and status
/// Then the CLI updates only the selected frontmatter fields
#[test]
fn ensure_metadata_write_preserves_the_document_body() {
    // Arrange
    let workspace = TempWorkspace::new();
    workspace.write("docs/order.md", order_document());
    let request = r#"{"targets":[{"path":"docs/order.md","scope":"prd"}],"metadata":{"version":"1.0.1","status":"in-review"}}"#;

    // Act
    let output = run_write(&workspace, "meta", request);
    let response = parse_json(&output);
    let content =
        fs::read_to_string(workspace.path().join("docs/order.md")).expect("read document");

    // Assert
    assert!(output.status.success());
    assert_eq!(response["updated"][0], "docs/order.md");
    assert!(content.contains("version: \"1.0.1\""));
    assert!(content.contains("status: \"in-review\""));
    assert!(content.contains("# Checkout :rc:REQ-001"));
}

/// Given a valid PRD with version 0.0.7
/// When metadata is written with version 0.0.6
/// Then CLI/Core rejects the backward transition without changing the file
#[test]
fn ensure_metadata_write_rejects_backward_versions() {
    // Arrange
    let workspace = TempWorkspace::new();
    workspace.write("docs/order.md", order_document());
    let request =
        r#"{"targets":[{"path":"docs/order.md","scope":"prd"}],"metadata":{"version":"0.0.6"}}"#;

    // Act
    let output = run_write(&workspace, "meta", request);
    let response = parse_json(&output);
    let content =
        fs::read_to_string(workspace.path().join("docs/order.md")).expect("read document");

    // Assert
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(response["ok"], false);
    assert_eq!(response["error"]["code"], "metadata-validation");
    assert!(content.contains("version: 1.0.0"));
}

/// Given a PRD with a requirements table
/// When the write requirement operation executes
/// Then CLI/Core allocates the next requirement code
#[test]
fn ensure_write_requirement_allocates_a_code() {
    // Arrange
    let workspace = TempWorkspace::new();
    workspace.write(
        "docs/order.md",
        &format!(
            "{}\n## Requirements\n\n| :rt:Code | Requirement | Reasoning | Priority | Acceptance criteria | Status |\n| --- | --- | --- | --- | --- | --- |\n| REQ-001 | Existing | Needed | should | Works | draft |\n",
            order_document().replace(" :rc:REQ-001", "")
        ),
    );
    let request = r#"{"target":{"path":"docs/order.md","scope":"prd"},"requirement":{"text":"Export orders","reasoning":"Audits need portability","acceptance":["Export downloads"]}}"#;

    // Act
    let output = run_write(&workspace, "requirement", request);
    let response = parse_json(&output);

    // Assert
    assert!(output.status.success());
    assert_eq!(response["code"], "REQ-002");
}

/// Given a PRD with two explicitly prefixed requirement sections
/// When a requirement is written to section 7.2
/// Then the CLI allocates the next code only within that section
#[test]
fn ensure_write_requirement_allocates_within_selected_section() {
    // Arrange
    let workspace = TempWorkspace::new();
    workspace.write(
        "docs/tenant.md",
        "---\nid: TEN-PRD-001\ntype: prd\ntitle: Tenant\nversion: 1.0.0\nowner: team\nupdated_at: 2025-01-01\nstatus: draft\n---\n\n## :rcs:7.1 - Foundation\n\n| :rt:Code | Requirement | Reasoning | Priority | Acceptance criteria | Status |\n| --- | --- | --- | --- | --- | --- |\n| REQ-7.1-001 | Create tenant | Identity | must | Works | draft |\n\n## :rcs:7.2 - Membership\n\n| :rt:Code | Requirement | Reasoning | Priority | Acceptance criteria | Status |\n| --- | --- | --- | --- | --- | --- |\n| REQ-7.2-001 | Add member | Access | must | Works | draft |\n",
    );
    let request = r#"{"target":{"path":"docs/tenant.md","scope":"prd","sectionPrefix":"7.2"},"requirement":{"text":"Remove member","reasoning":"Access changes","priority":"should","acceptance":["Removed"],"status":"draft"}}"#;

    // Act
    let output = run_write(&workspace, "requirement", request);
    let response = parse_json(&output);
    let content =
        fs::read_to_string(workspace.path().join("docs/tenant.md")).expect("read document");

    // Assert
    assert!(output.status.success());
    assert_eq!(response["code"], "REQ-7.2-002");
    assert_eq!(response["section_prefix"], "7.2");
    assert!(content.contains("| REQ-7.2-002 | Remove member |"));
    assert!(!content.contains("| REQ-7.1-002 |"));
}

/// Given a PRD with multiple explicitly prefixed requirement sections
/// When a requirement is written without a section selector
/// Then the CLI rejects the ambiguous operation without changing the file
#[test]
fn ensure_write_requirement_rejects_ambiguous_section() {
    // Arrange
    let workspace = TempWorkspace::new();
    let source = "---\nid: TEN-PRD-001\ntype: prd\ntitle: Tenant\nversion: 1.0.0\nowner: team\nupdated_at: 2025-01-01\nstatus: draft\n---\n\n## :rcs:7.1 - Foundation\n\n| :rt:Code | Requirement | Reasoning |\n| --- | --- | --- |\n| REQ-7.1-001 | Create tenant | Identity |\n\n## :rcs:7.2 - Membership\n\n| :rt:Code | Requirement | Reasoning |\n| --- | --- | --- |\n| REQ-7.2-001 | Add member | Access |\n";
    workspace.write("docs/tenant.md", source);
    let request = r#"{"target":{"path":"docs/tenant.md","scope":"prd"},"requirement":{"text":"Remove member","reasoning":"Access changes"}}"#;

    // Act
    let output = run_write(&workspace, "requirement", request);
    let response = parse_json(&output);
    let content =
        fs::read_to_string(workspace.path().join("docs/tenant.md")).expect("read document");

    // Assert
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(response["error"]["code"], "ambiguous-section");
    assert_eq!(content, source);
}

/// Given a PRD with one explicitly prefixed requirement section
/// When a requirement is written with an unknown section prefix
/// Then the CLI rejects the request without changing the document
#[test]
fn ensure_write_requirement_rejects_unknown_section() {
    // Arrange
    let workspace = TempWorkspace::new();
    let source = "---\nid: TEN-PRD-001\ntype: prd\ntitle: Tenant\nversion: 1.0.0\nowner: team\nupdated_at: 2025-01-01\nstatus: draft\n---\n\n## :rcs:7.1 - Foundation\n\n| :rt:Code | Requirement | Reasoning |\n| --- | --- | --- |\n| REQ-7.1-001 | Create tenant | Identity |\n";
    workspace.write("docs/tenant.md", source);
    let request = r#"{"target":{"path":"docs/tenant.md","scope":"prd","sectionPrefix":"7.2"},"requirement":{"text":"Add member","reasoning":"Access"}}"#;

    // Act
    let output = run_write(&workspace, "requirement", request);
    let response = parse_json(&output);
    let content =
        fs::read_to_string(workspace.path().join("docs/tenant.md")).expect("read document");

    // Assert
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(response["error"]["code"], "unknown-section");
    assert_eq!(content, source);
}

/// Given a PRD with a gap in a namespaced requirement sequence
/// When a requirement is written to that section
/// Then the CLI rejects the existing continuity error before allocation
#[test]
fn ensure_write_requirement_rejects_existing_continuity_errors() {
    // Arrange
    let workspace = TempWorkspace::new();
    let source = "---\nid: TEN-PRD-001\ntype: prd\ntitle: Tenant\nversion: 1.0.0\nowner: team\nupdated_at: 2025-01-01\nstatus: draft\n---\n\n## :rcs:7.1 - Foundation\n\n| :rt:Code | Requirement | Reasoning |\n| --- | --- | --- |\n| REQ-7.1-001 | Create tenant | Identity |\n| REQ-7.1-003 | Rename tenant | Owners |\n";
    workspace.write("docs/tenant.md", source);
    let request = r#"{"target":{"path":"docs/tenant.md","scope":"prd","sectionPrefix":"7.1"},"requirement":{"text":"Add member","reasoning":"Access"}}"#;

    // Act
    let output = run_write(&workspace, "requirement", request);
    let response = parse_json(&output);

    // Assert
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(response["error"]["code"], "document-validation");
}

/// Given a PRD with two unscoped requirement tables
/// When a requirement is written to table ordinal 2
/// Then the CLI rejects the unsupported layout without changing the document
#[test]
fn ensure_write_requirement_rejects_multiple_unscoped_tables() {
    // Arrange
    let workspace = TempWorkspace::new();
    let source = format!(
        "{}\n## Requirements\n\n| :rt:Code | Requirement | Reasoning |\n| --- | --- | --- |\n| REQ-001 | Existing one | Needed |\n\n### More\n\n| :rt:Code | Requirement | Reasoning |\n| --- | --- | --- |\n| REQ-002 | Existing two | Needed |\n",
        order_document().replace(" :rc:REQ-001", "")
    );
    workspace.write("docs/legacy.md", &source);
    let request = r#"{"target":{"path":"docs/legacy.md","scope":"prd","tableOrdinal":2},"requirement":{"text":"Third","reasoning":"Needed"}}"#;

    // Act
    let output = run_write(&workspace, "requirement", request);
    let response = parse_json(&output);
    let content =
        fs::read_to_string(workspace.path().join("docs/legacy.md")).expect("read document");

    // Assert
    assert!(!output.status.success());
    assert_eq!(response["error"]["code"], "document-validation");
    assert_eq!(content, source);
}

/// Given a PRD with a namespaced requirement section
/// When requirements are listed
/// Then section and table metadata are returned with each requirement
#[test]
fn ensure_requirement_listing_returns_section_metadata() {
    // Arrange
    let workspace = TempWorkspace::new();
    workspace.write(
        "docs/tenant.md",
        "---\nid: TEN-PRD-001\ntype: prd\ntitle: Tenant\nversion: 1.0.0\nowner: team\nupdated_at: 2025-01-01\nstatus: draft\n---\n\n## :rcs:7.1 - Foundation\n\n| :rt:Code | Requirement | Reasoning |\n| --- | --- | --- |\n| REQ-7.1-001 | Create tenant | Identity |\n",
    );

    // Act
    let output = run_requirements(&workspace, &["list", "docs/tenant.md"]);
    let response = parse_json(&output);

    // Assert
    assert!(output.status.success());
    assert_eq!(response["requirements"][0]["section_prefix"], "7.1");
    assert_eq!(response["sections"][0]["title"], "Foundation");
    assert_eq!(response["tables"][0]["ordinal"], 1);
}

/// Given documents with different titles and paths
/// When the document query includes a search term
/// Then only case-insensitive metadata matches are returned
#[test]
fn ensure_document_listing_supports_deterministic_search() {
    // Arrange
    let workspace = TempWorkspace::new();
    workspace.write("docs/product/order.md", order_document());
    workspace.write(
        "docs/product/account.md",
        "---\nid: ACC-PRD-001\ntype: prd\ntitle: Account\nversion: 1.0.0\nowner: team\nupdated_at: 2025-01-01\nstatus: draft\n---\n\n# Account\n",
    );

    // Act
    let output = run_query(
        &workspace,
        &["documents", "--type", "prd", "--query", "ORDER"],
    );
    let response = parse_json(&output);

    // Assert
    assert!(output.status.success());
    let documents = response["documents"].as_array().expect("documents array");
    assert_eq!(documents.len(), 1);
    assert_eq!(documents[0]["id"], "ORD-PRD-001");
}

/// Given a PRD with a decision table
/// When the write decision operation executes
/// Then CLI/Core allocates the next decision code and validates the table
#[test]
fn ensure_write_decision_allocates_a_code() {
    // Arrange
    let workspace = TempWorkspace::new();
    let source = order_document()
        .replace(" :dc:D1", "")
        + "\n## Decisions\n\n| :dt:Code | Question | Outcome | Reasoning |\n| --- | --- | --- | --- |\n| D1 | Existing? | Yes | Needed |\n";
    workspace.write("docs/order.md", &source);
    let request = r#"{"target":{"path":"docs/order.md","scope":"prd"},"decision":{"question":"Which transport?","outcome":"HTTPS","reasoning":"Security"}}"#;

    // Act
    let output = run_write(&workspace, "decision", request);
    let response = parse_json(&output);

    // Assert
    assert!(output.status.success());
    assert_eq!(response["code"], "D2");
}

fn terminology_workspace() -> TempWorkspace {
    let fixture: Value =
        serde_json::from_str(include_str!("../../../fixtures/m16t/terminology.json"))
            .expect("shared terminology fixture");
    let workspace = TempWorkspace::new();
    for document in fixture["documents"].as_array().expect("fixture documents") {
        workspace.write(
            document["path"].as_str().unwrap(),
            document["text"].as_str().unwrap(),
        );
    }
    workspace
}

/// Given shared untyped concepts, typed consumers, and protected examples
/// When terminology is listed through the real CLI
/// Then only canonical terms appear with deterministic preferred labels and source paths
#[test]
fn ensure_terms_query_uses_shared_semantic_fixture() {
    // Arrange
    let workspace = terminology_workspace();
    let fixture: Value =
        serde_json::from_str(include_str!("../../../fixtures/m16t/terminology.json")).unwrap();

    // Act
    let output = run_query(&workspace, &["terms"]);
    let response = parse_json(&output);
    let terms = response["terms"].as_array().expect("term records");

    // Assert
    assert!(output.status.success(), "{}", response);
    assert_eq!(
        terms
            .iter()
            .map(|term| term["id"].clone())
            .collect::<Vec<_>>(),
        fixture["expected_term_ids"].as_array().unwrap().clone()
    );
    assert_eq!(terms[0]["preferred_term"], "Tenant member");
    assert_eq!(terms[0]["kind"], "term");
    assert_eq!(terms[0]["source"]["path"], "concepts/tenant.md");
    assert_eq!(terms[0]["platform"], "example");
    assert_eq!(terms[0]["domain"], "tenant");
}

/// Given definitions in an ordinary page and consumers in ordinary and typed pages
/// When the canonical term is retrieved
/// Then content boundaries, exact token ranges, and resolved usage locations agree
#[test]
fn ensure_term_query_returns_definition_and_cross_page_usages() {
    // Arrange
    let workspace = terminology_workspace();
    let fixture: Value =
        serde_json::from_str(include_str!("../../../fixtures/m16t/terminology.json")).unwrap();

    // Act
    let output = run_query(&workspace, &["term", "example.tenant.member"]);
    let response = parse_json(&output);
    let term = &response["term"];
    let references = response["references"].as_array().expect("term usages");
    let range = &term["id_range"];
    let source = fs::read_to_string(workspace.path().join("concepts/tenant.md")).unwrap();
    let line = source
        .lines()
        .nth(range["start"]["line"].as_u64().unwrap() as usize)
        .unwrap();
    let start = range["start"]["character"].as_u64().unwrap() as usize;
    let end = range["end"]["character"].as_u64().unwrap() as usize;

    // Assert
    assert!(output.status.success(), "{}", response);
    assert_eq!(&line[start..end], "example.tenant.member");
    let definition = term["definition"]
        .as_str()
        .expect("canonical definition Markdown");
    assert!(definition.contains("### Context"));
    assert!(!definition.contains("## :td:example.tenant.membership"));
    assert_eq!(
        references
            .iter()
            .map(|reference| reference["source"]["path"].clone())
            .collect::<Vec<_>>(),
        fixture["expected_member_reference_paths"]
            .as_array()
            .unwrap()
            .clone()
    );
    assert!(references
        .iter()
        .all(|reference| reference["resolved"] == true));
}

/// Given terms belonging to an owning namespace and source page
/// When exact source and owner filters are combined or use a partial namespace
/// Then filtering respects source identity and namespace segment boundaries
#[test]
fn ensure_term_filters_do_not_match_partial_namespaces() {
    // Arrange
    let workspace = terminology_workspace();

    // Act
    let selected = run_query(
        &workspace,
        &[
            "terms",
            "--path",
            "./concepts/tenant.md",
            "--owner",
            "example.tenant",
        ],
    );
    let partial = run_query(&workspace, &["terms", "--owner", "example.ten"]);
    let other_path = run_query(&workspace, &["terms", "--path", "notes.md"]);

    // Assert
    assert!(selected.status.success());
    assert_eq!(parse_json(&selected)["terms"].as_array().unwrap().len(), 2);
    assert_eq!(parse_json(&partial)["terms"], serde_json::json!([]));
    assert_eq!(parse_json(&other_path)["terms"], serde_json::json!([]));
}

/// Given ordinary and typed pages that use a globally named term
/// When its graph is traversed upstream
/// Then the lowercase target and explicit ordinary source identity are preserved
#[test]
fn ensure_term_graph_records_vocabulary_usage_from_ordinary_sources() {
    // Arrange
    let workspace = terminology_workspace();

    // Act
    let output = run_query(
        &workspace,
        &["graph", "example.tenant.member", "--direction", "upstream"],
    );
    let response = parse_json(&output);

    // Assert
    assert!(output.status.success(), "{}", response);
    assert_eq!(response["target_id"], "example.tenant.member");
    assert!(response["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .any(|node| node["id"] == "source:notes.md" && node["node_type"] == "SourceFile"));
    assert!(response["edges"]
        .as_array()
        .unwrap()
        .iter()
        .any(
            |edge| edge["source"] == "source:notes.md" && edge["target"] == "example.tenant.member"
        ));
}

/// Given two identical declarations in one ordinary source
/// When lookup and document-scoped validation run
/// Then lookup is ambiguous and validation identifies both conflicting locations
#[test]
fn ensure_same_file_duplicate_terms_never_choose_a_canonical_target() {
    // Arrange
    let workspace = TempWorkspace::new();
    workspace.write("concept.md", "## :td:example.tenant.member Member\n\nA participant.\n\n## :td:example.tenant.member Member\n\nA participant.\n");

    // Act
    let lookup = run_query(&workspace, &["term", "example.tenant.member"]);
    let validation = run_validate_with_args(&workspace, &["document", "concept.md"]);
    let report = parse_json(&validation);

    // Assert
    assert!(!lookup.status.success());
    assert_eq!(parse_json(&lookup)["error"]["code"], "ambiguous-term");
    assert_eq!(report["ok"], true);
    assert_eq!(report["valid"], false);
    let diagnostics = report["files"][0]["diagnostics"].as_array().unwrap();
    let locations = diagnostics
        .iter()
        .filter(|diagnostic| {
            diagnostic["severity"] == "Error"
                && diagnostic["message"]
                    .as_str()
                    .unwrap_or("")
                    .contains("example.tenant.member")
        })
        .map(|diagnostic| diagnostic["range"]["start"]["line"].as_u64().unwrap())
        .collect::<std::collections::BTreeSet<_>>();
    assert!(
        locations.contains(&0) && locations.contains(&4),
        "{}",
        report
    );
}

/// Given a live canonical declaration and another occurrence in an inactive specification
/// When terms are listed or retrieved
/// Then archiving does not permit an ambiguous identity to resolve
#[test]
fn ensure_inactive_term_occurrences_still_enforce_global_uniqueness() {
    // Arrange
    let workspace = TempWorkspace::new();
    workspace.write(
        "concept.md",
        "## :td:example.tenant.member Member\n\nA participant.\n",
    );
    let archived = order_document()
        .replace("ORD-PRD-001", "ORD-PRD-999")
        .replace("status: draft", "status: deprecated")
        + "\n## :td:example.tenant.member Member\n\nA participant.\n";
    workspace.write("archived.md", &archived);

    // Act
    let listing = run_query(&workspace, &["terms"]);
    let lookup = run_query(&workspace, &["term", "example.tenant.member"]);

    // Assert
    assert_eq!(parse_json(&listing)["terms"], serde_json::json!([]));
    assert_eq!(parse_json(&lookup)["error"]["code"], "ambiguous-term");
    assert!(!lookup.status.success());
}

/// Given an excluded canonical source and a live ordinary consumer
/// When workspace validation and discovery run
/// Then the source stays excluded and the reference cannot resolve
#[test]
fn ensure_excluded_terms_do_not_expand_workspace_discovery() {
    // Arrange
    let workspace = TempWorkspace::new();
    workspace.write(
        "m16t.toml",
        "[workspace]\nincludes = [\"docs\"]\nexcludes = [\"docs/private\"]\n",
    );
    workspace.write(
        "docs/private/concept.md",
        "## :td:example.tenant.member Member\n\nA participant.\n",
    );
    workspace.write("docs/use.MD", "Uses :tr:example.tenant.member.\n");

    // Act
    let output = run_validate(&workspace);
    let response = parse_json(&output);
    let listing = run_query(&workspace, &["terms"]);

    // Assert
    assert_eq!(response["ok"], true);
    assert_eq!(response["valid"], false);
    assert_eq!(response["files"].as_array().unwrap().len(), 1);
    assert_eq!(response["files"][0]["path"], "docs/use.MD");
    assert_eq!(parse_json(&listing)["terms"], serde_json::json!([]));
}

/// Given a valid canonical ID and malformed extended or differently cased spellings
/// When those IDs are looked up or referenced
/// Then the CLI rejects them rather than resolving a valid shorter prefix
#[test]
fn ensure_malformed_term_ids_never_resolve_by_prefix_or_normalization() {
    // Arrange
    let workspace = TempWorkspace::new();
    workspace.write(
        "concept.md",
        "## :td:example.tenant.member Member\n\nA participant.\n",
    );

    for id in [
        "example.tenant.member.extra",
        "example.tenant.member/suffix",
        "Example.tenant.member",
        "example.tenant.member_bad",
    ] {
        // Act
        let lookup = run_query(&workspace, &["term", id]);
        workspace.write("use.md", &format!("Uses :tr:{id}.\n"));
        let validation = run_validate(&workspace);

        // Assert
        assert_eq!(parse_json(&lookup)["error"]["code"], "invalid-term");
        assert_eq!(parse_json(&validation)["valid"], false, "{id}");
    }
}

/// Given a canonical term and a conflicting declaration in another source
/// When only the first document is validated
/// Then its report still uses workspace-wide duplicate resolution
#[test]
fn ensure_ordinary_document_validation_uses_workspace_resolution() {
    // Arrange
    let workspace = TempWorkspace::new();
    let source = "## :td:example.tenant.member Member\n\nA participant.\n";
    workspace.write("one.md", source);
    workspace.write("two.md", source);

    // Act
    let output = run_validate_with_args(&workspace, &["document", "one.md"]);
    let response = parse_json(&output);

    // Assert
    assert_eq!(response["valid"], false);
    assert_eq!(response["files"].as_array().unwrap().len(), 1);
    assert_eq!(response["files"][0]["path"], "one.md");
    assert!(response["summary"]["errors"].as_u64().unwrap() >= 1);
}

/// Given a persisted ordinary source and a replacement candidate using the same identity
/// When candidate content is validated from stdin
/// Then it replaces that source in workspace resolution instead of becoming a duplicate
#[test]
fn ensure_ordinary_stdin_candidate_replaces_its_persisted_source() {
    // Arrange
    let workspace = TempWorkspace::new();
    workspace.write(
        "concept.md",
        "## :td:example.tenant.member Old name\n\nOld definition.\n",
    );
    let candidate = "## :td:example.tenant.member New name\n\nNew definition.\n";

    // Act
    let output = run_validate_stdin(&workspace, "concept.md", candidate);
    let response = parse_json(&output);

    // Assert
    assert!(output.status.success(), "{}", response);
    assert_eq!(response["valid"], true);
    assert_eq!(response["summary"]["errors"], 0);
    assert_eq!(response["files"][0]["path"], "concept.md");
}

/// Given an ordinary concept and a real specification missing required metadata
/// When both participate in workspace validation
/// Then ordinary term support does not relax specification validation
#[test]
fn ensure_terminology_support_keeps_managed_specification_metadata_strict() {
    // Arrange
    let workspace = TempWorkspace::new();
    workspace.write(
        "concept.md",
        "## :td:example.tenant.member Member\n\nA participant.\n",
    );
    workspace.write(
        "invalid.md",
        "---\ntype: prd\n---\n\nUses :tr:example.tenant.member.\n",
    );

    // Act
    let output = run_validate(&workspace);
    let response = parse_json(&output);

    // Assert
    assert_eq!(response["valid"], false);
    let invalid = response["files"]
        .as_array()
        .unwrap()
        .iter()
        .find(|file| file["path"] == "invalid.md")
        .unwrap();
    assert!(invalid["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .any(|diagnostic| diagnostic["severity"] == "Error"));
}

/// Given a graph node representing an ordinary Markdown source
/// When the node is queried by its returned identity
/// Then the response preserves that case-sensitive identity for subsequent queries
#[test]
fn ensure_source_graph_queries_preserve_round_trip_identity() {
    // Arrange
    let workspace = terminology_workspace();

    // Act
    let output = run_query(&workspace, &["graph", "source:notes.md"]);
    let response = parse_json(&output);

    // Assert
    assert!(output.status.success(), "{}", response);
    assert_eq!(response["target_id"], "source:notes.md");
    assert!(response["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .any(|node| node["id"] == response["target_id"]));
}
