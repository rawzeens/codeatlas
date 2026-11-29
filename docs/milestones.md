# CodeAtlas Development Milestones

Work one milestone at a time. Do not begin a later milestone until the current one meets its acceptance criteria.

## Milestone 1: Foundation

Deliverables:

- Tauri 2 project with React + TypeScript + Vite
- Routing and theme system (light/dark)
- SQLite connection and migrations
- Structured error handling
- CI workflow
- Basic Rust and frontend test configuration

Acceptance:

- Application launches
- Light and dark themes work
- Rust and frontend tests run
- Database initializes through migrations
- No network requests occur

## Milestone 2: Repository management

Deliverables:

- Native folder picker
- Repository validation
- Recent repositories and remove-index
- Welcome screen

Acceptance:

- User can select a repository
- Invalid directories show useful errors
- Recent repositories survive restart

## Milestone 3: File discovery

Deliverables:

- Recursive scanner with `.gitignore` and built-in exclusions
- Metadata, hashing, progress events, cancellation
- Preserve previous valid index on failure/cancel

Acceptance:

- Fixture discovery matches expectations
- `node_modules` and build outputs excluded
- Progress displays correctly
- Cancellation does not corrupt the old index

## Milestone 4: TypeScript parser

Deliverables:

- Language-adapter interface
- Tree-sitter TypeScript/JavaScript adapter
- Import/export/symbol extraction and parse diagnostics

Acceptance:

- Fixtures parse correctly
- Malformed files do not crash scanning
- Source locations are accurate

## Milestone 5: Dependency resolution

Deliverables:

- Relative, extensionless, and index-file resolution
- `tsconfig` / `jsconfig` aliases
- External package classification
- Unresolved-import diagnostics

Acceptance:

- Fixture imports resolve to correct files
- External packages are separated
- Unresolved local imports produce diagnostics

## Milestone 6: Graph interface

Deliverables:

- Cytoscape graph with layouts, filters, selection, inspector
- Aggregation for large repositories
- Loading/empty/error states

Acceptance:

- User can explore a real repository
- Selection reveals correct file details
- Large graphs use aggregation

## Milestone 7: Analysis engine

Deliverables:

- Tarjan SCC cycles, fan-in/out, impact, unused, oversized, unresolved
- Diagnostics UI

Acceptance:

- Cycle fixtures detected
- Impact matches reverse traversal
- Diagnostics filterable and openable in graph

## Milestone 8: Search

Deliverables:

- Symbol/file index, command palette, keyboard shortcuts, graph focus

Acceptance:

- Fast search, accessible keyboard navigation, correct focus

## Milestone 9: Incremental scanning

Deliverables:

- Changed-file detection, deleted-file cleanup, dependency/diagnostic updates

Acceptance:

- Unchanged files not reparsed
- Deleted files removed
- Modified imports update edges

## Milestone 10: Reports and polish

Deliverables:

- JSON/CSV/HTML/PNG export, onboarding, privacy page, README, screenshots, release builds

Acceptance:

- Portfolio-ready offline app with working offline reports and release artifacts
