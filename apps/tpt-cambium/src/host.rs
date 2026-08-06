// SPDX-License-Identifier: MIT OR Apache-2.0
//! In-process host: identity, Archive, ORACLE (RAG), and EYES.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tpt_cambium_archive::{Archive, Document};
use tpt_cambium_core::identity::{KeyPair, NodeId};
use tpt_cambium_intel::eyes::{Eyes, StubVision};
use tpt_cambium_intel::oracle::{Message, Oracle, OracleConfig};
use tpt_cambium_intel::rag::{LocalEmbedder, RagStore};

#[derive(Clone, Debug)]
pub struct MeshConfig {
    pub discovery_bind: String,
    pub discovery_broadcast: String,
    pub transport_bind: String,
    pub gossip_broadcast: String,
}

const IDENTITY_FILE: &str = "identity.json";

#[derive(Clone, Debug)]
pub struct HostConfig {
    /// Directory for node identity + Archive content. Created if missing.
    pub data_dir: PathBuf,
    /// ORACLE inference server configuration.
    pub oracle: OracleConfig,
    pub mesh: Option<MeshConfig>,
}

impl Default for HostConfig {
    fn default() -> Self {
        let data_dir = std::env::var("CAMBIUM_DATA")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from(".cambium"));
        HostConfig {
            data_dir,
            oracle: OracleConfig::default(),
            mesh: None,
        }
    }
}

#[derive(Serialize, Deserialize)]
struct StoredIdentity {
    seed: [u8; 32],
}

/// The composed seed node.
pub struct Host {
    pub identity: KeyPair,
    pub archive: Archive,
    pub oracle: Oracle,
    pub rag: RagStore<LocalEmbedder>,
    pub eyes: Eyes<StubVision>,
    pub data_dir: PathBuf,
}

impl Host {
    /// Open (or initialize) a host from config.
    pub fn open(config: &HostConfig) -> Result<Self> {
        std::fs::create_dir_all(&config.data_dir)
            .with_context(|| format!("create data dir {:?}", config.data_dir))?;

        let identity = load_or_create_identity(&config.data_dir)?;
        let archive = Archive::open(config.data_dir.join("archive")).context("open Archive")?;
        let oracle = Oracle::new(config.oracle.clone());
        let docs: Vec<Document> = archive.list();
        let mut rag = RagStore::new(LocalEmbedder::new(256));
        rag.index(&docs);
        let eyes = Eyes::stub();

        Ok(Host {
            identity,
            archive,
            oracle,
            rag,
            eyes,
            data_dir: config.data_dir.clone(),
        })
    }

    pub fn node_id(&self) -> NodeId {
        self.identity.node_id()
    }

    /// RAG-augmented single-turn question to ORACLE.
    pub async fn ask(&self, question: &str) -> Result<String> {
        let docs = self.archive.list();
        let context = self.rag.context_text(&docs, question, 3);
        let prompt = tpt_cambium_intel::rag::build_rag_prompt(&context, question);
        let reply = self
            .oracle
            .chat(&[
                Message::system(
                    "You are ORACLE, the local assistant for a self-sufficient TPT Cambium node. \
Answer concisely and only from the provided Archive context when available.",
                ),
                Message::user(prompt),
            ])
            .await?;
        Ok(reply)
    }

    /// Search the Archive directly.
    pub fn archive_query(&self, query: &str) -> Vec<Document> {
        self.archive.search(query)
    }

    pub async fn oracle_healthy(&self) -> bool {
        self.oracle.health().await.unwrap_or(false)
    }
}

fn load_or_create_identity(dir: &std::path::Path) -> Result<KeyPair> {
    let path = dir.join(IDENTITY_FILE);
    if path.exists() {
        let bytes = std::fs::read(&path).context("read identity")?;
        let stored: StoredIdentity = serde_json::from_slice(&bytes).context("parse identity")?;
        return Ok(KeyPair::from_seed(stored.seed));
    }
    let kp = KeyPair::generate();
    let stored = StoredIdentity { seed: kp.seed() };
    let bytes = serde_json::to_vec(&stored).context("serialize identity")?;
    std::fs::write(&path, bytes).context("write identity")?;
    Ok(kp)
}
