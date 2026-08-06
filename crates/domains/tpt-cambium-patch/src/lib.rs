// SPDX-License-Identifier: MIT OR Apache-2.0
//! Domain organ: REPAIR / PATCH (Phase 4). Depends only on
//! `tpt-cambium-core`.
//!
//! Like `clinic`, visual inspection is supplied by EYES via the daemon layer;
//! this organ models the repair state and records an externally-produced
//! inspection result.

use serde::{Deserialize, Serialize};
use tpt_cambium_core::error::Result;
use tpt_cambium_core::types::Timestamp;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct InspectionResult {
    pub item: String,
    pub condition: String,
    pub recommended_fix: Option<String>,
    pub updated: Timestamp,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct RepairState {
    pub last_inspection: Option<InspectionResult>,
    pub open_jobs: u32,
}

pub trait AttachInspection {
    fn record_inspection(&mut self, result: InspectionResult) -> Result<()>;
}

pub struct Patch {
    pub state: RepairState,
}

impl Patch {
    pub fn new() -> Self {
        Patch {
            state: RepairState::default(),
        }
    }
}

impl Default for Patch {
    fn default() -> Self {
        Self::new()
    }
}

impl AttachInspection for Patch {
    fn record_inspection(&mut self, result: InspectionResult) -> Result<()> {
        self.state.last_inspection = Some(result);
        Ok(())
    }
}
