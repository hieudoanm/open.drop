# AGENTS.md — crates/open-drop-cli

Thin command-line shell over `open-drop-core`. Binary `open-drop-server`;
workspace member.

## Commands

```bash
cargo run -p open-drop-cli -- --port 0      # smoke-run on a free port
cargo test -p open-drop-cli
cargo clippy -p open-drop-cli --all-targets -- -D warnings
cargo fmt -- --check
```

## Conventions

- This crate is a shell: argument parsing, token defaulting, URL/QR display,
  process lifetime. **Never** implement server, protocol or filesystem logic
  here — that belongs in `open-drop-core`.
- Flags are clap derive structs; every flag needs a `--long` name, and `--token`
  additionally reads `OPEN_DROP_TOKEN` from the environment.
- Default behavior must stay safe for an unattended terminal: random token,
  warnings on weak tokens, no telemetry, no network beyond the LAN.
- The terminal QR renders with unicode half-blocks (`Dense1x2`) so it scans
  correctly in both dark and light terminals; keep it dependency-light.
- The process intentionally parks instead of installing signal handlers —
  `Ctrl+C` kills it and the OS reclaims the socket. Do not add a signal
  dependency without a demonstrated need.

## Validation

`cargo clippy -p open-drop-cli --all-targets -- -D warnings` and
`cargo fmt -- --check` must pass. Behavioral coverage lives in
`open-drop-core`'s integration tests; only add tests here for argument parsing
or output formatting.
