use axum::response::Json;
use serde_json::Value;

/// JSON-RPC standard error codes plus A2A-specific extensions.
pub(super) mod jsonrpc_errors {
    pub const PARSE_ERROR: i64 = -32700;
    pub const INVALID_REQUEST: i64 = -32600;
    pub const METHOD_NOT_FOUND: i64 = -32601;
    pub const INVALID_PARAMS: i64 = -32602;
    pub const INTERNAL_ERROR: i64 = -32603;

    /// Task not found.
    pub const TASK_NOT_FOUND: i64 = -32001;
    /// Task cannot be cancelled in its current state.
    pub const TASK_NOT_CANCELABLE: i64 = -32002;
    /// The agent card disables push notifications (A2A spec 5.4).
    pub const PUSH_NOTIFICATION_NOT_SUPPORTED: i64 = -32003;
    /// The requested operation is not supported by this agent (A2A spec 8.2).
    pub const UNSUPPORTED_OPERATION: i64 = -32004;
    /// The request or response media type is not supported (A2A spec 8.2).
    pub const CONTENT_TYPE_NOT_SUPPORTED: i64 = -32005;
    /// The agent supports an extended card but none is configured (A2A spec 8.2).
    pub const AUTHENTICATED_EXTENDED_CARD_NOT_CONFIGURED: i64 = -32007;
    /// The requested `A2A-Version` is not supported (A2A spec 3.6).
    pub const VERSION_NOT_SUPPORTED: i64 = -32009;
}

/// The `google.rpc.ErrorInfo` reason of an A2A error code (A2A spec 5.4), or `None`
/// for plain JSON-RPC codes.
fn a2a_error_reason(code: i64) -> Option<&'static str> {
    match code {
        jsonrpc_errors::TASK_NOT_FOUND => Some("TASK_NOT_FOUND"),
        jsonrpc_errors::TASK_NOT_CANCELABLE => Some("TASK_NOT_CANCELABLE"),
        jsonrpc_errors::PUSH_NOTIFICATION_NOT_SUPPORTED => Some("PUSH_NOTIFICATION_NOT_SUPPORTED"),
        jsonrpc_errors::UNSUPPORTED_OPERATION => Some("UNSUPPORTED_OPERATION"),
        jsonrpc_errors::CONTENT_TYPE_NOT_SUPPORTED => Some("CONTENT_TYPE_NOT_SUPPORTED"),
        jsonrpc_errors::AUTHENTICATED_EXTENDED_CARD_NOT_CONFIGURED => {
            Some("EXTENDED_AGENT_CARD_NOT_CONFIGURED")
        }
        jsonrpc_errors::VERSION_NOT_SUPPORTED => Some("VERSION_NOT_SUPPORTED"),
        _ => None,
    }
}

/// The standard JSON-RPC `message` of an error code, so every response for a code
/// carries the same text.
fn standard_message(code: i64) -> &'static str {
    match code {
        jsonrpc_errors::PARSE_ERROR => "Parse error",
        jsonrpc_errors::INVALID_REQUEST => "Invalid Request",
        jsonrpc_errors::METHOD_NOT_FOUND => "Method not found",
        jsonrpc_errors::INVALID_PARAMS => "Invalid params",
        jsonrpc_errors::INTERNAL_ERROR => "Internal error",
        jsonrpc_errors::TASK_NOT_FOUND => "Task not found",
        jsonrpc_errors::TASK_NOT_CANCELABLE => "Task cannot be cancelled in its current state",
        jsonrpc_errors::PUSH_NOTIFICATION_NOT_SUPPORTED => "Push Notification is not supported",
        jsonrpc_errors::UNSUPPORTED_OPERATION => "Unsupported operation",
        jsonrpc_errors::CONTENT_TYPE_NOT_SUPPORTED => "Content type not supported",
        jsonrpc_errors::AUTHENTICATED_EXTENDED_CARD_NOT_CONFIGURED => {
            "Authenticated extended card not configured"
        }
        jsonrpc_errors::VERSION_NOT_SUPPORTED => "Version not supported",
        _ => "Server error",
    }
}

/// A2A errors carry their details as a `google.rpc.ErrorInfo` array (A2A spec 9.5);
/// a string detail moves into the ErrorInfo metadata.
fn a2a_error_details(code: i64, detail: Option<&Value>) -> Option<Value> {
    let reason = a2a_error_reason(code)?;
    let mut info = serde_json::json!({
        "@type": "type.googleapis.com/google.rpc.ErrorInfo",
        "reason": reason,
        "domain": "a2a-protocol.org",
    });
    if let Some(Value::String(detail)) = detail {
        info["metadata"] = serde_json::json!({ "detail": detail });
    }
    Some(Value::Array(vec![info]))
}

pub(super) fn json_rpc_success(id: Value, result: Value) -> Json<Value> {
    Json(serde_json::json!({
        "jsonrpc": "2.0",
        "id": id,
        "result": result,
    }))
}

pub(super) fn json_rpc_error(
    id: Value,
    code: i64,
    message: &str,
    data: Option<Value>,
) -> Json<Value> {
    let mut err = serde_json::json!({
        "code": code,
        "message": message,
    });
    if let Some(d) = a2a_error_details(code, data.as_ref()).or(data) {
        err["data"] = d;
    }
    Json(serde_json::json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": err,
    }))
}

/// A JSON-RPC error for `code` with its standard message and `detail` as the data.
pub(super) fn rpc_error(id: Value, code: i64, detail: impl Into<String>) -> Json<Value> {
    json_rpc_error(
        id,
        code,
        standard_message(code),
        Some(Value::String(detail.into())),
    )
}

pub(super) fn invalid_params(id: Value, e: serde_json::Error) -> Json<Value> {
    rpc_error(id, jsonrpc_errors::INVALID_PARAMS, e.to_string())
}

pub(super) fn invalid_params_message(id: Value, detail: impl Into<String>) -> Json<Value> {
    rpc_error(id, jsonrpc_errors::INVALID_PARAMS, detail)
}

pub(super) fn internal_error(id: Value, detail: impl std::fmt::Display) -> Json<Value> {
    rpc_error(id, jsonrpc_errors::INTERNAL_ERROR, detail.to_string())
}

pub(super) fn task_not_found(id: Value, task_id: &str) -> Json<Value> {
    rpc_error(id, jsonrpc_errors::TASK_NOT_FOUND, task_id)
}

/// Serialize `result` into a JSON-RPC success envelope, falling back to an
/// internal error when it is not representable as JSON.
pub(super) fn json_rpc_result(id: Value, result: impl serde::Serialize) -> Json<Value> {
    match serde_json::to_value(result) {
        Ok(v) => json_rpc_success(id, v),
        Err(e) => internal_error(id, e),
    }
}
