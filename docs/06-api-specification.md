# 06 — API specification

All API routes except `/api/health` require the pairing token as either the
`token` query parameter or the `x-open-drop-token` header.

| Route | Method | Auth | Purpose |
| ----- | ------ | ---- | ------- |
| `/` | GET | no | Embedded browser UI |
| `/api/health` | GET | no | Liveness probe |
| `/api/info` | GET | yes | Metadata and transfer statistics |
| `/api/list` | GET | yes | List a shared directory tree |
| `/api/upload` | PUT | yes | Stream a file into the share |
| `/api/download` | GET | yes | Stream a file out of the share |
| `/api/delete` | POST | yes | Delete a file or folder |
| `/api/mkdir` | POST | yes | Create a folder |

## Security behavior

- Token comparison is constant-time.
- More than 10 failed authentication attempts from one IP within 60 seconds
  returns `429 Too Many Requests` until the window expires.
- `..` path components are rejected before filesystem access.
- Request paths must remain inside the canonicalized shared root.
- Responses include `X-Content-Type-Options: nosniff`, `Referrer-Policy:
  no-referrer` and `X-Frame-Options: DENY`.
- Read-only mode rejects upload, mkdir and delete.

## Operational warning

The API is designed for trusted LANs, not internet exposure. The token is a
capability. Do not forward the port publicly and do not reuse passwords as
pairing tokens.
