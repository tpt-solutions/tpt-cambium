// SPDX-License-Identifier: MIT OR Apache-2.0
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;
use tokio::net::UdpSocket;
use tokio::sync::Mutex;
use tpt_cambium_core::identity::NodeId;

pub const DEFAULT_BEACON_PORT: u16 = 4747;
pub const BEACON_PERIOD: Duration = Duration::from_secs(3);

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Beacon {
    pub node_id: NodeId,
    pub addr: String,
}

/// UDP broadcast beacon discovery.
pub struct UdpDiscovery {
    socket: UdpSocket,
    broadcast_addr: SocketAddr,
    peers: Arc<Mutex<HashMap<NodeId, crate::types::Peer>>>,
}

impl UdpDiscovery {
    pub async fn new(bind: &str, broadcast: &str) -> Result<Arc<Self>> {
        let socket = UdpSocket::bind(bind)
            .await
            .context("bind discovery socket")?;
        socket.set_broadcast(true).ok();
        let broadcast_addr: SocketAddr = broadcast.parse().context("parse broadcast address")?;
        Ok(Arc::new(Self {
            socket,
            broadcast_addr,
            peers: Arc::new(Mutex::new(HashMap::new())),
        }))
    }

    pub async fn peers(&self) -> Vec<crate::types::Peer> {
        self.peers.lock().await.values().cloned().collect()
    }

    /// Spawn the beacon sender + listener. Runs until cancelled.
    pub async fn run(self: Arc<Self>, self_node: NodeId) -> Result<()> {
        let sender = {
            let me = self.clone();
            tokio::spawn(async move {
                let local = me
                    .socket
                    .local_addr()
                    .map(|a| a.to_string())
                    .unwrap_or_default();
                let beacon = Beacon {
                    node_id: self_node,
                    addr: local,
                };
                let buf = serde_json::to_vec(&beacon).unwrap_or_default();
                loop {
                    let _ = me.socket.send_to(&buf, me.broadcast_addr).await;
                    tokio::time::sleep(BEACON_PERIOD).await;
                }
            })
        };

        let receiver = {
            let me = self.clone();
            tokio::spawn(async move {
                let mut buf = vec![0u8; 65535];
                loop {
                    match me.socket.recv_from(&mut buf).await {
                        Ok((n, _addr)) => {
                            if let Ok(b) = serde_json::from_slice::<Beacon>(&buf[..n]) {
                                if b.node_id != self_node {
                                    me.peers.lock().await.insert(
                                        b.node_id,
                                        crate::types::Peer {
                                            id: b.node_id,
                                            addr: b.addr,
                                            last_seen_secs: chrono::Utc::now().timestamp(),
                                        },
                                    );
                                }
                            }
                        }
                        Err(_) => tokio::time::sleep(Duration::from_millis(200)).await,
                    }
                }
            })
        };

        let _ = sender.await;
        let _ = receiver.await;
        Ok(())
    }
}
