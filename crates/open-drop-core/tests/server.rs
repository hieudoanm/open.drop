use std::io::{Read, Write};
use std::net::{IpAddr, TcpStream};

use open_drop_core::{ServerConfig, TransferLogger, start_server};

fn request(port: u16, method: &str, path: &str, body: &[u8]) -> (u16, String) {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    let content_length = body.len();
    let content_type = if body.first() == Some(&b'{') {
        "application/json"
    } else {
        "application/octet-stream"
    };
    let head = format!(
        "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\nContent-Length: {content_length}\r\nContent-Type: {content_type}\r\n\r\n"
    );
    stream.write_all(head.as_bytes()).unwrap();
    stream.write_all(body).unwrap();
    let mut raw = Vec::new();
    stream.read_to_end(&mut raw).unwrap();
    let raw = String::from_utf8_lossy(&raw);
    let status = raw
        .split_whitespace()
        .nth(1)
        .and_then(|status| status.parse::<u16>().ok())
        .unwrap();
    let body = raw.split("\r\n\r\n").nth(1).unwrap_or_default().to_string();
    (status, body)
}

#[test]
fn serves_protected_upload_list_and_download() {
    let temp = tempfile::tempdir().unwrap();
    let mut server = start_server(ServerConfig {
        root: temp.path().to_path_buf(),
        bind: IpAddr::from([127, 0, 0, 1]),
        port: 0,
        token: "test-token".into(),
        readonly: false,
        logger: None,
    })
    .unwrap();
    let port = server.port();

    let (status, _) = request(port, "GET", "/api/health", b"");
    assert_eq!(status, 200);
    let (status, _) = request(port, "GET", "/api/list", b"");
    assert_eq!(status, 401);

    let (status, body) = request(
        port,
        "PUT",
        "/api/upload?path=docs%2Fhello.txt&token=test-token",
        b"hello",
    );
    assert_eq!(status, 200, "{body}");
    assert!(body.contains("hello.txt"));
    assert!(temp.path().join("docs/hello.txt").exists());

    let (status, body) = request(port, "GET", "/api/list?token=test-token", b"");
    assert_eq!(status, 200);
    assert!(body.contains("docs"));

    let (status, body) = request(
        port,
        "GET",
        "/api/download?path=docs%2Fhello.txt&token=test-token",
        b"",
    );
    assert_eq!(status, 200);
    assert!(body.ends_with("hello"));

    let (status, _) = request(
        port,
        "PUT",
        "/api/upload?path=..%2Fbad.txt&token=test-token",
        b"bad",
    );
    assert_eq!(status, 400);

    server.stop();
}

#[test]
fn readonly_rejects_writes() {
    let temp = tempfile::tempdir().unwrap();
    let mut server = start_server(ServerConfig {
        root: temp.path().to_path_buf(),
        bind: IpAddr::from([127, 0, 0, 1]),
        port: 0,
        token: "test-token".into(),
        readonly: true,
        logger: None,
    })
    .unwrap();
    let (status, _) = request(
        server.port(),
        "PUT",
        "/api/upload?path=hello.txt&token=test-token",
        b"hello",
    );
    assert_eq!(status, 403);
    server.stop();
}

#[test]
fn serves_split_browser_ui_assets() {
    let temp = tempfile::tempdir().unwrap();
    let mut server = start_server(ServerConfig {
        root: temp.path().to_path_buf(),
        bind: IpAddr::from([127, 0, 0, 1]),
        port: 0,
        token: "test-token".into(),
        readonly: false,
        logger: None,
    })
    .unwrap();

    let (status, html) = request(server.port(), "GET", "/", b"");
    assert_eq!(status, 200);
    assert!(html.contains(r#"<link rel="stylesheet" href="/styles.css" />"#));
    assert!(html.contains(r#"<script src="/scripts.js" defer></script>"#));
    assert!(!html.contains("<style>"));
    assert!(!html.contains("const $ ="));

    let (status, css) = request(server.port(), "GET", "/styles.css", b"");
    assert_eq!(status, 200);
    assert!(css.contains(":root"));
    assert!(css.contains("background: var(--accent-2);"));
    assert!(!css.contains("gradient"));

    let (status, js) = request(server.port(), "GET", "/scripts.js", b"");
    assert_eq!(status, 200);
    assert!(js.contains("const $ ="));
    assert!(js.contains("droppedFiles"));

    let (_, headers) = request_status_and_headers(server.port(), "/styles.css");
    assert!(
        headers
            .to_ascii_lowercase()
            .contains("content-type: text/css")
    );
    let (_, headers) = request_status_and_headers(server.port(), "/scripts.js");
    assert!(
        headers
            .to_ascii_lowercase()
            .contains("content-type: application/javascript")
    );
    server.stop();
}

fn request_status_and_headers(port: u16, path: &str) -> (u16, String) {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    let head = format!(
        "GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\nContent-Length: 0\r\n\r\n"
    );
    stream.write_all(head.as_bytes()).unwrap();
    let mut raw = Vec::new();
    stream.read_to_end(&mut raw).unwrap();
    let raw = String::from_utf8_lossy(&raw).into_owned();
    let status = raw
        .split_whitespace()
        .nth(1)
        .and_then(|status| status.parse::<u16>().ok())
        .unwrap();
    let headers = raw.split("\r\n\r\n").next().unwrap_or_default().to_string();
    (status, headers)
}

#[test]
fn repeated_bad_tokens_are_throttled_and_security_headers_are_present() {
    let temp = tempfile::tempdir().unwrap();
    let mut server = start_server(ServerConfig {
        root: temp.path().to_path_buf(),
        bind: IpAddr::from([127, 0, 0, 1]),
        port: 0,
        token: "test-token".into(),
        readonly: false,
        logger: None,
    })
    .unwrap();

    for _ in 0..10 {
        let (status, _) = request(server.port(), "GET", "/api/list?token=wrong", b"");
        assert_eq!(status, 401);
    }
    let (status, _) = request(server.port(), "GET", "/api/list?token=wrong", b"");
    assert_eq!(status, 429);

    let (status, headers) = request_status_and_headers(server.port(), "/api/health");
    assert_eq!(status, 200);
    assert!(
        headers
            .to_ascii_lowercase()
            .contains("x-content-type-options: nosniff")
    );
    assert!(
        headers
            .to_ascii_lowercase()
            .contains("referrer-policy: no-referrer")
    );
    assert!(
        headers
            .to_ascii_lowercase()
            .contains("x-frame-options: deny")
    );
    server.stop();
}

#[test]
fn mkdir_and_delete_round_trip() {
    let temp = tempfile::tempdir().unwrap();
    let mut server = start_server(ServerConfig {
        root: temp.path().to_path_buf(),
        bind: IpAddr::from([127, 0, 0, 1]),
        port: 0,
        token: "test-token".into(),
        readonly: false,
        logger: None,
    })
    .unwrap();

    let (status, _) = request(
        server.port(),
        "POST",
        "/api/mkdir?token=test-token",
        br#"{"path":"docs/nested"}"#,
    );
    assert_eq!(status, 201);
    assert!(temp.path().join("docs/nested").is_dir());

    let (status, _) = request(
        server.port(),
        "POST",
        "/api/delete?token=test-token",
        br#"{"path":"docs"}"#,
    );
    assert_eq!(status, 204);
    assert!(!temp.path().join("docs").exists());
    server.stop();
}

#[test]
fn writes_transfer_events_without_secrets_to_the_persistent_log() {
    let temp = tempfile::tempdir().unwrap();
    let log_path = temp.path().join("logs/open-drop.log");
    let logger = TransferLogger::open(&log_path).unwrap();
    let mut server = start_server(ServerConfig {
        root: temp.path().join("share"),
        bind: IpAddr::from([127, 0, 0, 1]),
        port: 0,
        token: "secret-test-token".into(),
        readonly: false,
        logger: Some(logger),
    })
    .unwrap();

    let (status, _) = request(
        server.port(),
        "PUT",
        "/api/upload?path=docs%2Fhello.txt&token=secret-test-token",
        b"hello",
    );
    assert_eq!(status, 200);
    let (status, _) = request(
        server.port(),
        "GET",
        "/api/download?path=docs%2Fhello.txt&token=secret-test-token",
        b"",
    );
    assert_eq!(status, 200);
    let (status, _) = request(
        server.port(),
        "PUT",
        "/api/upload?path=denied.txt&token=wrong",
        b"no",
    );
    assert_eq!(status, 401);
    let (status, _) = request(
        server.port(),
        "PUT",
        "/api/upload?path=..%2Fbad.txt&token=secret-test-token",
        b"no",
    );
    assert_eq!(status, 400);
    server.stop();

    let log = std::fs::read_to_string(&log_path).unwrap();
    for event in [
        "server_started",
        "upload_complete",
        "download_started",
        "auth_failed",
        "http_request_failed",
        "server_stopped",
    ] {
        assert!(log.contains(event), "missing {event} in {log}");
    }
    assert!(log.contains("docs/hello.txt"));
    assert!(!log.contains("secret-test-token"));
    assert!(!log.contains("token=wrong"));
    assert!(!log.contains("..%2Fbad.txt"));
}

#[test]
fn startup_failures_are_written_to_the_persistent_log() {
    let temp = tempfile::tempdir().unwrap();
    let log_path = temp.path().join("logs/open-drop.log");
    let logger = TransferLogger::open(&log_path).unwrap();
    let first = start_server(ServerConfig {
        root: temp.path().join("share"),
        bind: IpAddr::from([127, 0, 0, 1]),
        port: 0,
        token: "first-token".into(),
        readonly: false,
        logger: None,
    })
    .unwrap();

    let result = start_server(ServerConfig {
        root: temp.path().join("share"),
        bind: IpAddr::from([127, 0, 0, 1]),
        port: first.port(),
        token: "second-secret-token".into(),
        readonly: false,
        logger: Some(logger),
    });
    assert!(result.is_err());
    let log = std::fs::read_to_string(&log_path).unwrap();
    assert!(log.contains("server_start_failed"));
    assert!(!log.contains("second-secret-token"));
    drop(first);
}
