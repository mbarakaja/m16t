//! Workspace configuration, document storage, and Markdown discovery.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use crate::model::{Declaration, Diagnostic, Document, Reference, TermDeclaration, TermReference};
use crate::parser::parse_document;

/// Incrementally maintained workspace-wide traceability index.
#[derive(Clone, Debug, Default)]
pub struct WorkspaceIndex {
    /// Parsed documents keyed by workspace path.
    pub documents: HashMap<String, Document>,
    /// Discovery configuration used for this index.
    pub config: WorkspaceConfig,
}

/// A document supplied to the in-memory workspace-index API.
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
pub struct WorkspaceDocumentInput {
    /// POSIX workspace-relative document path.
    pub path: String,
    /// Markdown document text.
    pub text: String,
}

/// A duplicate semantic identity found while building a workspace index.
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
pub struct WorkspaceDuplicate {
    /// Identity category, such as `document`, `requirement`, or `decision`.
    pub kind: String,
    /// Normalized identity shared by multiple declarations or documents.
    pub identity: String,
    /// Workspace-relative paths participating in the duplicate.
    pub paths: Vec<String>,
}

/// Deterministic semantic snapshot returned by workspace-index APIs.
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
pub struct WorkspaceIndexResult {
    /// Parsed documents ordered by normalized workspace path.
    pub documents: Vec<Document>,
    /// Active declarations ordered by source path and source range.
    pub declarations: Vec<Declaration>,
    /// References from active documents ordered by source path and source range.
    pub references: Vec<Reference>,
    /// Unique structurally valid active terms, ordered by preferred label and ID.
    pub term_declarations: Vec<TermDeclaration>,
    /// References from eligible sources, with workspace resolution state.
    pub term_references: Vec<TermReference>,
    /// Diagnostics grouped by normalized workspace path.
    pub diagnostics: BTreeMap<String, Vec<Diagnostic>>,
    /// Duplicate semantic identities ordered by category and identity.
    pub duplicates: Vec<WorkspaceDuplicate>,
}

/// m16t workspace settings from the optional `m16t.toml`.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct WorkspaceConfig {
    /// Workspace inclusion and exclusion rules.
    #[serde(default)]
    pub workspace: WorkspaceBoundary,
}

/// Markdown discovery boundaries from `[workspace]` in `m16t.toml`.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct WorkspaceBoundary {
    /// Directories or globs to include. Empty means the workspace root.
    #[serde(default = "default_includes")]
    pub includes: Vec<String>,
    /// Directories or globs to exclude.
    #[serde(default)]
    pub excludes: Vec<String>,
}

fn default_includes() -> Vec<String> {
    vec![".".into()]
}

impl WorkspaceIndex {
    /// Creates an empty index using the supplied discovery configuration.
    pub fn new(config: WorkspaceConfig) -> Self {
        Self {
            documents: HashMap::new(),
            config,
        }
    }

    /// Creates an index from normalized, workspace-relative document records.
    pub fn from_documents(documents: &[WorkspaceDocumentInput]) -> Result<Self, String> {
        let mut index = Self::default();
        let mut paths = HashSet::new();
        for document in documents {
            let path = normalize_workspace_path(&document.path)?;
            if !paths.insert(path.clone()) {
                return Err(format!("duplicate document path `{path}`"));
            }
            index.update(path, &document.text);
        }
        Ok(index)
    }

    /// Parses or replaces a document and refreshes workspace resolution on demand.
    pub fn update(&mut self, path: impl AsRef<Path>, text: &str) {
        let key = path.as_ref().to_string_lossy().to_string();
        self.documents
            .insert(key.clone(), parse_document(&key, text).document);
    }

    /// Removes a document from the index.
    pub fn remove(&mut self, path: impl AsRef<Path>) {
        self.documents
            .remove(&path.as_ref().to_string_lossy().to_string());
    }

    /// Returns the parsed document for a workspace path.
    pub fn document(&self, path: &str) -> Option<&Document> {
        self.documents.get(path)
    }

    /// Returns documents that are eligible for semantic indexing.
    pub(crate) fn active_documents(&self) -> Vec<&Document> {
        let mut counts = HashMap::<String, usize>::new();
        for document in self
            .documents
            .values()
            .filter(|document| document.is_traceability_document())
        {
            if let Some(id) = &document.metadata.id {
                *counts.entry(crate::normalize(id)).or_default() += 1;
            }
        }
        self.documents
            .values()
            .filter(|document| document.is_traceability_document())
            .filter(|document| !document.is_terminal())
            .filter(|document| {
                document
                    .metadata
                    .id
                    .as_ref()
                    .and_then(|id| counts.get(&crate::normalize(id)))
                    == Some(&1)
            })
            .collect()
    }

    /// Materializes a deterministic semantic snapshot for external consumers.
    pub fn snapshot(&self) -> WorkspaceIndexResult {
        let mut documents = self.documents.values().cloned().collect::<Vec<_>>();
        documents.sort_by(|left, right| left.path.cmp(&right.path));

        let active_paths = self
            .active_documents()
            .into_iter()
            .map(|document| document.path.clone())
            .collect::<HashSet<_>>();
        let mut declarations = Vec::new();
        let mut references = Vec::new();
        for document in self
            .documents
            .values()
            .filter(|document| active_paths.contains(&document.path))
        {
            declarations.extend(document.declarations.clone());
            references.extend(document.references.clone());
        }
        declarations.sort_by(|left, right| {
            source_order(
                &left.source.path,
                &left.source.range.start,
                &right.source.path,
                &right.source.range.start,
            )
        });
        references.sort_by(|left, right| {
            source_order(
                &left.source.path,
                &left.source.range.start,
                &right.source.path,
                &right.source.range.start,
            )
        });

        let diagnostics = self
            .all_diagnostics()
            .into_iter()
            .collect::<BTreeMap<_, _>>();
        let duplicates = self.duplicates();
        WorkspaceIndexResult {
            documents,
            declarations,
            references,
            term_declarations: self.terms(None, None),
            term_references: self.resolved_term_references(),
            diagnostics,
            duplicates,
        }
    }

    fn duplicates(&self) -> Vec<WorkspaceDuplicate> {
        let mut groups = BTreeMap::<(String, String), HashSet<String>>::new();
        for document in self
            .documents
            .values()
            .filter(|document| document.is_traceability_document())
        {
            if let Some(id) = &document.metadata.id {
                groups
                    .entry(("document".into(), crate::normalize(id)))
                    .or_default()
                    .insert(document.path.clone());
            }
            for declaration in &document.declarations {
                let kind = if declaration.requirement {
                    "requirement"
                } else {
                    "decision"
                };
                groups
                    .entry((kind.into(), declaration.qualified_id.clone()))
                    .or_default()
                    .insert(document.path.clone());
            }
        }
        let mut duplicates = groups
            .into_iter()
            .filter(|(_, paths)| paths.len() > 1)
            .map(|((kind, identity), paths)| WorkspaceDuplicate {
                kind,
                identity,
                paths: {
                    let mut paths = paths.into_iter().collect::<Vec<_>>();
                    paths.sort();
                    paths
                },
            })
            .collect::<Vec<_>>();
        duplicates.extend(self.term_duplicates());
        duplicates.sort_by(|left, right| {
            left.kind
                .cmp(&right.kind)
                .then(left.identity.cmp(&right.identity))
        });
        duplicates
    }
}

/// Builds a deterministic workspace index from path/text records.
pub fn build_workspace_index_from_documents(
    documents: &[WorkspaceDocumentInput],
) -> Result<WorkspaceIndexResult, String> {
    Ok(WorkspaceIndex::from_documents(documents)?.snapshot())
}

/// Builds a deterministic workspace index by scanning a content root.
pub fn build_workspace_index(
    content_root: &Path,
    config_root: Option<&Path>,
) -> Result<WorkspaceIndexResult, String> {
    let config = load_workspace_config(config_root.unwrap_or(content_root))?;
    let mut documents = Vec::new();
    for path in discover_markdown(content_root, &config) {
        let text = fs::read_to_string(&path)
            .map_err(|error| format!("{}: {error}", path.to_string_lossy()))?;
        let relative = path
            .strip_prefix(content_root)
            .map_err(|_| format!("document is outside content root: {}", path.display()))?
            .to_string_lossy()
            .replace('\\', "/");
        documents.push(WorkspaceDocumentInput {
            path: normalize_workspace_path(&relative)?,
            text,
        });
    }
    documents.sort_by(|left, right| left.path.cmp(&right.path));
    let mut index = WorkspaceIndex::from_documents(&documents)?;
    index.config = config;
    Ok(index.snapshot())
}

/// Normalizes and validates a POSIX workspace-relative path.
pub fn normalize_workspace_path(path: &str) -> Result<String, String> {
    if path.is_empty() || path.starts_with('/') || path.contains('\0') {
        return Err(format!("path must be workspace-relative: `{path}`"));
    }
    let path = path.replace('\\', "/");
    if path.len() >= 2 && path.as_bytes()[1] == b':' {
        return Err(format!("path must be workspace-relative: `{path}`"));
    }
    let mut parts = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => return Err(format!("path must not escape workspace: `{path}`")),
            value => parts.push(value),
        }
    }
    if parts.is_empty() {
        return Err(format!("path must name a document: `{path}`"));
    }
    Ok(parts.join("/"))
}

pub(crate) fn source_order(
    left_path: &str,
    left_position: &crate::model::Position,
    right_path: &str,
    right_position: &crate::model::Position,
) -> std::cmp::Ordering {
    left_path
        .cmp(right_path)
        .then(left_position.line.cmp(&right_position.line))
        .then(left_position.character.cmp(&right_position.character))
}

/// Loads `[workspace]` from `m16t.toml`, or returns default boundaries
/// when the optional configuration is absent.
pub fn load_workspace_config(root: &Path) -> Result<WorkspaceConfig, String> {
    let path = root.join("m16t.toml");
    if !path.exists() {
        return Ok(WorkspaceConfig::default());
    }
    let text = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    toml::from_str(&text).map_err(|e| format!("Invalid m16t.toml: {e}"))
}

/// Tests discovery eligibility without requiring the source path to exist.
///
/// `path` may be absolute beneath `root`, root-prefixed relative, or directly
/// workspace-relative. The predicate shares discovery's Markdown extension,
/// built-in exclusions, and configured boundary matchers.
pub fn workspace_path_included(root: &Path, path: &Path, config: &WorkspaceConfig) -> bool {
    let relative = if path.is_absolute() {
        let Ok(relative) = path.strip_prefix(root) else {
            return false;
        };
        relative
    } else {
        path.strip_prefix(root).unwrap_or(path)
    };
    let Ok(relative) = normalize_workspace_path(&relative.to_string_lossy()) else {
        return false;
    };
    if relative
        .split('/')
        .any(|part| part.starts_with('.') || matches!(part, "node_modules" | "target" | ".git"))
    {
        return false;
    }
    if !Path::new(&relative)
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("md"))
    {
        return false;
    }
    // Discovery prunes excluded directories before reaching their children.
    // Check each ancestor as well as the complete source path to share that
    // behavior for unsaved buffers.
    let mut prefix_end = 0;
    for part in relative.split('/') {
        prefix_end += part.len();
        if excluded(&relative[..prefix_end], &config.workspace.excludes) {
            return false;
        }
        prefix_end += 1;
    }
    let mut candidate = root.to_path_buf();
    for part in relative.split('/') {
        candidate.push(part);
        if fs::symlink_metadata(&candidate).is_ok_and(|metadata| metadata.file_type().is_symlink())
        {
            return false;
        }
    }
    included(&relative, &config.workspace.includes)
}

/// Discovers Markdown files while honoring configured and built-in exclusions.
pub fn discover_markdown(root: &Path, config: &WorkspaceConfig) -> Vec<PathBuf> {
    let mut files = Vec::new();
    discover_recursive(root, root, config, &mut files);
    files.sort();
    files
}

fn discover_recursive(root: &Path, dir: &Path, config: &WorkspaceConfig, files: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') || matches!(name.as_str(), "node_modules" | "target" | ".git") {
            continue;
        }
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if meta.file_type().is_symlink() {
            continue;
        }
        let rel = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        if excluded(&rel, &config.workspace.excludes) {
            continue;
        }
        if meta.is_dir() {
            discover_recursive(root, &path, config, files);
        } else if workspace_path_included(root, &path, config) {
            files.push(path);
        }
    }
}

fn included(path: &str, includes: &[String]) -> bool {
    includes.is_empty()
        || includes.iter().any(|i| {
            i == "."
                || path == i.trim_end_matches('/')
                || path.starts_with(&format!("{}/", i.trim_end_matches('/')))
                || glob_match(i, path)
        })
}
fn excluded(path: &str, excludes: &[String]) -> bool {
    excludes.iter().any(|x| {
        path == x.trim_end_matches('/')
            || path.starts_with(&format!("{}/", x.trim_end_matches('/')))
            || glob_match(x, path)
    })
}
fn glob_match(pattern: &str, path: &str) -> bool {
    let p = pattern.trim_matches('/').replace("**", "*");
    if p.contains('*') {
        let parts: Vec<&str> = p.split('*').collect();
        parts.first().map(|x| path.starts_with(*x)).unwrap_or(false)
            && parts.last().map(|x| path.ends_with(*x)).unwrap_or(false)
    } else {
        path == p
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temporary_workspace() -> PathBuf {
        let suffix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock must be after the Unix epoch")
            .as_nanos();
        let path = std::env::temp_dir().join(format!("m16t-workspace-{suffix}"));
        fs::create_dir_all(&path).expect("temporary workspace should be created");
        path
    }

    #[test]
    fn ensure_loads_optional_workspace_settings() {
        // Arrange
        let root = temporary_workspace();
        fs::write(
            root.join("m16t.toml"),
            "[workspace]\nincludes = [\"docs/product\"]\nexcludes = [\"docs/drafts/**\"]\n",
        )
        .expect("configuration should be written");

        // Act
        let config = load_workspace_config(&root).expect("configuration should be valid");

        // Assert
        assert_eq!(config.workspace.includes, vec!["docs/product"]);
        assert_eq!(config.workspace.excludes, vec!["docs/drafts/**"]);
        fs::remove_dir_all(root).expect("temporary workspace should be removed");
    }

    #[test]
    fn ensure_uses_default_scope_without_m16t_toml() {
        // Arrange
        let root = temporary_workspace();
        fs::write(
            root.join("other.toml"),
            "[workspace]\nincludes = [\"docs/product\"]\n",
        )
        .expect("unrelated configuration should be written");

        // Act
        let config = load_workspace_config(&root).expect("missing optional configuration is valid");

        // Assert
        assert!(config.workspace.includes.is_empty());
        fs::remove_dir_all(root).expect("temporary workspace should be removed");
    }

    #[test]
    fn ensure_discovers_included_markdown_and_skips_excluded_content() {
        // Arrange
        let root = temporary_workspace();
        fs::create_dir_all(root.join("docs/drafts"))
            .expect("document directories should be created");
        fs::create_dir_all(root.join("node_modules")).expect("ignored directory should be created");
        fs::write(root.join("docs/keep.md"), "# Keep")
            .expect("included document should be written");
        fs::write(root.join("docs/drafts/skip.md"), "# Skip")
            .expect("excluded document should be written");
        fs::write(root.join("notes.md"), "# Outside").expect("outside document should be written");
        fs::write(root.join("node_modules/dependency.md"), "# Dependency")
            .expect("dependency document should be written");
        let config = WorkspaceConfig {
            workspace: WorkspaceBoundary {
                includes: vec!["docs".into()],
                excludes: vec!["docs/drafts/**".into()],
            },
        };

        // Act
        let files = discover_markdown(&root, &config);
        let relative = files
            .iter()
            .map(|path| {
                path.strip_prefix(&root)
                    .expect("path should be inside workspace")
            })
            .collect::<Vec<_>>();

        // Assert
        assert_eq!(relative, vec![std::path::Path::new("docs/keep.md")]);
        fs::remove_dir_all(root).expect("temporary workspace should be removed");
    }
}
