// SPDX-License-Identifier: MIT OR Apache-2.0
//! Domain organ: HEALTH / CLINIC (Phase 4). Depends only on
//! `tpt-cambium-core`.
//!
//! NOTE on EYES: visual diagnostics are produced by the `tpt-cambium-intel`
//! EYES pipeline, which lives in the Foundation layer. To respect the
//! layering rule (organs depend on `core` only, never on each other or on
//! intel), EYES is *wired at the daemon layer* (`apps/tpt-cambium`), not
//! inside this crate. This organ models the clinical state and exposes a slot
//! for an externally-supplied `VisionReport`.

use serde::{Deserialize, Serialize};
use tpt_cambium_core::error::Result;
use tpt_cambium_core::types::Timestamp;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Vitals {
    pub heart_rate_bpm: f32,
    pub body_temp_c: f32,
    pub spo2_pct: f32,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ClinicState {
    pub vitals: Vitals,
    /// Free-text or structured note from a vision-based inspection (filled by
    /// the daemon after calling EYES).
    pub vision_note: Option<String>,
    pub updated: Timestamp,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ClinicReading {
    pub vitals: Vitals,
}

pub trait Ingest {
    fn ingest(&mut self, r: &ClinicReading) -> Result<()>;
}

/// Slot for the daemon to push a vision-based finding into clinic state.
pub trait AttachVision {
    fn attach_vision_note(&mut self, note: &str) -> Result<()>;
}

pub struct Clinic {
    pub state: ClinicState,
}

impl Clinic {
    pub fn new() -> Self {
        Clinic {
            state: ClinicState::default(),
        }
    }
}

impl Default for Clinic {
    fn default() -> Self {
        Self::new()
    }
}

impl Ingest for Clinic {
    fn ingest(&mut self, r: &ClinicReading) -> Result<()> {
        self.state.vitals = r.vitals.clone();
        self.state.updated = Timestamp::now();
        Ok(())
    }
}

impl AttachVision for Clinic {
    fn attach_vision_note(&mut self, note: &str) -> Result<()> {
        self.state.vision_note = Some(note.to_string());
        Ok(())
    }
}
