# open.drop

[![CI / Rune](https://github.com/hieudoanm/open.drop/actions/workflows/ci-rune.yaml/badge.svg?branch=master)](https://github.com/hieudoanm/open.drop/actions/workflows/ci-rune.yaml?branch=master) [![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

Topics: `macos`, `drag-and-drop`, `rust`, `rune`, `file-management`, `desktop`

Native macOS drag-and-drop file shelf — stage files mid-drag, drop them where they belong.

![OpenDrop](assets/branding/png/og.png)

**Live site:** [hieudoanm.github.io/open.drop](https://hieudoanm.github.io/open.drop/)

OpenDrop is a native Rust + Rune desktop app that removes the acrobatics from drag-and-drop: drag files onto the shelf to park them, navigate to the destination, then drag them out. The repository also contains a static landing site deployed to GitHub Pages.

## Features

- **Native desktop app** — Rust + Rune, no embedded browser shell.
- **Drop shelf** — park files mid-drag, singly or in batches, and drop them out later.
- **Linear-inspired interface** — layered cards, quiet light/dark visual language.
- **Static landing site** — Next.js 16 static export for GitHub Pages.
- **Local-first privacy** — no accounts, analytics, telemetry upload or cloud dependency.

## Repository layout

```text
packages/
  apps/desktop/rune/    # native Rust/Rune macOS app (binary: open-drop)
  landing/              # Next.js static site
assets/                 # canonical branding SVGs and generated PNGs
docs/                   # numbered product/engineering specification
scripts/                # install, local-install and release helpers
crates/                 # reserved for future shared Rust libraries
```

## Get started

### Run the desktop app

```bash
cd packages/apps/desktop/rune
cargo run
```

Run checks:

```bash
cargo fmt -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

### Run the landing site

```bash
pnpm install
pnpm --filter @open.drop/landing dev
```

## Install

```bash
curl -fsSL https://raw.githubusercontent.com/hieudoanm/open.drop/master/scripts/install.sh | bash
```

## License

[MIT](LICENSE)
