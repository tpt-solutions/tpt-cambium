// SPDX-License-Identifier: MIT OR Apache-2.0
//! ESP32-S3 / ESP32-C6 edge firmware (Phase 2).
//!
//! `no_std` + `esp-hal`/`embassy` base. This is a scaffold: real sensor read
//! and mesh-join tasks land in Phase 2. The crate intentionally carries no HAL
//! dependency yet so it can be linted without the ESP toolchain installed.

#![no_std]

/// Placeholder sensor-read + mesh-join loop.
///
/// Phase 2 replaces this with an embassy task that reads a sensor, frames it
/// for the mesh transport (`tpt-cambium-mesh`), and sleeps duty-cycle-aware
/// (compute only when the brain says the sun is up).
pub fn sensor_loop() {
    // loop {
    //     let reading = read_sensor();
    //     mesh_send(reading);
    //     embassy_time::Timer::after(Duration::from_secs(30)).await;
    // }
}
