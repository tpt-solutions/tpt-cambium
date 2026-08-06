// SPDX-License-Identifier: MIT OR Apache-2.0
//! Federation: BEACON — emergency / mutual-aid broadcast + discovery
//! (Phase 7). Depends only on `tpt-cambium-core`.
//!
//! Fills the Phase 2 seam (`Broadcast` trait) with a concrete JSON framing and
//! adds the mutual-aid request type used for cross-community aid signaling.

use serde::{Deserialize, Serialize};
use tpt_cambium_core::identity::NodeId;
use tpt_cambium_core::types::Timestamp;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MutualAidRequest {
    pub id: String,
    pub from: NodeId,
    pub need: String,
    pub offer: Option<String>,
    pub created: Timestamp,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Beacon {
    pub from: NodeId,
    pub message: String,
    pub created: Timestamp,
}

/// Beacon broadcast seam (Phase 7 fills in long-range discovery + relay).
pub trait Broadcast {
    fn emit(&self, beacon: &Beacon) -> Vec<u8>;
    fn decode(&self, bytes: &[u8]) -> Option<Beacon>;
}

/// JSON framing of a beacon. Compact enough for LoRa/long-range relay; receivers
/// decode without needing the sender's state.
pub struct JsonBroadcast;

impl Broadcast for JsonBroadcast {
    fn emit(&self, beacon: &Beacon) -> Vec<u8> {
        serde_json::to_vec(beacon).unwrap_or_default()
    }

    fn decode(&self, bytes: &[u8]) -> Option<Beacon> {
        serde_json::from_slice(bytes).ok()
    }
}

/// Build a mutual-aid request beacon payload for relay over the federation.
pub fn aid_request_to_beacon(req: &MutualAidRequest) -> Beacon {
    let message = match &req.offer {
        Some(offer) => format!("[AID] need: {} | offer: {}", req.need, offer),
        None => format!("[AID] need: {}", req.need),
    };
    Beacon {
        from: req.from,
        message,
        created: req.created,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn beacon_roundtrips() {
        let n = NodeId::from_bytes([7u8; 32]);
        let b = Beacon {
            from: n,
            message: "mutual aid: need water".into(),
            created: Timestamp::now(),
        };
        let bytes = JsonBroadcast.emit(&b);
        let got = JsonBroadcast.decode(&bytes).unwrap();
        assert_eq!(got.from, n);
        assert_eq!(got.message, b.message);
    }

    #[test]
    fn aid_request_converts_to_beacon() {
        let n = NodeId::from_bytes([9u8; 32]);
        let req = MutualAidRequest {
            id: "r1".into(),
            from: n,
            need: "water".into(),
            offer: Some("solar panels".into()),
            created: Timestamp::now(),
        };
        let b = aid_request_to_beacon(&req);
        assert!(b.message.contains("water"));
        assert!(b.message.contains("solar panels"));
    }
}
