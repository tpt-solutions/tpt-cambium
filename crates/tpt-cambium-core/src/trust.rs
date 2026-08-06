// SPDX-License-Identifier: MIT OR Apache-2.0
//! IDENTITY hardening (Phase 2): multi-device trust + peer authentication.
//!
//! A node may have several devices; each is a [`KeyPair`]. Peer trust is an
//! explicit allow-list, and authentication uses a signed challenge so a peer
//! proves possession of its private key without transmitting it.

use crate::error::Result;
use crate::identity::{verify_detached, KeyPair, NodeId};
use rand::rngs::OsRng;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PeerTrust {
    pub node_id: NodeId,
    pub public_hex: String,
    pub label: String,
    pub trusted: bool,
}

#[derive(Clone, Debug, Default)]
pub struct TrustStore {
    peers: BTreeMap<NodeId, PeerTrust>,
}

impl TrustStore {
    pub fn new() -> Self {
        TrustStore::default()
    }

    /// Add (or update) a peer's trust record.
    pub fn add(&mut self, node_id: NodeId, public_hex: String, label: String, trusted: bool) {
        self.peers.insert(
            node_id,
            PeerTrust {
                node_id,
                public_hex,
                label,
                trusted,
            },
        );
    }

    pub fn is_trusted(&self, id: &NodeId) -> bool {
        self.peers.get(id).map(|p| p.trusted).unwrap_or(false)
    }

    pub fn get(&self, id: &NodeId) -> Option<&PeerTrust> {
        self.peers.get(id)
    }

    pub fn list(&self) -> Vec<PeerTrust> {
        self.peers.values().cloned().collect()
    }

    pub fn public_hex(&self, id: &NodeId) -> Option<&str> {
        self.peers.get(id).map(|p| p.public_hex.as_str())
    }
}

/// Issue a random 32-byte nonce for a peer to sign.
pub fn issue_challenge() -> [u8; 32] {
    let mut nonce = [0u8; 32];
    OsRng.fill_bytes(&mut nonce);
    nonce
}

/// Verify a peer's response: it must have signed `nonce` with the key whose
/// `public_hex` is on file, and that key must derive to `node_id`.
pub fn verify_challenge(
    store: &TrustStore,
    node_id: &NodeId,
    nonce: &[u8; 32],
    signature: &[u8; 64],
) -> Result<bool> {
    let Some(peer) = store.get(node_id) else {
        return Ok(false);
    };
    if !peer.trusted {
        return Ok(false);
    }
    let pub_bytes =
        hex::decode(&peer.public_hex).map_err(|e| crate::error::Error::Encoding(e.to_string()))?;
    let mut pk = [0u8; 32];
    if pub_bytes.len() != 32 {
        return Ok(false);
    }
    pk.copy_from_slice(&pub_bytes);
    Ok(verify_detached(&pk, node_id, nonce, signature))
}

/// Convenience: sign a challenge with our own keypair.
pub fn answer_challenge(keypair: &KeyPair, nonce: &[u8; 32]) -> [u8; 64] {
    keypair.sign(nonce).to_bytes()
}
