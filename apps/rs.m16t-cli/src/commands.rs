use m16t_core::{
    discover_markdown, load_workspace_config, normalize, valid_term_id, workspace_path_included,
    Declaration, GraphQueryResult, WorkspaceIndex,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::fs::{self, OpenOptions};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::Duration;

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum CommandRequest {
    Rules {
        root: PathBuf,
        document_type: Option<String>,
        device: Option<String>,
    },
    WriteRule {
        root: PathBuf,
        request: String,
    },
    Terms {
        root: PathBuf,
        path: Option<PathBuf>,
        owner: Option<String>,
    },
    Term {
        root: PathBuf,
        id: String,
    },
    Graph {
        target_id: String,
        root: PathBuf,
        direction: String,
        depth: i32,
        limit: usize,
    },
    Document {
        document_id: String,
        root: PathBuf,
        kind: Option<DeclarationKind>,
    },
    Documents {
        document_type: String,
        root: PathBuf,
        query: Option<String>,
    },
    Validate {
        root: PathBuf,
        /// Optional workspace-relative path for document-scoped validation.
        path: Option<PathBuf>,
        /// Whether the document content is supplied through stdin.
        stdin: bool,
    },
    RequirementsList {
        root: PathBuf,
        path: PathBuf,
    },
    RequirementsAdd {
        root: PathBuf,
        path: PathBuf,
        text: String,
        priority: String,
        reasoning: String,
        acceptance: Vec<String>,
        status: String,
        document_type: Option<String>,
        section_prefix: Option<String>,
        table_ordinal: Option<u32>,
    },
    WriteMeta {
        root: PathBuf,
        request: String,
    },
    WriteDocument {
        root: PathBuf,
        request: String,
    },
    WriteRequirement {
        root: PathBuf,
        request: String,
    },
    WriteDecision {
        root: PathBuf,
        request: String,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum DeclarationKind {
    Requirement,
    Decision,
    Rule,
}

impl DeclarationKind {
    fn matches(self, declaration: &Declaration) -> bool {
        match self {
            Self::Requirement => declaration.requirement,
            Self::Decision => !declaration.requirement,
            Self::Rule => declaration.requirement && m16t_core::valid_rule_code(&declaration.code),
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Requirement => "requirement",
            Self::Decision => "decision",
            Self::Rule => "rule",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub(crate) struct CommandError {
    code: String,
    message: String,
}

impl CommandError {
    pub(crate) fn new(code: &str, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
        }
    }
}

pub(crate) fn execute(request: CommandRequest) -> Result<Value, CommandError> {
    match request {
        CommandRequest::Rules {
            root,
            document_type,
            device,
        } => {
            let root = canonical_root(root)?;
            let index = load_index(&root)?;
            let rules = index
                .collect_rules(document_type.as_deref(), device.as_deref())
                .map_err(|error| CommandError::new("guideline-collection", error))?;
            Ok(json!({ "ok": true, "rules": rules }))
        }
        CommandRequest::WriteRule { root, request } => {
            let root = canonical_root(root)?;
            run_rule_write(&root, &request)
        }
        CommandRequest::Terms { root, path, owner } => {
            let root = canonical_root(root)?;
            run_terms_query(&root, path.as_deref(), owner.as_deref())
        }
        CommandRequest::Term { root, id } => {
            let root = canonical_root(root)?;
            run_term_query(&root, &id)
        }
        CommandRequest::Graph {
            target_id,
            root,
            direction,
            depth,
            limit,
        } => {
            let root = canonical_root(root)?;
            run_graph_query(&root, &target_id, &direction, depth, limit)
        }
        CommandRequest::Document {
            document_id,
            root,
            kind,
        } => {
            let root = canonical_root(root)?;
            run_document_query(&root, &document_id, kind)
        }
        CommandRequest::Documents {
            document_type,
            root,
            query,
        } => {
            let root = canonical_root(root)?;
            run_documents_query(&root, &document_type, query.as_deref())
        }
        CommandRequest::Validate { root, path, stdin } => {
            let root = canonical_root(root)?;
            run_validation(&root, path.as_deref(), stdin)
        }
        CommandRequest::RequirementsList { root, path } => {
            let root = canonical_root(root)?;
            run_requirements_list(&root, &path)
        }
        CommandRequest::RequirementsAdd {
            root,
            path,
            text,
            priority,
            reasoning,
            acceptance,
            status,
            document_type,
            section_prefix,
            table_ordinal,
        } => {
            let root = canonical_root(root)?;
            run_requirements_add(
                &root,
                &path,
                &RequirementPayload {
                    text,
                    priority,
                    reasoning,
                    acceptance,
                    status,
                },
                document_type.as_deref(),
                section_prefix.as_deref(),
                table_ordinal,
            )
        }
        CommandRequest::WriteMeta { root, request } => {
            let root = canonical_root(root)?;
            run_metadata_write(&root, &request)
        }
        CommandRequest::WriteDocument { root, request } => {
            let root = canonical_root(root)?;
            run_document_write(&root, &request)
        }
        CommandRequest::WriteRequirement { root, request } => {
            let root = canonical_root(root)?;
            run_requirement_write(&root, &request)
        }
        CommandRequest::WriteDecision { root, request } => {
            let root = canonical_root(root)?;
            run_decision_write(&root, &request)
        }
    }
}

fn canonical_root(root: PathBuf) -> Result<PathBuf, CommandError> {
    let directory = root.canonicalize().map_err(|error| {
        CommandError::new("invalid-workspace", format!("{}: {error}", root.display()))
    })?;
    if !directory.is_dir() {
        return Err(CommandError::new(
            "invalid-workspace",
            format!("{} is not a directory", root.display()),
        ));
    }
    Ok(directory)
}

fn load_index(root: &Path) -> Result<WorkspaceIndex, CommandError> {
    let config = load_workspace_config(root)
        .map_err(|error| CommandError::new("workspace-config", error))?;
    let paths = discover_markdown(root, &config);
    let mut index = WorkspaceIndex::new(config);
    for path in paths {
        let text = fs::read_to_string(&path).map_err(|error| {
            CommandError::new(
                "read-document",
                format!("{}: {error}", path.to_string_lossy()),
            )
        })?;
        index.update(relative_path(root, &path.to_string_lossy()), &text);
    }
    Ok(index)
}

fn run_terms_query(
    root: &Path,
    path: Option<&Path>,
    owner: Option<&str>,
) -> Result<Value, CommandError> {
    let path = path
        .map(|path| {
            m16t_core::normalize_workspace_path(&path.to_string_lossy())
                .map_err(|error| CommandError::new("invalid-path", error))
        })
        .transpose()?;
    if let Some(owner) = owner {
        let segments = owner.split('.').count();
        let candidate = match segments {
            1 => format!("{owner}.domain.concept"),
            2 => format!("{owner}.concept"),
            _ => String::new(),
        };
        if !valid_term_id(&candidate) {
            return Err(CommandError::new(
                "invalid-owner",
                "owner must be a lowercase platform or platform.module namespace",
            ));
        }
    }
    let index = load_index(root)?;
    Ok(json!({ "ok": true, "terms": index.terms(path.as_deref(), owner) }))
}

fn run_term_query(root: &Path, id: &str) -> Result<Value, CommandError> {
    if !valid_term_id(id) {
        return Err(CommandError::new(
            "invalid-term",
            format!("Invalid global term ID `{id}`"),
        ));
    }
    let index = load_index(root)?;
    let term = index.term(id).ok_or_else(|| {
        let ambiguous = index
            .snapshot()
            .duplicates
            .iter()
            .any(|duplicate| duplicate.kind == "term" && duplicate.identity == id);
        if ambiguous {
            CommandError::new(
                "ambiguous-term",
                format!("Term `{id}` has conflicting declarations"),
            )
        } else {
            CommandError::new("term-not-found", format!("No active canonical term `{id}`"))
        }
    })?;
    Ok(json!({ "ok": true, "term": term, "references": index.term_references(id) }))
}

fn run_graph_query(
    root: &Path,
    target_id: &str,
    direction: &str,
    depth: i32,
    limit: usize,
) -> Result<Value, CommandError> {
    let index = load_index(root)?;
    let result = index
        .graph_query(target_id, depth, limit, direction)
        .map_err(|message| CommandError::new("invalid-query", message))?;
    let mut result = relative_graph_result(root, result);
    result.nodes.sort_by(|left, right| left.id.cmp(&right.id));
    result.edges.sort_by(|left, right| {
        (&left.source, &left.target, &left.edge_type).cmp(&(
            &right.source,
            &right.target,
            &right.edge_type,
        ))
    });
    Ok(json!({
        "ok": true,
        "target_id": if valid_term_id(target_id) || target_id.starts_with("source:") { target_id.to_string() } else { normalize(target_id) },
        "direction": direction,
        "depth": depth,
        "limit": limit,
        "nodes": result.nodes,
        "edges": result.edges,
    }))
}

fn relative_graph_result(root: &Path, mut result: GraphQueryResult) -> GraphQueryResult {
    for node in &mut result.nodes {
        node.uri = relative_path(root, &node.uri);
    }
    for edge in &mut result.edges {
        if let Some(uri) = &mut edge.uri {
            *uri = relative_path(root, uri);
        }
    }
    result
}

fn run_documents_query(
    root: &Path,
    document_type: &str,
    query: Option<&str>,
) -> Result<Value, CommandError> {
    let index = load_index(root)?;
    let requested_type = document_type.to_ascii_lowercase();
    let mut documents = index
        .documents
        .values()
        .filter(|document| {
            document.metadata.document_type.as_deref() == Some(requested_type.as_str())
        })
        .filter(|document| {
            let Some(query) = query.map(str::trim).filter(|query| !query.is_empty()) else {
                return true;
            };
            let query = query.to_ascii_lowercase();
            [
                document.metadata.id.as_deref(),
                document.metadata.title.as_deref(),
                Some(document.path.as_str()),
                document.metadata.status.as_deref(),
            ]
            .into_iter()
            .flatten()
            .any(|value| value.to_ascii_lowercase().contains(&query))
        })
        .map(|document| {
            let has_errors = document.diagnostics.iter().any(|diagnostic| {
                matches!(diagnostic.severity, m16t_core::DiagnosticSeverity::Error)
            });
            json!({
                "path": relative_path(root, &document.path),
                "id": document.metadata.id,
                "type": document.metadata.document_type,
                "title": document.metadata.title,
                "version": document.metadata.version,
                "owner": document.metadata.owner,
                "updated_at": document.metadata.updated_at,
                "status": document.metadata.status,
                "valid": !has_errors,
                "diagnostics": document.diagnostics,
            })
        })
        .collect::<Vec<_>>();
    documents.sort_by(|left, right| left["path"].as_str().cmp(&right["path"].as_str()));
    Ok(json!({
        "ok": true,
        "type": requested_type,
        "documents": documents,
    }))
}

fn run_validation(root: &Path, path: Option<&Path>, stdin: bool) -> Result<Value, CommandError> {
    let mut index = load_index(root)?;
    let selected_path = path
        .map(|path| {
            let source = if stdin {
                let relative = if path.is_absolute() {
                    path.strip_prefix(root).map_err(|_| {
                        CommandError::new(
                            "invalid-path",
                            "document path must remain inside the workspace",
                        )
                    })?
                } else {
                    path
                };
                m16t_core::normalize_workspace_path(&relative.to_string_lossy())
                    .map_err(|error| CommandError::new("invalid-path", error))?
            } else {
                relative_path(root, &resolve_document_path(root, path)?.to_string_lossy())
            };
            if !workspace_path_included(root, &root.join(&source), &index.config) {
                return Err(CommandError::new(
                    "outside-discovery",
                    "document is outside the configured Markdown discovery set",
                ));
            }
            Ok(source)
        })
        .transpose()?;
    if let Some(path) = &selected_path {
        let text = if stdin {
            let mut text = String::new();
            std::io::stdin()
                .read_to_string(&mut text)
                .map_err(|error| CommandError::new("read-document", error.to_string()))?;
            text
        } else {
            fs::read_to_string(root.join(path))
                .map_err(|error| CommandError::new("read-document", format!("{path}: {error}")))?
        };
        index.update(path, &text);
    }
    let all_diagnostics = index.all_diagnostics();
    let mut files = Vec::new();
    let mut errors = 0usize;
    let mut warnings = 0usize;

    for document in index.documents.values().filter(|document| {
        selected_path
            .as_deref()
            .map(|path| document.path == path)
            .unwrap_or(true)
    }) {
        let diagnostics = all_diagnostics
            .get(&document.path)
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .map(|diagnostic| {
                match diagnostic.severity {
                    m16t_core::DiagnosticSeverity::Error => errors += 1,
                    m16t_core::DiagnosticSeverity::Warning => warnings += 1,
                    _ => {}
                }
                diagnostic
            })
            .collect::<Vec<_>>();
        files.push(json!({
            "path": relative_path(root, &document.path),
            "diagnostics": diagnostics,
        }));
    }
    files.sort_by(|left, right| left["path"].as_str().cmp(&right["path"].as_str()));

    Ok(json!({
        "ok": true,
        "scope": if selected_path.is_some() { "document" } else { "workspace" },
        "valid": errors == 0,
        "summary": { "errors": errors, "warnings": warnings, "files": files.len() },
        "files": files,
    }))
}

fn resolve_document_path(root: &Path, path: &Path) -> Result<PathBuf, CommandError> {
    let candidate = if path.is_absolute() {
        path.to_path_buf()
    } else {
        root.join(path)
    };
    let canonical = candidate.canonicalize().map_err(|error| {
        CommandError::new("read-document", format!("{}: {error}", candidate.display()))
    })?;
    if !canonical.starts_with(root) {
        return Err(CommandError::new(
            "invalid-path",
            format!("document path must remain inside {}", root.display()),
        ));
    }
    Ok(canonical)
}

#[derive(Clone, Debug, Deserialize)]
struct WriteTarget {
    path: String,
    scope: String,
    #[serde(rename = "sectionPrefix", default)]
    section_prefix: Option<String>,
    #[serde(rename = "tableOrdinal", default)]
    table_ordinal: Option<u32>,
}

#[derive(Clone, Debug, Deserialize)]
struct MetadataWriteRequest {
    targets: Vec<WriteTarget>,
    metadata: m16t_core::MetadataPatch,
    #[serde(default = "default_write_mode")]
    mode: String,
    #[serde(rename = "dryRun", default)]
    dry_run: bool,
}

fn default_write_mode() -> String {
    "atomic".into()
}

#[derive(Clone, Debug, Deserialize)]
struct DocumentWriteRequest {
    path: String,
    scope: String,
    content: String,
}

#[derive(Clone, Debug, Deserialize)]
struct RequirementWriteRequest {
    target: WriteTarget,
    requirement: RequirementPayload,
}

#[derive(Clone, Debug, Deserialize)]
struct RequirementPayload {
    text: String,
    reasoning: String,
    #[serde(default = "default_priority")]
    priority: String,
    #[serde(default)]
    acceptance: Vec<String>,
    #[serde(default = "default_status")]
    status: String,
}

#[derive(Clone, Debug, Deserialize)]
struct DecisionWriteRequest {
    target: WriteTarget,
    decision: DecisionPayload,
}

#[derive(Clone, Debug, Deserialize)]
struct DecisionPayload {
    question: String,
    outcome: String,
    reasoning: String,
}

fn default_priority() -> String {
    "should".into()
}

fn default_status() -> String {
    "draft".into()
}

fn parse_request<T: for<'de> Deserialize<'de>>(request: &str) -> Result<T, CommandError> {
    serde_json::from_str(request).map_err(|error| {
        CommandError::new("invalid-request", format!("invalid write request: {error}"))
    })
}

fn validate_scope(document: &m16t_core::Document, expected: &str) -> Result<(), CommandError> {
    let actual = document
        .metadata
        .document_type
        .as_deref()
        .map(|value| value.to_ascii_lowercase());
    if actual.as_deref() != Some(&expected.to_ascii_lowercase()) {
        return Err(CommandError::new(
            "document-type-mismatch",
            format!("document type does not match expected scope `{expected}`"),
        ));
    }
    Ok(())
}

fn run_metadata_write(root: &Path, request: &str) -> Result<Value, CommandError> {
    let request: MetadataWriteRequest = parse_request(request)?;
    if request.targets.is_empty() {
        return Err(CommandError::new(
            "missing-target",
            "metadata write requires at least one target",
        ));
    }
    if request.mode != "atomic" && request.mode != "best_effort" {
        return Err(CommandError::new(
            "invalid-mode",
            "mode must be `atomic` or `best_effort`",
        ));
    }

    let mut prepared = Vec::new();
    let mut failed = Vec::new();
    for target in &request.targets {
        let result = (|| {
            let path = resolve_document_path(root, Path::new(&target.path))?;
            let source = fs::read_to_string(&path).map_err(|error| {
                CommandError::new("read-document", format!("{}: {error}", path.display()))
            })?;
            let document = m16t_core::parse_document(&path, &source).document;
            validate_scope(&document, &target.scope)?;
            let updated = m16t_core::apply_metadata_patch(
                &path.to_string_lossy(),
                &source,
                &request.metadata,
            )
            .map_err(|message| CommandError::new("metadata-validation", message))?;
            Ok::<_, CommandError>((path, source, updated))
        })();
        match result {
            Ok(value) => prepared.push(value),
            Err(error) if request.mode == "best_effort" => failed.push(json!({
                "path": target.path,
                "error": error,
            })),
            Err(error) => return Err(error),
        }
    }

    let mut updated_paths = Vec::new();
    let mut unchanged_paths = Vec::new();
    if !request.dry_run {
        for (path, source, updated) in &prepared {
            if source == updated {
                unchanged_paths.push(relative_path(root, &path.to_string_lossy()));
            } else {
                atomic_write(path, updated)?;
                updated_paths.push(relative_path(root, &path.to_string_lossy()));
            }
        }
    } else {
        unchanged_paths = prepared
            .iter()
            .filter(|(_, source, updated)| source == updated)
            .map(|(path, _, _)| relative_path(root, &path.to_string_lossy()))
            .collect();
        updated_paths = prepared
            .iter()
            .filter(|(_, source, updated)| source != updated)
            .map(|(path, _, _)| relative_path(root, &path.to_string_lossy()))
            .collect();
    }
    Ok(json!({
        "ok": true,
        "action": "meta",
        "mode": request.mode,
        "dry_run": request.dry_run,
        "updated": updated_paths,
        "unchanged": unchanged_paths,
        "failed": failed,
        "validated": true,
    }))
}

fn run_document_write(root: &Path, request: &str) -> Result<Value, CommandError> {
    let request: DocumentWriteRequest = parse_request(request)?;
    let path = root.join(&request.path);
    let normalized = m16t_core::normalize_workspace_path(&request.path)
        .map_err(|error| CommandError::new("invalid-path", error))?;
    if normalized != request.path.replace('\\', "/") {
        return Err(CommandError::new(
            "invalid-path",
            "document path must be workspace-relative",
        ));
    }
    let document = m16t_core::parse_document(&path, &request.content).document;
    validate_scope(&document, &request.scope)?;
    if let Some(error) = m16t_core::first_document_error(&document) {
        return Err(CommandError::new("document-validation", error));
    }
    let content = if request.content.ends_with('\n') {
        request.content
    } else {
        format!("{}\n", request.content)
    };
    atomic_write(&path, &content)?;
    Ok(
        json!({ "ok": true, "action": "document", "changed": true, "path": request.path, "validated": true }),
    )
}

fn run_requirement_write(root: &Path, request: &str) -> Result<Value, CommandError> {
    let request: RequirementWriteRequest = parse_request(request)?;
    run_requirements_add(
        root,
        Path::new(&request.target.path),
        &request.requirement,
        Some(&request.target.scope),
        request.target.section_prefix.as_deref(),
        request.target.table_ordinal,
    )
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RuleWriteRequest {
    target: WriteTarget,
    rule: RulePayload,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RulePayload {
    title: String,
    body: String,
}

fn run_rule_write(root: &Path, request: &str) -> Result<Value, CommandError> {
    let request: RuleWriteRequest = parse_request(request)?;
    if request.target.table_ordinal.is_some() {
        return Err(CommandError::new(
            "invalid-target",
            "rules use explicit declarations, not requirement table ordinals",
        ));
    }
    let path = resolve_document_path(root, Path::new(&request.target.path))?;
    let _lock = RequirementFileLock::acquire(&path)?;
    let source = fs::read_to_string(&path)
        .map_err(|error| CommandError::new("read-document", error.to_string()))?;
    let document = m16t_core::parse_document(&path, &source).document;
    validate_scope(&document, &request.target.scope)?;
    let (code, updated) = m16t_core::append_rule_in_section(
        &path.to_string_lossy(),
        &source,
        &request.rule.title,
        &request.rule.body,
        request.target.section_prefix.as_deref(),
    )
    .map_err(|error| CommandError::new("rule-validation", error))?;
    atomic_write(&path, &updated)?;
    Ok(
        json!({ "ok": true, "action": "rule", "code": code, "path": request.target.path, "validated": true }),
    )
}

fn run_decision_write(root: &Path, request: &str) -> Result<Value, CommandError> {
    let request: DecisionWriteRequest = parse_request(request)?;
    let document_path = resolve_document_path(root, Path::new(&request.target.path))?;
    let _lock = RequirementFileLock::acquire(&document_path)?;
    let source = fs::read_to_string(&document_path).map_err(|error| {
        CommandError::new(
            "read-document",
            format!("{}: {error}", document_path.display()),
        )
    })?;
    let document = m16t_core::parse_document(&document_path, &source).document;
    validate_scope(&document, &request.target.scope)?;
    if request.decision.question.trim().is_empty()
        || request.decision.outcome.trim().is_empty()
        || request.decision.reasoning.trim().is_empty()
    {
        return Err(CommandError::new(
            "invalid-decision",
            "question, outcome, and reasoning are required",
        ));
    }
    let next_number = document
        .declarations
        .iter()
        .filter(|declaration| !declaration.requirement && declaration.code.starts_with('D'))
        .filter_map(|declaration| declaration.code[1..].parse::<u32>().ok())
        .max()
        .unwrap_or(0)
        + 1;
    let code = format!("D{next_number}");
    let row = format!(
        "| {code} | {} | {} | {} |",
        escape_table_cell(&request.decision.question),
        escape_table_cell(&request.decision.outcome),
        escape_table_cell(&request.decision.reasoning),
    );
    let updated = insert_marked_row(&source, "Decisions", ":dt:Code", &row)?;
    let candidate = m16t_core::parse_document(&document_path, &updated).document;
    if let Some(error) = m16t_core::first_document_error(&candidate) {
        return Err(CommandError::new("document-validation", error));
    }
    atomic_write(&document_path, &updated)?;
    Ok(json!({
        "ok": true,
        "action": "decision",
        "changed": true,
        "path": relative_path(root, &document_path.to_string_lossy()),
        "code": code,
    }))
}

fn insert_marked_row(
    source: &str,
    section_name: &str,
    marker: &str,
    row: &str,
) -> Result<String, CommandError> {
    let lines: Vec<&str> = source.split_inclusive('\n').collect();
    let heading_index = lines
        .iter()
        .position(|line| {
            let heading = line.trim();
            heading.starts_with("## ") && heading[3..].trim().eq_ignore_ascii_case(section_name)
        })
        .ok_or_else(|| {
            CommandError::new(
                "missing-table",
                format!("document has no {section_name} section"),
            )
        })?;
    let section_end = (heading_index + 1..lines.len())
        .find(|&index| lines[index].trim_start().starts_with("## "))
        .unwrap_or(lines.len());
    let table_start = (heading_index + 1..section_end)
        .find(|&index| lines[index].trim_start().starts_with('|'))
        .ok_or_else(|| {
            CommandError::new(
                "missing-table",
                format!("{section_name} section has no Markdown table"),
            )
        })?;
    if !lines[table_start].contains(marker) {
        return Err(CommandError::new(
            "invalid-table-marker",
            format!("{section_name} table must use {marker} in its first header cell"),
        ));
    }
    let mut table_end = table_start;
    while table_end < lines.len() && lines[table_end].trim_start().starts_with('|') {
        table_end += 1;
    }
    let mut result = String::with_capacity(source.len() + row.len() + 1);
    for line in &lines[..table_end] {
        result.push_str(line);
    }
    if !result.ends_with('\n') {
        result.push('\n');
    }
    result.push_str(row);
    result.push('\n');
    for line in &lines[table_end..] {
        result.push_str(line);
    }
    Ok(result)
}

fn run_requirements_list(root: &Path, path: &Path) -> Result<Value, CommandError> {
    let document_path = resolve_document_path(root, path)?;
    let text = fs::read_to_string(&document_path).map_err(|error| {
        CommandError::new(
            "read-document",
            format!("{}: {error}", document_path.display()),
        )
    })?;
    let document = m16t_core::parse_document(&document_path, &text).document;
    let requirements = document
        .declarations
        .iter()
        .filter(|declaration| declaration.requirement)
        .map(|declaration| {
            let section_title = declaration.table_ordinal.and_then(|ordinal| {
                document
                    .requirement_tables
                    .iter()
                    .find(|table| table.ordinal == ordinal)
                    .and_then(|table| table.section_title.clone())
            });
            json!({
                "code": declaration.display_code,
                "qualified_id": declaration.qualified_id,
                "line": declaration.source.range.start.line + 1,
                "snippet": declaration.source.snippet,
                "section_prefix": declaration.section_prefix,
                "section_title": section_title,
                "table_ordinal": declaration.table_ordinal,
            })
        })
        .collect::<Vec<_>>();
    let sections = document
        .requirement_sections
        .iter()
        .map(|section| {
            json!({
                "prefix": section.prefix,
                "title": section.title,
                "ordinal": section.ordinal,
                "table_ordinal": section.table_ordinal,
            })
        })
        .collect::<Vec<_>>();
    let tables = document
        .requirement_tables
        .iter()
        .map(|table| {
            json!({
                "ordinal": table.ordinal,
                "section_prefix": table.section_prefix,
                "section_title": table.section_title,
                "first_data_line": table.first_data_line + 1,
                "last_data_line": table.last_data_line + 1,
            })
        })
        .collect::<Vec<_>>();
    Ok(json!({
        "ok": true,
        "path": relative_path(root, &document_path.to_string_lossy()),
        "requirements": requirements,
        "sections": sections,
        "tables": tables,
    }))
}

fn run_requirements_add(
    root: &Path,
    path: &Path,
    requirement: &RequirementPayload,
    expected_type: Option<&str>,
    section_prefix: Option<&str>,
    table_ordinal: Option<u32>,
) -> Result<Value, CommandError> {
    let RequirementPayload {
        text,
        priority,
        reasoning,
        acceptance,
        status,
    } = requirement;
    let document_path = resolve_document_path(root, path)?;
    let _lock = RequirementFileLock::acquire(&document_path)?;
    let source = fs::read_to_string(&document_path).map_err(|error| {
        CommandError::new(
            "read-document",
            format!("{}: {error}", document_path.display()),
        )
    })?;
    let document = m16t_core::parse_document(&document_path, &source).document;
    if let Some(expected_type) = expected_type {
        let actual_type = document
            .metadata
            .document_type
            .as_deref()
            .map(|value| value.to_ascii_lowercase());
        if actual_type != Some(expected_type.to_ascii_lowercase()) {
            return Err(CommandError::new(
                "document-type-mismatch",
                format!("document is not a {expected_type} document"),
            ));
        }
    }
    if let Some(error) = m16t_core::first_document_error(&document) {
        return Err(CommandError::new("document-validation", error));
    }
    let selected = if document.requirement_sections.is_empty() {
        if section_prefix.is_some() {
            return Err(CommandError::new(
                "unknown-section",
                "a section prefix requires an explicit :rcs: requirement section",
            ));
        }
        if let Some(ordinal) = table_ordinal {
            if !document
                .requirement_tables
                .iter()
                .any(|table| table.ordinal == ordinal && table.section_prefix.is_none())
            {
                return Err(CommandError::new(
                    "unknown-table",
                    format!("no legacy requirement table has ordinal {ordinal}"),
                ));
            }
        } else if document.requirement_tables.len() != 1 {
            return Err(CommandError::new(
                "ambiguous-section",
                "select a section prefix when the document has multiple requirement tables",
            ));
        }
        None
    } else {
        let section = match (section_prefix, table_ordinal) {
            (Some(prefix), Some(ordinal)) => document
                .requirement_sections
                .iter()
                .find(|section| section.prefix == prefix && section.table_ordinal == Some(ordinal)),
            (Some(prefix), None) => document
                .requirement_sections
                .iter()
                .find(|section| section.prefix == prefix),
            (None, Some(ordinal)) => document
                .requirement_sections
                .iter()
                .find(|section| section.table_ordinal == Some(ordinal)),
            (None, None) if document.requirement_sections.len() == 1 => {
                document.requirement_sections.first()
            }
            (None, None) => {
                return Err(CommandError::new(
                    "ambiguous-section",
                    format!(
                        "select one of: {}",
                        document
                            .requirement_sections
                            .iter()
                            .map(|section| format!("{} ({})", section.prefix, section.title))
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                ));
            }
        };
        Some(section.ok_or_else(|| {
            CommandError::new(
                "unknown-section",
                format!(
                    "no requirement section matches prefix `{}`",
                    section_prefix.unwrap_or_default()
                ),
            )
        })?)
    };
    let (code, selected_prefix, selected_title, selected_table) = if let Some(section) = selected {
        let next = document
            .declarations
            .iter()
            .filter(|declaration| declaration.requirement)
            .filter_map(|declaration| namespaced_suffix(&declaration.display_code, &section.prefix))
            .max()
            .unwrap_or(0)
            + 1;
        (
            format!("REQ-{}-{next:03}", section.prefix),
            Some(section.prefix.as_str()),
            Some(section.title.as_str()),
            table_ordinal.or(section.table_ordinal),
        )
    } else {
        let next = document
            .declarations
            .iter()
            .filter(|declaration| declaration.requirement)
            .filter_map(|declaration| legacy_suffix(&declaration.display_code))
            .max()
            .unwrap_or(0)
            + 1;
        (
            format!("REQ-{next:03}"),
            None,
            None,
            table_ordinal.or_else(|| {
                document
                    .requirement_tables
                    .first()
                    .map(|table| table.ordinal)
            }),
        )
    };
    let row = format!(
        "| {code} | {} | {} | {} | {} | {} |",
        escape_table_cell(text),
        escape_table_cell(reasoning),
        escape_table_cell(priority),
        escape_table_cell(&acceptance.join("; ")),
        escape_table_cell(status),
    );
    let table = document
        .requirement_tables
        .iter()
        .find(|table| Some(table.ordinal) == selected_table)
        .ok_or_else(|| {
            CommandError::new(
                "missing-requirements-table",
                "selected requirement table was not found",
            )
        })?;
    let updated = insert_requirement_row(&source, &row, table);
    let candidate = m16t_core::parse_document(&document_path, &updated).document;
    if let Some(error) = m16t_core::first_document_error(&candidate) {
        return Err(CommandError::new("document-validation", error));
    }
    atomic_write(&document_path, &updated)?;
    Ok(json!({
        "ok": true,
        "changed": true,
        "path": relative_path(root, &document_path.to_string_lossy()),
        "code": code,
        "section_prefix": selected_prefix,
        "section_title": selected_title,
        "table_ordinal": selected_table,
    }))
}

fn namespaced_suffix(code: &str, prefix: &str) -> Option<u32> {
    let expected = format!("REQ-{prefix}-");
    let suffix = code.strip_prefix(&expected)?;
    (suffix.len() >= 3 && suffix.bytes().all(|byte| byte.is_ascii_digit()))
        .then(|| suffix.parse().ok())
        .flatten()
}

fn legacy_suffix(code: &str) -> Option<u32> {
    let suffix = code.strip_prefix("REQ-")?;
    (suffix.len() >= 3 && suffix.bytes().all(|byte| byte.is_ascii_digit()))
        .then(|| suffix.parse().ok())
        .flatten()
}

fn insert_requirement_row(source: &str, row: &str, table: &m16t_core::RequirementTable) -> String {
    let lines: Vec<&str> = source.split_inclusive('\n').collect();
    let table_end = table.last_data_line as usize + 1;
    let newline = if source.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    let mut result = String::with_capacity(source.len() + row.len() + 1);
    for line in &lines[..table_end] {
        result.push_str(line);
    }
    if !result.ends_with('\n') {
        result.push_str(newline);
    }
    result.push_str(row);
    result.push_str(newline);
    for line in &lines[table_end..] {
        result.push_str(line);
    }
    result
}

fn escape_table_cell(value: &str) -> String {
    value.trim().replace('|', "\\|").replace('\n', " ")
}

struct RequirementFileLock {
    path: PathBuf,
}

impl RequirementFileLock {
    fn acquire(document: &Path) -> Result<Self, CommandError> {
        let path = document.with_file_name(format!(
            ".{}.requirements.lock",
            document
                .file_name()
                .and_then(|value| value.to_str())
                .unwrap_or("document")
        ));
        for _ in 0..100 {
            match OpenOptions::new().write(true).create_new(true).open(&path) {
                Ok(_) => return Ok(Self { path }),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                    sleep(Duration::from_millis(10));
                }
                Err(error) => {
                    return Err(CommandError::new(
                        "lock-document",
                        format!("{}: {error}", document.display()),
                    ));
                }
            }
        }
        Err(CommandError::new(
            "lock-timeout",
            format!("timed out waiting to update {}", document.display()),
        ))
    }
}

impl Drop for RequirementFileLock {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

fn atomic_write(path: &Path, content: &str) -> Result<(), CommandError> {
    let name = path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("document");
    let temporary = path.with_file_name(format!(".{name}.{}.tmp", std::process::id()));
    fs::write(&temporary, content).map_err(|error| {
        CommandError::new("write-document", format!("{}: {error}", path.display()))
    })?;
    fs::rename(&temporary, path).map_err(|error| {
        let _ = fs::remove_file(&temporary);
        CommandError::new("write-document", format!("{}: {error}", path.display()))
    })
}

fn run_document_query(
    root: &Path,
    document_id: &str,
    kind: Option<DeclarationKind>,
) -> Result<Value, CommandError> {
    let index = load_index(root)?;
    let normalized_id = normalize(document_id);
    let matches = index
        .documents
        .values()
        .filter(|document| {
            document.is_traceability_document()
                && document.metadata.id.as_deref().map(normalize).as_deref()
                    == Some(normalized_id.as_str())
        })
        .collect::<Vec<_>>();
    let document = match matches.as_slice() {
        [] => {
            return Err(CommandError::new(
                "unknown-document",
                format!("Unknown document ID `{document_id}`"),
            ))
        }
        [document] => *document,
        _ => {
            return Err(CommandError::new(
                "ambiguous-document",
                format!("Document ID `{document_id}` is declared by multiple files"),
            ))
        }
    };

    let mut declarations = document
        .declarations
        .iter()
        .filter(|declaration| kind.map(|kind| kind.matches(declaration)).unwrap_or(true))
        .cloned()
        .collect::<Vec<_>>();
    declarations.sort_by(|left, right| left.qualified_id.cmp(&right.qualified_id));
    for declaration in &mut declarations {
        declaration.source.path = relative_path(root, &declaration.source.path);
    }

    Ok(json!({
        "ok": true,
        "document_id": normalized_id,
        "path": relative_path(root, &document.path),
        "kind": kind.map(DeclarationKind::as_str),
        "metadata": document.metadata,
        "rule_sections": document.rule_sections,
        "declarations": declarations,
    }))
}

fn relative_path(root: &Path, path: &str) -> String {
    Path::new(path)
        .strip_prefix(root)
        .unwrap_or_else(|_| Path::new(path))
        .to_string_lossy()
        .replace('\\', "/")
}
