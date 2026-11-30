//! Handlers for document synchronization and watched-file updates.

use std::collections::BTreeSet;

use crate::backend::Backend;
use crate::protocol;
use tower_lsp::lsp_types::*;

pub(crate) async fn did_open(backend: &Backend, params: DidOpenTextDocumentParams) {
    let document = params.text_document;
    let Some(path) = protocol::path_for_uri(&document.uri) else {
        return;
    };
    let _update = backend.updates.lock().await;
    let key = document.uri.to_string();
    backend
        .versions
        .write()
        .await
        .insert(key.clone(), document.version);
    let mut texts = backend.open_text.write().await;
    let text = texts.entry(key).or_default();
    *text = document.text;
    backend.refresh_path(&path, text).await;
}

pub(crate) async fn did_change(backend: &Backend, params: DidChangeTextDocumentParams) {
    let Some(path) = protocol::path_for_uri(&params.text_document.uri) else {
        return;
    };
    let _update = backend.updates.lock().await;
    let key = params.text_document.uri.to_string();
    let mut texts = backend.open_text.write().await;
    let Some(text) = texts.get_mut(&key) else {
        return;
    };
    {
        let mut versions = backend.versions.write().await;
        if versions
            .get(&key)
            .is_some_and(|old| params.text_document.version <= *old)
        {
            return;
        }
        versions.insert(key, params.text_document.version);
    }
    for change in params.content_changes {
        match change.range {
            None => *text = change.text,
            Some(range) => protocol::apply_change(text, range, &change.text),
        }
    }
    backend.refresh_path(&path, text).await;
}

pub(crate) async fn did_close(backend: &Backend, params: DidCloseTextDocumentParams) {
    let _update = backend.updates.lock().await;
    let uri = params.text_document.uri;
    backend.open_text.write().await.remove(uri.as_str());
    backend.versions.write().await.remove(uri.as_str());
    backend.forget_local_diagnostics(&uri).await;
    if let Some(path) = protocol::path_for_uri(&uri) {
        backend.refresh_disk_paths(&[path]).await;
    } else {
        backend.publish_all().await;
    }
}

pub(crate) async fn did_change_watched_files(
    backend: &Backend,
    params: DidChangeWatchedFilesParams,
) {
    let _update = backend.updates.lock().await;
    let root = backend.root.read().await.clone();
    let mut paths = BTreeSet::new();
    let mut config_changed = false;
    for event in params.changes {
        let Some(path) = protocol::path_for_uri(&event.uri) else {
            continue;
        };
        if root
            .as_ref()
            .is_some_and(|root| path == root.join("m16t.toml"))
        {
            config_changed = true;
        } else if matches!(
            event.typ,
            FileChangeType::CREATED | FileChangeType::CHANGED | FileChangeType::DELETED
        ) {
            paths.insert(path);
        }
    }
    if config_changed {
        backend.reload_workspace().await;
        backend.publish_all().await;
    } else if !paths.is_empty() {
        backend
            .refresh_disk_paths(&paths.into_iter().collect::<Vec<_>>())
            .await;
    }
}
