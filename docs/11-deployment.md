# 11 — Deployment

- `ci-rune.yaml` — quality gate plus binary/DMG builds for
  `aarch64-apple-darwin` and `x86_64-apple-darwin`, Windows executables for
  `x86_64-pc-windows-msvc` and `aarch64-pc-windows-msvc`.
- `ci-landing.yaml` — typecheck, lint, coverage-test, build and GitHub
  Pages deploy of `packages/landing/out`.
- `ci-release.yaml` — tag-driven GitHub release with artifacts and sha256
  sidecars.
