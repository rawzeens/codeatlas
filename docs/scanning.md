# Scanning

CodeAtlas discovers TypeScript and JavaScript files while respecting `.gitignore`
and built-in exclusions such as `node_modules`, `dist`, and `build`.

Discovery records relative path, language, size, line count, modified time, and
content hash. Cancellation preserves the previous valid index.
