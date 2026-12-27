use std::net::IpAddr;
use std::path::PathBuf;
use std::process::Command;

use open_drop_core::{ServerConfig, generate_token, lan_ip, start_server};
use qrcode::QrCode;
use rune::Pixels;

use crate::state::State;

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
