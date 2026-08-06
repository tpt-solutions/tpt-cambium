// SPDX-License-Identifier: MIT OR Apache-2.0
//! EYES — local vision pipeline (scaffold).
//!
//! Phase 1 provides the trait and a stub implementation so downstream organs
//! (clinic diagnostics, patch inspection) can be wired now and gain real
//! inference later. Production swaps [`StubVision`] for an `ort`/`candle` +
//! YOLO-family model (see `spec.txt` §5).

use anyhow::Result;
use serde::Serialize;

/// A structured vision analysis result.
#[derive(Clone, Debug, Serialize)]
pub struct VisionReport {
    pub summary: String,
    pub tags: Vec<String>,
    /// Model confidence in [0, 1]; the stub reports a fixed low value.
    pub confidence: f32,
}

pub trait VisionModel {
    fn analyze(&self, image: &[u8]) -> Result<VisionReport>;
}

/// Placeholder vision model. Reports that no real model is loaded so callers
/// degrade gracefully.
pub struct StubVision;

impl VisionModel for StubVision {
    fn analyze(&self, _image: &[u8]) -> Result<VisionReport> {
        Ok(VisionReport {
            summary: "EYES stub: no vision model loaded. Wire an ort/candle model in Phase 4."
                .to_string(),
            tags: vec!["stub".into()],
            confidence: 0.0,
        })
    }
}

/// EYES wraps a [`VisionModel`] and exposes the analyze call used by organs.
pub struct Eyes<V: VisionModel> {
    model: V,
}

impl<V: VisionModel> Eyes<V> {
    pub fn new(model: V) -> Self {
        Eyes { model }
    }

    pub fn analyze(&self, image: &[u8]) -> Result<VisionReport> {
        self.model.analyze(image)
    }
}

impl Eyes<StubVision> {
    /// Convenience constructor for the default stub-backed EYES.
    pub fn stub() -> Self {
        Eyes::new(StubVision)
    }
}
