//! Handlers for custom m16t commands.

use crate::backend::Backend;
use tower_lsp::lsp_types::ExecuteCommandParams;

pub(crate) async fn execute_command(
    backend: &Backend,
    params: ExecuteCommandParams,
) -> Result<Option<serde_json::Value>, tower_lsp::jsonrpc::Error> {
    if params.command != "m16t.graphQuery" {
        return Ok(None);
    }
    let Some(arguments) = params
        .arguments
        .first()
        .and_then(serde_json::Value::as_object)
    else {
        return Err(tower_lsp::jsonrpc::Error {
            code: tower_lsp::jsonrpc::ErrorCode::InvalidParams,
            message: "m16t.graphQuery expects an object argument".into(),
            data: None,
        });
    };
    let Some(target) = arguments
        .get("target_id")
        .and_then(serde_json::Value::as_str)
    else {
        return Err(tower_lsp::jsonrpc::Error {
            code: tower_lsp::jsonrpc::ErrorCode::InvalidParams,
            message: "target_id is required".into(),
            data: None,
        });
    };
    let depth = arguments
        .get("depth")
        .and_then(serde_json::Value::as_i64)
        .unwrap_or(1) as i32;
    let limit = arguments
        .get("limit")
        .and_then(serde_json::Value::as_u64)
        .unwrap_or(100) as usize;
    let direction = arguments
        .get("direction")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("both");
    backend
        .graph_query(target, depth, limit, direction)
        .await
        .map(Some)
        .map_err(|message| tower_lsp::jsonrpc::Error {
            code: if message.contains("limit") {
                tower_lsp::jsonrpc::ErrorCode::ServerError(-32000)
            } else {
                tower_lsp::jsonrpc::ErrorCode::InvalidParams
            },
            message: message.into(),
            data: None,
        })
}
