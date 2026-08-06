// SPDX-License-Identifier: MIT OR Apache-2.0
use crate::types::MeshMessage;
use anyhow::{Context, Result};
use std::collections::VecDeque;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::net::UdpSocket;
use tokio::sync::Mutex;

/// A pending (store-and-forward) frame: destination address and serialized bytes.
type OutboxEntry = (SocketAddr, Vec<u8>);

/// UDP datagram transport with a store-and-forward outbox.
///
/// When a send fails (peer unreachable / partitioned), the frame is queued and
/// retried by [`UdpTransport::flush`], so messages survive partition and are
/// delivered on reconnect.
pub struct UdpTransport {
    socket: UdpSocket,
    outbox: Arc<Mutex<VecDeque<OutboxEntry>>>,
}

impl UdpTransport {
    pub async fn bind(addr: &str) -> Result<Self> {
        let socket = UdpSocket::bind(addr)
            .await
            .context("bind transport socket")?;
        Ok(Self {
            socket,
            outbox: Arc::new(Mutex::new(VecDeque::new())),
        })
    }

    pub fn local_addr(&self) -> std::io::Result<SocketAddr> {
        self.socket.local_addr()
    }

    /// Send a message; on failure, queue it for later retry.
    pub async fn send(&self, addr: &SocketAddr, msg: &MeshMessage) -> Result<()> {
        let buf = serde_json::to_vec(msg).context("serialize mesh message")?;
        if self.socket.send_to(&buf, addr).await.is_err() {
            self.outbox.lock().await.push_back((*addr, buf));
        }
        Ok(())
    }

    /// Receive one message (blocks until one arrives on this socket).
    pub async fn recv(&self) -> Result<MeshMessage> {
        let mut buf = vec![0u8; 65535];
        loop {
            let (n, _addr) = self.socket.recv_from(&mut buf).await.context("recv")?;
            if let Ok(msg) = serde_json::from_slice::<MeshMessage>(&buf[..n]) {
                return Ok(msg);
            }
            // Ignore undecodable frames (e.g. stray traffic).
        }
    }

    /// Retry any queued (store-and-forward) frames.
    pub async fn flush(&self) -> Result<()> {
        let mut outbox = self.outbox.lock().await;
        let mut i = 0;
        while i < outbox.len() {
            let (addr, buf) = outbox[i].clone();
            if self.socket.send_to(&buf, &addr).await.is_ok() {
                outbox.remove(i);
            } else {
                i += 1;
            }
        }
        Ok(())
    }

    pub async fn pending(&self) -> usize {
        self.outbox.lock().await.len()
    }
}
