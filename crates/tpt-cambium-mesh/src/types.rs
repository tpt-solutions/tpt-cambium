// SPDX-License-Identifier: MIT OR Apache-2.0
use serde::{Deserialize, Serialize};
use tpt_cambium_core::identity::NodeId;

/// A peer node discovered on the mesh.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Peer {
    pub id: NodeId,
    /// Transport address (IP:port, LoRa channel id, etc.) — opaque to core.
    pub addr: String,
    /// Seconds since last contact; used for partition detection.
    pub last_seen_secs: i64,
}

/// A frame carried over the mesh. Payloads are opaque bytes (e.g. CRDT change
/// logs gossiped by `core` SYNC in Phase 2).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MeshMessage {
    pub from: NodeId,
    pub to: Option<NodeId>,
    pub payload: Vec<u8>,
}
