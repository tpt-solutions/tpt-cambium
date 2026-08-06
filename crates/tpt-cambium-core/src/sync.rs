// SPDX-License-Identifier: MIT OR Apache-2.0
//! SYNC — minimal CRDT layer (Phase 2).
//!
//! Replaces the Phase 1 pre-CRDT key/value overlay with a last-writer-wins
//! register map. Each entry carries the writer's [`NodeId`] and a Lamport clock,
//! so merges are commutative, associative, and idempotent — safe to gossip over
//! the mesh and to reconcile after a partition.

use crate::identity::NodeId;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Lamport(pub u64);

/// A single replicated register.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Entry {
    pub value: Vec<u8>,
    pub writer: NodeId,
    pub lamport: Lamport,
    pub updated: i64,
}

/// A last-writer-wins key/value CRDT.
///
/// Ordering: `(lamport, writer)` lexicographically; a tie is broken by node id
/// so two writers never disagree on the winner.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CrdtMap {
    entries: BTreeMap<String, Entry>,
    lamport: Lamport,
}

impl CrdtMap {
    pub fn new() -> Self {
        CrdtMap::default()
    }

    /// Advance the local clock past any observed timestamp.
    fn observe(&mut self, other: Lamport) {
        if other.0 >= self.lamport.0 {
            self.lamport = Lamport(other.0 + 1);
        }
    }

    /// Set a key locally. Bumps the Lamport clock.
    pub fn set(&mut self, key: &str, value: Vec<u8>, writer: NodeId) {
        self.lamport = Lamport(self.lamport.0 + 1);
        let entry = Entry {
            value,
            writer,
            lamport: self.lamport,
            updated: crate::types::Timestamp::now().as_secs(),
        };
        self.entries.insert(key.to_string(), entry);
    }

    /// Merge a remote map. Remote entries win only when strictly newer.
    pub fn merge(&mut self, remote: &CrdtMap) {
        self.observe(remote.lamport);
        for (k, remote_entry) in &remote.entries {
            match self.entries.get(k) {
                None => {
                    self.entries.insert(k.clone(), remote_entry.clone());
                }
                Some(local) => {
                    if is_newer(remote_entry, local) {
                        self.entries.insert(k.clone(), remote_entry.clone());
                    }
                }
            }
        }
    }

    pub fn get(&self, key: &str) -> Option<&Entry> {
        self.entries.get(key)
    }

    pub fn get_string(&self, key: &str) -> Option<String> {
        self.entries
            .get(key)
            .map(|e| String::from_utf8_lossy(&e.value).into_owned())
    }

    pub fn keys(&self) -> Vec<String> {
        self.entries.keys().cloned().collect()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Entries changed after `since` (exclusive), for gossip deltas.
    pub fn changes_since(&self, since: Lamport) -> Vec<Entry> {
        self.entries
            .values()
            .filter(|e| e.lamport.0 > since.0)
            .cloned()
            .collect()
    }

    pub fn lamport(&self) -> Lamport {
        self.lamport
    }
}

fn is_newer(a: &Entry, b: &Entry) -> bool {
    (a.lamport, a.writer) > (b.lamport, b.writer)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identity::KeyPair;

    #[test]
    fn lww_merge_is_commutative() {
        let a = KeyPair::generate().node_id();
        let b = KeyPair::generate().node_id();
        let mut m1 = CrdtMap::new();
        let mut m2 = CrdtMap::new();

        m1.set("sun", b"up".to_vec(), a);
        // Bump m2's clock first so its "sun" write is strictly newer (higher
        // lamport) than m1's, making the winner deterministic rather than a
        // NodeId tiebreak.
        m2.set("__pad", b"x".to_vec(), b);
        m2.set("sun", b"down".to_vec(), b); // higher lamport -> wins
        m2.set("water", b"low".to_vec(), b);

        let mut x = m1.clone();
        x.merge(&m2);
        let mut y = m2.clone();
        y.merge(&m1);
        assert_eq!(x.get_string("sun"), y.get_string("sun"));
        assert_eq!(x.get_string("sun").unwrap(), "down");
        assert_eq!(x.get_string("water").unwrap(), "low");
    }

    #[test]
    fn changes_since_filters() {
        let n = KeyPair::generate().node_id();
        let mut m = CrdtMap::new();
        m.set("a", b"1".to_vec(), n);
        let after_first = m.lamport();
        m.set("b", b"2".to_vec(), n);
        assert_eq!(m.changes_since(after_first).len(), 1);
    }
}
