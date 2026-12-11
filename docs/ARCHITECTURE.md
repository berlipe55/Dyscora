# Architecture

Dyscora is split into three layers so the filesystem logic can be tested without
a window.

1. **`dyscora-core`** (Rust library): traversal, sizes, categories, duplicate
   detection, reports and history. It has no dependency on Tauri or the UI.
2. **`dyscora-app`** (`src-tauri`): exposes core functions as Tauri commands,
   keeps the latest scan in memory, runs scans on background threads and emits
   progress events.
3. **React interface** (`src`): renders overviews, the explorer, file tables,
   duplicates and history. It requests data on demand.

Design decisions:

- **Arena of nodes.** Every file and folder is a `Node` in one vector, linked by
  indices. This is compact and lets the UI ask for one folder's children at a time.
- **No recursion in the walker.** An explicit stack avoids stack overflows on deep
  trees.
- **Partial results on cancel or error.** Users keep what was measured.
- **Two-stage hashing.** Only files with equal sizes are hashed, and a 64 KB
  prefix hash filters most non-matches before a full read.
- **Atomic history writes.** A temporary file is renamed over the old one.
