# packages/apps/desktop — OpenDrop desktop clients

Desktop implementations of the OpenDrop controller. Each subdirectory is a
standalone native app sharing one job: host the LAN transfer server from
[`crates/open-drop-core`](../../../../crates/open-drop-core/), present the
pairing URL/QR, accept drag-and-drop files/folders, and expose start/stop plus
transfer stats in a native interface.

## Clients

| Path            | Toolkit                                                     | Platform                          | Binary              |
| --------------- | ----------------------------------------------------------- | --------------------------------- | ------------------- |
| [`rune`](rune/) | Rust + [Rune](https://github.com/anomalyco/rune) / rune-kit | Linux, macOS 14+, Windows | `open-drop-desktop` |

## Why standalone crates

Desktop apps here are intentionally **not** members of the root Cargo workspace:
UI frameworks are pinned by git revision and heavy to build, so each app carries
its own `Cargo.lock` and builds in its own `target/`. They still consume
`open-drop-core` by path dependency, keeping the engine shared while the shells
stay independent.

## Packaging

```bash
cd rune
./scripts/generate-icon.sh   # regenerate assets/OpenDrop.icns from assets/branding
./scripts/package-app.sh     # native-arch .app + DMG under target/dist/
```

CI reproduces this per target triple — see
[`ci-rune.yaml`](../../../../.github/workflows/ci-rune.yaml) — and `ci-release`
publishes the DMGs/exes that the landing
[`/downloads`](../../../landing/src/app/downloads/) page links to.

## Conventions

- Thin shells only: server lifecycle, pairing display, native chrome. All
  protocol, storage and security logic belongs in `open-drop-core`.
- Icons derive from the canonical brand tiles in
  [`assets/branding/`](../../../../assets/branding/); never ship a hand-drawn or
  framework-default icon.
- Local-first: no telemetry, no accounts, no cloud relay — pairing never leaves
  the LAN.
