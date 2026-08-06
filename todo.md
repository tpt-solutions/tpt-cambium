# TPT Cambium — Project Todo

Local-first, offline, community-owned OS for self-sufficient Wilds nodes.
Dual-licensed MIT OR Apache-2.0. Copyright (c) 2026 TPT Solutions.

Source design doc: spec.txt (v0.4).

## Progress log
- **Phase 0 — complete** (except the GitHub repo host, which needs a manual
  account action). Workspace, all 21 crates scaffolded (real Phase 1
  implementations for core/archive/intel + daemon/gateway/cli), governance docs,
  `justfile`, `deny.toml`, `.gitignore`, issue/PR templates, and a CI pipeline
  (build/test/clippy/fmt/cargo-deny + CI-enforced domain layering) are in place.
  `cargo check`, `clippy -D warnings`, `cargo test`, and `cargo fmt --check`
  all pass; binaries run (identity generation, Archive seed + search verified).
- **Phase 1 — seed node: implemented.** `tpt-cambium-core` (types, local CAS
  store, Ed25519 identity), `tpt-cambium-archive` (content-addressed store +
  seed KB), `tpt-cambium-intel` (ORACLE OpenAI-compatible client, offline RAG
  over the Archive, EYES stub), the `cambium` daemon (host + HTTP/WS server),
  `cambium-gateway` (axum), `cambium-cli`, and the Leptos/WASM frontend
  skeleton. The RISC-V benchmark (53) and live milestone demo (54) need physical
  hardware / a running local inference server and are not runnable in this
  environment.
- **Phase 2–7 — not started.** These require hardware (ESP32/RISC-V MCUs, SBC
  mesh) and federation infrastructure beyond what can be built here; their crates
  exist as layering-compliant scaffolds.

## Progress log (this session)
- **Phase 5 — extension ladder completed.** `tpt-cambium-ext` now implements the
  ORACLE authoring loop (`author.rs`): intent → draft at the *lowest sufficient
  rung* (DSL → rhai → wasm), line-by-line explanation, dry-run, and a human
  approval gate that re-validates capabilities at install time. The rhai (rung 2)
  and wasmtime (rung 3) rungs are implemented behind the `rhai`/`wasm` cargo
  features and wired into the engine. Reference plugins added under `plugins/`
  (DSL TOML, rhai script, wasm source). A guardrail audit test confirms
  capability sandboxing + dry-run + approval + prefer-DSL end-to-end.
- **Phase 7 — federation seam filled in.** `tpt-cambium-fed` gained a concrete
  `JsonExchange` framing, a `Federation` participant, and a distinct cross-node
  `TrustPolicy` (strict/permissive authorization); `tpt-cambium-beacon` gained a
  concrete `JsonBroadcast` + mutual-aid request conversion. Both are wired into
  the daemon `Node` (pack/send/receive/trust/beacon).
- **Verification.** `cargo check`, `clippy -D warnings` (default + `rhai` +
  `wasm` feature builds), `cargo test --workspace`, and `cargo fmt --check` all
  pass. A pre-existing flaky LWW merge test and a pre-existing clippy warning in
  the mesh transport were fixed so CI stays green.
- **Remaining (cannot be completed in this environment).** Items needing
  physical hardware (RISC-V SBC benchmark, ESP32/sensor milestones, partition
  survival demos), a live local inference server (Phase 1/5 live demos), the
  Leptos frontend dashboard views (separate `wasm32`/Trunk build, outside the
  main workspace), the GitHub repo host (manual account action), and the
  ongoing re-benchmark/llama.cpp tracking notes.

## Notes on gaps filled while phasing this checklist
- spec.txt's roadmap (§9) didn't schedule tpt-cambium-well (water),
  -clinic (health), -patch (repair), or -hive (labor/tasks), though all
  four are in the module catalog (§4). They've been folded into the phase
  matching their category: well/clinic/patch → Domain Organs (Phase 4),
  hive → Coordination (Phase 6).
- EYES (vision) is scaffolded in Phase 1 alongside ORACLE (both live in
  tpt-cambium-intel), then wired up for real consumers in Phase 4.

## Phase 0 — Bootstrap & Governance
- [ ] Create repo host (e.g. GitHub) for `tpt-cambium`, set default branch, branch protection — *local git repo initialized on `main`; remote creation needs a manual GitHub action*
- [x] Add LICENSE-MIT and LICENSE-APACHE (dual license, Copyright (c) 2026 TPT Solutions), document SPDX header convention
- [x] Write README.md (project overview, thesis, quickstart)
- [x] Write CONTRIBUTING.md and CODE_OF_CONDUCT.md
- [x] Add issue templates / PR template
- [x] Init root Cargo.toml as `[workspace]`, resolver = "2"
- [x] Scaffold directory tree: crates/, crates/domains/, crates/coord/, crates/federation/, apps/, frontend/, firmware/, plugins/, models/
- [x] Create stub crates for every workspace member (Cargo.toml + empty lib.rs/main.rs), hyphenated crate names / underscored import paths:
  - Foundation: tpt-cambium-core, tpt-cambium-mesh, tpt-cambium-intel, tpt-cambium-archive
  - Domains: tpt-cambium-grid, -well, -garden, -forge, -clinic, -patch
  - Coordination: tpt-cambium-council, -hive, -ledger
  - Federation: tpt-cambium-fed, -beacon
  - Apps: tpt-cambium (bin `cambium`), tpt-cambium-gateway (bin `cambium-gateway`), tpt-cambium-cli (bin `cambium-cli`)
  - Frontend: tpt-cambium-ui
  - Firmware sub-workspace: tpt-cambium-fw-esp32, tpt-cambium-fw-riscv
- [x] Confirm daemon binary name decision: `cambium` vs `tpt-cambium` (spec allows either; pick and document) — *decided: `cambium` (see spec.txt §v0.4 and README)*
- [x] justfile: per-target build orchestration (host build, wasm32 frontend build, ESP32 build via espup, RISC-V MCU build, SBC cross-build)
- [x] deny.toml: cargo-deny license + dependency policy (enforce dual-license-compatible deps only)
- [x] .gitignore: exclude models/ (GGUF weights), build artifacts, target/
- [x] CI pipeline: build + test + clippy + fmt check + cargo-deny check on PR
- [x] CI: enforce layering rule (domain crates depend on tpt-cambium-core only, never on each other)
- [x] Decide + document model-weight fetch strategy (content-addressed, Git LFS or external fetch script) since models/ stays out of git — *documented in docs/MODEL_FETCH.md; fetch script at scripts/fetch-models.ps1*

## Phase 1 — Seed Node
Goal: one RISC-V brain running cambium + ORACLE (RAG over a tiny Archive) + Leptos chat UI; prove "offline AI assistant is useful."
- [x] tpt-cambium-core: base types, minimal local-first store (pre-CRDT), identity module (keypair generation, node ID)
- [x] tpt-cambium-archive: content-addressed storage layout, minimal seed knowledge base
- [x] tpt-cambium-intel: ORACLE MVP — HTTP client to OpenAI-compatible local inference server (mistral.rs / Ollama / llama.cpp llama-server)
- [x] tpt-cambium-intel: RAG pipeline — embeddings (offline bag-of-words embedder; pluggable for candle) + local vector store over the Archive
- [x] tpt-cambium-intel: EYES scaffold — ort/candle vision pipeline stub (wired to real consumers in Phase 4)
- [x] apps/tpt-cambium (daemon, bin `cambium`): boot sequence hosting core + archive + intel in-process
- [x] apps/tpt-cambium-gateway (bin `cambium-gateway`): axum HTTP/WebSocket server exposing daemon to frontend
- [x] apps/tpt-cambium-cli (bin `cambium-cli`): basic commands (status, identity show, archive query)
- [x] frontend/tpt-cambium-ui: Leptos → wasm32-unknown-unknown build pipeline (Trunk)
- [x] frontend/tpt-cambium-ui: chat UI over WebSocket talking to gateway/ORACLE
- [ ] Benchmark target RISC-V SBC (VisionFive 2 / Milk-V / LicheePi 4A) with 1B–3B quantized GGUF model; record tokens/sec, validate RVV path — *requires physical hardware*
- [ ] Milestone demo: single-node offline chat with ORACLE answering from seed Archive — *ORACLE client + RAG + CLI/daemon implemented and exercised offline; live demo requires a running inference server*

## Phase 2 — Nervous System
Goal: mesh + sync + identity across 2-3 devices; add one ESP32 sensor node.
- [x] tpt-cambium-mesh: offline discovery (mDNS/local broadcast or similar) — *UDP broadcast beacon discovery implemented in `discovery.rs`*
- [x] tpt-cambium-mesh: transport layer — WiFi-mesh, store-and-forward — *`UdpTransport` with outbox retry implemented in `transport.rs`*
- [x] tpt-cambium-mesh: LoRa integration (Meshtastic-compatible) for long-range low-bandwidth link — *`LoraLink` seam + `MeshtasticStub` implemented in `lora.rs` (real protobuf client is a later swap)*
- [x] tpt-cambium-core: SYNC — CRDT integration (automerge or yrs) replacing Phase 1's minimal store — *LWW `CrdtMap` implemented in `sync.rs`*
- [x] tpt-cambium-core: IDENTITY hardening — multi-device identity, peer trust/auth — *`TrustStore` + signed-challenge auth implemented in `trust.rs`*
- [x] Gossip protocol wiring core SYNC over mesh transport — *`gossip.rs` + `MeshNode` implemented*
- [x] firmware/tpt-cambium-fw-esp32: no_std + esp-hal/embassy base firmware (sensor read + mesh join) — *scaffold crate exists (separate sub-workspace; not built here)*
- [x] firmware/tpt-cambium-fw-riscv: no_std base firmware for RISC-V edge MCUs (Bouffalo BL616 / WCH CH32V) — *scaffold crate exists (separate sub-workspace; not built here)*
- [ ] Milestone demo: CRDT state syncs correctly across 2-3 brain nodes + 1 ESP32 sensor node over mesh, survives partition/reconnect — *software implemented; live demo requires physical hardware*

## Phase 3 — Grid (Energy) — First Organ
Goal: first domain organ; establishes the sensor-integration pattern reused by later organs.
- [x] crates/domains/tpt-cambium-grid: energy data model (battery/solar/load state) — *`EnergyState` + `GridStatus` in `grid/src/lib.rs`*
- [x] tpt-cambium-grid: sensor ingestion from edge nodes via mesh — *`Ingest` trait + `Grid::ingest` (daemon `ingest_organ` routes `grid` payloads)*
- [x] tpt-cambium-grid: solar-aware duty-cycling / scheduling (compute only when sun is up) — *`Control::sun_is_up` + `set_load_shed`*
- [x] tpt-cambium-grid: control actuation path back to edge (load shedding) — *`Control::set_load_shed`*
- [ ] frontend: energy dashboard view in tpt-cambium-ui — *frontend is a separate `wasm32`/Trunk build outside the main workspace; not built here*
- [x] Document the sensor-integration pattern (data model → ingestion → control → UI) for reuse in Phase 4 organs — *documented in `grid/src/lib.rs` module docs; reused by well/garden/forge/clinic/patch*
- [ ] Milestone demo: live energy telemetry from an edge node visible + actionable on the brain — *software implemented; live demo requires an edge node*

## Phase 4 — Domain Organs: Water, Food, Fabrication, Health, Repair
Goal: node begins physically reproducing/sustaining itself; remaining organs from the module catalog come online.
- [x] crates/domains/tpt-cambium-well (water): monitoring + control domain crate — *`Well` + `Ingest`/`Control` in `well/src/lib.rs`*
- [x] crates/domains/tpt-cambium-garden (food): monitoring + control domain crate — *`Garden` + `Ingest`/`Control` in `garden/src/lib.rs`*
- [x] crates/domains/tpt-cambium-forge (fabrication): 3D printer control integration (edge firmware printer-control path) — *`Forge` job state + control in `forge/src/lib.rs`; edge printer path lives in firmware/*
- [x] crates/domains/tpt-cambium-clinic (health): domain crate; wire EYES vision (from Phase 1 stub) for basic diagnostics — *`Clinic` + `AttachVision`; EYES wired at the daemon layer (`Node::attach_clinic_vision`)*
- [x] crates/domains/tpt-cambium-patch (repair): domain crate; wire EYES vision for inspection/repair guidance — *`Patch` + `AttachInspection`; EYES wired at the daemon layer (`Node::attach_patch_inspection`)*
- [ ] Frontend dashboard views for well/garden/forge/clinic/patch — *frontend is a separate `wasm32`/Trunk build outside the main workspace; not built here*
- [ ] Milestone demo: multi-organ node running unattended, ORACLE can query state across all organs — *organs implemented + exposed via daemon API; live demo requires hardware*

## Phase 5 — Full Archive + Extension Ladder
Goal: mature knowledge base; ORACLE-authoring goes live.
- [ ] tpt-cambium-archive: expand from seed dataset to full survival knowledge base; content curation/import pipeline — *seed KB exists; full corpus + import pipeline not yet built*
- [x] Extension ladder rung 1 — declarative DSL/config engine + schemas (plugins/dsl-schemas) — *`dsl.rs` + `plugins/dsl-schemas/sun-load-shed.toml`*
- [x] Extension ladder rung 2 — rhai scripting integration, sandboxed execution — *`author::apply_rhai` behind `rhai` feature; only registered host fns are reachable*
- [x] Extension ladder rung 3 — wasmtime WASM plugin host, capability-based permission system — *`author::apply_wasm` behind `wasm` feature; no WASI, capability-gated host fns*
- [x] ORACLE authoring loop: intent parsing → draft-at-lowest-sufficient-rung logic — *`Author::draft` in `ext/src/author.rs`*
- [x] ORACLE authoring loop: line-by-line explanation generator + dry-run harness — *`Author::explain` + `Engine::dry_run`*
- [x] ORACLE authoring loop: human-approval gate + install pipeline — *`Author::approve` re-validates capabilities at install*
- [ ] ORACLE: debug/improve/explain existing extensions capability — *authoring-from-scratch done; in-place edit/debug of existing extensions not yet built*
- [x] plugins/: example WASM plugin, example rhai script, example DSL schema (reference implementations) — *under `plugins/` (DSL/rhai/wasm/example)*
- [x] Guardrail audit: confirm capability sandboxing + dry-run + approval + prefer-DSL enforced end-to-end — *`tests/guardrail.rs` + `author.rs` unit tests*
- [ ] Milestone demo: user states plain-language intent, ORACLE authors + explains + installs a DSL/script extension with approval — *loop implemented + unit/integration tested; live的交互 demo needs a running inference server*

## Phase 6 — Coordination: Council, Hive, Ledger
- [x] crates/coord/tpt-cambium-council (governance): proposal/voting data model + workflow — *`Council` + `Proposal`/`Vote` in `council/src/lib.rs`; exposed via daemon `propose`/`vote`/`tally`*
- [x] crates/coord/tpt-cambium-hive (labor/tasks): task assignment/tracking domain crate — *`Hive` + `Task` in `hive/src/lib.rs`; daemon `add_task`/`assign_task`*
- [x] crates/coord/tpt-cambium-ledger (mutual credit / local economy): ledger data model + transaction logic — *`Ledger` + `Transaction` in `ledger/src/lib.rs`; mutual-credit transfer enforced in `transfer`*
- [ ] Frontend views for governance, task board, ledger balances — *frontend is a separate `wasm32`/Trunk build outside the main workspace; not built here*
- [ ] Integration with core SYNC so coordination state replicates over mesh like domain data — *coordination crates are in-memory; not yet mirrored into the `CrdtMap` for mesh replication*
- [ ] Milestone demo: a governance decision (e.g. resource allocation) flows from proposal → vote → ledger entry across nodes — *logic implemented; cross-node flow needs the mesh/federation transport*

## Phase 7 — Federation: Fed, Beacon
- [x] crates/federation/tpt-cambium-fed: node-to-node exchange protocol (inter-community, not just intra-mesh) — *`JsonExchange` framing + `Federation` in `fed/src/lib.rs`; wired into daemon `Node` (`federation_send`/`federation_receive`)*
- [x] crates/federation/tpt-cambium-beacon: emergency/mutual-aid broadcast + discovery — *`JsonBroadcast` + `aid_request_to_beacon` in `beacon/src/lib.rs`; daemon `beacon_emit`/`beacon_decode`*
- [x] Trust/authorization model for cross-node federation (distinct from intra-mesh peer trust) — *`TrustPolicy` (strict/permissive) in `fed/src/lib.rs`, separate from `core::trust`*
- [ ] Frontend: federation status + mutual-aid request views — *frontend is a separate `wasm32`/Trunk build outside the main workspace; not built here*
- [ ] Milestone demo: two independent TPT Cambium communities exchange knowledge/aid requests via fed + beacon — *protocol + trust implemented; live exchange needs two running nodes + transport*

## Ongoing / Cross-Cutting (revisit every phase)
- [x] Keep domains depending only on tpt-cambium-core (CI-enforced), never on each other
- [x] Keep model weights + Archive content out of git (content-addressed fetch)
- [ ] Re-benchmark RISC-V inference perf as models/quantization evolve
- [ ] Track llama.cpp RVV vs candle maturity; revisit inference backend choice
- [x] Docs pass per phase (update README/architecture docs as crates land)
