// SPDX-License-Identifier: MIT OR Apache-2.0
//! Federation: node-to-node EXCHANGE (Phase 7). Inter-community, distinct from
//! intra-mesh sync. Depends only on `tpt-cambium-core`.

use serde::{Deserialize, Serialize};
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
