use anyhow::Result;
use iroh::protocol::Router;
use iroh::Endpoint;
use iroh_mem_leak_test::node_name::{NodeNameProto, NODE_NAME_ALPN};
use tracing::{info};
use tracing_subscriber::prelude::*;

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
                .unwrap_or_else(|_| "libdiscovery=info,uxvd=info,libuxv=info".into()),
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

    // Get node name
    let node_name = std::env::var("NODE_NAME").unwrap_or_else(|_| "unknown".to_string());
    info!(node_name = node_name, "Node name");
    let node_name_proto = NodeNameProto::new(node_name);

    // Setup router
    let router = Router::builder(endpoint.clone())
        .accept(NODE_NAME_ALPN, node_name_proto)
        .spawn();

    // Wait for termination
    let _ = tokio::signal::ctrl_c().await;

    // Clean up resources
    router.shutdown().await?;

    Ok(())
}
