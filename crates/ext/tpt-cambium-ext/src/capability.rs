// SPDX-License-Identifier: MIT OR Apache-2.0
//! Capability model — the sandbox boundary for extensions.
//!
//! An extension requests capabilities; the community's policy grants a subset.
//! The engine refuses any action whose capability isn't granted, so a hostile
//! or mistaken extension can never exceed what was approved.

use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Capability {
    /// Read documents from the local Archive.
    ReadArchive,
    /// Ingest sensor readings into an organ.
    IngestOrgan,
    /// Actuate an organ (load shedding, pumps, irrigation).
    ControlOrgan,
    /// Open a governance proposal.
    Propose,
    /// Cast a governance vote.
    Vote,
    /// Assign a labor task.
    AssignTask,
    /// Move mutual credit.
    Transfer,
    /// Emit a federation beacon / aid request.
    EmitBeacon,
    /// Make outbound HTTP requests.
    Http,
    /// Spawn a process (never granted by default; highest risk).
    Shell,
}

impl Capability {
    /// Parse a capability from its kebab-case string form.
    pub fn parse(s: &str) -> Option<Capability> {
        match s.trim().to_lowercase().as_str() {
            "read-archive" => Some(Capability::ReadArchive),
            "ingest-organ" => Some(Capability::IngestOrgan),
            "control-organ" => Some(Capability::ControlOrgan),
            "propose" => Some(Capability::Propose),
            "vote" => Some(Capability::Vote),
            "assign-task" => Some(Capability::AssignTask),
            "transfer" => Some(Capability::Transfer),
            "emit-beacon" => Some(Capability::EmitBeacon),
            "http" => Some(Capability::Http),
            "shell" => Some(Capability::Shell),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Capability::ReadArchive => "read-archive",
            Capability::IngestOrgan => "ingest-organ",
            Capability::ControlOrgan => "control-organ",
            Capability::Propose => "propose",
            Capability::Vote => "vote",
            Capability::AssignTask => "assign-task",
            Capability::Transfer => "transfer",
            Capability::EmitBeacon => "emit-beacon",
            Capability::Http => "http",
            Capability::Shell => "shell",
        }
    }
}

/// A set of granted capabilities (the community's policy).
#[derive(Clone, Debug, Default)]
pub struct CapabilitySet {
    inner: HashSet<Capability>,
}

impl CapabilitySet {
    pub fn new() -> Self {
        CapabilitySet::default()
    }

    /// Parse a list of kebab-case strings; unknown tokens are ignored.
    pub fn from_strings(iter: impl IntoIterator<Item = String>) -> Self {
        let mut s = CapabilitySet::new();
        for c in iter {
            if let Some(cap) = Capability::parse(&c) {
                s.inner.insert(cap);
            }
        }
        s
    }

    pub fn grant(&mut self, cap: Capability) {
        self.inner.insert(cap);
    }

    pub fn contains(&self, cap: Capability) -> bool {
        self.inner.contains(&cap)
    }

    pub fn is_superset_of(&self, other: &CapabilitySet) -> bool {
        other.inner.iter().all(|c| self.inner.contains(c))
    }

    pub fn list(&self) -> Vec<Capability> {
        let mut v: Vec<_> = self.inner.iter().copied().collect();
        v.sort_by_key(|c| c.as_str());
        v
    }
}
