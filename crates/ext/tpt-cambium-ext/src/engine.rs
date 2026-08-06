// SPDX-License-Identifier: MIT OR Apache-2.0
//! Execution engine: validate against the capability policy, dry-run, apply.
//!
//! `apply` only ever performs actions whose capability is present in the
//! policy, so a reviewed-and-approved extension still cannot exceed what the
//! community granted.

use crate::capability::CapabilitySet;
use crate::dsl::{ActionKind, Extension, Rule};
use anyhow::{anyhow, Result};
use std::fmt::Write;

/// Side-effecting operations an extension may drive, performed by the host on
/// the extension's behalf. The engine calls these only after a capability
/// check, so implementing them is safe.
pub trait HostAction {
    fn propose(&mut self, title: &str, body: &str);
    fn ingest(&mut self, organ: &str, payload: &[u8]);
    fn set_load_shed(&mut self, frac: f32);
    fn emit_beacon(&mut self, message: &str);
    /// Outbound HTTP; only invoked when `Http` is granted.
    fn http(&self, url: &str, body: &str) -> Result<()>;
}

pub struct Engine {
    policy: CapabilitySet,
}

impl Engine {
    pub fn new(policy: CapabilitySet) -> Self {
        Engine { policy }
    }

    /// The capability policy this engine enforces.
    pub fn policy(&self) -> &CapabilitySet {
        &self.policy
    }

    /// Ensure every requested capability is within the granted policy.
    pub fn validate(&self, ext: &Extension) -> Result<()> {
        let requested = CapabilitySet::from_strings(ext.capabilities.clone());
        if self.policy.is_superset_of(&requested) {
            Ok(())
        } else {
            let missing: Vec<_> = ext
                .requested_caps()
                .into_iter()
                .filter(|c| !self.policy.contains(*c))
                .map(|c| c.as_str())
                .collect();
            Err(anyhow!("capability not granted: {}", missing.join(", ")))
        }
    }

    /// Human-readable execution plan (dry-run / explain step).
    pub fn dry_run(&self, ext: &Extension) -> String {
        let mut out = String::new();
        let _ = writeln!(out, "extension {} v{}", ext.name, ext.version);
        let _ = writeln!(out, "capabilities: {:?}", ext.capabilities);
        for (i, rule) in ext.rules.iter().enumerate() {
            let need = ActionKind::parse(&rule.action)
                .map(|k| k.required_cap().as_str().to_string())
                .unwrap_or_else(|| "UNKNOWN".to_string());
            let _ = writeln!(
                out,
                "  {i}. on '{}' -> {} (needs {need})",
                rule.on, rule.action
            );
        }
        out
    }

    /// Execute an approved extension's rules, gated by the policy.
    pub fn apply(&self, ext: &Extension, host: &mut dyn HostAction) -> Result<()> {
        self.validate(ext)?;
        for rule in &ext.rules {
            let Some(kind) = ActionKind::parse(&rule.action) else {
                return Err(anyhow!("unknown action: {}", rule.action));
            };
            if !self.policy.contains(kind.required_cap()) {
                return Err(anyhow!(
                    "capability not granted: {}",
                    kind.required_cap().as_str()
                ));
            }
            execute(kind, rule, host)?;
        }
        Ok(())
    }
}

fn execute(kind: ActionKind, rule: &Rule, host: &mut dyn HostAction) -> Result<()> {
    match kind {
        ActionKind::Propose => {
            let title = rule
                .args
                .get("title")
                .cloned()
                .unwrap_or_else(|| rule.on.clone());
            let body = rule.args.get("body").cloned().unwrap_or_default();
            host.propose(&title, &body);
        }
        ActionKind::Ingest => {
            let organ = rule
                .args
                .get("organ")
                .cloned()
                .unwrap_or_else(|| "grid".into());
            let payload = rule.args.get("payload").cloned().unwrap_or_default();
            host.ingest(&organ, payload.as_bytes());
        }
        ActionKind::SetLoadShed => {
            let frac = rule
                .args
                .get("frac")
                .and_then(|s| s.parse::<f32>().ok())
                .unwrap_or(0.0);
            host.set_load_shed(frac);
        }
        ActionKind::EmitBeacon => {
            let msg = rule.args.get("message").cloned().unwrap_or_default();
            host.emit_beacon(&msg);
        }
        ActionKind::Http => {
            let url = rule.args.get("url").cloned().unwrap_or_default();
            let body = rule.args.get("body").cloned().unwrap_or_default();
            host.http(&url, &body)?;
        }
        ActionKind::Shell => {
            return Err(anyhow!("shell action is disabled in this build"));
        }
    }
    Ok(())
}
