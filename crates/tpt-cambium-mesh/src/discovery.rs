// SPDX-License-Identifier: MIT OR Apache-2.0
use crate::types::Peer;
use anyhow::Result;

/// Peer discovery seam. Phase 2 implements mDNS / local broadcast discovery.
pub trait Discovery {
    fn start(&mut self) -> Result<()>;
    fn peers(&self) -> Vec<Peer>;
}

/// Phase 0 stub: advertises no peers until real discovery lands.
pub struct LocalDiscovery;

impl Discovery for LocalDiscovery {
    fn start(&mut self) -> Result<()> {
        Ok(())
    }
    fn peers(&self) -> Vec<Peer> {
        Vec::new()
    }
}
