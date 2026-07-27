use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::{ApiError, db::AppState, mcp};

const LATEST_PROTOCOL_VERSION: &str = "2025-11-25";
const SUPPORTED_PROTOCOL_VERSIONS: &[&str] =
    &["2025-11-25", "2025-06-18", "2025-03-26"];

#[derive(Deserialize)]
struct JsonRpcRequest {
    jsonrpc: String,
    #[serde(default)]
    id: Option<Value>,
    method: String,
    #[serde(default)]
    params: Value,
}

#[derive(Deserialize)]
struct ToolCallParams {
    name: String,
    #[serde(default)]
    arguments: Value,
}

pub async fn handle(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<JsonRpcRequest>,
) -> Response {
    if request.jsonrpc != "2.0" {
        return rpc_error(request.id, -32600, "Invalid JSON-RPC version");
    }

    let Some(id) = request.id else {
        return match request.method.as_str() {
            "notifications/initialized" | "notifications/cancelled" => {
                StatusCode::ACCEPTED.into_response()
            }
            _ => StatusCode::ACCEPTED.into_response(),
        };
    };

    match request.method.as_str() {
        "initialize" => initialize(id, request.params),
        "ping" => rpc_result(id, json!({})),
        "tools/list" => rpc_result(id, json!({"tools": tools()})),
        "tools/call" => call_tool(id, state, headers, request.params).await,
        _ => rpc_error(Some(id), -32601, "Method not found"),
    }
}

fn initialize(id: Value, params: Value) -> Response {
    let requested = params
        .get("protocolVersion")
        .and_then(Value::as_str)
        .unwrap_or(LATEST_PROTOCOL_VERSION);
    let protocol_version = if SUPPORTED_PROTOCOL_VERSIONS.contains(&requested) {
        requested
    } else {
        LATEST_PROTOCOL_VERSION
    };

    rpc_result(
        id,
        json!({
            "protocolVersion": protocol_version,
            "capabilities": {"tools": {"listChanged": false}},
            "serverInfo": {
                "name": "codex-drive",
                "title": "Codex Drive",
                "version": env!("CARGO_PKG_VERSION")
            },
            "instructions": "Use the read-only tools to inspect files. Use drive_mkdir only after the user explicitly asks to create a folder. Access is limited by the bearer token scopes and optional folder boundary."
        }),
    )
}

async fn call_tool(
    id: Value,
    state: AppState,
    headers: HeaderMap,
    params: Value,
) -> Response {
    let params: ToolCallParams = match serde_json::from_value(params) {
        Ok(params) => params,
        Err(_) => return rpc_error(Some(id), -32602, "Invalid tools/call parameters"),
    };

    let internal_name = match params.name.as_str() {
        "drive_list" => "drive.list",
        "drive_search" => "drive.search",
        "drive_stat" => "drive.stat",
        "drive_mkdir" => "drive.mkdir",
        _ => return rpc_error(Some(id), -32602, "Unknown tool"),
    };

    match mcp::invoke_mcp(
        State(state),
        headers,
        Json(mcp::McpCall {
            tool: internal_name.to_owned(),
            arguments: params.arguments,
        }),
    )
    .await
    {
        Ok(Json(value)) => {
            let structured = value.get("data").cloned().unwrap_or(value);
            let text = serde_json::to_string_pretty(&structured)
                .unwrap_or_else(|_| "Tool completed".to_owned());
            rpc_result(
                id,
                json!({
                    "content": [{"type": "text", "text": text}],
                    "structuredContent": structured,
                    "isError": false
                }),
            )
        }
        Err(error) => tool_error(id, error),
    }
}

fn tool_error(id: Value, error: ApiError) -> Response {
    let (kind, message) = match error {
        ApiError::Unauthorized => ("unauthorized", "A valid Codex Drive bearer token is required"),
        ApiError::Forbidden => ("forbidden", "The token does not permit this operation"),
        ApiError::NotFound => ("not_found", "The requested file or folder was not found"),
        ApiError::Conflict(message) => ("conflict", Box::leak(message.into_boxed_str())),
        ApiError::BadRequest(message) => ("bad_request", Box::leak(message.into_boxed_str())),
        ApiError::NotImplemented(message) => ("not_implemented", Box::leak(message.into_boxed_str())),
        ApiError::Internal => ("internal", "The tool could not complete the request"),
    };
    rpc_result(
        id,
        json!({
            "content": [{"type": "text", "text": message}],
            "structuredContent": {"error": {"code": kind, "message": message}},
            "isError": true
        }),
    )
}

fn tools() -> Vec<Value> {
    vec![
        json!({
            "name": "drive_list",
            "title": "List drive items",
            "description": "List files and folders in Codex Drive. Results are restricted to the token workspace and optional folder boundary.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "parent_id": {"type": ["string", "null"], "format": "uuid", "description": "Folder UUID. Omit to use the token root or boundary."},
                    "limit": {"type": "integer", "minimum": 1, "maximum": 100, "default": 100}
                },
                "additionalProperties": false
            },
            "annotations": {"readOnlyHint": true, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false}
        }),
        json!({
            "name": "drive_search",
            "title": "Search drive",
            "description": "Search file and folder names inside the permitted Codex Drive boundary.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "query": {"type": "string", "minLength": 1},
                    "limit": {"type": "integer", "minimum": 1, "maximum": 100, "default": 50}
                },
                "required": ["query"],
                "additionalProperties": false
            },
            "annotations": {"readOnlyHint": true, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false}
        }),
        json!({
            "name": "drive_stat",
            "title": "Get drive item metadata",
            "description": "Get metadata for one file or folder by UUID.",
            "inputSchema": {
                "type": "object",
                "properties": {"id": {"type": "string", "format": "uuid"}},
                "required": ["id"],
                "additionalProperties": false
            },
            "annotations": {"readOnlyHint": true, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false}
        }),
        json!({
            "name": "drive_mkdir",
            "title": "Create drive folder",
            "description": "Create a folder inside the permitted Codex Drive boundary.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "name": {"type": "string", "minLength": 1, "maxLength": 255},
                    "parent_id": {"type": ["string", "null"], "format": "uuid"}
                },
                "required": ["name"],
                "additionalProperties": false
            },
            "annotations": {"readOnlyHint": false, "destructiveHint": false, "idempotentHint": false, "openWorldHint": false}
        }),
    ]
}

fn rpc_result(id: Value, result: Value) -> Response {
    Json(json!({"jsonrpc": "2.0", "id": id, "result": result})).into_response()
}

fn rpc_error(id: Option<Value>, code: i64, message: &str) -> Response {
    Json(json!({
        "jsonrpc": "2.0",
        "id": id.unwrap_or(Value::Null),
        "error": {"code": code, "message": message}
    }))
    .into_response()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    #[test]
    fn exposes_chatgpt_safe_tool_names_and_annotations() {
        let tools = super::tools();
        assert_eq!(tools.len(), 4);
        assert!(tools.iter().all(|tool| tool["name"].as_str().unwrap().contains('_')));
        assert_eq!(tools[0]["annotations"]["readOnlyHint"], true);
        assert_eq!(tools[3]["annotations"]["readOnlyHint"], false);
    }

    #[test]
    fn negotiates_supported_protocol_version() {
        let response = super::initialize(
            json!(1),
            json!({"protocolVersion": "2025-06-18"}),
        );
        assert_eq!(response.status(), 200);
    }
}
