# Finance

A small, fast desktop app for tracking household money. Import bank statements (Pekao or mBank CSV), see where the money goes, and share the household costs with a partner through a folder on your NAS.

Built with Tauri 2 (Rust), React 19, TypeScript, styled-components and SQLite. macOS only for now.

## Features

- **Import** Pekao and mBank CSV exports. Overlapping files are fine: rows you already have are skipped.
- **Automatic categories** from remembered rules, known merchants and the bank's own category. Change one transaction and the app remembers it for the next import.
- **Overview** with a donut chart for income and expenses, category totals per month and summary bars.
- **Transactions** with search and filters, plus an **Uploads** history.
- **Shared or personal** is always your call: every transaction starts out personal, and you share one with a click. Nothing is shared automatically.
- **Sync** through one folder on your NAS (SMB), which the app can mount again by itself. The **Shared** screen combines everybody's shared transactions and works out who owes whom.
- **English and Polish** interface, chosen in Settings. Statements are always read, and exports always written, in the Polish formats.
- **Export** to a spreadsheet-ready CSV (`DATA;TYP;KATEGORIA;ILOŚĆ;OSOBA;WSPÓLNE;OPIS`).
- Light and dark themes, green by default, with accent, font and density options.

## Install

You need macOS, Node 22.12+ and Rust 1.85+.

```sh
git clone <this repository>
cd finance
./scripts/install.sh
```

The script builds the app and installs it to `/Applications/Finance.app`. Run it again after `git pull` to update. Your data stays in `~/.finance`. See [docs/installation.md](docs/installation.md).

## Documentation

- [Installation and maintenance](docs/installation.md)
- [Using the app](docs/usage.md)
- [Sharing with a partner](docs/sharing.md)
- [Architecture and data storage](docs/architecture.md)
- [Development](docs/development.md)

## Privacy

Everything stays on your computer. Only transactions you mark as shared are written to the shared location, and only if you set one up. The repository contains no personal data; test fixtures are synthetic.
