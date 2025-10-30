//! Node Name Protocol
//!
//! This module provides a simple protocol for exchanging node names during mDNS discovery.
//! When a new node is discovered via mDNS, we connect to it using this protocol to retrieve
//! its human-readable name.

use anyhow::Result;
use bytes::Bytes;
use futures_util::sink::SinkExt;
use futures_util::future::Future;
use futures_util::stream::StreamExt;
use iroh::endpoint::{Connection, VarInt};
use iroh::protocol::AcceptError;
use iroh::protocol::ProtocolHandler;
use serde::{Deserialize, Serialize};
use tokio_util::codec::{FramedRead, FramedWrite, LengthDelimitedCodec};
use tracing::{debug, error};

/// ALPN identifier for the node name protocol
pub const NODE_NAME_ALPN: &[u8] = b"saronic/discovery/node-name/1";

/// Request for a node's name
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeNameRequest {}

/// Response containing the node's name
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeNameResponse {
    pub node_name: String,
}

/// Protocol handler for responding to node name requests
#[derive(Debug, Clone)]
pub struct NodeNameProto {
    /// The node name to respond with
    node_name: String,
}

impl NodeNameProto {
    /// Create a new NodeNameProto
    pub fn new(node_name: String) -> Self {
        Self { node_name }
    }
}

impl ProtocolHandler for NodeNameProto {
    fn accept(&self, connection: Connection) -> impl Future<Output = Result<(), AcceptError>> + Send {
        let node_name = self.node_name.clone();
        Box::pin(async move {
            let node_id = connection.remote_id()?;
            debug!("Node name request connection from {}", node_id);

            let (send_stream, recv_stream) = connection.accept_bi().await?;
            let mut framed_recv = FramedRead::new(recv_stream, LengthDelimitedCodec::new());
            let mut framed_send = FramedWrite::new(send_stream, LengthDelimitedCodec::new());

            // Handle node name requests
            loop {
                if connection.close_reason().is_some() {
                    debug!(
                        "Connection to {:?} is closed, exiting protocol handler",
                        connection.remote_id()
                    );
                    return Ok(());
                }

                if let Some(result) = framed_recv.next().await {
                    match result {
                        Ok(frame) => match postcard::from_bytes::<NodeNameRequest>(&frame) {
                            Ok(_request) => {
                                debug!(
                                    "Received node name request from {}, responding with: {}",
                                    node_id, node_name
                                );
                                let response = NodeNameResponse {
                                    node_name: node_name.clone(),
                                };
                                let data: Bytes = postcard::to_stdvec(&response).unwrap().into();
                                if let Err(e) = framed_send.send(data).await {
                                    error!("Failed to send node name response: {}", e);
                                }
                                framed_send.flush().await?;
                                debug!("Sent node name response: {}", node_name);
                            }
                            Err(e) => {
                                error!("Failed to deserialize node name request: {}", e);
                            }
                        },
                        Err(e) => {
                            debug!("Node name frame read error: {}", e);
                        }
                    }
                }
            }
        })
    }
}

/// Client function to request a node's name
pub async fn request_node_name(connection: &Connection) -> Result<String> {
    let (send_stream, recv_stream) = connection.open_bi().await?;
    let mut framed_send = FramedWrite::new(send_stream, LengthDelimitedCodec::new());
    let mut framed_recv = FramedRead::new(recv_stream, LengthDelimitedCodec::new());

    // Send the request
    let request = NodeNameRequest {};
    let data: Bytes = postcard::to_stdvec(&request)?.into();
    framed_send.send(data).await?;
    framed_send.flush().await?;

    // Read the response
    if let Some(result) = framed_recv.next().await {
        let frame = result?;
        let response: NodeNameResponse = postcard::from_bytes(&frame)?;

        // Terminate the connection now that we have
        // successfully received the node name from the remote node
        connection.close(VarInt::from_u32(0), &[]);

        Ok(response.node_name)
    } else {
        Err(anyhow::anyhow!("No response received"))
    }
}