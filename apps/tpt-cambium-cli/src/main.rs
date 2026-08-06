// SPDX-License-Identifier: MIT OR Apache-2.0
//! `cambium-cli` — lean operator interface.
//!
//! Reads the same on-disk identity and Archive the daemon uses, but depends
//! only on `core` + `archive` so it builds without the intelligence/gateway
//! stack.

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use serde::Deserialize;
use std::path::PathBuf;
use tpt_cambium_archive::Archive;
use tpt_cambium_core::identity::KeyPair;

#[derive(Parser)]
#[command(name = "cambium-cli", version, about = "CLI for TPT Cambium")]
struct Cli {
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Show host + archive status.
    Status,
    /// Show this node's identity.
    Identity,
    /// Query the Archive by keyword.
    Archive {
        query: String,
        #[arg(long, default_value_t = 5)]
        limit: usize,
    },
}

#[derive(Deserialize)]
struct StoredIdentity {
    seed: [u8; 32],
}

fn data_dir() -> PathBuf {
    std::env::var("CAMBIUM_DATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(".cambium"))
}

fn load_identity() -> Result<KeyPair> {
    let path = data_dir().join("identity.json");
    let bytes = std::fs::read(&path)
        .with_context(|| format!("identity not found at {path:?}; run `cambium identity` first"))?;
    let stored: StoredIdentity = serde_json::from_slice(&bytes).context("parse identity")?;
    Ok(KeyPair::from_seed(stored.seed))
}

fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "warn".into()),
        )
        .init();

    let cli = Cli::parse();
    match cli.command {
        Cmd::Status => {
            let archive = Archive::open(data_dir().join("archive"))?;
            let id = load_identity()?;
            println!("node_id:      {}", id.node_id().to_hex());
            println!("archive_docs: {}", archive.list().len());
        }
        Cmd::Identity => {
            let id = load_identity()?;
            println!("node_id: {}", id.node_id().to_hex());
            println!("public:  {}", id.public_hex());
        }
        Cmd::Archive { query, limit } => {
            let archive = Archive::open(data_dir().join("archive"))?;
            let results = archive.search(&query);
            println!("Archive results for {query:?} ({}):", results.len());
            for doc in results.into_iter().take(limit) {
                println!("- [{}] {}", doc.id, doc.title);
            }
        }
    }
    Ok(())
}
