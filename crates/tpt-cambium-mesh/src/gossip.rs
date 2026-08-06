// SPDX-License-Identifier: MIT OR Apache-2.0
//! Gossip: exchange CRDT change logs over the mesh transport.
//!
//! The brain serializes its [`CrdtMap`] and ships it as the payload of a
//! [`MeshMessage`]; receivers merge it. Because CRDT merges are idempotent,
//! duplicate or out-of-order frames are harmless.

use crate::transport::UdpTransport;
use crate::types::MeshMessage;
use anyhow::{Context, Result};
use std::net::SocketAddr;
use std::sync::Arc;
use tpt_cambium_core::identity::NodeId;
use tpt_cambium_core::sync::CrdtMap;

pub fn encode(state: &CrdtMap) -> Result<Vec<u8>> {
    serde_json::to_vec(state).context("encode crdt map")
}

pub fn decode(buf: &[u8]) -> Result<CrdtMap> {
    serde_json::from_slice(buf).context("decode crdt map")
}

/// Drives periodic/event-driven gossip of the local CRDT state.
pub struct Gossip {
    transport: Arc<UdpTransport>,
    broadcast: SocketAddr,
    self_node: NodeId,
}

impl Gossip {
    pub fn new(transport: Arc<UdpTransport>, broadcast: SocketAddr, self_node: NodeId) -> Self {
        Gossip {
            transport,
            broadcast,
            self_node,
        }
    }

    /// Broadcast the full local state (small for a seed node; delta-sync lands
    /// later via `changes_since`).
    pub async fn publish(&self, state: &CrdtMap) -> Result<()> {
        let payload = encode(state)?;
        let msg = MeshMessage {
            from: self.self_node,
            to: None,
            payload,
        };
        self.transport.send(&self.broadcast, &msg).await
    }
}
