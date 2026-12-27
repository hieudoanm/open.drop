# 11 — Deployment

## Desktop artifacts

`ci-rune.yaml` builds:

- `open-drop-aarch64-apple-darwin.dmg`
- `open-drop-x86_64-apple-darwin.dmg`
- `open-drop-x86_64-pc-windows-msvc.exe`
- `open-drop-aarch64-pc-windows-msvc.exe`
- `open-drop-x86_64-unknown-linux-gnu`

macOS artifacts are ad-hoc signed `.app` bundles inside drag-install DMGs.
Windows and Linux artifacts are raw executables with SHA-256 files.

## CLI artifacts

`ci-cli.yaml` builds `open-drop-server` for x86_64/ARM64 Linux, x86_64/ARM64
macOS and x86_64/ARM64 Windows.

## Release publication

`ci-release.yaml` downloads successful workflow artifacts and publishes them
to a rolling `latest` release. `scripts/release.sh` dispatches the workflow.

## Landing site

`ci-landing.yaml` typechecks, lints, tests and builds the Next.js static
export, then deploys `packages/landing/out` to GitHub Pages from `master`.

## Local install

- `scripts/install-local.sh` builds and installs from the current checkout.
- `scripts/install.sh` downloads release artifacts and falls back to source.
