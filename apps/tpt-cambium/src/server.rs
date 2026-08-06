// SPDX-License-Identifier: MIT OR Apache-2.0
//! HTTP/WebSocket server exposing the daemon to the frontend and other nodes.
//!
//! Built on axum. The gateway binary (`cambium-gateway`) and the daemon's own
//! `serve` subcommand both call [`run_http`]; the daemon hosts the `Host`
//! in-process and this server is the wire format in front of it.

use axum::extract::ws::{Message as WsMessage, WebSocket, WebSocketUpgrade};
use axum::extract::{Query, State};
use axum::response::IntoResponse;
use axum::routing::{get, post};
use axum::{Json, Router};
use futures::{SinkExt, StreamExt};
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::Arc;
use tokio::sync::Mutex;

use crate::host::Host;

pub type AppState = Arc<Mutex<Host>>;

#[derive(Deserialize)]
pub struct ChatRequest {
    pub prompt: String,
}

#[derive(Deserialize)]
pub struct ArchiveQuery {
    q: String,
}

/// Start the HTTP server bound to `addr` (e.g. `0.0.0.0:8080`).
pub async fn run_http(host: Host, addr: &str) -> anyhow::Result<()> {
    let state: AppState = Arc::new(Mutex::new(host));
    let app = Router::new()
        .route("/api/status", get(status))
        .route("/api/chat", post(chat))
        .route("/api/archive", get(archive_search))
        .route("/ws", get(ws_handler))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!("cambium HTTP listening on {addr}");
    axum::serve(listener, app).await?;
    Ok(())
}

async fn status(State(state): State<AppState>) -> impl IntoResponse {
    let host = state.lock().await;
    let healthy = host.oracle_healthy().await;
    Json(json!({
        "node_id": host.node_id().to_hex(),
        "archive_docs": host.archive.list().len(),
        "oracle_model": host.oracle.config().model,
        "oracle_healthy": healthy,
    }))
}

async fn chat(State(state): State<AppState>, Json(req): Json<ChatRequest>) -> impl IntoResponse {
    let host = state.lock().await;
    match host.ask(&req.prompt).await {
        Ok(reply) => Json(json!({ "reply": reply })),
        Err(e) => Json(json!({ "error": e.to_string() })),
    }
}

async fn archive_search(
    State(state): State<AppState>,
    Query(q): Query<ArchiveQuery>,
) -> impl IntoResponse {
    let host = state.lock().await;
    let docs = host.archive_query(&q.q);
    let titles: Vec<Value> = docs
        .iter()
        .map(|d| json!({ "id": d.id, "title": d.title }))
        .collect();
    Json(json!({ "results": titles }))
}

async fn ws_handler(ws: WebSocketUpgrade, State(state): State<AppState>) -> impl IntoResponse {
    ws.on_upgrade(|socket| handle_ws(socket, state))
}

async fn handle_ws(socket: WebSocket, state: AppState) {
    let (mut sender, mut receiver) = socket.split();
    while let Some(Ok(msg)) = receiver.next().await {
        if let WsMessage::Text(prompt) = msg {
            let reply = {
                let host = state.lock().await;
                host.ask(&prompt)
                    .await
                    .unwrap_or_else(|e| format!("error: {e}"))
            };
            if sender.send(WsMessage::Text(reply)).await.is_err() {
                break;
            }
        }
    }
}
