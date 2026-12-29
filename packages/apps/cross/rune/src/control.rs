use std::net::IpAddr;
use std::path::PathBuf;
use std::process::Command;

use open_drop_core::{ServerConfig, generate_token, lan_ip, start_server};
use qrcode::QrCode;
use rune::Pixels;
use serde_json::json;

use crate::state::State;
use crate::transfer::{ImportReport, import_paths, summarize};

pub fn qr_pixels(payload: &str) -> Result<Pixels, String> {
    let code = QrCode::new(payload.as_bytes()).map_err(|e| e.to_string())?;
    let modules = code.width();
    let quiet = 4usize;
    let scale = 7usize;
    let side = (modules + quiet * 2) * scale;
    let mut rgba = vec![255u8; side * side * 4];
    let colors = code.to_colors();
    for y in 0..modules {
        for x in 0..modules {
            if colors[y * modules + x] != qrcode::Color::Dark {
                continue;
            }
            for dy in 0..scale {
                for dx in 0..scale {
                    let px = (x + quiet) * scale + dx;
                    let py = (y + quiet) * scale + dy;
                    let index = (py * side + px) * 4;
                    rgba[index] = 12;
                    rgba[index + 1] = 12;
                    rgba[index + 2] = 14;
                    rgba[index + 3] = 255;
                }
            }
        }
    }
    Ok(Pixels::from_rgba(side as u32, side as u32, rgba))
}

pub fn parse_port(input: &str) -> Result<u16, String> {
    input
        .trim()
        .parse::<u16>()
        .map_err(|_| "port must be a number from 0 to 65535".to_string())
}

pub fn sharing_url(ip: IpAddr, port: u16, token: &str) -> String {
    format!("http://{ip}:{port}/?token={token}")
}

pub fn toggle_server(s: &mut State) {
    if let Some(server) = &mut s.server {
        server.stop();
        s.server = None;
        s.url.clear();
        s.qr = Pixels::new();
        s.notice = "Sharing stopped.".into();
        s.error.clear();
        return;
    }

    s.error.clear();
    let port = match parse_port(&s.port.text) {
        Ok(port) => port,
        Err(error) => {
            s.error = error;
            return;
        }
    };
    if s.folder.text.trim().is_empty() {
        s.error = "choose a shared folder".into();
        return;
    }
    if s.token.text.trim().is_empty() {
        s.token.text = generate_token();
    }
    let config = ServerConfig {
        root: PathBuf::from(s.folder.text.trim()),
        bind: IpAddr::from([0, 0, 0, 0]),
        port,
        token: s.token.text.trim().to_string(),
        readonly: s.readonly,
        logger: s.logger.clone(),
    };
    match start_server(config) {
        Ok(server) => {
            let url = sharing_url(lan_ip(), server.port(), server.token());
            s.qr = qr_pixels(&url).unwrap_or_else(|_| Pixels::new());
            s.url = url;
            s.notice = "Scan the QR code or open the link on another device.".into();
            s.server = Some(server);
        }
        Err(error) => {
            s.error = error;
        }
    }
}

fn log_import(
    logger: Option<open_drop_core::TransferLogger>,
    result: &Result<ImportReport, String>,
) {
    let Some(logger) = logger else { return };
    match result {
        Ok(report) => logger.info(
            "desktop_import_complete",
            json!({
                "files": report.files,
                "directories": report.directories,
                "bytes": report.bytes,
                "skipped": report.skipped.len(),
            }),
        ),
        Err(error) => logger.error("desktop_import_failed", json!({ "error": error })),
    }
}

fn finish_import(s: &mut State, result: Result<ImportReport, String>, count: usize) {
    s.importing = s.importing.saturating_sub(count);
    match result {
        Ok(report) => {
            let mut summary = summarize(&report);
            if !report.skipped.is_empty() {
                summary.push_str(&format!("; skipped {}", report.skipped.len()));
            }
            s.import_summary = summary.clone();
            if report.files > 0 || report.directories > 0 {
                s.notice = format!("{summary}. Other devices can download it now.");
                s.error.clear();
            } else {
                s.error = if report.skipped.is_empty() {
                    "nothing new to share".into()
                } else {
                    format!("skipped {}", report.skipped.join(", "))
                };
            }
        }
        Err(error) => {
            s.error = error;
        }
    }
}

/// Copy dropped files/folders into the active shared folder. Dropping while
/// stopped starts sharing first, so the gesture itself completes the transfer
/// setup instead of requiring a separate button press.
pub fn drop_files(s: &mut State, paths: &[PathBuf]) {
    if paths.is_empty() {
        return;
    }
    if !s.running() {
        toggle_server(s);
    }
    let Some(server) = &s.server else {
        if s.error.is_empty() {
            s.error = "start sharing before dropping files".into();
        }
        return;
    };
    let root = server.root().to_path_buf();
    let count = paths.len();
    let paths = paths.to_vec();
    s.importing += count;
    s.notice = format!(
        "Copying {} item{} into the shared folder…",
        count,
        if count == 1 { "" } else { "s" }
    );
    let logger = s.logger.clone();
    if let Some(handle) = s.handle.clone() {
        let _ = rune::task::spawn_background("opendrop import", move || {
            let result = import_paths(&root, &paths);
            log_import(logger, &result);
            handle.update_if(move |s, tx| {
                finish_import(s, result, count);
                tx.instant();
                true
            });
        });
    } else {
        // Headless/unit-test states have no app handle; run synchronously there
        // rather than silently dropping the user's files.
        let result = import_paths(&root, &paths);
        log_import(logger, &result);
        finish_import(s, result, count);
    }
}

pub fn choose_folder(s: &mut State) {
    let mut dialog = rfd::FileDialog::new();
    let current = s.folder.text.trim();
    if !current.is_empty() {
        dialog = dialog.set_directory(current);
    }
    if let Some(path) = dialog.pick_folder() {
        s.folder.text = path.display().to_string();
    }
}

pub fn regenerate_token(s: &mut State) {
    if s.running() {
        s.error = "stop sharing before changing the token".into();
        return;
    }
    s.token.text = generate_token();
}

pub fn open_browser(s: &State) {
    if s.url.is_empty() {
        return;
    }
    let url = s.url.clone();
    std::thread::spawn(move || {
        #[cfg(target_os = "macos")]
        let mut command = Command::new("open");
        #[cfg(target_os = "linux")]
        let mut command = Command::new("xdg-open");
        #[cfg(target_os = "windows")]
        let mut command = {
            let mut command = Command::new("cmd");
            command.args(["/C", "start", "", &url]);
            command
        };
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        command.arg(&url);
        let _ = command.spawn();
    });
}
