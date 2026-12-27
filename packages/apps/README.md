# packages/apps — OpenDrop client applications

Native OpenDrop clients, organized by platform. Every app is a thin shell over
the shared transfer engine in
[`crates/open-drop-core`](../../crates/open-drop-core/) — pairing, serving and
security logic live in the core crate, never in the clients.

## Platforms

| Path                            | App                                                                                                                                                | Status |
| ------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------- | ------ |
| [`desktop/rune`](desktop/rune/) | OpenDrop for macOS — native Rust/[Rune](https://github.com/anomalyco/rune) controller with pairing QR, start/stop controls and live transfer stats | active |

Future platforms (mobile, Windows/Linux shells) slot in as sibling directories —
`apps/mobile/…`, `apps/desktop/<toolkit>/` — without touching the core engine.

## Conventions

- Apps consume `open-drop-core` by path dependency; the transfer engine is the
  single source of truth for the HTTP surface and security model.
- Desktop packaging artifacts (`.app` bundles, DMGs, checksums) are built by
  each app's own `scripts/package-app.sh` and published by `ci-release`.
- Branding comes from the canonical sources in
  [`assets/branding/`](../../../assets/branding/) — see each app's
  `scripts/generate-icon.sh`; never hand-edit generated icons.
- No telemetry, accounts or cloud relay in any client: pairing stays a URL/QR on
  the local network.

## See also

- [`crates/`](../../crates/) — the shared Rust workspace (`open-drop-core`,
  `open-drop-cli`)
- [`docs/04-architecture.md`](../../../docs/04-architecture.md) — how apps,
  crates and the landing site fit together
