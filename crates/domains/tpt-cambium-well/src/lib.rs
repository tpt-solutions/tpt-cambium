// SPDX-License-Identifier: MIT OR Apache-2.0
//! Domain organ: WATER (Phase 4). Depends only on `tpt-cambium-core`.

use serde::{Deserialize, Serialize};
use tpt_cambium_core::error::Result;
use tpt_cambium_core::types::Timestamp;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct WaterState {
    pub tank_level_pct: f32,
    pub flow_lpm: f32,
    pub pump_on: bool,
    pub updated: Timestamp,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WaterReading {
    pub tank_level_pct: f32,
    pub flow_lpm: f32,
}

pub trait Ingest {
    fn ingest(&mut self, r: &WaterReading) -> Result<()>;
}

pub trait Control {
    fn set_pump(&mut self, on: bool) -> Result<()>;
}

pub struct Well {
    pub state: WaterState,
}

impl Well {
    pub fn new() -> Self {
        Well {
            state: WaterState::default(),
        }
    }
}

impl Default for Well {
    fn default() -> Self {
        Self::new()
    }
}

impl Ingest for Well {
    fn ingest(&mut self, r: &WaterReading) -> Result<()> {
        self.state.tank_level_pct = r.tank_level_pct.clamp(0.0, 100.0);
        self.state.flow_lpm = r.flow_lpm.max(0.0);
        self.state.updated = Timestamp::now();
        Ok(())
    }
}

impl Control for Well {
    fn set_pump(&mut self, on: bool) -> Result<()> {
        self.state.pump_on = on;
        Ok(())
    }
}
