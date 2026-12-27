//! Shared local-first LAN transfer server used by the OpenDrop CLI and the
//! native desktop controller.

mod server;

pub use server::{
    ServerConfig, ServerHandle, TransferStats, default_share_dir, generate_token, lan_ip,
    start_server,
};
