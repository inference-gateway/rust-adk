use crate::a2a_types::{
    A2aMethod, AgentCard, CancelTaskRequest, DeleteTaskPushNotificationConfigRequest,
    GetExtendedAgentCardRequest, GetTaskPushNotificationConfigRequest, GetTaskRequest,
    JsonrpcRequest, ListTaskPushNotificationConfigsRequest,
    ListTaskPushNotificationConfigsResponse, ListTasksRequest, ListTasksResponse,
    SendMessageRequest, SendMessageResponse, StreamResponse, Struct, SubscribeToTaskRequest, Task,
    TaskPushNotificationConfig,
};
use crate::config::ClientConfig;
use crate::server::OPAQUE_PARAM_FIELDS;
use anyhow::{Result, anyhow};
use eventsource_stream::Eventsource;
use futures::stream::{Stream, StreamExt};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;
use tracing::debug;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthStatus {
    pub status: String,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub details: Option<serde_json::Value>,
}

#[derive(Debug)]
pub struct A2AClient {
    http_client: reqwest::Client,
    base_url: String,
    config: ClientConfig,
}

/// Build a reqwest client honoring the request timeout from [`ClientConfig`].
///
/// `config.max_retries` is not applied here: reqwest has no built-in retry, so
/// it remains an advisory knob for callers that layer their own retry policy.
fn build_http_client(config: &ClientConfig) -> Result<reqwest::Client> {
    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert(
        "A2A-Version",
        reqwest::header::HeaderValue::from_static(crate::A2A_PROTOCOL_VERSION),
    );
    if !config.extensions.is_empty() {
        let extensions = reqwest::header::HeaderValue::from_str(&config.extensions.join(", "))
            .map_err(|e| anyhow!("invalid A2A-Extensions header: {e}"))?;
        headers.insert("A2A-Extensions", extensions);
    }
    reqwest::Client::builder()
        .timeout(config.timeout)
        .default_headers(headers)
        .build()
        .map_err(|e| anyhow!("failed to build HTTP client: {e}"))
}

impl A2AClient {
    pub fn new(base_url: impl Into<String>) -> Result<Self> {
        let base_url = base_url.into();
        let config = ClientConfig::new(base_url.clone());
        let http_client = build_http_client(&config)?;

        Ok(Self {
            http_client,
            base_url,
            config,
        })
    }

    pub fn with_config(config: ClientConfig) -> Result<Self> {
        let http_client = build_http_client(&config)?;

        Ok(Self {
            http_client,
            base_url: config.base_url.clone(),
            config,
        })
    }

    /// The [`ClientConfig`] this client was built with.
    pub fn config(&self) -> &ClientConfig {
        &self.config
    }

    pub async fn get_health(&self) -> Result<HealthStatus> {
        debug!("Making health check request to A2A server");

        let url = format!("{}/health", self.base_url);
        let response = self
            .http_client
            .get(&url)
            .send()
            .await
            .map_err(|e| anyhow!("Health check request failed: {}", e))?;

        if !response.status().is_success() {
            return Err(anyhow!("Health check failed: HTTP {}", response.status()));
        }

        let health_status = response
            .json::<HealthStatus>()
            .await
            .map_err(|e| anyhow!("Failed to parse health response: {}", e))?;

        debug!("Health check response: {:?}", health_status);
        Ok(health_status)
    }

    pub async fn get_agent_card(&self) -> Result<AgentCard> {
        debug!("Fetching agent card from server");

        let url = format!("{}/.well-known/agent-card.json", self.base_url);
        let response = self
            .http_client
            .get(&url)
            .send()
            .await
            .map_err(|e| anyhow!("Failed to fetch agent card: {}", e))?;

        if !response.status().is_success() {
            return Err(anyhow!(
                "Failed to fetch agent card: HTTP {}",
                response.status()
            ));
        }

        let body = response
            .json::<Value>()
            .await
            .map_err(|e| anyhow!("Failed to parse agent card response: {}", e))?;
        let agent_card = serde_json::from_value::<AgentCard>(without_nulls(body))
            .map_err(|e| anyhow!("Failed to parse agent card response: {}", e))?;

        debug!("Agent card retrieved successfully");
        Ok(agent_card)
    }

    /// POST a raw JSON-RPC envelope to `/a2a` and return the response body.
    ///
    /// Most callers should prefer the typed helpers below (e.g.
    /// `send_message`, `get_task`); this entry point exists primarily for
    /// custom payloads and for examples.
    pub async fn send_task(&self, params: serde_json::Value) -> Result<serde_json::Value> {
        debug!("Posting JSON-RPC envelope to A2A server");
        self.post_raw(&params).await
    }

    /// Send a request and stream the response back through `event_handler`.
    ///
    /// Real SSE streaming is tracked in a follow-up ticket; for now this
    /// helper performs a non-streaming `send_task` and invokes the handler
    /// once with the full response payload.
    pub async fn send_task_streaming<F>(
        &self,
        params: serde_json::Value,
        mut event_handler: F,
    ) -> Result<()>
    where
        F: FnMut(serde_json::Value) -> Result<()>,
    {
        debug!("Making streaming task request via SDK");
        let result = self.send_task(params).await?;
        event_handler(result)?;
        debug!("Streaming task completed");
        Ok(())
    }

    // -------------------------------------------------------------------
    // Typed JSON-RPC methods (one per A2A specification method)
    // -------------------------------------------------------------------

    /// `SendMessage` - dispatch a message and return the resulting task /
    /// agent response.
    pub async fn send_message(&self, params: SendMessageRequest) -> Result<SendMessageResponse> {
        self.call_typed(A2aMethod::SendMessage, params).await
    }

    /// `SendStreamingMessage` - open an SSE stream and yield each
    /// [`StreamResponse`] event as it arrives.
    ///
    /// The first event typically carries the freshly-created `Task` in
    /// `Submitted`; subsequent events are `TaskStatusUpdateEvent` /
    /// `TaskArtifactUpdateEvent` deltas. The stream terminates after the
    /// server emits an event with `final: true` (or closes the connection).
    pub async fn stream_message(
        &self,
        params: SendMessageRequest,
    ) -> Result<impl Stream<Item = Result<StreamResponse>> + Send + 'static> {
        self.call_streaming(A2aMethod::SendStreamingMessage, params)
            .await
    }

    /// `SubscribeToTask` - re-attach to an existing task by `tasks/{task_id}`
    /// resource name and stream subsequent state transitions over SSE.
    ///
    /// The first event carries a snapshot of the task as currently
    /// persisted; later events are `TaskStatusUpdateEvent` deltas as the
    /// task progresses. The stream terminates after the server emits an
    /// event with `final: true` (i.e. the task has reached a terminal
    /// state).
    pub async fn resubscribe_task(
        &self,
        params: SubscribeToTaskRequest,
    ) -> Result<impl Stream<Item = Result<StreamResponse>> + Send + 'static> {
        self.call_streaming(A2aMethod::SubscribeToTask, params)
            .await
    }

    /// `SendStreamingMessage` - drain the SSE stream and return a single
    /// [`SendMessageResponse`] assembled from the last task seen and the
    /// final agent message (if any). Kept for callers that prefer a
    /// `SendMessage`-shaped response; use [`A2AClient::stream_message`]
    /// when you want to observe state transitions as they happen.
    pub async fn send_streaming_message(
        &self,
        params: SendMessageRequest,
    ) -> Result<SendMessageResponse> {
        let mut stream = Box::pin(self.stream_message(params).await?);

        let mut latest_task: Option<Task> = None;
        let mut final_message: Option<crate::a2a_types::Message> = None;

        while let Some(event) = stream.next().await {
            let response = event?;
            if let Some(task) = response.task {
                latest_task = Some(task);
            }
            if let Some(update) = response.status_update.as_ref() {
                if let Some(ref mut task) = latest_task {
                    task.status = update.status.clone();
                }
                if update.status.state.is_terminal()
                    && let Some(msg) = update.status.message.clone()
                {
                    final_message = Some(msg);
                }
            }
            if let Some(msg) = response.message {
                final_message = Some(msg);
            }
        }

        Ok(SendMessageResponse {
            message: final_message,
            task: latest_task,
        })
    }

    /// `GetTask` - fetch a stored task by resource name (`tasks/{task_id}`).
    pub async fn get_task(&self, params: GetTaskRequest) -> Result<Task> {
        self.call_typed(A2aMethod::GetTask, params).await
    }

    /// `ListTasks` - page through stored tasks.
    pub async fn list_tasks(&self, params: ListTasksRequest) -> Result<ListTasksResponse> {
        self.call_typed(A2aMethod::ListTasks, params).await
    }

    /// `CancelTask` - request cancellation of a stored task.
    pub async fn cancel_task(&self, params: CancelTaskRequest) -> Result<Task> {
        self.call_typed(A2aMethod::CancelTask, params).await
    }

    /// `CreateTaskPushNotificationConfig` - create/replace a push
    /// notification configuration for a task.
    pub async fn set_task_push_notification_config(
        &self,
        params: TaskPushNotificationConfig,
    ) -> Result<TaskPushNotificationConfig> {
        self.call_typed(A2aMethod::CreateTaskPushNotificationConfig, params)
            .await
    }

    /// `GetTaskPushNotificationConfig` - fetch a push notification
    /// configuration by resource name.
    pub async fn get_task_push_notification_config(
        &self,
        params: GetTaskPushNotificationConfigRequest,
    ) -> Result<TaskPushNotificationConfig> {
        self.call_typed(A2aMethod::GetTaskPushNotificationConfig, params)
            .await
    }

    /// `ListTaskPushNotificationConfigs` - list push notification configs
    /// belonging to a parent task.
    pub async fn list_task_push_notification_configs(
        &self,
        params: ListTaskPushNotificationConfigsRequest,
    ) -> Result<ListTaskPushNotificationConfigsResponse> {
        self.call_typed(A2aMethod::ListTaskPushNotificationConfigs, params)
            .await
    }

    /// `DeleteTaskPushNotificationConfig` - remove a push notification
    /// configuration.
    pub async fn delete_task_push_notification_config(
        &self,
        params: DeleteTaskPushNotificationConfigRequest,
    ) -> Result<Value> {
        self.call_typed(A2aMethod::DeleteTaskPushNotificationConfig, params)
            .await
    }

    /// `GetExtendedAgentCard` - fetch the authenticated
    /// extended [`AgentCard`] for the calling tenant.
    ///
    /// The server returns the separate card registered with
    /// `A2AServerBuilder::with_extended_agent_card()`. When the public card
    /// does not advertise `supportsExtendedAgentCard: true` the call surfaces
    /// a JSON-RPC `-32004` (unsupported operation) error; when the flag is set
    /// but no extended card is configured it surfaces `-32007`.
    pub async fn get_authenticated_extended_card(
        &self,
        params: GetExtendedAgentCardRequest,
    ) -> Result<AgentCard> {
        self.call_typed(A2aMethod::GetExtendedAgentCard, params)
            .await
    }

    // -------------------------------------------------------------------
    // Internals
    // -------------------------------------------------------------------

    /// Drive a JSON-RPC method that responds over SSE, decoding each
    /// event's `result` field as a [`StreamResponse`]. Shared by
    /// [`A2AClient::stream_message`] and [`A2AClient::resubscribe_task`].
    async fn call_streaming<P>(
        &self,
        method: A2aMethod,
        params: P,
    ) -> Result<impl Stream<Item = Result<StreamResponse>> + Send + 'static>
    where
        P: Serialize,
    {
        let envelope = jsonrpc_request(method, params)?;

        let url = format!("{}/a2a", self.base_url);
        let response = self
            .http_client
            .post(&url)
            .header("Accept", "text/event-stream")
            .json(&envelope)
            .send()
            .await
            .map_err(|e| anyhow!("{method} request failed: {e}"))?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            return Err(anyhow!("{method} failed: HTTP {status}: {body}"));
        }

        let content_type = response
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string();
        if !content_type.starts_with("text/event-stream") {
            let body = response.text().await.unwrap_or_default();
            let parsed: Value = serde_json::from_str(&body)
                .map_err(|e| anyhow!("{method} unexpected non-SSE response: {e}: {body}"))?;
            if let Some(err) = parsed.get("error") {
                return Err(anyhow!("JSON-RPC error for {method}: {err}"));
            }
            return Err(anyhow!(
                "{method} returned an unexpected payload (content-type={content_type:?}): {body}"
            ));
        }

        let event_stream = response.bytes_stream().eventsource();
        let method_owned = method.to_string();

        let stream = event_stream.filter_map(move |event| {
            let method = method_owned.clone();
            async move {
                match event {
                    Ok(event) => {
                        if event.data.is_empty() {
                            return None;
                        }
                        let parsed: Value = match serde_json::from_str(&event.data) {
                            Ok(v) => v,
                            Err(e) => {
                                return Some(Err(anyhow!(
                                    "failed to parse SSE event as JSON: {e}: {data}",
                                    data = event.data
                                )));
                            }
                        };
                        if let Some(err) = parsed.get("error") {
                            return Some(Err(anyhow!("JSON-RPC error in {method} stream: {err}")));
                        }
                        let result = match parsed.get("result").cloned() {
                            Some(v) => v,
                            None => {
                                return Some(Err(anyhow!(
                                    "SSE event missing `result`: {data}",
                                    data = event.data
                                )));
                            }
                        };
                        match serde_json::from_value::<StreamResponse>(without_nulls(result)) {
                            Ok(r) => Some(Ok(r)),
                            Err(e) => Some(Err(anyhow!("failed to decode StreamResponse: {e}"))),
                        }
                    }
                    Err(e) => Some(Err(anyhow!("SSE transport error: {e}"))),
                }
            }
        });

        Ok(stream)
    }

    async fn post_raw(&self, body: &impl Serialize) -> Result<Value> {
        let url = format!("{}/a2a", self.base_url);
        let response = self
            .http_client
            .post(&url)
            .json(body)
            .send()
            .await
            .map_err(|e| anyhow!("Task request failed: {}", e))?;

        if !response.status().is_success() {
            return Err(anyhow!("Task request failed: HTTP {}", response.status()));
        }

        let body = response
            .json::<Value>()
            .await
            .map_err(|e| anyhow!("Failed to parse task response: {}", e))?;

        Ok(body)
    }

    async fn call_typed<P, R>(&self, method: A2aMethod, params: P) -> Result<R>
    where
        P: Serialize,
        R: DeserializeOwned,
    {
        let response = self.post_raw(&jsonrpc_request(method, params)?).await?;

        if let Some(err) = response.get("error").cloned() {
            return Err(anyhow!("JSON-RPC error for {method}: {err}"));
        }

        let result = response
            .get("result")
            .cloned()
            .ok_or_else(|| anyhow!("missing `result` in JSON-RPC response for {method}"))?;

        serde_json::from_value(without_nulls(result))
            .map_err(|e| anyhow!("failed to deserialize result for {method}: {e}"))
    }
}

/// Drops null-valued keys from a peer response, leaving caller-owned maps verbatim.
/// Proto3 JSON reads `null` as an absent field, but the generated types reject it
/// on non-nullable optional fields. Keys are never renamed.
fn without_nulls(value: Value) -> Value {
    match value {
        Value::Object(map) => Value::Object(
            map.into_iter()
                .filter(|(_, value)| !value.is_null())
                .map(|(key, value)| {
                    let value = if OPAQUE_PARAM_FIELDS.contains(&key.as_str()) {
                        value
                    } else {
                        without_nulls(value)
                    };
                    (key, value)
                })
                .collect(),
        ),
        Value::Array(items) => Value::Array(items.into_iter().map(without_nulls).collect()),
        other => other,
    }
}

/// Builds the JSON-RPC request envelope for `method`, carrying `params` as its JSON object.
fn jsonrpc_request<P: Serialize>(method: A2aMethod, params: P) -> Result<JsonrpcRequest> {
    let params: Struct = serde_json::to_value(params)
        .and_then(serde_json::from_value)
        .map_err(|e| anyhow!("failed to serialize params for {method}: {e}"))?;
    Ok(JsonrpcRequest {
        id: Some(crate::a2a_types::Value(Value::String(
            Uuid::new_v4().to_string(),
        ))),
        jsonrpc: "2.0".to_string(),
        method,
        params: Some(params),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    async fn client_for(app: axum::Router) -> A2AClient {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(listener, app).await.ok() });
        A2AClient::new(format!("http://{addr}")).unwrap()
    }

    #[test]
    fn without_nulls_drops_null_keys_and_leaves_opaque_maps_alone() {
        let cases = [
            (json!({"id": "t1", "contextId": null}), json!({"id": "t1"})),
            (
                json!({"history": [{"messageId": "m1", "taskId": null}]}),
                json!({"history": [{"messageId": "m1"}]}),
            ),
            (
                json!({"metadata": {"kept": null}, "artifacts": null}),
                json!({"metadata": {"kept": null}}),
            ),
            (
                json!({"parts": [{"data": {"raw_key": null}}]}),
                json!({"parts": [{"data": {"raw_key": null}}]}),
            ),
            (
                json!({"securitySchemes": {"my_scheme": {"description": null}}}),
                json!({"securitySchemes": {"my_scheme": {}}}),
            ),
            (
                json!({"extensions": [{"params": {"k": null}, "description": null}]}),
                json!({"extensions": [{"params": {"k": null}}]}),
            ),
        ];

        for (input, expected) in cases {
            assert_eq!(without_nulls(input.clone()), expected, "input: {input}");
        }
    }

    #[tokio::test]
    async fn peer_responses_with_explicit_nulls_decode_as_absent_fields() {
        use axum::{
            Json, Router,
            http::{HeaderMap, header},
            response::IntoResponse,
            routing::{get, post},
        };

        let task = json!({
            "id": "t1",
            "contextId": null,
            "metadata": null,
            "status": {
                "state": "TASK_STATE_COMPLETED",
                "message": {
                    "messageId": "m1",
                    "role": "ROLE_AGENT",
                    "parts": [{"text": "done", "metadata": null}],
                    "contextId": null,
                    "taskId": null,
                },
            },
        });
        let card = json!({
            "name": "Peer",
            "description": "Peer that sends explicit nulls",
            "version": "0.0.0",
            "documentationUrl": null,
            "provider": null,
            "supportedInterfaces": [{"url": "http://localhost/a2a", "protocolBinding": "JSONRPC", "protocolVersion": "1.0"}],
            "capabilities": {"streaming": true, "pushNotifications": null},
            "defaultInputModes": ["text/plain"],
            "defaultOutputModes": ["text/plain"],
            "skills": [{"id": "echo", "name": "echo", "description": "echo", "tags": ["echo"]}],
        });
        let app = Router::new()
            .route(
                "/.well-known/agent-card.json",
                get(move || async move { Json(card) }),
            )
            .route(
                "/a2a",
                post(move |headers: HeaderMap| async move {
                    if headers
                        .get(header::ACCEPT)
                        .is_some_and(|v| v == "text/event-stream")
                    {
                        let event = json!({
                            "jsonrpc": "2.0",
                            "id": 1,
                            "result": {"task": task, "message": null, "statusUpdate": null},
                        });
                        (
                            [(header::CONTENT_TYPE, "text/event-stream")],
                            format!("data: {event}\n\n"),
                        )
                            .into_response()
                    } else {
                        Json(json!({"jsonrpc": "2.0", "id": 1, "result": task})).into_response()
                    }
                }),
            );
        let client = client_for(app).await;

        let card = client.get_agent_card().await.expect("agent card decodes");
        assert!(card.documentation_url.is_none());
        assert!(card.capabilities.push_notifications.is_none());

        let task = client
            .get_task(GetTaskRequest {
                history_length: None,
                id: "t1".to_string(),
                tenant: None,
            })
            .await
            .expect("task decodes");
        assert!(task.context_id.is_none());
        assert!(task.metadata.is_none());
        assert!(
            task.status
                .message
                .expect("status message")
                .task_id
                .is_none()
        );

        let request: SendMessageRequest = serde_json::from_value(json!({
            "message": {"messageId": "m0", "role": "ROLE_USER", "parts": [{"text": "hi"}]},
        }))
        .unwrap();
        let mut stream = Box::pin(client.stream_message(request).await.unwrap());
        let event = stream
            .next()
            .await
            .expect("one event")
            .expect("event decodes");
        assert!(event.message.is_none());
        assert!(event.task.expect("task event").context_id.is_none());
    }

    #[test]
    fn test_client_creation() {
        let client = A2AClient::new("http://localhost:8080").unwrap();
        assert_eq!(client.base_url, "http://localhost:8080");
    }

    #[test]
    fn test_config_creation() {
        let config = ClientConfig::new("http://example.com");
        assert_eq!(config.base_url, "http://example.com");
        assert_eq!(config.timeout, std::time::Duration::from_secs(30));
        assert_eq!(config.max_retries, 3);
    }

    #[tokio::test]
    async fn configured_extensions_are_activated_on_every_request() {
        use axum::{Json, Router, http::HeaderMap, routing::post};
        use std::sync::{Arc, Mutex};

        let seen = Arc::new(Mutex::new(None::<String>));
        let recorder = Arc::clone(&seen);
        let app = Router::new().route(
            "/a2a",
            post(move |headers: HeaderMap| async move {
                *recorder.lock().unwrap() = headers
                    .get("A2A-Extensions")
                    .and_then(|v| v.to_str().ok())
                    .map(str::to_string);
                Json(serde_json::json!({
                    "jsonrpc": "2.0",
                    "id": 1,
                    "result": {"id": "t1", "status": {"state": "TASK_STATE_COMPLETED"}},
                }))
            }),
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(listener, app).await.ok() });

        let mut config = ClientConfig::new(format!("http://{addr}"));
        config.extensions = vec![
            crate::USAGE_EXTENSION_URI.to_string(),
            "https://example.com/ext/other/v1".to_string(),
        ];
        let client = A2AClient::with_config(config).unwrap();
        client
            .get_task(GetTaskRequest {
                history_length: None,
                id: "t1".to_string(),
                tenant: None,
            })
            .await
            .unwrap();

        assert_eq!(
            seen.lock().unwrap().as_deref(),
            Some(
                format!(
                    "{}, https://example.com/ext/other/v1",
                    crate::USAGE_EXTENSION_URI
                )
                .as_str()
            )
        );
    }
}
