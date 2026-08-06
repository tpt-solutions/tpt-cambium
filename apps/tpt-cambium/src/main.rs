// SPDX-License-Identifier: MIT OR Apache-2.0
use anyhow::Result;
use clap::{Parser, Subcommand};
use std::io::Write;
use tpt_cambium::{run_http, HostConfig, MeshConfig, Node};

#[derive(Parser)]
#[command(name = "cambium", version, about = "TPT Cambium brain daemon")]
struct Cli {
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Show this node's identity.
    Identity,
    /// Show host + organ + coordination status.
    Status,
    /// Ask ORACLE a single question (RAG over the Archive).
    Ask { prompt: String },
    /// Interactive offline chat with ORACLE.
    Chat,
    /// Serve the HTTP/WebSocket API (optionally start the mesh).
    Serve {
        #[arg(long, default_value = "0.0.0.0:8080")]
        addr: String,
        /// Enable the offline mesh (UDP discovery + gossip).
        #[arg(long)]
        mesh: bool,
    },
}

fn config(mesh: bool) -> HostConfig {
    let mut config = HostConfig::default();
    if mesh {
        config.mesh = Some(MeshConfig {
            discovery_bind: "0.0.0.0:4747".into(),
            discovery_broadcast: "255.255.255.255:4747".into(),
            transport_bind: "0.0.0.0:4748".into(),
            gossip_broadcast: "255.255.255.255:4748".into(),
        });
    }
    config
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();

    let cli = Cli::parse();

    match cli.command {
        Cmd::Identity => {
            let node = Node::open(&config(false)).await?;
            println!("node_id: {}", node.node_id().to_hex());
            println!("public:  {}", node.host.identity.public_hex());
        }
        Cmd::Status => {
            let node = Node::open(&config(false)).await?;
            let snap = node.snapshot().await;
            println!("node_id: {}", snap.node_id);
            println!("mesh_enabled: {}", snap.mesh_enabled);
            println!("archive_docs: {}", node.host.archive.list().len());
            println!("oracle_model: {}", node.host.oracle.config().model);
            println!("oracle_healthy: {}", node.oracle_healthy().await);
            println!("proposals: {}", snap.coordination.proposals);
            println!("tasks: {}", snap.coordination.tasks);
            println!("ledger_accounts: {}", snap.coordination.ledger_accounts);
        }
        Cmd::Ask { prompt } => {
            let node = Node::open(&config(false)).await?;
            let reply = node.ask(&prompt).await?;
            println!("{reply}");
        }
        Cmd::Chat => {
            let node = Node::open(&config(false)).await?;
            println!("ORACLE offline chat — type 'exit' to quit");
            let stdin = std::io::stdin();
            loop {
                print!("> ");
                std::io::stdout().flush()?;
                let mut line = String::new();
                if stdin.read_line(&mut line)? == 0 {
                    break;
                }
                let line = line.trim();
                if line == "exit" || line == "quit" {
                    break;
                }
                if line.is_empty() {
                    continue;
                }
                match node.ask(line).await {
                    Ok(r) => println!("{r}"),
                    Err(e) => eprintln!("error: {e}"),
                }
            }
        }
        Cmd::Serve { addr, mesh } => {
            let node = Node::open(&config(mesh)).await?;
            println!(
                "cambium online as node {} on {addr}",
                node.node_id().to_hex()
            );
            run_http(node, &addr).await?;
        }
    }
    Ok(())
}
