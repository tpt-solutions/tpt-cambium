// SPDX-License-Identifier: MIT OR Apache-2.0
//! Federation: BEACON — emergency / mutual-aid broadcast + discovery
//! (Phase 7). Depends only on `tpt-cambium-core`.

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
