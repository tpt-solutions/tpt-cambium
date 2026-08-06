// SPDX-License-Identifier: MIT OR Apache-2.0
//! Mesh networking layer (L1).
//!
//! Phase 2 implementation:
//! - [`discovery`]: UDP broadcast beacon discovery.
//! - [`transport`]: UDP datagram transport with a store-and-forward outbox.
//! - [`gossip`]: exchange CRDT change logs over the transport.
//! - [`lora`]: Meshtastic-compatible long-range link trait + stub.
//!
//! The mesh crate depends only on `tpt-cambium-core`.

pub mod discovery;
pub mod gossip;
pub mod lora;
pub mod node;
pub mod transport;
pub mod types;

pub use node::MeshNode;
pub use types::{MeshMessage, Peer};
