//! Shared local-first LAN transfer server used by the OpenDrop CLI and the
//! native desktop controller.

mod logging;
mod server;

pub use logging::{TransferLogger, configured_log_path, default_log_path};
pub use server::{
    ServerConfig, ServerHandle, TransferStats, default_share_dir, generate_token, lan_ip,
    start_server,
};
