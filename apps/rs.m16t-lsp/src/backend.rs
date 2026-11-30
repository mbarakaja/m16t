//! Shared state and workspace operations for the language server.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::protocol;
use m16t_core::{
    discover_markdown, load_workspace_config, parse_document, workspace_path_included,
    DiagnosticSeverity as CoreSeverity, Position as CorePosition, WorkspaceIndex,
};
use tokio::sync::{Mutex, RwLock};
use tower_lsp::lsp_types::{Diagnostic, DiagnosticSeverity, Location, NumberOrString};
use tower_lsp::Client;
use url::Url;

#[derive(Clone)]
pub(crate) struct Backend {
    pub(crate) client: Client,
    pub(crate) root: Arc<RwLock<Option<PathBuf>>>,
    pub(crate) index: Arc<RwLock<WorkspaceIndex>>,
    pub(crate) open_text: Arc<RwLock<HashMap<String, String>>>,
    pub(crate) versions: Arc<RwLock<HashMap<String, i32>>>,
    // Serialize buffer/index mutations and their diagnostic publications.
    pub(crate) updates: Arc<Mutex<()>>,
    local_diagnostics: Arc<RwLock<HashMap<Url, Vec<Diagnostic>>>>,
    published: Arc<Mutex<HashSet<Url>>>,
}

impl Backend {
    pub(crate) fn new(client: Client) -> Self {
        Self {
            client,
            root: Arc::new(RwLock::new(None)),
            index: Arc::new(RwLock::new(WorkspaceIndex::default())),
            open_text: Arc::new(RwLock::new(HashMap::new())),
            versions: Arc::new(RwLock::new(HashMap::new())),
            updates: Arc::new(Mutex::new(())),
            local_diagnostics: Arc::new(RwLock::new(HashMap::new())),
            published: Arc::new(Mutex::new(HashSet::new())),
        }
    }

    pub(crate) async fn source_key(&self, path: &Path) -> Option<String> {
        let root = self.root.read().await;
        protocol::workspace_path(root.as_deref()?, path)
    }

    pub(crate) async fn source_uri(&self, path: &str) -> Option<Url> {
        let root = self.root.read().await;
        protocol::uri_for_source(root.as_deref(), path)
    }

    pub(crate) async fn publish_all(&self) {
        let root = self.root.read().await.clone();
        let mut diagnostics = HashMap::new();
        for (path, issues) in self.index.read().await.all_diagnostics() {
            if let Some(uri) = protocol::uri_for_source(root.as_deref(), &path) {
                diagnostics.insert(uri, issues.iter().map(lsp_diagnostic).collect::<Vec<_>>());
            }
        }
        diagnostics.extend(self.local_diagnostics.read().await.clone());
        let current = diagnostics.keys().cloned().collect::<HashSet<_>>();
        let previous = std::mem::replace(&mut *self.published.lock().await, current);
        for uri in previous {
            diagnostics.entry(uri).or_default();
        }
        let versions = self.versions.read().await;
        let mut publications = diagnostics
            .into_iter()
            .map(|(uri, issues)| {
                let version = versions.get(uri.as_str()).copied();
                (uri, issues, version)
            })
            .collect::<Vec<_>>();
        drop(versions);
        publications.sort_by(|left, right| left.0.as_str().cmp(right.0.as_str()));
        for (uri, issues, version) in publications {
            self.client.publish_diagnostics(uri, issues, version).await;
        }
    }

    // The caller holds `updates` while synchronizing buffers and the index.
    pub(crate) async fn refresh_path(&self, path: &Path, text: &str) {
        let Some(uri) = Url::from_file_path(path).ok() else {
            return;
        };
        let root = self.root.read().await.clone();
        let key = root
            .as_deref()
            .and_then(|root| protocol::workspace_path(root, path));
        let mut index = self.index.write().await;
        let included = root
            .as_deref()
            .is_some_and(|root| workspace_path_included(root, path, &index.config));
        let mut local = self.local_diagnostics.write().await;
        if included {
            if let Some(key) = key {
                index.update(key, text);
                local.remove(&uri);
            }
        } else {
            if let Some(key) = key {
                index.remove(key);
            }
            local.insert(uri, local_diagnostics(&path.to_string_lossy(), text));
        }
        drop(local);
        drop(index);
        self.publish_all().await;
    }

    pub(crate) async fn initialize_workspace(&self, root: PathBuf) {
        let _update = self.updates.lock().await;
        *self.root.write().await = Some(root);
        self.reload_workspace().await;
    }

    // Rebuild discovery while retaining every open buffer as the source of truth.
    // The caller holds `updates` and publishes after initialization is complete.
    pub(crate) async fn reload_workspace(&self) {
        let Some(root) = self.root.read().await.clone() else {
            return;
        };
        let config = match load_workspace_config(&root) {
            Ok(config) => config,
            Err(error) => {
                self.client
                    .log_message(tower_lsp::lsp_types::MessageType::ERROR, error)
                    .await;
                self.index.read().await.config.clone()
            }
        };
        let mut index = WorkspaceIndex::new(config);
        let texts = self.open_text.read().await;
        for path in discover_markdown(&root, &index.config) {
            let Some(key) = protocol::workspace_path(&root, &path) else {
                continue;
            };
            let uri = Url::from_file_path(&path).ok();
            if let Some(text) = uri.as_ref().and_then(|uri| texts.get(uri.as_str())) {
                index.update(key, text);
            } else if let Ok(text) = std::fs::read_to_string(&path) {
                index.update(key, &text);
            }
        }
        let mut local = HashMap::new();
        for (uri, text) in texts.iter() {
            let Ok(uri) = Url::parse(uri) else {
                continue;
            };
            let Some(path) = protocol::path_for_uri(&uri) else {
                continue;
            };
            if workspace_path_included(&root, &path, &index.config) {
                if let Some(key) = protocol::workspace_path(&root, &path) {
                    if index.document(&key).is_none() {
                        index.update(key, text);
                    }
                }
            } else {
                local.insert(uri, local_diagnostics(&path.to_string_lossy(), text));
            }
        }
        drop(texts);
        *self.index.write().await = index;
        *self.local_diagnostics.write().await = local;
    }

    // Read watched paths only when no live buffer overrides their disk content.
    // The caller holds `updates`; a move is processed as one atomic batch.
    pub(crate) async fn refresh_disk_paths(&self, paths: &[PathBuf]) {
        let root = self.root.read().await.clone();
        let texts = self.open_text.read().await;
        let mut index = self.index.write().await;
        let mut local = self.local_diagnostics.write().await;
        for path in paths {
            let Some(uri) = Url::from_file_path(path).ok() else {
                continue;
            };
            let key = root
                .as_deref()
                .and_then(|root| protocol::workspace_path(root, path));
            let included = root
                .as_deref()
                .is_some_and(|root| workspace_path_included(root, path, &index.config));
            if included {
                if let Some(key) = key {
                    if let Some(text) = texts.get(uri.as_str()) {
                        index.update(key, text);
                    } else if let Ok(text) = std::fs::read_to_string(path) {
                        index.update(key, &text);
                    } else {
                        index.remove(key);
                    }
                }
                local.remove(&uri);
            } else {
                if let Some(key) = key {
                    index.remove(key);
                }
                if let Some(text) = texts.get(uri.as_str()) {
                    local.insert(uri, local_diagnostics(&path.to_string_lossy(), text));
                } else {
                    local.remove(&uri);
                }
            }
        }
        drop(local);
        drop(index);
        drop(texts);
        self.publish_all().await;
    }

    pub(crate) async fn forget_local_diagnostics(&self, uri: &Url) {
        self.local_diagnostics.write().await.remove(uri);
    }

    pub(crate) async fn target_at(
        &self,
        params: &tower_lsp::lsp_types::TextDocumentPositionParams,
    ) -> Option<String> {
        let path = protocol::path_for_uri(&params.text_document.uri)?;
        let key = self.source_key(&path).await?;
        self.index.read().await.symbol_at(
            &key,
            CorePosition::new(params.position.line, params.position.character),
        )
    }

    pub(crate) async fn node_location(&self, id: &str) -> Option<Location> {
        let index = self.index.read().await;
        if let Some(term) = index.term(id) {
            return Some(Location {
                uri: self.source_uri(&term.source.path).await?,
                range: protocol::lsp_range(&term.id_range),
            });
        }
        let (nodes, _) = index.graph();
        let node = nodes.get(id)?;
        Some(Location {
            uri: self.source_uri(&node.uri).await?,
            range: protocol::lsp_range(&node.range),
        })
    }

    pub(crate) async fn graph_query(
        &self,
        target_id: &str,
        depth: i32,
        limit: usize,
        direction: &str,
    ) -> Result<serde_json::Value, String> {
        let result = self
            .index
            .read()
            .await
            .graph_query(target_id, depth, limit, direction)?;
        serde_json::to_value(result).map_err(|error| error.to_string())
    }
}

fn local_diagnostics(path: &str, text: &str) -> Vec<Diagnostic> {
    parse_document(path, text)
        .document
        .diagnostics
        .iter()
        .map(lsp_diagnostic)
        .collect()
}

fn lsp_diagnostic(diagnostic: &m16t_core::Diagnostic) -> Diagnostic {
    Diagnostic {
        range: protocol::lsp_range(&diagnostic.range),
        severity: Some(match diagnostic.severity {
            CoreSeverity::Error => DiagnosticSeverity::ERROR,
            CoreSeverity::Warning => DiagnosticSeverity::WARNING,
            CoreSeverity::Information => DiagnosticSeverity::INFORMATION,
            CoreSeverity::Hint => DiagnosticSeverity::HINT,
        }),
        code: Some(NumberOrString::String(diagnostic.code.clone())),
        code_description: None,
        source: Some("m16t".into()),
        message: diagnostic.message.clone(),
        related_information: None,
        tags: None,
        data: None,
    }
}
