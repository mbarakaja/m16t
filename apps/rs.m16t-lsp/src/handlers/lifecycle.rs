//! Handlers for server startup, configuration, and shutdown.

use std::path::PathBuf;

use crate::backend::Backend;
use crate::protocol;
use tower_lsp::lsp_types::*;

#[allow(deprecated)]
pub(crate) async fn initialize(
    backend: &Backend,
    params: InitializeParams,
) -> Result<InitializeResult, tower_lsp::jsonrpc::Error> {
    let root = params
        .workspace_folders
        .as_ref()
        .and_then(|folders| folders.first())
        .and_then(|folder| protocol::path_for_uri(&folder.uri))
        .or_else(|| params.root_uri.as_ref().and_then(protocol::path_for_uri))
        .or_else(|| params.root_path.as_ref().map(PathBuf::from));
    if let Some(root) = root {
        backend.initialize_workspace(root).await;
    }
    Ok(InitializeResult {
        capabilities: ServerCapabilities {
            position_encoding: Some(PositionEncodingKind::UTF8),
            text_document_sync: Some(TextDocumentSyncCapability::Kind(
                TextDocumentSyncKind::INCREMENTAL,
            )),
            definition_provider: Some(OneOf::Left(true)),
            references_provider: Some(OneOf::Left(true)),
            hover_provider: Some(HoverProviderCapability::Simple(true)),
            completion_provider: Some(CompletionOptions {
                trigger_characters: Some(vec![":".into(), "/".into(), ".".into()]),
                ..Default::default()
            }),
            workspace_symbol_provider: Some(OneOf::Left(true)),
            rename_provider: Some(OneOf::Left(true)),
            code_action_provider: Some(CodeActionProviderCapability::Simple(true)),
            execute_command_provider: Some(ExecuteCommandOptions {
                commands: vec!["m16t.graphQuery".into()],
                ..Default::default()
            }),
            ..Default::default()
        },
        server_info: Some(ServerInfo {
            name: "m16t-lsp".into(),
            version: Some(env!("CARGO_PKG_VERSION").into()),
        }),
    })
}

pub(crate) async fn initialized(backend: &Backend, _: InitializedParams) {
    let registration = Registration {
        id: "m16t-file-watcher".into(),
        method: "workspace/didChangeWatchedFiles".into(),
        register_options: Some(serde_json::json!({
            "watchers": [{ "globPattern": "**/*.[mM][dD]" }, { "globPattern": "m16t.toml" }]
        })),
    };
    let _ = backend.client.register_capability(vec![registration]).await;
    backend
        .client
        .log_message(MessageType::INFO, "m16t language server initialized")
        .await;
    let _update = backend.updates.lock().await;
    backend.publish_all().await;
}

pub(crate) async fn did_change_configuration(backend: &Backend, _: DidChangeConfigurationParams) {
    let _update = backend.updates.lock().await;
    backend.reload_workspace().await;
    backend.publish_all().await;
}

pub(crate) async fn shutdown(_: &Backend) -> Result<(), tower_lsp::jsonrpc::Error> {
    Ok(())
}
