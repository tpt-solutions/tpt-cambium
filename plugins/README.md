# SPDX-License-Identifier: MIT OR Apache-2.0
# TPT Cambium — Extension plugins (reference implementations)

These are reference implementations of the three extension-ladder rungs
(see `crates/ext/tpt-cambium-ext`, Phase 5 of the roadmap). ORACLE can author
all three from plain-language intent; these files show the hand-written
equivalents for review and as starting points.

## Rung 1 — declarative DSL (`dsl-schemas/`)

`tpt-cambium-ext` parses TOML into the `Extension` model. Safest and most
auditable. Example: [`sun-load-shed.toml`](dsl-schemas/sun-load-shed.toml).

## Rung 2 — rhai scripting (`rhai/`)

Sandboxed scripting behind the `rhai` cargo feature. The engine registers a
fixed set of host functions; the script cannot reach the filesystem or network
unless those capabilities are granted. Example:
[`sun-load-shed.rhai`](rhai/sun-load-shed.rhai).

Build/run is handled by the extension engine; no separate toolchain is needed.

## Rung 3 — wasm plugin (`wasm/example/`)

A capability-sandboxed `wasmtime` module (no WASI). The host links only the
`cambium_*` host functions, so the module can only invoke granted host actions.

```sh
rustup target add wasm32-unknown-unknown
cargo build --target wasm32-unknown-unknown --release \
  --manifest-path plugins/wasm/example/Cargo.toml
# -> target/wasm32-unknown-unknown/release/cambium_wasm_example.wasm
```

Load the produced `.wasm` bytes into a `PendingApproval::wasm_bytes` and call
`Author::approve` with the `wasm` feature enabled.
