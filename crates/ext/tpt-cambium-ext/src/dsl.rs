// SPDX-License-Identifier: MIT OR Apache-2.0
//! Rung 1: the declarative DSL.
//!
//! The safest, most auditable extension form. Example:
//!
//! ```toml
//! name = "sun-load-shed"
//! version = "0.1.0"
//! capabilities = ["control-organ", "ingest-organ"]
//!
//! [[rules]]
//! on = "organ.grid.update"
//! action = "set-load-shed"
//! args = { frac = "0.4" }
//! ```

use crate::capability::Capability;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tpt_cambium_core::error::Result;

/// A single automation rule.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Rule {
    /// Trigger, e.g. `organ.grid.update` or `schedule.dusk`.
    pub on: String,
    /// Action name; mapped to [`ActionKind`].
    pub action: String,
    #[serde(default)]
    pub args: HashMap<String, String>,
}

/// A declarative extension.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Extension {
    pub name: String,
    pub version: String,
    /// Requested capabilities (kebab-case strings).
    #[serde(default)]
    pub capabilities: Vec<String>,
    #[serde(default)]
    pub rules: Vec<Rule>,
}

/// The concrete action an engine can execute.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionKind {
    Propose,
    Ingest,
    SetLoadShed,
    EmitBeacon,
    Http,
    Shell,
}

impl ActionKind {
    pub fn parse(s: &str) -> Option<ActionKind> {
        match s.trim().to_lowercase().as_str() {
            "propose" => Some(ActionKind::Propose),
            "ingest" => Some(ActionKind::Ingest),
            "set-load-shed" => Some(ActionKind::SetLoadShed),
            "emit-beacon" => Some(ActionKind::EmitBeacon),
            "http" => Some(ActionKind::Http),
            "shell" => Some(ActionKind::Shell),
            _ => None,
        }
    }

    /// The capability required to perform this action.
    pub fn required_cap(&self) -> Capability {
        match self {
            ActionKind::Propose => Capability::Propose,
            ActionKind::Ingest => Capability::IngestOrgan,
            ActionKind::SetLoadShed => Capability::ControlOrgan,
            ActionKind::EmitBeacon => Capability::EmitBeacon,
            ActionKind::Http => Capability::Http,
            ActionKind::Shell => Capability::Shell,
        }
    }

    /// The DSL action string this variant maps to.
    pub fn as_action_str(&self) -> &'static str {
        match self {
            ActionKind::Propose => "propose",
            ActionKind::Ingest => "ingest",
            ActionKind::SetLoadShed => "set-load-shed",
            ActionKind::EmitBeacon => "emit-beacon",
            ActionKind::Http => "http",
            ActionKind::Shell => "shell",
        }
    }
}

impl Extension {
    /// Parse a declarative extension from TOML.
    pub fn from_toml(s: &str) -> Result<Self> {
        let ext: Extension = toml::from_str(s)
            .map_err(|e| tpt_cambium_core::error::Error::Encoding(e.to_string()))?;
        if ext.name.trim().is_empty() {
            return Err(tpt_cambium_core::error::Error::Encoding(
                "extension name is required".into(),
            ));
        }
        Ok(ext)
    }

    /// Capabilities this extension requests, valid or not.
    pub fn requested_caps(&self) -> Vec<Capability> {
        self.capabilities
            .iter()
            .filter_map(|c| Capability::parse(c))
            .collect()
    }

    /// Resolve each rule's action to a concrete [`ActionKind`]; `None` for
    /// unknown actions.
    pub fn actions(&self) -> Vec<Option<ActionKind>> {
        self.rules
            .iter()
            .map(|r| ActionKind::parse(&r.action))
            .collect()
    }
}
