# Architecture

## Layout

```
src/            React frontend
  app/          shell, providers (navigation, imports, sync), theme
  components/   ui-kit, charts, sidebar, export dialog
  screens/      setup, dashboard, transactions, uploads, shared, settings
  services/     typed bridge to Tauri commands
  i18n/         English and Polish messages, plural rules, locale
src-tauri/src/  Rust core
  import/       bank CSV decoding and parsing (mbank, pekao)
  ledger/       categories, rules, transactions, stats, export
  share/        shared folder, mounting the NAS share, merged views
  storage/      SQLite, settings, paths
  commands/     Tauri command handlers
tests/          backend (cargo) and frontend (vitest) tests
scripts/        install and maintenance
```

## Data storage

`~/.finance` (override with `FINANCE_HOME`) holds `finance.db` (SQLite, versioned with `PRAGMA user_version`) and settings. Amounts are stored as integer cents.

## Sharing

`FolderStore` is the shared folder: list, read and replace a file through a temporary one. `share::sync` pushes this person's file and rebuilds the merged one. When a NAS address is set, `Volumes` mounts the share (Finder's own mounting via `osascript`, so macOS handles the password) and checks the folder is on a network volume. It is a trait so the tests can fake it.

## Language

Only the interface follows the language setting. The Rust side has no notion of it: bank CSVs are parsed, and exports written, in the Polish formats always. Category names are stored data and are not translated.

## Import pipeline

Decode (UTF-8 with Windows-1250 fallback), detect the bank, parse rows, categorize, then insert. Duplicates are found by a fingerprint of date, amount and description plus an occurrence counter within the file, so two identical purchases on one day still import twice. The `import_rows` table links every upload to all the transactions its file held (new or already known), which lets overlapping uploads coexist: deleting one hands shared rows to another upload instead of removing them.

## Frontend

State is small: navigation is an in-memory router, data loads through `useResource`, and the backend emits a `ledger-changed` event so screens refresh. Charts are custom SVG, with a categorical palette checked for contrast and colour-blind safety in light and dark.
