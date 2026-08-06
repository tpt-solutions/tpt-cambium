// SPDX-License-Identifier: MIT OR Apache-2.0
//! Coordination: MUTUAL CREDIT / LOCAL ECONOMY (Phase 6). Depends only on
//! `tpt-cambium-core`.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tpt_cambium_core::error::{Error, Result};
use tpt_cambium_core::identity::NodeId;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Transaction {
    pub from: NodeId,
    pub to: NodeId,
    /// Positive amount of mutual-credit transferred.
    pub amount: i64,
    pub memo: String,
}

#[derive(Clone, Debug, Default)]
pub struct Ledger {
    /// Balance per node (mutual credit can be negative).
    balances: HashMap<NodeId, i64>,
}

impl Ledger {
    pub fn new() -> Self {
        Ledger::default()
    }

    pub fn balance(&self, who: &NodeId) -> i64 {
        *self.balances.get(who).unwrap_or(&0)
    }

    /// Record a transfer. Mutual credit requires the payer to have sufficient
    /// balance (no fractional-reserve creation at the edge).
    pub fn transfer(&mut self, tx: &Transaction) -> Result<()> {
        if tx.amount <= 0 {
            return Err(Error::Store("amount must be positive".into()));
        }
        let payer = self.balance(&tx.from);
        if payer < tx.amount {
            return Err(Error::Store("insufficient mutual credit".into()));
        }
        *self.balances.entry(tx.from).or_default() -= tx.amount;
        *self.balances.entry(tx.to).or_default() += tx.amount;
        Ok(())
    }

    pub fn count(&self) -> usize {
        self.balances.len()
    }
}
