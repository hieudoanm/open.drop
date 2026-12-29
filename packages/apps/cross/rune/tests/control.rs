use std::net::IpAddr;

use open_drop_rune::control::{parse_port, qr_pixels, sharing_url};
use open_drop_rune::state::State;

#[test]
fn parses_ports() {
    assert_eq!(parse_port("8734").unwrap(), 8734);
    assert_eq!(parse_port("0").unwrap(), 0);
    assert!(parse_port("not-a-port").is_err());
    assert!(parse_port("65536").is_err());
}

#[test]
fn builds_pairing_url() {
    assert_eq!(
        sharing_url(IpAddr::from([192, 168, 1, 20]), 8734, "token"),
        "http://192.168.1.20:8734/?token=token"
    );
}

#[test]
fn renders_qr_pixels() {
    let pixels = qr_pixels("http://192.168.1.20:8734/?token=token").unwrap();
    let (width, height) = pixels.size();
    assert_eq!(width, height);
    assert!(width > 100);
}

#[test]
fn initial_state_is_stopped() {
    let state = State::new();
    assert!(!state.running());
    assert!(!state.folder.text.trim().is_empty());
    assert!(!state.token.text.trim().is_empty());
}
