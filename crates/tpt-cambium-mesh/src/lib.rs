// SPDX-License-Identifier: MIT OR Apache-2.0
//! Mesh networking layer (L1).
//!
//! Scaffolded in Phase 0; real discovery (mDNS/local broadcast), transport
//! (WiFi-mesh store-and-forward), and LoRa (Meshtastic-compatible) land in
//! Phase 2. The traits here define the seams the Phase 2 work fills in.

pub mod discovery;
pub mod transport;
pub mod types;

pub use types::{MeshMessage, Peer};
