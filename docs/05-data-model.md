# 05 — Data Model

## Shelf item

| Field   | Type     | Notes                              |
| ------- | -------- | ---------------------------------- |
| `id`    | uuid     | stable identity within the shelf   |
| `kind`  | enum     | file, folder, text                 |
| `path`  | string?  | absolute path for file/folder      |
| `text`  | string?  | payload for text items             |
| `name`  | string   | display name                       |
| `added` | datetime | staging time                       |

## Persistence

Shelf contents serialize to JSON in the application-support directory;
writes are atomic (temp file + rename).
