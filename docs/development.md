# Development

```bash
pnpm install                        # workspace deps + husky hooks
cd packages/apps/desktop/rune
cargo run                           # run the shelf app
cargo test                          # engine tests
```

Landing:

```bash
pnpm --filter @open.drop/landing dev
```

Regenerate branding PNGs after editing SVGs: `./assets/svg-to-png.sh`.
