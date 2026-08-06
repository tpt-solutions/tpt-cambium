// SPDX-License-Identifier: MIT OR Apache-2.0
//! `cambium-gateway` — the public-facing HTTP/WebSocket server.
//!
//! It composes the in-process `Node` (the same one the daemon uses) and serves
//! the API consumed by the Leptos frontend over WebSockets. Offline by
//! default: it only ever talks to the local node, never the internet.

use anyhow::Result;
use tpt_cambium::{run_http, HostConfig, Node};

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info".into()),
        )
        .init();

    let addr = std::env::var("CAMBIUM_GATEWAY_ADDR")
        .unwrap_or_else(|_| "0.0.0.0:8080".into());

    let config = HostConfig::default();
    let node = Node::open(&config).await?;
    println!(
        "cambium-gateway online as node {} on {addr}",
        node.node_id().to_hex()
    );
    run_http(node, &addr).await?;
    Ok(())
}
