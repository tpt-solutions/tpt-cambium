// SPDX-License-Identifier: MIT OR Apache-2.0
// Reference rhai plugin (rung 2) for TPT Cambium.
//
// Sandboxed: it can only call the host functions ORACLE registered
// (propose / ingest / set_load_shed / emit_beacon / http). No filesystem or
// network is reachable unless those specific capabilities are granted.
//
// Run via the extension engine with `--features rhai`.

// Shed 40% of non-essential load when the sun is down.
set_load_shed(0.4);

// Broadcast a status beacon for the community.
emit_beacon("sun-load-shed active: 40% load shed");
