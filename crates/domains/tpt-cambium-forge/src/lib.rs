// SPDX-License-Identifier: MIT OR Apache-2.0
//! Domain organ: FABRICATION / FORGE (Phase 4). Depends only on
//! `tpt-cambium-core`. The edge firmware printer-control path lives in
//! `firmware/`; this crate models job state and issues control commands.

use serde::{Deserialize, Serialize};
use tpt_cambium_core::error::Result;
use tpt_cambium_core::types::Timestamp;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum PrinterStatus {
    #[default]
    Idle,
    Printing,
    Paused,
    Error,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct PrinterState {
    pub status: PrinterStatus,
    pub job_id: Option<String>,
    pub progress_pct: f32,
    pub hotend_c: f32,
    pub updated: Timestamp,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PrinterReading {
    pub status: PrinterStatus,
    pub progress_pct: f32,
    pub hotend_c: f32,
}

pub trait Ingest {
    fn ingest(&mut self, r: &PrinterReading) -> Result<()>;
}

pub trait Control {
    fn start_job(&mut self, job_id: &str) -> Result<()>;
    fn cancel_job(&mut self) -> Result<()>;
}

pub struct Forge {
    pub state: PrinterState,
}

impl Forge {
    pub fn new() -> Self {
        Forge {
            state: PrinterState::default(),
        }
    }
}

impl Default for Forge {
    fn default() -> Self {
        Self::new()
    }
}

impl Ingest for Forge {
    fn ingest(&mut self, r: &PrinterReading) -> Result<()> {
        self.state.status = r.status;
        self.state.progress_pct = r.progress_pct.clamp(0.0, 100.0);
        self.state.hotend_c = r.hotend_c;
        self.state.updated = Timestamp::now();
        Ok(())
    }
}

impl Control for Forge {
    fn start_job(&mut self, job_id: &str) -> Result<()> {
        self.state.status = PrinterStatus::Printing;
        self.state.job_id = Some(job_id.to_string());
        self.state.progress_pct = 0.0;
        Ok(())
    }
    fn cancel_job(&mut self) -> Result<()> {
        self.state.status = PrinterStatus::Idle;
        self.state.job_id = None;
        self.state.progress_pct = 0.0;
        Ok(())
    }
}
