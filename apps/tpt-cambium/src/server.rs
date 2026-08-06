// SPDX-License-Identifier: MIT OR Apache-2.0
//! HTTP/WebSocket server exposing the node to the frontend and other nodes.
//!
//! Built on axum. The gateway binary (`cambium-gateway`) and the daemon's own
//! `serve` subcommand both call [`run_http`]; the daemon hosts the `Node`
//! in-process and this server is the wire format in front of it.

use axum::extract::ws::{Message as WsMessage, WebSocket, WebSocketUpgrade};
use axum::extract::{Path, Query, State};
use axum::response::IntoResponse;
use axum::routing::{get, post};
use axum::{Json, Router};
use futures::{SinkExt, StreamExt};
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::Arc;
use tokio::sync::Mutex;

use tpt_cambium_council::Vote;

use crate::node::{parse_node_id, Node};

pub type AppState = Arc<Mutex<Node>>;

// --- Request bodies --------------------------------------------------------

#[derive(Deserialize)]
pub struct ChatRequest {
    pub prompt: String,
}

#[derive(Deserialize)]
pub struct ArchiveQuery {
    q: String,
}

#[derive(Deserialize)]
pub struct ProposeRequest {
    id: String,
    title: String,
    body: String,
}

#[derive(Deserialize)]
pub struct VoteRequest {
    proposal_id: String,
    vote: String,
}

#[derive(Deserialize)]
pub struct TaskRequest {
    id: String,
    title: String,
}

#[derive(Deserialize)]
pub struct TransferRequest {
    from: String,
    to: String,
    amount: i64,
    memo: String,
}

// --- Server -----------------------------------------------------------------

/// Start the HTTP server bound to `addr` (e.g. `0.0.0.0:8080`).
pub async fn run_http(node: Node, addr: &str) -> anyhow::Result<()> {
    let state: AppState = Arc::new(Mutex::new(node));
    let app = Router::new()
        .route("/api/status", get(status))
        .route("/api/chat", post(chat))
        .route("/api/archive", get(archive_search))
        .route("/api/organs", get(organs))
        .route("/api/organs/:name/ingest", post(organ_ingest))
        .route("/api/coordination", get(coordination))
        .route("/api/coordination/propose", post(propose))
        .route("/api/coordination/vote", post(vote))
        .route("/api/coordination/task", post(task))
        .route("/api/coordination/transfer", post(transfer))
        .route("/api/federation", get(federation))
        .route("/ws", get(ws_handler))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!("cambium HTTP listening on {addr}");
    axum::serve(listener, app).await?;
    Ok(())
}

async fn status(State(state): State<AppState>) -> impl IntoResponse {
    let node = state.lock().await;
    let healthy = node.oracle_healthy().await;
    let snapshot = node.snapshot().await;
    Json(json!({
        "node_id": snapshot.node_id,
        "mesh_enabled": snapshot.mesh_enabled,
        "oracle_model": node.host.oracle.config().model,
        "oracle_healthy": healthy,
        "peers": snapshot.peers,
        "organs": snapshot.organs,
        "coordination": snapshot.coordination,
    }))
}

async fn chat(State(state): State<AppState>, Json(req): Json<ChatRequest>) -> impl IntoResponse {
    let node = state.lock().await;
    match node.ask(&req.prompt).await {
        Ok(reply) => Json(json!({ "reply": reply })),
        Err(e) => Json(json!({ "error": e.to_string() })),
    }
}

async fn archive_search(
    State(state): State<AppState>,
    Query(q): Query<ArchiveQuery>,
) -> impl IntoResponse {
    let node = state.lock().await;
    let docs = node.archive_query(&q.q);
    let titles: Vec<Value> = docs
        .iter()
        .map(|d| json!({ "id": d.id, "title": d.title }))
        .collect();
    Json(json!({ "results": titles }))
}

async fn organs(State(state): State<AppState>) -> impl IntoResponse {
    let node = state.lock().await;
    Json(json!({ "organs": node.snapshot().await.organs }))
}

async fn organ_ingest(
    State(state): State<AppState>,
    Path(name): Path<String>,
    bytes: axum::body::Bytes,
) -> impl IntoResponse {
    let mut node = state.lock().await;
    match node.ingest_organ(&name, &bytes) {
        Ok(()) => Json(json!({ "ok": true })),
        Err(e) => Json(json!({ "error": e.to_string() })),
    }
}

async fn coordination(State(state): State<AppState>) -> impl IntoResponse {
    let node = state.lock().await;
    Json(json!({ "coordination": node.snapshot().await.coordination }))
}

async fn propose(
    State(state): State<AppState>,
    Json(req): Json<ProposeRequest>,
) -> impl IntoResponse {
    let mut node = state.lock().await;
    match node.propose(&req.id, &req.title, &req.body) {
        Ok(()) => Json(json!({ "ok": true })),
        Err(e) => Json(json!({ "error": e.to_string() })),
    }
}

async fn vote(State(state): State<AppState>, Json(req): Json<VoteRequest>) -> impl IntoResponse {
    let v = match req.vote.to_lowercase().as_str() {
        "for" | "yes" => Vote::For,
        "against" | "no" => Vote::Against,
        _ => Vote::Abstain,
    };
    let mut node = state.lock().await;
    match node.vote(&req.proposal_id, v) {
        Ok(()) => Json(json!({ "ok": true })),
        Err(e) => Json(json!({ "error": e.to_string() })),
    }
}

async fn task(State(state): State<AppState>, Json(req): Json<TaskRequest>) -> impl IntoResponse {
    let mut node = state.lock().await;
    match node.add_task(&req.id, &req.title) {
        Ok(()) => Json(json!({ "ok": true })),
        Err(e) => Json(json!({ "error": e.to_string() })),
    }
}

async fn transfer(
    State(state): State<AppState>,
    Json(req): Json<TransferRequest>,
) -> impl IntoResponse {
    let from = match parse_node_id(&req.from) {
        Ok(n) => n,
        Err(e) => return Json(json!({ "error": e.to_string() })),
    };
    let to = match parse_node_id(&req.to) {
        Ok(n) => n,
        Err(e) => return Json(json!({ "error": e.to_string() })),
    };
    let mut node = state.lock().await;
    match node.transfer(&from, &to, req.amount, &req.memo) {
        Ok(()) => Json(json!({
            "ok": true,
            "from_balance": node.balance(&from),
            "to_balance": node.balance(&to),
        })),
        Err(e) => Json(json!({ "error": e.to_string() })),
    }
}

async fn federation(State(state): State<AppState>) -> impl IntoResponse {
    let node = state.lock().await;
    let beacon = node.beacon("status ping");
    Json(json!({
        "node_id": node.node_id().to_hex(),
        "beacon": beacon.message,
        "peers": node.snapshot().await.peers,
    }))
}

async fn ws_handler(ws: WebSocketUpgrade, State(state): State<AppState>) -> impl IntoResponse {
    ws.on_upgrade(|socket| handle_ws(socket, state))
}

async fn handle_ws(socket: WebSocket, state: AppState) {
    let (mut sender, mut receiver) = socket.split();
    while let Some(Ok(msg)) = receiver.next().await {
        if let WsMessage::Text(prompt) = msg {
            let reply = {
                let node = state.lock().await;
                node.ask(&prompt)
                    .await
                    .unwrap_or_else(|e| format!("error: {e}"))
            };
            if sender.send(WsMessage::Text(reply)).await.is_err() {
                break;
            }
        }
    }
}
