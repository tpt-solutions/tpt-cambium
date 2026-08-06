// SPDX-License-Identifier: MIT OR Apache-2.0
//! TPT Cambium brain daemon library.
//!
//! Composes the Foundation crates (core + archive + intel) into a single
//! in-process `Host` that the binary and the gateway both drive. This is the
//! Phase 1 "seed node": ORACLE (RAG over the Archive) plus EYES scaffold.

pub mod host;
pub mod node;
pub mod server;

pub use host::{Host, HostConfig, MeshConfig};
pub use node::{
    parse_node_id, CoordinationSnapshot, Node, NodeSnapshot, OrganSnapshot,
};
pub use server::run_http;
