# CodeAtlas Architecture

## Overview

CodeAtlas is a Tauri 2 desktop application. React owns presentation and temporary UI state. Rust owns filesystem access, parsing, analysis, SQLite, and report generation.

```
┌──────────────────────────────────────────────────┐
│ React + TypeScript interface                     │
│ Views · state · graph · filters · search         │
└────────────────────┬─────────────────────────────┘
                     │ Tauri commands and events
┌────────────────────▼─────────────────────────────┐
│ Rust application core                            │
│ Repository · Scanner · Parsers · Resolver        │
│ Graph · Diagnostics · Reports · Settings         │
└───────────────┬────────────────────┬─────────────┘
                │                    │
┌───────────────▼──────────┐  ┌──────▼────────────┐
│ SQLite local index       │  │ Local filesystem  │
│ (read/write app data)    │  │ (read-only source)│
└──────────────────────────┘  └───────────────────┘
```

## Frontend stack

- React + TypeScript (strict)
- Vite
- Tailwind CSS + shadcn/ui
- Cytoscape.js for graphs
- Zustand (or minimal equivalent) for UI state
- Vitest + React Testing Library
- Playwright for e2e

The frontend must not scan the filesystem directly. It calls narrowly scoped Tauri commands and listens for typed progress events.

## Rust modules

| Module | Responsibility |
|--------|----------------|
| `commands` | Tauri command surface |
| `database` | SQLite connection, migrations, repository layer |
| `repositories` | Repository lifecycle and validation |
| `scanner` | Discovery, hashing, ignore rules, progress, cancellation |
| `parsers` | Language-adapter trait + TypeScript/JavaScript adapter |
| `resolution` | Import resolution and alias handling |
| `graph` | Graph construction and analysis helpers |
| `diagnostics` | Architecture health rules |
| `reports` | JSON / CSV / HTML / PNG export |
| `settings` | Local preferences |
| `errors` | Structured `AppError` |
| `models` | Shared serializable types |

## Data flow

1. User selects a folder via the native picker (`select_repository`).
2. `add_repository` validates and persists a repository record.
3. `scan_repository` walks files, emits progress events, parses, resolves, analyzes, and commits index updates in transactions.
4. UI loads overview, graph, and diagnostics through typed getters.
5. Search uses SQLite FTS5 (or equivalent indexed queries).
6. Export writes local files only.

## Command surface (v1)

- `select_repository`
- `add_repository`
- `list_repositories`
- `scan_repository`
- `cancel_scan`
- `get_repository_overview`
- `get_dependency_graph`
- `get_file_details`
- `search_symbols`
- `get_change_impact`
- `export_report`

Scan progress is pushed via Tauri events, not polled.

## Parsing architecture

Language support uses a common adapter interface so Python, Rust, Go, and Java can be added later without rewriting the scanner or index.

v1 implements TypeScript/JavaScript via Tree-sitter.

## Error model

Rust returns structured `AppError` variants. Frontend receives:

```ts
type AppError = {
  code: string;
  message: string;
  recoverable: boolean;
  suggestedAction?: string;
};
```

Do not expose stack traces or unnecessary absolute paths.

## Offline constraint

No analytics, no external HTTP, no remote fonts, no CDN assets, no authentication providers, no cloud databases. CI includes a guard that fails if an HTTP client dependency is introduced without justification.

## Performance targets

- ~1,000 files scanned in under 10 seconds on a normal laptop
- Search under 100 ms
- Smooth graph interaction around 2,000 visible nodes
- Reasonable memory for ~10,000 files
- Unchanged files are not reparsed
