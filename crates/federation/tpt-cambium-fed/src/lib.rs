// SPDX-License-Identifier: MIT OR Apache-2.0
//! Federation: node-to-node EXCHANGE (Phase 7). Inter-community, distinct from
//! intra-mesh sync. Depends only on `tpt-cambium-core`.
//!
//! This module turns the Phase 2 seam (`Exchange` trait) into a concrete,
//! wire-ready protocol: a JSON framing of [`ExchangeEnvelope`], plus a
//! [`TrustPolicy`] that authorizes *cross-node* exchange (separate from the
//! intra-mesh peer trust in `core::trust`).

use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use tpt_cambium_core::identity::NodeId;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExchangeKind {
    Knowledge,
    AidRequest,
    AidOffer,
    Trust,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ExchangeEnvelope {
    pub from: NodeId,
    pub to: Option<NodeId>,
    pub kind: ExchangeKind,
    /// Opaque, content-addressed payload (e.g. an Archive doc hash + body).
    pub payload: Vec<u8>,
}

/// Federation exchange protocol seam (Phase 7 fills in transport + trust).
pub trait Exchange {
    fn pack(&self, env: &ExchangeEnvelope) -> Vec<u8>;
    fn unpack(&self, bytes: &[u8]) -> Option<ExchangeEnvelope>;
}

/// JSON framing of the exchange envelope. Compact, debuggable, and trivially
/// relayed by lo-fi federation transports (store-and-forward over mesh/beacon).
pub struct JsonExchange;

impl Exchange for JsonExchange {
    fn pack(&self, env: &ExchangeEnvelope) -> Vec<u8> {
        serde_json::to_vec(env).unwrap_or_default()
    }

    fn unpack(&self, bytes: &[u8]) -> Option<ExchangeEnvelope> {
        serde_json::from_slice(bytes).ok()
    }
}

/// Authorization model for cross-node federation, intentionally distinct from the
/// intra-mesh [`tpt_cambium_core::trust::TrustStore`]. A community enumerates the
/// peer communities/nodes it trusts for exchange; unknown senders are rejected.
#[derive(Clone, Debug, Default)]
pub struct TrustPolicy {
    trusted: HashSet<NodeId>,
    /// When true, only explicitly trusted nodes may exchange (deny-by-default).
    strict: bool,
}

impl TrustPolicy {
    pub fn new() -> Self {
        TrustPolicy::default()
    }

    /// Permissive mode (default-off). When disabled, any node may exchange
    /// (suitable for open mutual-aid discovery); when enabled, only trusted
    /// nodes pass [`TrustPolicy::authorize`].
    pub fn strict(&mut self, strict: bool) -> &mut Self {
        self.strict = strict;
        self
    }

    pub fn allow(&mut self, id: NodeId) {
        self.trusted.insert(id);
    }

    pub fn revoke(&mut self, id: &NodeId) {
        self.trusted.remove(id);
    }

    pub fn is_trusted(&self, id: &NodeId) -> bool {
        self.trusted.contains(id)
    }

    /// Decide whether an envelope from `from` may be accepted/exchanged.
    /// - In strict mode: only trusted senders.
    /// - In open mode: anyone (but we still record trust for audit).
    pub fn authorize(&self, from: &NodeId) -> bool {
        if self.strict {
            self.trusted.contains(from)
        } else {
            true
        }
    }
}

/// A federation participant that frames envelopes and enforces the trust policy.
pub struct Federation {
    self_node: NodeId,
    trust: TrustPolicy,
}

impl Federation {
    pub fn new(self_node: NodeId) -> Self {
        Federation {
            self_node,
            trust: TrustPolicy::new(),
        }
    }

    pub fn trust_policy(&mut self) -> &mut TrustPolicy {
        &mut self.trust
    }

    /// Build an envelope from this node, addressed (optionally) to a peer.
    pub fn envelope(
        &self,
        to: Option<NodeId>,
        kind: ExchangeKind,
        payload: Vec<u8>,
    ) -> ExchangeEnvelope {
        ExchangeEnvelope {
            from: self.self_node,
            to,
            kind,
            payload,
        }
    }

    /// Pack an envelope, refusing to send if the recipient is explicitly
    /// untrusted in strict mode.
    pub fn send(&self, env: &ExchangeEnvelope) -> Option<Vec<u8>> {
        if let Some(to) = &env.to {
            if self.trust.strict && !self.trust.is_trusted(to) {
                return None;
            }
        }
        Some(JsonExchange.pack(env))
    }

    /// Receive a packed envelope, refusing those from unauthorized senders.
    pub fn receive(&self, bytes: &[u8]) -> Option<ExchangeEnvelope> {
        let env = JsonExchange.unpack(bytes)?;
        if self.trust.authorize(&env.from) {
            Some(env)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn envelope_roundtrips() {
        let a = NodeId::from_bytes([1u8; 32]);
        let b = NodeId::from_bytes([2u8; 32]);
        let fed = Federation::new(a);
        let env = fed.envelope(Some(b), ExchangeKind::AidRequest, b"need water".to_vec());
        let packed = fed.send(&env).unwrap();
        let got = fed.receive(&packed).unwrap();
        assert_eq!(got.from, a);
        assert_eq!(got.to, Some(b));
        assert_eq!(got.payload, b"need water");
    }

    #[test]
    fn strict_mode_rejects_untrusted() {
        let a = NodeId::from_bytes([1u8; 32]);
        let b = NodeId::from_bytes([2u8; 32]);
        let mut fed = Federation::new(a);
        fed.trust_policy().strict(true);

        // An envelope from an untrusted remote sender must be dropped on receive.
        let remote = ExchangeEnvelope {
            from: b,
            to: None,
            kind: ExchangeKind::Trust,
            payload: vec![],
        };
        let packed = JsonExchange.pack(&remote);
        assert!(fed.receive(&packed).is_none());

        // Sending to an untrusted recipient is refused up front.
        let outbound = fed.envelope(Some(b), ExchangeKind::Trust, vec![]);
        assert!(fed.send(&outbound).is_none());

        // Once the remote is trusted, both directions succeed.
        fed.trust_policy().allow(b);
        assert!(fed.receive(&packed).is_some());
        assert!(fed.send(&outbound).is_some());
    }
}
