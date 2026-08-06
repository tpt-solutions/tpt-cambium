// SPDX-License-Identifier: MIT OR Apache-2.0
//! ORACLE authoring loop (Phase 5).
//!
//! Turns plain-language intent into a draft extension at the *lowest sufficient
//! rung* (DSL → rhai → wasm), explains it line-by-line, dry-runs it, and — only
//! after explicit human approval — installs it through the [`Engine`]. Every step
//! is gated by the community [`CapabilitySet`], so an authored extension can
//! never exceed what was granted.

use crate::capability::CapabilitySet;
use crate::dsl::{ActionKind, Extension, Rule};
use crate::engine::{Engine, HostAction};
use anyhow::{anyhow, Result};
use std::collections::HashMap;
use std::fmt::Write;

/// The execution rung an authored extension will use. Lower is safer and more
/// auditable.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rung {
    /// Rung 1: declarative DSL (most auditable).
    Dsl = 1,
    /// Rung 2: sandboxed `rhai` scripting.
    Rhai = 2,
    /// Rung 3: capability-sandboxed `wasmtime` plugin.
    Wasm = 3,
}

impl Rung {
    pub fn label(&self) -> &'static str {
        match self {
            Rung::Dsl => "dsl",
            Rung::Rhai => "rhai",
            Rung::Wasm => "wasm",
        }
    }
}

/// A drafted extension awaiting explicit human approval.
#[derive(Debug)]
pub struct PendingApproval {
    pub rung: Rung,
    pub extension: Extension,
    /// Source for rung 2/3 (rhai script / wasm source), when escalated.
    pub script: Option<String>,
    /// Compiled wasm bytes for rung 3 (supplied externally, e.g. a plugin file).
    pub wasm_bytes: Option<Vec<u8>>,
    pub explanation: String,
    pub dry_run: String,
}

/// Parsed intent reduced to a single rule.
struct Intent {
    on: String,
    action: ActionKind,
    args: HashMap<String, String>,
}

/// ORACLE's authoring agent. Holds the community capability policy.
pub struct Author {
    engine: Engine,
}

/// A host operation queued by a script/module, drained onto the real
/// [`HostAction`] only after capability checks pass.
pub enum HostOp {
    Propose { title: String, body: String },
    Ingest { organ: String, payload: String },
    SetLoadShed { frac: f32 },
    EmitBeacon { message: String },
    Http { url: String, body: String },
}

impl HostOp {
    pub fn run(self, host: &mut dyn HostAction) -> Result<()> {
        match self {
            HostOp::Propose { title, body } => {
                host.propose(&title, &body);
                Ok(())
            }
            HostOp::Ingest { organ, payload } => {
                host.ingest(&organ, payload.as_bytes());
                Ok(())
            }
            HostOp::SetLoadShed { frac } => {
                host.set_load_shed(frac);
                Ok(())
            }
            HostOp::EmitBeacon { message } => {
                host.emit_beacon(&message);
                Ok(())
            }
            HostOp::Http { url, body } => host.http(&url, &body),
        }
    }
}

impl Author {
    pub fn new(policy: CapabilitySet) -> Self {
        Author {
            engine: Engine::new(policy),
        }
    }

    pub fn policy(&self) -> &CapabilitySet {
        self.engine.policy()
    }

    /// Parse intent into a draft at the lowest sufficient rung, with an
    /// explanation and a dry-run plan. Errors if the required capability is not
    /// present in the community policy (the guardrail fires before anything is
    /// drafted).
    pub fn draft(&self, intent: &str) -> Result<PendingApproval> {
        let parsed = parse_intent(intent)?;
        let cap = parsed.action.required_cap();

        if !self.engine.policy().contains(cap) {
            return Err(anyhow!(
                "intent requires capability '{}' which is not granted by the community policy",
                cap.as_str()
            ));
        }

        // Prefer the DSL; only escalate when the wording truly needs a script.
        let rung = if needs_script(intent) {
            select_rung(intent)
        } else {
            Rung::Dsl
        };

        let extension = Extension {
            name: slugify(intent),
            version: "0.1.0".to_string(),
            capabilities: vec![cap.as_str().to_string()],
            rules: vec![Rule {
                on: parsed.on,
                action: parsed.action.as_action_str().to_string(),
                args: parsed.args,
            }],
        };

        let (script, wasm_bytes) = match rung {
            Rung::Dsl => (None, None),
            Rung::Rhai => (Some(self.to_rhai(&extension)), None),
            Rung::Wasm => (Some(self.to_wasm_source(&extension)), None),
        };

        let explanation = self.explain(intent, rung, &extension);
        let dry_run = self.engine.dry_run(&extension);
        Ok(PendingApproval {
            rung,
            extension,
            script,
            wasm_bytes,
            explanation,
            dry_run,
        })
    }

    /// Approve and install. Re-validates capabilities at install time (the
    /// guardrail is enforced twice: at draft and at apply).
    pub fn approve(&self, pending: &PendingApproval, host: &mut dyn HostAction) -> Result<()> {
        match pending.rung {
            Rung::Dsl => self.engine.apply(&pending.extension, host),
            #[cfg(feature = "rhai")]
            Rung::Rhai => self.apply_rhai(pending, host),
            #[cfg(not(feature = "rhai"))]
            Rung::Rhai => Err(anyhow!(
                "this build has no 'rhai' rung; rebuild with --features rhai"
            )),
            #[cfg(feature = "wasm")]
            Rung::Wasm => self.apply_wasm(pending, host),
            #[cfg(not(feature = "wasm"))]
            Rung::Wasm => Err(anyhow!(
                "this build has no 'wasm' rung; rebuild with --features wasm"
            )),
        }
    }

    fn explain(&self, intent: &str, rung: Rung, ext: &Extension) -> String {
        let mut out = String::new();
        let _ = writeln!(out, "ORACLE authoring plan");
        let _ = writeln!(out, "=====================");
        let _ = writeln!(out, "intent: {intent}");
        let _ = writeln!(
            out,
            "rung: {} ({})",
            rung.label(),
            match rung {
                Rung::Dsl => "declarative, most auditable",
                Rung::Rhai => "scripting needed for control flow",
                Rung::Wasm => "native plugin requested",
            }
        );
        let _ = writeln!(
            out,
            "capabilities required: {}",
            ext.capabilities.join(", ")
        );
        let _ = writeln!(out, "actions:");
        for (i, rule) in ext.rules.iter().enumerate() {
            let _ = writeln!(
                out,
                "  {}. on '{}' -> {} (needs {})",
                i + 1,
                rule.on,
                rule.action,
                ext.capabilities.join(", ")
            );
            for (k, v) in &rule.args {
                let _ = writeln!(out, "       {k} = {v}");
            }
        }
        out
    }

    fn to_rhai(&self, ext: &Extension) -> String {
        let mut s = String::from("// ORACLE-authored rhai script (rung 2)\n");
        s.push_str("// Sandboxed: no filesystem or network unless explicitly granted.\n");
        for rule in &ext.rules {
            match ActionKind::parse(&rule.action) {
                Some(ActionKind::Propose) => {
                    let title = rule.args.get("title").cloned().unwrap_or_default();
                    let body = rule.args.get("body").cloned().unwrap_or_default();
                    s.push_str(&format!(
                        "propose(\"{}\", \"{}\");\n",
                        escape(&title),
                        escape(&body)
                    ));
                }
                Some(ActionKind::Ingest) => {
                    let organ = rule
                        .args
                        .get("organ")
                        .cloned()
                        .unwrap_or_else(|| "grid".into());
                    let payload = rule.args.get("payload").cloned().unwrap_or_default();
                    s.push_str(&format!(
                        "ingest(\"{}\", \"{}\");\n",
                        escape(&organ),
                        escape(&payload)
                    ));
                }
                Some(ActionKind::SetLoadShed) => {
                    let frac = rule.args.get("frac").cloned().unwrap_or_else(|| "0".into());
                    s.push_str(&format!("set_load_shed({frac});\n"));
                }
                Some(ActionKind::EmitBeacon) => {
                    let msg = rule.args.get("message").cloned().unwrap_or_default();
                    s.push_str(&format!("emit_beacon(\"{}\");\n", escape(&msg)));
                }
                Some(ActionKind::Http) => {
                    let url = rule.args.get("url").cloned().unwrap_or_default();
                    let body = rule.args.get("body").cloned().unwrap_or_default();
                    s.push_str(&format!(
                        "http(\"{}\", \"{}\");\n",
                        escape(&url),
                        escape(&body)
                    ));
                }
                _ => {}
            }
        }
        s
    }

    fn to_wasm_source(&self, ext: &Extension) -> String {
        // Reference Rust source for a wasm32 plugin; build with
        // `cargo build --target wasm32-wasip1` (see plugins/wasm/example).
        let mut s = String::from("// ORACLE-authored WASM plugin source (rung 3)\n");
        s.push_str("// Compiled to a capability-sandboxed module loaded by the wasm rung.\n");
        s.push_str("#[no_mangle]\npub extern \"C\" fn run() {\n");
        for rule in &ext.rules {
            match ActionKind::parse(&rule.action) {
                Some(ActionKind::EmitBeacon) => {
                    let msg = rule.args.get("message").cloned().unwrap_or_default();
                    s.push_str(&format!(
                        "    cambium_emit_beacon(b\"{}\");\n",
                        escape(&msg)
                    ));
                }
                Some(ActionKind::Propose) => {
                    let title = rule.args.get("title").cloned().unwrap_or_default();
                    let body = rule.args.get("body").cloned().unwrap_or_default();
                    s.push_str(&format!(
                        "    cambium_propose(b\"{}\", b\"{}\");\n",
                        escape(&title),
                        escape(&body)
                    ));
                }
                Some(ActionKind::Http) => {
                    let url = rule.args.get("url").cloned().unwrap_or_default();
                    let body = rule.args.get("body").cloned().unwrap_or_default();
                    s.push_str(&format!(
                        "    cambium_http(b\"{}\", b\"{}\");\n",
                        escape(&url),
                        escape(&body)
                    ));
                }
                _ => {}
            }
        }
        s.push_str("}\n");
        s
    }
}

// --- Intent parsing ---------------------------------------------------------

fn parse_intent(intent: &str) -> Result<Intent> {
    let i = intent.to_lowercase();
    if i.contains("shed") || (i.contains("load") && i.contains("battery")) || i.contains("unplug") {
        let frac = extract_frac(&i).unwrap_or(0.4);
        return Ok(Intent {
            on: "organ.grid.update".into(),
            action: ActionKind::SetLoadShed,
            args: HashMap::from([("frac".to_string(), format!("{frac}"))]),
        });
    }
    if i.contains("propose") || i.contains("proposal") || i.contains("vote on") {
        return Ok(Intent {
            on: "schedule.daily".into(),
            action: ActionKind::Propose,
            args: HashMap::from([
                ("title".to_string(), "Community proposal".into()),
                ("body".to_string(), intent.into()),
            ]),
        });
    }
    if i.contains("beacon") || i.contains("aid") || i.contains("broadcast") || i.contains("mutual")
    {
        return Ok(Intent {
            on: "schedule.now".into(),
            action: ActionKind::EmitBeacon,
            args: HashMap::from([("message".to_string(), intent.into())]),
        });
    }
    if i.contains("ingest") || i.contains("sensor") {
        return Ok(Intent {
            on: "organ.update".into(),
            action: ActionKind::Ingest,
            args: HashMap::from([("organ".to_string(), "grid".into())]),
        });
    }
    if i.contains("http") || i.contains("fetch") || i.contains("request") {
        return Ok(Intent {
            on: "schedule.now".into(),
            action: ActionKind::Http,
            args: HashMap::from([
                ("url".to_string(), "https://example.invalid/".into()),
                ("body".to_string(), String::new()),
            ]),
        });
    }
    Err(anyhow!("could not map intent to a known action: {intent}"))
}

fn extract_frac(i: &str) -> Option<f32> {
    for token in i.split_whitespace() {
        if let Ok(n) = token.trim_matches('%').parse::<f32>() {
            if token.contains('%') {
                return Some((n / 100.0).clamp(0.0, 1.0));
            } else if (0.0..=1.0).contains(&n) {
                return Some(n);
            }
        }
    }
    None
}

fn needs_script(intent: &str) -> bool {
    let i = intent.to_lowercase();
    // Only escalate when the wording genuinely needs control flow or a native
    // plugin. A "when <trigger>" phrase is just a trigger and stays on the DSL.
    i.contains("wasm")
        || i.contains("plugin")
        || i.contains("native")
        || i.contains("if ")
        || i.contains(" loop")
        || i.contains("script")
        || i.contains("otherwise")
        || i.contains("every ")
        || i.contains("while ")
}

fn select_rung(intent: &str) -> Rung {
    let i = intent.to_lowercase();
    if i.contains("wasm") || i.contains("plugin") || i.contains("native") {
        Rung::Wasm
    } else {
        Rung::Rhai
    }
}

fn slugify(s: &str) -> String {
    s.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|t| !t.is_empty())
        .collect::<Vec<_>>()
        .join("-")
        .chars()
        .take(48)
        .collect()
}

fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

// --- Rung 2: rhai -----------------------------------------------------------

#[cfg(feature = "rhai")]
impl Author {
    fn apply_rhai(&self, pending: &PendingApproval, host: &mut dyn HostAction) -> Result<()> {
        // Guardrail: re-validate capabilities before any execution.
        self.engine.validate(&pending.extension)?;
        let script = pending
            .script
            .clone()
            .ok_or_else(|| anyhow!("missing rhai script"))?;

        let ops = std::rc::Rc::new(std::cell::RefCell::new(Vec::<HostOp>::new()));
        let mut engine = rhai::Engine::new();

        let p = ops.clone();
        engine.register_fn("propose", move |title: &str, body: &str| {
            p.borrow_mut().push(HostOp::Propose {
                title: title.into(),
                body: body.into(),
            });
        });
        let n = ops.clone();
        engine.register_fn("ingest", move |organ: &str, payload: &str| {
            n.borrow_mut().push(HostOp::Ingest {
                organ: organ.into(),
                payload: payload.into(),
            });
        });
        let s = ops.clone();
        engine.register_fn("set_load_shed", move |frac: f64| {
            s.borrow_mut()
                .push(HostOp::SetLoadShed { frac: frac as f32 });
        });
        let e = ops.clone();
        engine.register_fn("emit_beacon", move |message: &str| {
            e.borrow_mut().push(HostOp::EmitBeacon {
                message: message.into(),
            });
        });
        let h = ops.clone();
        engine.register_fn("http", move |url: &str, body: &str| {
            h.borrow_mut().push(HostOp::Http {
                url: url.into(),
                body: body.into(),
            });
        });

        engine
            .eval::<()>(&script)
            .map_err(|e| anyhow!("rhai eval error: {e}"))?;

        let ops = std::rc::Rc::try_unwrap(ops)
            .map(|c| c.into_inner())
            .unwrap_or_default();
        for op in ops {
            op.run(host)?;
        }
        Ok(())
    }
}

// --- Rung 3: wasm -----------------------------------------------------------

#[cfg(feature = "wasm")]
impl Author {
    fn apply_wasm(&self, pending: &PendingApproval, host: &mut dyn HostAction) -> Result<()> {
        // Guardrail: re-validate capabilities before loading any module.
        self.engine.validate(&pending.extension)?;
        let bytes = pending
            .wasm_bytes
            .clone()
            .ok_or_else(|| anyhow!("missing wasm bytes"))?;

        let config = wasmtime::Config::new();
        let engine = wasmtime::Engine::new(&config)?;
        let module = wasmtime::Module::new(&engine, &bytes)?;
        let mut store = wasmtime::Store::new(&engine, WasmState { ops: Vec::new() });
        let mut linker = wasmtime::Linker::new(&engine);

        linker.func_wrap(
            "cambium",
            "propose",
            |mut caller: wasmtime::Caller<'_, WasmState>,
             tp: i32,
             tl: i32,
             bp: i32,
             bl: i32|
             -> i32 {
                let (title, body) = read_two(&mut caller, tp, tl, bp, bl);
                caller.data_mut().ops.push(HostOp::Propose { title, body });
                0
            },
        )?;
        linker.func_wrap(
            "cambium",
            "ingest",
            |mut caller: wasmtime::Caller<'_, WasmState>,
             op: i32,
             ol: i32,
             pp: i32,
             pl: i32|
             -> i32 {
                let (organ, payload) = read_two(&mut caller, op, ol, pp, pl);
                caller
                    .data_mut()
                    .ops
                    .push(HostOp::Ingest { organ, payload });
                0
            },
        )?;
        linker.func_wrap(
            "cambium",
            "set_load_shed",
            |mut caller: wasmtime::Caller<'_, WasmState>, frac: f32| -> i32 {
                caller.data_mut().ops.push(HostOp::SetLoadShed { frac });
                0
            },
        )?;
        linker.func_wrap(
            "cambium",
            "emit_beacon",
            |mut caller: wasmtime::Caller<'_, WasmState>, mp: i32, ml: i32| -> i32 {
                let message = read_one(&mut caller, mp, ml);
                caller.data_mut().ops.push(HostOp::EmitBeacon { message });
                0
            },
        )?;
        linker.func_wrap(
            "cambium",
            "http",
            |mut caller: wasmtime::Caller<'_, WasmState>,
             up: i32,
             ul: i32,
             bp: i32,
             bl: i32|
             -> i32 {
                let (url, body) = read_two(&mut caller, up, ul, bp, bl);
                caller.data_mut().ops.push(HostOp::Http { url, body });
                0
            },
        )?;

        let instance = linker.instantiate(&mut store, &module)?;
        if let Ok(run) = instance.get_typed_func::<(), ()>(&mut store, "run") {
            run.call(&mut store, ())
                .map_err(|e| anyhow!("wasm run error: {e}"))?;
        }

        let ops = std::mem::take(&mut store.data_mut().ops);
        for op in ops {
            op.run(host)?;
        }
        Ok(())
    }
}

/// State carried in the wasm `Store`: host ops queued by the plugin.
#[cfg(feature = "wasm")]
pub struct WasmState {
    pub ops: Vec<HostOp>,
}

#[cfg(feature = "wasm")]
fn read_bytes(caller: &mut wasmtime::Caller<'_, WasmState>, ptr: i32, len: i32) -> Vec<u8> {
    if len <= 0 {
        return Vec::new();
    }
    if let Some(mem) = caller.get_export("memory").and_then(|e| e.into_memory()) {
        let mut buf = vec![0u8; len as usize];
        if mem.read(caller, ptr as usize, &mut buf).is_ok() {
            return buf;
        }
    }
    Vec::new()
}

#[cfg(feature = "wasm")]
fn read_one(caller: &mut wasmtime::Caller<'_, WasmState>, ptr: i32, len: i32) -> String {
    String::from_utf8_lossy(&read_bytes(caller, ptr, len)).into_owned()
}

#[cfg(feature = "wasm")]
fn read_two(
    caller: &mut wasmtime::Caller<'_, WasmState>,
    p1: i32,
    l1: i32,
    p2: i32,
    l2: i32,
) -> (String, String) {
    (read_one(caller, p1, l1), read_one(caller, p2, l2))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capability::Capability;

    fn policy(caps: &[Capability]) -> CapabilitySet {
        let mut s = CapabilitySet::new();
        for c in caps {
            s.grant(*c);
        }
        s
    }

    #[test]
    fn draft_prefers_dsl() {
        let a = Author::new(policy(&[Capability::ControlOrgan]));
        let p = a.draft("shed 40% of load when battery is low").unwrap();
        assert_eq!(p.rung, Rung::Dsl);
        assert_eq!(p.extension.actions()[0], Some(ActionKind::SetLoadShed));
        assert!(p.explanation.contains("ORACLE authoring plan"));
        assert!(p.dry_run.contains("set-load-shed"));
    }

    #[test]
    fn draft_rejects_ungranted_capability() {
        let a = Author::new(policy(&[Capability::ReadArchive]));
        let err = a.draft("shed 40% of load").unwrap_err();
        assert!(err.to_string().contains("not granted"));
    }

    #[test]
    fn draft_escalates_to_rhai_on_control_flow() {
        let a = Author::new(policy(&[Capability::EmitBeacon]));
        let p = a
            .draft("if the river rises, broadcast a beacon for aid")
            .unwrap();
        assert_eq!(p.rung, Rung::Rhai);
        assert!(p.script.is_some());
    }

    #[test]
    fn draft_escalates_to_wasm_on_plugin() {
        let a = Author::new(policy(&[Capability::EmitBeacon]));
        let p = a.draft("emit a wasm plugin beacon asking for aid").unwrap();
        assert_eq!(p.rung, Rung::Wasm);
        assert!(p.script.is_some());
    }
}
