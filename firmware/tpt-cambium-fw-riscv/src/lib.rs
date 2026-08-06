// SPDX-License-Identifier: MIT OR Apache-2.0
//! RISC-V edge MCU firmware (Phase 2) — Bouffalo BL616 / WCH CH32V.
//!
//! `no_std` base firmware for low-cost RISC-V edge nodes. Scaffold only; the
//! real HAL and mesh integration arrive in Phase 2.

#![no_std]

/// Placeholder edge control loop.
///
/// Phase 2 drives actuators (e.g. relay/pump control) from commands received
/// over the mesh, with solar-aware duty cycling.
pub fn control_loop() {
    // loop {
    //     let cmd = mesh_recv();
    //     apply_actuator(cmd);
    // }
}
