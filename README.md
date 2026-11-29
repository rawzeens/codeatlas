# CodeAtlas

CodeAtlas is an offline desktop application that scans a local codebase and turns it into an interactive architecture map.

No accounts. No API keys. No source-code uploads.

## Status

**Milestone 2–3 in progress** — open repository, discover files, scan progress, and rescan are wired.

Next: complete incremental scan polish, then TypeScript parser (Milestone 4).

See [docs/milestones.md](docs/milestones.md).

## Privacy promise

CodeAtlas does not upload your source code. All repository analysis and storage remain on this device. There are no analytics, remote fonts, CDN assets, or cloud services.

## Documentation

- [Product requirements](docs/product-requirements.md)
- [Architecture](docs/architecture.md)
- [Database](docs/database.md)
- [Security](docs/security.md)
- [Milestones](docs/milestones.md)

## Supported languages (v1)

TypeScript and JavaScript: `.ts`, `.tsx`, `.js`, `.jsx`, `.mjs`, `.cjs`

## Development

Requirements:

- Node.js 22+
- Rust stable
- Platform dependencies for [Tauri 2](https://v2.tauri.app/start/prerequisites/)

```bash
npm install
npm run tauri dev
```

Frontend-only (browser preview with mocked Tauri commands):

```bash
npm run dev
```

## Testing

```bash
npm run typecheck
npm test
cd src-tauri && cargo test
```

## Architecture

React + TypeScript UI communicates with a Rust core through typed Tauri commands. Rust owns filesystem access, SQLite, parsing, and analysis. The UI owns presentation and temporary state.

## Roadmap

Milestones 2–10 cover repository management, scanning, parsing, resolution, graph UI, analysis, search, incremental indexing, and reports.

## License

[MIT](LICENSE)
