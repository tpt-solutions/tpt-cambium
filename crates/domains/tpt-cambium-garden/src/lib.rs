// SPDX-License-Identifier: MIT OR Apache-2.0
//! Domain organ: FOOD / GARDEN (Phase 4). Depends only on `tpt-cambium-core`.

use serde::{Deserialize, Serialize};
use tpt_cambium_core::error::Result;
use tpt_cambium_core::types::Timestamp;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct GardenState {
    pub soil_moisture_pct: f32,
    pub air_temp_c: f32,
    pub irrigating: bool,
    pub updated: Timestamp,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GardenReading {
    pub soil_moisture_pct: f32,
    pub air_temp_c: f32,
}

pub trait Ingest {
    fn ingest(&mut self, r: &GardenReading) -> Result<()>;
}

pub trait Control {
    fn set_irrigation(&mut self, on: bool) -> Result<()>;
}

pub struct Garden {
    pub state: GardenState,
}

impl Garden {
    pub fn new() -> Self {
        Garden {
            state: GardenState::default(),
        }
    }
}

impl Default for Garden {
    fn default() -> Self {
        Self::new()
    }
}

impl Ingest for Garden {
    fn ingest(&mut self, r: &GardenReading) -> Result<()> {
        self.state.soil_moisture_pct = r.soil_moisture_pct.clamp(0.0, 100.0);
        self.state.air_temp_c = r.air_temp_c;
        self.state.updated = Timestamp::now();
        Ok(())
    }
}

impl Control for Garden {
    fn set_irrigation(&mut self, on: bool) -> Result<()> {
        self.state.irrigating = on;
        Ok(())
    }
}
