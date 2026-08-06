// SPDX-License-Identifier: MIT OR Apache-2.0
use crate::types::MeshMessage;
use anyhow::Result;
use std::collections::VecDeque;
use std::sync::Mutex;

/// Transport seam. Phase 2 implements WiFi-mesh store-and-forward and LoRa.
pub trait Transport {
    fn send(&self, msg: MeshMessage) -> Result<()>;
    fn recv(&self) -> Result<Option<MeshMessage>>;
}

/// In-process transport used for tests and the single-node demo.
pub struct MemoryTransport {
    inbox: Mutex<VecDeque<MeshMessage>>,
}

impl MemoryTransport {
    pub fn new() -> Self {
        MemoryTransport {
            inbox: Mutex::new(VecDeque::new()),
        }
    }
}

impl Default for MemoryTransport {
    fn default() -> Self {
        Self::new()
    }
}

impl Transport for MemoryTransport {
    fn send(&self, msg: MeshMessage) -> Result<()> {
        self.inbox.lock().unwrap().push_back(msg);
        Ok(())
    }
    fn recv(&self) -> Result<Option<MeshMessage>> {
        Ok(self.inbox.lock().unwrap().pop_front())
    }
}
