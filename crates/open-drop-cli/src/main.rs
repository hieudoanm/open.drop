mod figlet;

use std::net::IpAddr;
use std::path::PathBuf;

use clap::Parser;
use open_drop_core::{
    ServerConfig, TransferLogger, configured_log_path, default_share_dir, generate_token, lan_ip,
    start_server,
};

#[derive(Parser)]
#[command(
    name = "open-drop-server",
    about = "Transfer files between computers and phones over existing Wi-Fi"
)]
struct Args {
    /// Folder shared with devices on the network.
    #[arg(long, default_value_os_t = default_share_dir())]
    dir: PathBuf,

    /// Bind address. Use 127.0.0.1 for local-only testing.
    #[arg(long, default_value = "0.0.0.0")]
    bind: IpAddr,

    /// Port to listen on; 0 picks a free port.
    #[arg(long, default_value_t = 8734)]
    port: u16,

    /// Pairing token. Generated randomly when omitted.
    #[arg(long, env = "OPEN_DROP_TOKEN")]
    token: Option<String>,

    /// Persistent JSON-lines transfer log.
    #[arg(long, env = "OPEN_DROP_LOG", default_value_os_t = configured_log_path())]
    log_file: PathBuf,

    /// Allow browsing and downloading, but disallow upload, mkdir and delete.
    #[arg(long)]
    readonly: bool,
}

fn main() {
    eprintln!("{}", figlet::self_banner());
    let args = Args::parse();
    let token = args.token.unwrap_or_else(generate_token);
    if token.len() < 8 {
        eprintln!("warning: pairing tokens shorter than 8 characters are easy to guess");
    }
    let logger = match TransferLogger::open(&args.log_file) {
        Ok(logger) => Some(logger.with_component("cli")),
        Err(error) => {
            eprintln!("warning: persistent logging disabled: {error}");
            None
        }
    };
    let config = ServerConfig {
        root: args.dir,
        bind: args.bind,
        port: args.port,
        token,
        readonly: args.readonly,
        logger: logger.clone(),
    };
    let server = match start_server(config) {
        Ok(server) => server,
        Err(error) => {
            eprintln!("open-drop: {error}");
            std::process::exit(1);
        }
    };

    let ip = if args.bind.is_unspecified() {
        lan_ip()
    } else {
        args.bind
    };
    let url = format!("http://{}:{}/?token={}", ip, server.port(), server.token());
    println!("=== OpenDrop is running ===");
    println!("  Shared folder : {}", server.root().display());
    println!(
        "  Mode          : {}",
        if args.readonly {
            "read-only"
        } else {
            "read-write"
        }
    );
    println!("  Pairing token : {}", server.token());
    if let Some(logger) = &logger {
        println!("  Log file      : {}", logger.path().display());
    }
    println!("  Web UI        : {url}");
    println!("============================");
    if let Ok(code) = qrcode::QrCode::new(url.as_bytes()) {
        println!();
        println!(
            "{}",
            code.render::<qrcode::render::unicode::Dense1x2>().build()
        );
    }
    println!();
    println!("Open the URL or scan the QR code from a phone on the same Wi-Fi.");
    println!("Press Ctrl+C to stop.");

    // The process can be interrupted normally with Ctrl+C; parking keeps the
    // server thread alive without adding a signal dependency.
    loop {
        std::thread::park();
    }
}
