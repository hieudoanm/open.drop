# 08 — Tech Stack

| Layer       | Technology                                  |
| ----------- | ------------------------------------------- |
| Desktop app | Rust (pinned toolchain), Rune + rune-kit    |
| Landing     | Next.js 16 static export, Tailwind, DaisyUI |
| Workspace   | pnpm + Turborepo                            |
| CI          | GitHub Actions                              |

Dependency policy: pin versions; prefer crates published more than 7 days
ago; no embedded browser runtimes in the desktop app.
