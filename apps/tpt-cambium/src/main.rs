// SPDX-License-Identifier: MIT OR Apache-2.0
use anyhow::Result;
use clap::{Parser, Subcommand};
use std::io::Write;
use tpt_cambium::{run_http, Host, HostConfig};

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
    /// Show host status.
    Status,
    /// Ask ORACLE a single question (RAG over the Archive).
    Ask { prompt: String },
    /// Interactive offline chat with ORACLE.
    Chat,
    /// Serve the HTTP/WebSocket API (default 0.0.0.0:8080).
    Serve {
        #[arg(long, default_value = "0.0.0.0:8080")]
        addr: String,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();

    let cli = Cli::parse();
    let config = HostConfig::default();

    match cli.command {
        Cmd::Identity => {
            let host = Host::open(&config)?;
            println!("node_id: {}", host.node_id().to_hex());
            println!("public:  {}", host.identity.public_hex());
        }
        Cmd::Status => {
            let host = Host::open(&config)?;
            println!("node_id:      {}", host.node_id().to_hex());
            println!("archive_docs: {}", host.archive.list().len());
            println!("oracle_model: {}", host.oracle.config().model);
            println!("oracle_healthy: {}", host.oracle_healthy().await);
        }
        Cmd::Ask { prompt } => {
            let host = Host::open(&config)?;
            let reply = host.ask(&prompt).await?;
            println!("{reply}");
        }
        Cmd::Chat => {
            let host = Host::open(&config)?;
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
                match host.ask(line).await {
                    Ok(r) => println!("{r}"),
                    Err(e) => eprintln!("error: {e}"),
                }
            }
        }
        Cmd::Serve { addr } => {
            let host = Host::open(&config)?;
            println!(
                "cambium online as node {} on {addr}",
                host.node_id().to_hex()
            );
            run_http(host, &addr).await?;
        }
    }
    Ok(())
}
