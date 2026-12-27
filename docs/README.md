# open.drop — Product Specification

Product strategy · Requirements · Architecture · Design · Delivery

## Normative documents

| #   | Document                                                 | Governs                                     |
| --- | -------------------------------------------------------- | ------------------------------------------- |
| 00  | [`00-overview.md`](00-overview.md)                       | Product vision and scope                    |
| 01  | [`01-requirements.md`](01-requirements.md)               | Functional and non-functional requirements  |
| 02  | [`02-features.md`](02-features.md)                       | User-visible behavior                       |
| 03  | [`03-user-stories.md`](03-user-stories.md)               | User goals and acceptance scenarios         |
| 04  | [`04-architecture.md`](04-architecture.md)               | Desktop, landing and data-flow boundaries   |
| 05  | [`05-data-model.md`](05-data-model.md)                   | Shelf items and persistence shapes          |
| 06  | [`06-api-specification.md`](06-api-specification.md)     | Internal APIs and platform capabilities     |
| 07  | [`07-ui-ux-design.md`](07-ui-ux-design.md)               | Visual language and interaction design      |
| 08  | [`08-tech-stack.md`](08-tech-stack.md)                   | Allowed technologies and dependency policy  |
| 09  | [`09-testing-strategy.md`](09-testing-strategy.md)       | Verification layers and acceptance criteria |
| 10  | [`10-implementation-plan.md`](10-implementation-plan.md) | Delivery phases                             |
| 11  | [`11-deployment.md`](11-deployment.md)                   | CI, releases and GitHub Pages               |
| 12  | [`12-operations.md`](12-operations.md)                   | Maintenance, security and rollback          |

Additional guides: [`development.md`](development.md) and [`usage.md`](usage.md).

## Product vision

OpenDrop removes the acrobatics from drag-and-drop on macOS. Dragging files
between windows often means holding the mouse with one hand while navigating
with the other; OpenDrop provides a shelf to park items mid-drag so the user
can navigate freely and drop them where they belong.

## Application surface

| Surface                      | Purpose                                |
| ---------------------------- | -------------------------------------- |
| `packages/apps/desktop/rune` | Native macOS shelf app (`open-drop`)   |
| `packages/landing`           | Marketing site and documentation       |
| `assets`                     | Brand sources and generated artwork    |
| `scripts`                    | Install and release automation         |

## Current implementation status

Scaffolded. The Rune desktop app and landing site are not yet implemented.
