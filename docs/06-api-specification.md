# 06 — API Specification

Internal only — there is no network API.

## Engine API

- `stage(items) -> [ShelfItem]` — add dropped payloads.
- `unstage(id)` — remove one item.
- `reorder(id, index)` — move within the shelf.
- `clear()` — empty the shelf.
- `load()` / `save()` — persistence round-trips.

## Platform capabilities

- Registering the shelf window as a drag destination.
- Initiating a drag-out with the correct pasteboard types.
