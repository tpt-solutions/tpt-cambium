// SPDX-License-Identifier: MIT OR Apache-2.0
//! Coordination: GOVERNANCE (Phase 6). Depends only on `tpt-cambium-core`.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tpt_cambium_core::error::Result;
use tpt_cambium_core::identity::NodeId;
use tpt_cambium_core::types::Timestamp;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Proposal {
    pub id: String,
    pub title: String,
    pub body: String,
    pub author: NodeId,
    pub created: Timestamp,
    pub open: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Vote {
    For,
    Against,
    Abstain,
}

#[derive(Clone, Debug, Default)]
pub struct Council {
    proposals: HashMap<String, Proposal>,
    votes: HashMap<String, HashMap<NodeId, Vote>>,
}

impl Council {
    pub fn new() -> Self {
        Council::default()
    }

    pub fn propose(&mut self, p: Proposal) -> Result<()> {
        self.proposals.insert(p.id.clone(), p);
        Ok(())
    }

    pub fn cast(&mut self, proposal_id: &str, voter: NodeId, vote: Vote) -> Result<()> {
        self.votes
            .entry(proposal_id.to_string())
            .or_default()
            .insert(voter, vote);
        Ok(())
    }

    pub fn tally(&self, proposal_id: &str) -> (usize, usize, usize) {
        let mut f = 0;
        let mut a = 0;
        let mut ab = 0;
        if let Some(v) = self.votes.get(proposal_id) {
            for vote in v.values() {
                match vote {
                    Vote::For => f += 1,
                    Vote::Against => a += 1,
                    Vote::Abstain => ab += 1,
                }
            }
        }
        (f, a, ab)
    }

    pub fn close(&mut self, proposal_id: &str) -> Result<()> {
        if let Some(p) = self.proposals.get_mut(proposal_id) {
            p.open = false;
        }
        Ok(())
    }

    pub fn list_open(&self) -> Vec<Proposal> {
        self.proposals
            .values()
            .filter(|p| p.open)
            .cloned()
            .collect()
    }
}
