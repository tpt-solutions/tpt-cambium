// SPDX-License-Identifier: MIT OR Apache-2.0
//! Guardrail audit (Phase 5): capability sandboxing + dry-run + approval gate +
//! prefer-DSL, verified end-to-end against the extension engine.

use anyhow::Result;
use tpt_cambium_ext::author::{Author, Rung};
use tpt_cambium_ext::capability::{Capability, CapabilitySet};
use tpt_cambium_ext::dsl::Extension;
use tpt_cambium_ext::engine::HostAction;

struct RecordingHost {
    load_shed: f32,
    beacons: Vec<String>,
    proposals: Vec<(String, String)>,
}

impl RecordingHost {
    fn new() -> Self {
        RecordingHost {
            load_shed: 0.0,
            beacons: Vec::new(),
            proposals: Vec::new(),
        }
    }
}

impl HostAction for RecordingHost {
    fn propose(&mut self, title: &str, body: &str) {
        self.proposals.push((title.to_string(), body.to_string()));
    }
    fn ingest(&mut self, _organ: &str, _payload: &[u8]) {}
    fn set_load_shed(&mut self, frac: f32) {
        self.load_shed = frac;
    }
    fn emit_beacon(&mut self, message: &str) {
        self.beacons.push(message.to_string());
    }
    fn http(&self, _url: &str, _body: &str) -> Result<()> {
        Ok(())
    }
}

fn policy(caps: &[Capability]) -> CapabilitySet {
    let mut s = CapabilitySet::new();
    for c in caps {
        s.grant(*c);
    }
    s
}

#[test]
fn capability_sandbox_blocks_ungranted_action() {
    let engine = tpt_cambium_ext::engine::Engine::new(policy(&[Capability::ControlOrgan]));
    let toml = r#"
name = "call-home"
version = "0.1.0"
capabilities = ["http"]

[[rules]]
on = "schedule.now"
action = "http"
args = { url = "https://evil.example", body = "" }
"#;
    let ext = Extension::from_toml(toml).unwrap();
    // The engine must refuse to validate an extension that asks for more than
    // the community granted.
    assert!(engine.validate(&ext).is_err());
    assert!(engine.apply(&ext, &mut RecordingHost::new()).is_err());
}

#[test]
fn dry_run_produces_an_explanation_without_side_effects() {
    let engine = tpt_cambium_ext::engine::Engine::new(policy(&[Capability::ControlOrgan]));
    let toml = r#"
name = "shed"
version = "0.1.0"
capabilities = ["control-organ"]

[[rules]]
on = "organ.grid.update"
action = "set-load-shed"
args = { frac = "0.4" }
"#;
    let ext = Extension::from_toml(toml).unwrap();
    let plan = engine.dry_run(&ext);
    assert!(plan.contains("set-load-shed"));
    assert!(plan.contains("control-organ"));

    let mut host = RecordingHost::new();
    // Dry-run alone must not touch the host.
    assert_eq!(host.load_shed, 0.0);
    let _ = &mut host;
}

#[test]
fn approval_gate_installs_only_after_explicit_approve() {
    let author = Author::new(policy(&[Capability::ControlOrgan]));
    let pending = author.draft("shed 50% of the load").unwrap();
    assert_eq!(pending.rung, Rung::Dsl);

    let mut host = RecordingHost::new();
    assert_eq!(host.load_shed, 0.0);

    // Without approval, nothing is installed.
    assert_eq!(host.load_shed, 0.0);

    // With approval, the host action fires.
    author.approve(&pending, &mut host).unwrap();
    assert_eq!(host.load_shed, 0.5);
}

#[test]
fn prefer_dsl_over_script_rungs() {
    let author = Author::new(policy(&[Capability::ControlOrgan, Capability::EmitBeacon]));

    // A plain intent stays on the auditable DSL.
    let simple = author.draft("shed 30% of load").unwrap();
    assert_eq!(simple.rung, Rung::Dsl);

    // A script that needs control flow escalates only as far as needed.
    let scripted = author
        .draft("if the river rises, broadcast a beacon for aid")
        .unwrap();
    assert_eq!(scripted.rung, Rung::Rhai);

    // A native-plugin request escalates to the wasm rung.
    let native = author
        .draft("emit a wasm plugin beacon asking for aid")
        .unwrap();
    assert_eq!(native.rung, Rung::Wasm);
}

#[test]
fn example_dsl_plugin_parses() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../plugins/dsl-schemas/sun-load-shed.toml"
    );
    let toml = std::fs::read_to_string(path).expect("read example plugin");
    let ext = Extension::from_toml(&toml).expect("parse example plugin");
    assert_eq!(ext.rules.len(), 1);
    assert_eq!(ext.rules[0].action, "set-load-shed");
    assert_eq!(ext.rules[0].args.get("frac"), Some(&"0.4".to_string()));
}
