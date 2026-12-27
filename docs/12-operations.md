# 12 — Operations

- Local-only application; there is no service to operate.
- Release rollback: re-tag a previous commit or delete the broken release
  and re-run `ci-release.yaml`.
- Dependency updates land through normal PRs with full CI.
