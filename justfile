# SPDX-License-Identifier: MIT OR Apache-2.0
# TPT Cambium — per-target build orchestration.
# Requires: cargo, just, and (for cross targets) the relevant toolchains.

set dotenv-load := false
set shell := ["pwsh", "-NoProfile", "-Command"]

# List available recipes.
default:
    @just --list

# --- Host (brain daemon + gateway + cli + libs) -------------------------------

# Format all Rust in the main workspace.
fmt:
    cargo fmt --all

# Check (no codegen) the main workspace.
check:
    cargo check --workspace --all-targets

# Build release binaries for the brain.
build-host:
    cargo build --release -p tpt-cambium -p tpt-cambium-gateway -p tpt-cambium-cli

# Run the test suite.
test:
    cargo test --workspace

# Lint with clippy, denying warnings.
clippy:
    cargo clippy --workspace --all-targets -- -D warnings

# Full local gate (matches CI).
ci: fmt check clippy test deny

# --- Dependency policy --------------------------------------------------------

# Run cargo-deny license + advisory + source checks.
deny:
    cargo deny check

# --- Frontend (Leptos -> wasm32) ---------------------------------------------

# Add the wasm target if missing, then build the UI.
build-frontend:
    rustup target add wasm32-unknown-unknown
    cd frontend && trunk build --release

# Serve the frontend with hot reload during development.
serve-frontend:
    cd frontend && trunk serve

# --- Firmware sub-workspace (ESP32 + RISC-V MCU) ------------------------------

# Build the ESP32-S3 firmware (requires espup: `cargo install espup && espup install`).
build-esp32:
    cd firmware && cargo +esp build --target riscv32imc-esp-espidf -p tpt-cambium-fw-esp32

# Build the bare RISC-V edge MCU firmware (requires the riscv32 target).
build-riscv-mcu:
    cd firmware && cargo build --target riscv32imac-unknown-none-elf -p tpt-cambium-fw-riscv

# --- Model / archive fetch ----------------------------------------------------

# Fetch model weights + seed archive content (content-addressed; out of git).
fetch-models:
    pwsh scripts/fetch-models.ps1
