# 07 — UI/UX design

## Desktop controller

The controller uses a quiet Linear-inspired card layout in light and dark. Panels,
buttons and brand marks use flat solid fills rather than decorative gradients:

- Header: product identity, sharing state and theme toggle.
- Drop target: large, first and visually obvious. Hover feedback uses the
  accent color; progress copy explains background copying.
- Shared folder card: folder picker, read-write/read-only toggle, port, token,
  token regeneration and start/stop button.
- Pairing card: QR code, truncated link and button to open the browser UI.
- Server card: bound port, folder and live transfer counters.

The default flow is intentionally short: drop files → sharing starts → scan QR.

## Browser client

The embedded web UI is static HTML, CSS and JavaScript served locally by the
server with no third-party assets. It must be legible on narrow mobile
screens, expose upload/download actions clearly and keep token handling local
to the browser session.

## Accessibility

Rune controls expose button/status semantics where available. Browser controls
use ordinary links, buttons and form inputs. Color is not the only state
indicator: sharing state and errors are also written as text.

## Screenshot determinism

`RUNE_THEME=light|dark` forces desktop appearance. `OPEN_DROP_AUTOSTART`,
`OPEN_DROP_DIR`, `OPEN_DROP_PORT` and `OPEN_DROP_TOKEN` produce reproducible
sharing states. `e2e/capture.py` uses Rune headless `--snap` rendering.
