// SPDX-License-Identifier: MIT OR Apache-2.0
//! LoRa / Meshtastic-compatible long-range link (Phase 2 seam).
//!
//! Meshtastic speaks Protocol Buffers over a serial/BLE link. The real
//! implementation belongs behind this trait; the stub records intent so callers
//! can be written now and gain low-bandwidth reach later without churn.

use anyhow::Result;

/// A long-range, low-bandwidth mesh link.
pub trait LoraLink {
    /// Send a frame over LoRa. Bandwidth is tiny; keep payloads small.
    fn send(&self, payload: &[u8]) -> Result<()>;
    /// Non-blocking receive; returns `None` when nothing is queued.
    fn try_recv(&self) -> Result<Option<Vec<u8>>>;
}

/// Phase 2 stub. Swap for a real Meshtastic client (protobuf over serial)
/// without changing callers.
pub struct MeshtasticStub;

impl LoraLink for MeshtasticStub {
    fn send(&self, _payload: &[u8]) -> Result<()> {
        Ok(())
    }
    fn try_recv(&self) -> Result<Option<Vec<u8>>> {
        Ok(None)
    }
}
