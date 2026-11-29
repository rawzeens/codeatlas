# CodeAtlas Security and Privacy

## Privacy promise

CodeAtlas does not upload your source code. All repository analysis and storage remain on this device.

## Non-negotiable constraints

- No analytics by default
- No external HTTP requests
- No remote fonts or CDN assets
- No authentication providers
- No cloud databases or sync
- No source-code uploads
- No modification of analyzed repositories
- No execution of repository code or package scripts
- No arbitrary shell execution

## Filesystem safety

- Canonicalize selected paths before use
- Validate that selected paths exist and are directories
- Ensure accessed files remain inside the selected repository root
- Do not follow symbolic links outside the repository by default
- Skip device files and sockets
- Skip binary and oversized files
- Treat source code as untrusted input for parsers

## Data minimization

Store only:

- Repository metadata needed to reopen projects
- File metadata and content hashes
- Extracted symbols, dependencies, and diagnostics

Do not store full file contents in the index. Read-only source preview may load file contents on demand in memory; it must never write back.

## Path disclosure

User-facing errors should avoid leaking sensitive absolute paths when a relative path or count is sufficient. Example:

> CodeAtlas could not read 3 files because of local permissions. The rest of the repository was analyzed successfully.

## Index deletion

Users can remove a repository from the recent list and delete its local index. Cascading foreign keys remove related files, symbols, dependencies, and diagnostics.

## Dependency policy

Prefer crates and npm packages that do not pull in network clients. An automated test should fail if an HTTP client dependency is introduced without explicit justification documented in the repository.

## Threat model (local)

Primary risks are:

1. Path traversal outside the selected root
2. Accidental writes to user source trees
3. Accidental network exfiltration via dependencies
4. Denial of service via maliciously large or pathological files

Mitigations: root confinement, read-only access, size limits, cooperative cancellation, offline dependency policy, and structured error handling without panicking on untrusted input.
