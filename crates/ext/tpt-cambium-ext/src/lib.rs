// SPDX-License-Identifier: MIT OR Apache-2.0
//! Extension ladder (Phase 5).
//!
//! ORACLE authors extensions at the *lowest sufficient rung*:
//! 1. declarative DSL (safest, auditable) — always available,
//! 2. `rhai` scripting — sandboxed, opt-in feature `rhai`,
//! 3. `wasmtime` WASM — capability-sandboxed, opt-in feature `wasm`.
//!
//! Every rung is gated by a [`capability`] policy: an extension may only do
//! what the community granted. The [`engine`] performs a dry-run and requires
//! human approval before [`engine::Engine::apply`]. The [`author`] loop turns
//! plain-language intent into a draft at the lowest rung.

pub mod author;
pub mod capability;
pub mod dsl;
pub mod engine;

pub use author::{Author, HostOp, PendingApproval, Rung};
pub use capability::{Capability, CapabilitySet};
pub use dsl::Extension;
pub use engine::{Engine, HostAction};
