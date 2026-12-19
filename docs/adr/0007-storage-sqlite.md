# ADR-0007: SQLite for all local storage; one self-contained file per project

- **Status:** Proposed
- **Date:** 2026-12-09

## Decision

- `app.db` (business, customers, project and quote index, settings, job queue) and `catalogue.db` (products, offers, price and stock history) in `%APPDATA%`.
- Each project is a single SQLite file (`*.h3dproj`) containing entities, the command journal, snapshots, quotes, cut plans and embedded assets.
- rusqlite with the bundled SQLite build; WAL mode; embedded, versioned, forward-only migrations.
- Binary assets go in a content-addressed store outside the databases.

## Reasons

SQLite is embedded, zero-administration, transactional and crash-safe, and well suited to offline desktop apps. A one-file project is portable (copy, back up, email) and isolates corruption. Journaling commands gives undo, autosave and recovery from the same mechanism.

## Alternatives

- **JSON files:** no transactions; poor for history and search.
- **Embedded key-value stores (LMDB/sled):** no ad-hoc queries.
- **IndexedDB in the WebView:** wrong process; harder to back up.
- **Server database:** violates offline-first.
