# Release

Releases are cut from `master` with `scripts/release.sh`, which dispatches the
`ci-release.yaml` workflow for a tag (default: rolling `latest`). The release
collects successful artifacts from both build workflows:

- `ci-rune.yaml` — macOS `.app`/DMG artifacts for Apple Silicon and Intel,
  Windows desktop executables for x86_64 and ARM64, and the x86_64 Linux
  desktop executable;
- `ci-cli.yaml` — `open-drop-server` executables for Linux, macOS and Windows
  on x86_64/ARM64 where supported.

Each artifact is published with a SHA-256 sidecar. `scripts/install.sh`
installs the latest published release and falls back to building from source
when no matching artifact exists.
