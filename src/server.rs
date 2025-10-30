use anyhow::Result;
use iroh::{Endpoint, PublicKey};
use iroh_mem_leak_test::node_name::{request_node_name, NODE_NAME_ALPN};
use tracing::info;
use tracing_subscriber::prelude::*;
use std::time::Duration;
use std::str::FromStr;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::fmt::layer()
                .with_target(false)
                .with_thread_ids(false)
                .with_line_number(false)
                .with_file(false)
                .compact()
                .with_writer(std::io::stderr),
        )
        .with(
            tracing_subscriber::filter::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info".into()),
        )
        .init();

    // Create endpoint for networking
    let mdns = iroh::discovery::mdns::MdnsDiscovery::builder();
    let endpoint = Endpoint::builder()
        .discovery(mdns)
        .bind()
        .await?;
    info!("Endpoint bound to: {:?}", endpoint.bound_sockets());

    // Get node id
    let node_id = endpoint.id();
    info!(%node_id, "Client started");

    // Get nodes to connect to
    let node_names = std::env::var("NODE_NAMES").unwrap_or_else(|_| "unknown".to_string());
    let node_names: Vec<PublicKey> = node_names
        .split(',')
        .filter_map(|s| {
            let trimmed = s.trim();
            match PublicKey::from_str(trimmed) {
                Ok(pk) => Some(pk),
                Err(e) => {
                    eprintln!("⚠️ Skipping invalid key '{}': {}", trimmed, e);
                    None
                }
            }
        })
        .collect();
    info!(node_names = ?node_names, "Node names to connect to");

    // Connect to nodes
    loop {
        for entry in node_names.iter() {
            let conn = endpoint.connect(entry.clone(), NODE_NAME_ALPN).await?;
            let res = request_node_name(&conn).await;
            
            info!("Result for node: {}: {:?}", entry, res);
        }
        
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
}
