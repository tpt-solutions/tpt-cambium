// SPDX-License-Identifier: MIT OR Apache-2.0
//! Domain organ: ENERGY (the first organ, Phase 3).
//!
//! Establishes the sensor-integration pattern reused by later organs:
//! data model (`EnergyState`) -> ingestion (`Ingest`) -> control
//! (`Control`) -> UI (driven by the frontend from this state). Depends only on
//! `tpt-cambium-core`.

use serde::{Deserialize, Serialize};
use tpt_cambium_core::error::Result;
use tpt_cambium_core::types::Timestamp;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct EnergyState {
    /// Battery state of charge, percent [0, 100].
    pub battery_soc_pct: f32,
    /// Instantaneous solar input, watts.
    pub solar_w: f32,
    /// Instantaneous load draw, watts.
    pub load_w: f32,
    /// True when the array is net-positive (sun up, charging).
    pub charging: bool,
    pub updated: Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GridStatus {
    Offline,
    OnSolar,
    OnBattery,
}

/// Ingest sensor readings into organ state.
pub trait Ingest {
    fn ingest(&mut self, reading: &SensorReading) -> Result<()>;
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SensorReading {
    pub battery_soc_pct: f32,
    pub solar_w: f32,
    pub load_w: f32,
}

/// Actuation back to edge nodes (e.g. load shedding).
pub trait Control {
    /// Shed a fraction [0,1] of non-essential load.
    fn set_load_shed(&mut self, fraction: f32) -> Result<()>;
    /// True when it is safe to run heavy, non-urgent compute (sun is up).
    fn sun_is_up(&self) -> bool;
}

/// Concrete grid organ combining state + control.
pub struct Grid {
    pub state: EnergyState,
    pub shed_fraction: f32,
}

impl Grid {
    pub fn new() -> Self {
        Grid {
            state: EnergyState::default(),
            shed_fraction: 0.0,
        }
    }
}

impl Default for Grid {
    fn default() -> Self {
        Self::new()
    }
}

impl Ingest for Grid {
    fn ingest(&mut self, r: &SensorReading) -> Result<()> {
        self.state.battery_soc_pct = r.battery_soc_pct.clamp(0.0, 100.0);
        self.state.solar_w = r.solar_w.max(0.0);
        self.state.load_w = r.load_w.max(0.0);
        self.state.charging = self.state.solar_w > self.state.load_w;
        self.state.updated = Timestamp::now();
        Ok(())
    }
}

impl Control for Grid {
    fn set_load_shed(&mut self, fraction: f32) -> Result<()> {
        self.shed_fraction = fraction.clamp(0.0, 1.0);
        Ok(())
    }
    fn sun_is_up(&self) -> bool {
        self.state.charging
    }
}
