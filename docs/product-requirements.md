# CodeAtlas Product Requirements

## Tagline

Understand any codebase visually.

## Summary

CodeAtlas is a local-first desktop application that scans a software repository, analyzes its structure, and presents an interactive map of files, modules, symbols, dependencies, routes, and architectural problems.

Everything happens locally. No accounts, API keys, cloud databases, or source-code uploads.

## Portfolio objectives

The project demonstrates:

- Desktop application development (Tauri 2)
- React and TypeScript
- Rust systems programming
- Filesystem traversal
- Source-code parsing and ASTs
- Graph algorithms
- Search and indexing
- Local database design
- Incremental processing
- Performance optimization
- Accessible data visualization
- Testing and CI
- Product design
- Security-conscious local file handling

## Target users

### Primary

A software developer joining an unfamiliar TypeScript or JavaScript project who wants to understand structure without opening hundreds of files.

### Secondary

- Technical leads reviewing architecture
- Students learning project structure
- Open-source maintainers
- Developers preparing a refactor
- Reviewers examining unfamiliar repositories
- Teams identifying technical debt

## Language support (v1)

Supported source files:

- `.ts`, `.tsx`, `.js`, `.jsx`, `.mjs`, `.cjs`

Recognized configuration files:

- `package.json`
- `tsconfig.json`
- `vite.config.*`
- `next.config.*`
- `eslint.config.*`

Future adapters (common interface only; not in v1):

- Python, Rust, Go, Java

## Core user journey

1. Launch CodeAtlas
2. Welcome screen shows recent repositories
3. Select a local project folder
4. Validate the directory
5. Scan while respecting ignore rules
6. Parse and index locally
7. Progress screen shows stages
8. Repository overview opens
9. Explore the dependency graph
10. Select a node for details
11. View dependencies, dependents, symbols, warnings
12. Run architecture checks
13. Export a local HTML or JSON report

## Feature requirements

### Repository selection

- Native folder picker
- Recent repositories with last scan time
- Remove from recent list
- Rescan
- Validation: path exists, is directory, readable, contains supported files, not already scanning
- Never modify source files

### Scanning

- Recursive walk with `.gitignore` and built-in exclusions
- Skip binary and oversized files (default 2 MB)
- Record metadata and content hashes
- Incremental parse of new/changed files
- Remove deleted files from index
- Progress events and cooperative cancellation
- Preserve previous valid index on cancel/failure

Default exclusions: `.git`, `node_modules`, `dist`, `build`, `coverage`, `.next`, `.nuxt`, `.svelte-kit`, `out`, `target`, `vendor`, `.cache`, `.turbo`, `storybook-static`

### Parsing

Extract imports, exports, re-exports, functions, classes, interfaces, type aliases, enums, variables, React components, parameters, source locations, documentation comments, named/default exports.

Parse failures store diagnostics and continue.

### Module resolution

- Relative and extensionless imports
- Directory index files
- TypeScript `baseUrl` / `paths` and `jsconfig.json` aliases
- External packages identified but not parsed as project files

### Dependency graph

Files as nodes, imports as directed edges, optional folder groups, sizing by connection count, warning indicators, pan/zoom/fit, search/focus, filters, layout algorithms (hierarchical, force-directed, circular, grid), PNG export. Large repos start with folder aggregation.

### Analysis

- Circular dependencies (Tarjan SCC)
- Change-impact (reverse traversal) with Low/Moderate/High/Critical bands
- Potentially unused files (cautious wording)
- Architecture health checks: circular, high fan-in/out, unused, oversized, excessive symbols, deep chains, cross-layer, parse failure, unresolved imports

### Search

Filename, path, functions, classes, interfaces, types, exports via SQLite FTS5 or equivalent. Cmd/Ctrl+K palette.

### Reports

JSON, CSV diagnostics, self-contained HTML, graph PNG. No uploads.

## Screens

1. Welcome
2. Scan progress
3. Repository overview
4. Graph workspace
5. Diagnostics
6. Search palette
7. Settings (including privacy statement)

## Non-goals for v1

- User accounts, cloud sync, AI chat
- Online cloning / GitHub integration
- Plugin marketplace
- Multi-language breadth over TS/JS depth
- Automatic source modification
- IDE extension or mobile

## Definition of done

A feature is complete only when it works with real repository data; loading/empty/failure states exist; errors are understandable; keyboard access works; tests pass; TypeScript avoids unexplained `any`; Rust avoids `unwrap()` in production paths; no external network is required; docs are updated; no placeholder controls remain.
