// SPDX-License-Identifier: MIT OR Apache-2.0
//! `MeshNode` — composes discovery + transport + CRDT state into a running
//! mesh participant. The daemon drives this; edge firmware talks to it over the
//! same transport.

use crate::discovery::UdpDiscovery;
use crate::gossip::{self, Gossip};
use crate::transport::UdpTransport;
use crate::types::Peer;
use anyhow::Context;
use anyhow::Result;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Mutex;
use tpt_cambium_core::identity::{KeyPair, NodeId};
use tpt_cambium_core::sync::CrdtMap;

pub struct MeshNode {
    identity: KeyPair,
    discovery: Arc<UdpDiscovery>,
    transport: Arc<UdpTransport>,
    gossip: Gossip,
    state: Arc<Mutex<CrdtMap>>,
}

impl MeshNode {
    #[allow(clippy::too_many_arguments)]
    pub async fn new(
        identity: KeyPair,
        discovery_bind: &str,
        discovery_broadcast: &str,
        transport_bind: &str,
        gossip_broadcast: &str,
    ) -> Result<Arc<Self>> {
        let discovery = UdpDiscovery::new(discovery_bind, discovery_broadcast).await?;
        let transport = Arc::new(UdpTransport::bind(transport_bind).await?);
        let gossip_broadcast: SocketAddr =
            gossip_broadcast.parse().context("parse gossip broadcast")?;
        let node_id = identity.node_id();
        let gossip = Gossip::new(transport.clone(), gossip_broadcast, node_id);
        Ok(Arc::new(Self {
            identity,
            discovery,
            transport,
            gossip,
            state: Arc::new(Mutex::new(CrdtMap::new())),
        }))
    }

    /// Spawn discovery + the transport listener (which merges incoming CRDT
    /// state and retries the store-and-forward outbox).
    pub fn run(self: Arc<Self>) {
        let disc = self.discovery.clone();
        let disc_node = self.identity.node_id();
        tokio::spawn(async move {
            let _ = disc.run(disc_node).await;
        });

        let me = self.clone();
        tokio::spawn(async move {
            loop {
                match me.transport.recv().await {
                    Ok(msg) => {
                        if let Ok(remote) = gossip::decode(&msg.payload) {
                            me.state.lock().await.merge(&remote);
                        }
                    }
                    Err(_) => tokio::time::sleep(Duration::from_millis(200)).await,
                }
                let _ = me.transport.flush().await;
            }
        });
    }

    /// Set a replicated key locally and gossip it.
    pub async fn publish(&self, key: &str, value: Vec<u8>) -> Result<()> {
        let mut state = self.state.lock().await;
        state.set(key, value, self.identity.node_id());
        self.gossip.publish(&state).await
    }

    pub async fn get(&self, key: &str) -> Option<String> {
        self.state.lock().await.get_string(key)
    }

    pub async fn keys(&self) -> Vec<String> {
        self.state.lock().await.keys()
    }

    pub async fn peers(&self) -> Vec<Peer> {
        self.discovery.peers().await
    }

    pub fn node_id(&self) -> NodeId {
        self.identity.node_id()
    }
}
