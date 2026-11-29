# Contributing to CodeAtlas

## Workflow

1. Inspect the existing repository and docs.
2. State the current milestone from `docs/milestones.md`.
3. Implement only that milestone.
4. Add tests.
5. Run formatting, type checks, and tests.
6. Keep commits reviewable.

## Non-negotiable constraints

- No external APIs, cloud services, or network requests
- No remote fonts or CDN assets
- Do not modify analyzed repositories
- Do not execute repository code or package scripts
- Prefer migrations for every database change
- Avoid `unwrap()` in production Rust paths
- Avoid unexplained `any` in TypeScript

## Local development

```bash
npm install
npm run tauri dev
```

Frontend-only preview:

```bash
npm run dev
```

Tests:

```bash
npm test
cd src-tauri && cargo test
```
