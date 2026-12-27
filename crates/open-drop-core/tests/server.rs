use std::io::{Read, Write};
use std::net::{IpAddr, TcpStream};

use open_drop_core::{ServerConfig, start_server};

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
