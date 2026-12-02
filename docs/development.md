# Development

```sh
npm install
npm run dev          # Tauri app with hot reload
npm run check        # typecheck, lint (Biome, stylelint, clippy) and all tests
npm run test         # vitest and cargo tests
npm run lint:fix
npm run format:rust
npm run icons        # regenerate icons from src/resources/icon.svg
```

## Conventions

- Rust tests live in `tests/backend` and are registered as `[[test]]` targets in `src-tauri/Cargo.toml`. Fixtures are in `tests/backend/fixtures` and must stay synthetic.
- Frontend tests live in `tests/frontend`.
- Never commit real statements, names, account numbers or network paths. Anything environment-specific, such as the sync folder, belongs in Settings.
- Adding a bank: add a parser in `src-tauri/src/import`, register it in `import/mod.rs` (including detection), and add the bank to the frontend bank list.
