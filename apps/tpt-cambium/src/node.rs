// SPDX-License-Identifier: MIT OR Apache-2.0
//! Node — the composed brain.
//!
//! Hosts `core`/`archive`/`intel` (via [`Host`]) plus every organ, the
//! coordination layer, the federation layer, and (optionally) the mesh. This is
//! the Phase 2+ integration that turns independent crates into one
//! self-sufficient node. The daemon and gateway both drive a `Node`.

use anyhow::{anyhow, Result};
use serde::Serialize;
use std::sync::Arc;

use tpt_cambium_beacon::{Beacon, Broadcast, JsonBroadcast, MutualAidRequest};
use tpt_cambium_core::identity::{KeyPair, NodeId};
use tpt_cambium_core::trust::TrustStore;
use tpt_cambium_core::types::Timestamp;
use tpt_cambium_fed::{ExchangeEnvelope, ExchangeKind, Federation};
use tpt_cambium_mesh::MeshNode;

use tpt_cambium_clinic::{AttachVision as _, Clinic, ClinicReading, ClinicState, Ingest as _};
use tpt_cambium_forge::{Forge, Ingest as _, PrinterReading, PrinterState};
use tpt_cambium_garden::{Control as _, Garden, GardenReading, GardenState, Ingest as _};
use tpt_cambium_grid::{Control as _, EnergyState, Grid, Ingest as _, SensorReading};
use tpt_cambium_patch::{AttachInspection as _, Patch, RepairState};
use tpt_cambium_well::{Control as _, Ingest as _, WaterReading, WaterState, Well};

use tpt_cambium_council::{Council, Proposal, Vote};
use tpt_cambium_hive::{Hive, Task, TaskStatus};
use tpt_cambium_ledger::{Ledger, Transaction};

use crate::host::{Host, HostConfig};

/// Parse a `NodeId` from its hex form.
pub fn parse_node_id(hex: &str) -> Result<NodeId> {
    let bytes = hex::decode(hex).map_err(|e| anyhow!("invalid node id: {e}"))?;
    if bytes.len() != 32 {
        return Err(anyhow!("node id must be 32 bytes"));
    }
    let mut arr = [0u8; 32];
    arr.copy_from_slice(&bytes);
    Ok(NodeId::from_bytes(arr))
}

#[derive(Serialize)]
pub struct OrganSnapshot {
    pub grid: EnergyState,
    pub well: WaterState,
    pub garden: GardenState,
    pub forge: PrinterState,
    pub clinic: ClinicState,
    pub patch: RepairState,
}

#[derive(Serialize)]
pub struct CoordinationSnapshot {
    pub proposals: usize,
    pub open_proposals: usize,
    pub tasks: usize,
    pub ledger_accounts: usize,
}

#[derive(Serialize)]
pub struct NodeSnapshot {
    pub node_id: String,
    pub mesh_enabled: bool,
    pub organs: OrganSnapshot,
    pub coordination: CoordinationSnapshot,
    pub peers: Vec<String>,
}

/// The composed, in-process brain node.
pub struct Node {
    pub host: Host,
    pub mesh: Option<Arc<MeshNode>>,
    pub trust: TrustStore,
    pub grid: Grid,
    pub well: Well,
    pub garden: Garden,
    pub forge: Forge,
    pub clinic: Clinic,
    pub patch: Patch,
    pub council: Council,
    pub hive: Hive,
    pub ledger: Ledger,
    pub federation: Federation,
}

impl Node {
    /// Build a node. If `config.mesh` is set, the mesh is started (spawns
    /// discovery + listener tasks on the current tokio runtime).
    pub async fn open(config: &HostConfig) -> Result<Node> {
        let host = Host::open(config)?;
        let self_node = host.node_id();
        let mesh = if let Some(m) = &config.mesh {
            let identity: KeyPair = host.identity.clone();
            let node = MeshNode::new(
                identity,
                &m.discovery_bind,
                &m.discovery_broadcast,
                &m.transport_bind,
                &m.gossip_broadcast,
            )
            .await?;
            node.clone().run();
            Some(node)
        } else {
            None
        };

        Ok(Node {
            host,
            mesh,
            trust: TrustStore::new(),
            grid: Grid::new(),
            well: Well::new(),
            garden: Garden::new(),
            forge: Forge::new(),
            clinic: Clinic::new(),
            patch: Patch::new(),
            council: Council::new(),
            hive: Hive::new(),
            ledger: Ledger::new(),
            federation: Federation::new(self_node),
        })
    }

    pub fn node_id(&self) -> NodeId {
        self.host.node_id()
    }

    // --- Intelligence -------------------------------------------------------

    pub async fn ask(&self, q: &str) -> Result<String> {
        self.host.ask(q).await
    }

    pub fn archive_query(&self, q: &str) -> Vec<tpt_cambium_archive::Document> {
        self.host.archive_query(q)
    }

    pub async fn oracle_healthy(&self) -> bool {
        self.host.oracle_healthy().await
    }

    // --- Organs: sensor ingestion (Phase 3 pattern) -------------------------

    /// Ingest a sensor reading into an organ by name. `payload` is JSON.
    pub fn ingest_organ(&mut self, name: &str, payload: &[u8]) -> Result<()> {
        match name {
            "grid" => {
                let r: SensorReading = serde_json::from_slice(payload)?;
                self.grid.ingest(&r)?;
            }
            "well" => {
                let r: WaterReading = serde_json::from_slice(payload)?;
                self.well.ingest(&r)?;
            }
            "garden" => {
                let r: GardenReading = serde_json::from_slice(payload)?;
                self.garden.ingest(&r)?;
            }
            "forge" => {
                let r: PrinterReading = serde_json::from_slice(payload)?;
                self.forge.ingest(&r)?;
            }
            "clinic" => {
                let r: ClinicReading = serde_json::from_slice(payload)?;
                self.clinic.ingest(&r)?;
            }
            other => return Err(anyhow!("unknown organ: {other}")),
        }
        Ok(())
    }

    /// Wire EYES vision into the clinic organ (Phase 4 — daemon-layer wiring).
    pub fn attach_clinic_vision(&mut self, image: &[u8]) -> Result<()> {
        let report = self.host.eyes.analyze(image)?;
        self.clinic.attach_vision_note(&report.summary)?;
        Ok(())
    }

    /// Wire EYES vision into the repair organ (Phase 4).
    pub fn attach_patch_inspection(&mut self, item: &str, image: &[u8]) -> Result<()> {
        let report = self.host.eyes.analyze(image)?;
        self.patch
            .record_inspection(tpt_cambium_patch::InspectionResult {
                item: item.to_string(),
                condition: report.summary,
                recommended_fix: None,
                updated: Timestamp::now(),
            })?;
        Ok(())
    }

    // --- Control ------------------------------------------------------------

    pub fn set_load_shed(&mut self, frac: f32) -> Result<()> {
        self.grid.set_load_shed(frac)?;
        Ok(())
    }
    pub fn set_pump(&mut self, on: bool) -> Result<()> {
        self.well.set_pump(on)?;
        Ok(())
    }
    pub fn set_irrigation(&mut self, on: bool) -> Result<()> {
        self.garden.set_irrigation(on)?;
        Ok(())
    }

    // --- Coordination -------------------------------------------------------

    pub fn propose(&mut self, id: &str, title: &str, body: &str) -> Result<()> {
        let p = Proposal {
            id: id.to_string(),
            title: title.to_string(),
            body: body.to_string(),
            author: self.node_id(),
            created: Timestamp::now(),
            open: true,
        };
        self.council.propose(p)?;
        Ok(())
    }

    pub fn vote(&mut self, proposal_id: &str, v: Vote) -> Result<()> {
        self.council.cast(proposal_id, self.node_id(), v)?;
        Ok(())
    }

    pub fn tally(&self, proposal_id: &str) -> (usize, usize, usize) {
        self.council.tally(proposal_id)
    }

    pub fn add_task(&mut self, id: &str, title: &str) -> Result<()> {
        self.hive.add(Task {
            id: id.to_string(),
            title: title.to_string(),
            assignee: None,
            status: TaskStatus::Backlog,
        })?;
        Ok(())
    }

    pub fn assign_task(&mut self, id: &str, who: &NodeId) -> Result<()> {
        self.hive.assign(id, *who)?;
        Ok(())
    }

    pub fn transfer(&mut self, from: &NodeId, to: &NodeId, amount: i64, memo: &str) -> Result<()> {
        self.ledger.transfer(&Transaction {
            from: *from,
            to: *to,
            amount,
            memo: memo.to_string(),
        })?;
        Ok(())
    }

    pub fn balance(&self, who: &NodeId) -> i64 {
        self.ledger.balance(who)
    }

    // --- Federation ---------------------------------------------------------

    pub fn make_aid_request(&self, id: &str, need: &str, offer: Option<&str>) -> MutualAidRequest {
        MutualAidRequest {
            id: id.to_string(),
            from: self.node_id(),
            need: need.to_string(),
            offer: offer.map(|s| s.to_string()),
            created: Timestamp::now(),
        }
    }

    pub fn beacon(&self, message: &str) -> Beacon {
        Beacon {
            from: self.node_id(),
            message: message.to_string(),
            created: Timestamp::now(),
        }
    }

    pub fn pack_exchange(
        &self,
        kind: tpt_cambium_fed::ExchangeKind,
        payload: Vec<u8>,
    ) -> ExchangeEnvelope {
        ExchangeEnvelope {
            from: self.node_id(),
            to: None,
            kind,
            payload,
        }
    }

    // --- Federation (Phase 7) -------------------------------------------------

    /// Trust a remote community/node for cross-node exchange.
    pub fn trust_allow(&mut self, id: &NodeId) {
        self.federation.trust_policy().allow(*id);
    }

    /// Pack an exchange envelope (refusing to send to untrusted peers in strict
    /// mode) and return the wire bytes.
    pub fn federation_send(
        &self,
        kind: ExchangeKind,
        payload: Vec<u8>,
        to: Option<NodeId>,
    ) -> Option<Vec<u8>> {
        let env = self.federation.envelope(to, kind, payload);
        self.federation.send(&env)
    }

    /// Receive and authorize a packed envelope from a remote community.
    pub fn federation_receive(&self, bytes: &[u8]) -> Option<ExchangeEnvelope> {
        self.federation.receive(bytes)
    }

    /// Frame a beacon for long-range relay.
    pub fn beacon_emit(&self, beacon: &Beacon) -> Vec<u8> {
        JsonBroadcast.emit(beacon)
    }

    /// Decode a relayed beacon.
    pub fn beacon_decode(&self, bytes: &[u8]) -> Option<Beacon> {
        JsonBroadcast.decode(bytes)
    }

    // --- Snapshot -----------------------------------------------------------

    pub async fn snapshot(&self) -> NodeSnapshot {
        let peers = match &self.mesh {
            Some(m) => m.peers().await.into_iter().map(|p| p.id.to_hex()).collect(),
            None => Vec::new(),
        };
        let open = self.council.list_open();
        NodeSnapshot {
            node_id: self.node_id().to_hex(),
            mesh_enabled: self.mesh.is_some(),
            organs: OrganSnapshot {
                grid: self.grid.state.clone(),
                well: self.well.state.clone(),
                garden: self.garden.state.clone(),
                forge: self.forge.state.clone(),
                clinic: self.clinic.state.clone(),
                patch: self.patch.state.clone(),
            },
            coordination: CoordinationSnapshot {
                proposals: open.len(),
                open_proposals: open.len(),
                tasks: self.hive.count(),
                ledger_accounts: self.ledger.count(),
            },
            peers,
        }
    }
}
