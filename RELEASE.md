# Release

Releases are cut from `master` with `scripts/release.sh`, which creates and
pushes a `vX.Y.Z` tag. The `ci-release.yaml` workflow then:

1. builds the `open-drop` binary and `OpenDrop.app` DMG for
   `aarch64-apple-darwin` and `x86_64-apple-darwin`, plus Windows executables
   for `x86_64-pc-windows-msvc` and `aarch64-pc-windows-msvc`;
2. publishes a GitHub release with the artifacts and sha256 sidecars.

`scripts/install.sh` installs the latest published release.
