# Dyscora

**Dyscora** is a native disk analyzer for Windows 10 and Windows 11 (64-bit). It shows where your space went: folder sizes, an interactive treemap, the largest files, space by file type, duplicate files and exportable reports. Everything runs locally.

<p>
  <img src="https://raw.githubusercontent.com/devicons/devicon/master/icons/rust/rust-original.svg" height="40" alt="Rust" title="Rust" />
  <img src="https://raw.githubusercontent.com/devicons/devicon/master/icons/tauri/tauri-original.svg" height="40" alt="Tauri" title="Tauri" />
  <img src="https://raw.githubusercontent.com/devicons/devicon/master/icons/react/react-original.svg" height="40" alt="React" title="React" />
  <img src="https://raw.githubusercontent.com/devicons/devicon/master/icons/typescript/typescript-original.svg" height="40" alt="TypeScript" title="TypeScript" />
  <img src="https://raw.githubusercontent.com/devicons/devicon/master/icons/vitejs/vitejs-original.svg" height="40" alt="Vite" title="Vite" />
  <img src="https://raw.githubusercontent.com/devicons/devicon/master/icons/windows8/windows8-original.svg" height="40" alt="Windows" title="Windows" />
</p>

## Features

- **Drives and folders:** detect local, removable and network drives, see capacity, used and free space, and scan any folder.
- **Fast recursive scanning:** iterative traversal in Rust, live progress, and cancellation at any time. Partial results stay visible.
- **Folder sizes:** every folder is rolled up recursively; contents sort by size, name or file count.
- **Interactive treemap:** click a folder to drill in, select a file to see its details.
- **Largest files, file types and extensions:** top files, space per category and per extension, with filters.
- **Duplicate detection:** files are grouped by size, pre-checked with a 64 KB BLAKE3 hash, then confirmed with a full BLAKE3 hash. Dyscora reports duplicates and never deletes them.
- **Search and filtering:** search names across the whole scan.
- **Scan history:** the 50 most recent scans are stored locally and can be repeated.
- **Reports:** export CSV (every file), JSON (summary and details) or HTML (a styled, readable page).
- **Safety by default:** symbolic links and junctions are not followed unless you enable it, unreadable folders are reported instead of stopping the scan, and no administrator rights are needed.
- **Dark and light themes.**

## Requirements

| Requirement | Details |
| ----------- | ------- |
| Operating system | Windows 10 version 1809 or later, or Windows 11; 64-bit only |
| Runtime | Microsoft Edge WebView2 Runtime (included with Windows 11; the installer bootstraps it on Windows 10) |
| Build tools (developers) | Rust stable with the MSVC toolchain, Microsoft C++ Build Tools ("Desktop development with C++"), Node.js 20 or later |

Dyscora does not require administrator privileges. To analyse protected system folders, some entries will appear in the Errors list because Windows denies access to them.

## Installation

### Installer (recommended)

1. Download `Dyscora_<version>_x64_en-US.msi` (or `Dyscora_<version>_x64-setup.exe`) from [GitHub Releases](https://github.com/berlipe55/Dyscora/releases).
2. Run it and follow the prompts. Uninstall from *Settings > Apps* as with any Windows program.

### Portable

Download `Dyscora-portable-x64.exe` from [GitHub Releases](https://github.com/berlipe55/Dyscora/releases/tag/v1.0.0) and run it. No installation is needed.

## Building from source with BUILD.bat

The repository contains four batch scripts at the root. You can double-click them, or run them from a terminal in the repository folder.

| Script | What it does |
| ------ | ------------ |
| [`INSTALL.bat`](INSTALL.bat) | Checks Windows, Rust, Node.js, npm, the C++ build tools and WebView2; then installs npm and Cargo dependencies. Stops with clear instructions if anything is missing. |
| [`BUILD.bat`](BUILD.bat) | Main build script. Checks the environment, installs dependencies if needed, type-checks and compiles the interface, runs the core test suite, builds the Rust application and installers, then copies the results to `release\`. |
| [`RUN.bat`](RUN.bat) | Starts Dyscora in development mode with hot reload. |
| [`CLEAN.bat`](CLEAN.bat) | Removes generated output (`target\`, `dist\`, `release\`). `CLEAN.bat /all` also removes `node_modules\`. Source code, documentation and configuration are never touched. |

Supporting logic lives in [`scripts/check-env.bat`](scripts/check-env.bat).

### Output locations

After a successful `BUILD.bat`:

- Executable: `release\portable\Dyscora.exe`
- Installers: `release\installers\` (MSI and NSIS setup, when the WiX and NSIS toolchains are available)
- Intermediate Cargo output: `target\release\`

### Exit codes

| Code | Meaning |
| ---- | ------- |
| 0 | Success |
| 10 | Environment check failed (missing dependency or unsupported system) |
| 20 | `npm ci` failed |
| 30 | Interface compilation failed |
| 40 | Automated tests failed |
| 50 | Application or installer build failed |
| 51 | Executable was not produced |
| 60 | Output folder could not be prepared |

## Development

```bat
INSTALL.bat
RUN.bat
```

Useful commands from a terminal:

```bat
npm run dev            :: frontend only, on http://localhost:1420
npm run tauri -- dev   :: full application with hot reload
npm run typecheck      :: TypeScript checks
npx vitest run         :: frontend unit tests
cargo test -p dyscora-core
```

## Testing

- **Rust core** (`crates/dyscora-core/tests/engine.rs`, 20 tests): recursive folder sizes, case-insensitive categorisation, extension and largest-file ordering, depth and file limits, missing and file roots, cancellation (before the walk and from the progress callback), symbolic links, unreadable directories, duplicate detection (content, minimum size, cancellation), CSV, JSON and HTML reports with escaping, report format parsing, scan history limits and corrupt history files. All tests use temporary directories.
- **Frontend** (`src/treemap.test.ts`): treemap layout coverage, proportional areas and bounds.

Run everything with `BUILD.bat`, or run the commands in the Development section.

## Technology stack

| Layer | Technology |
| ----- | ---------- |
| Core engine | Rust 2021, `blake3` for hashing, `rayon` for parallel hashing, `serde` and `serde_json`, `windows-sys` for drive information |
| Desktop shell | Tauri 2 with WebView2 |
| Interface | React 18, TypeScript 5, Vite 5, lucide-react icons |
| Tests | `cargo test`, Vitest |
| Packaging | Tauri bundler (MSI via WiX, NSIS setup) |

## Project architecture

```
React UI  ──invoke / events──►  Tauri commands (src-tauri)  ──►  dyscora-core (Rust)
  │                                   │                              │
  │  renders snapshots,               │  holds the last scan,        │  walks the filesystem,
  │  treemap, tables, dialogs         │  runs scans on threads,      │  categorises files,
  │                                   │  emits progress events       │  hashes duplicates,
  ◄──────── scan-progress / scan-finished events ────────────────────┘  writes reports and history
```

- The scan runs on a background thread. The UI receives throttled `scan-progress` events and a final `scan-finished` event, so it never blocks.
- The scan result is an arena of nodes (`Vec<Node>`) with parent and child indices. The UI requests only the children of the folder it shows, which keeps memory and IPC traffic small on large drives.
- Folder sizes are computed in one reverse pass over the arena, because children are always created after their parents.

## Project structure

```
dyscora/
├── Cargo.toml                     Cargo workspace
├── package.json                   Frontend and Tauri CLI scripts
├── INSTALL.bat · BUILD.bat · RUN.bat · CLEAN.bat
├── scripts/
│   └── check-env.bat              Windows environment checks
├── crates/
│   └── dyscora-core/              Rust engine (no UI code)
│       ├── src/
│       │   ├── lib.rs             Public API
│       │   ├── scanner.rs         Iterative traversal, sizes, cancellation
│       │   ├── analysis.rs        File categories, extension statistics
│       │   ├── duplicates.rs      Size grouping, BLAKE3 partial and full hashing
│       │   ├── report.rs          CSV, JSON and HTML export
│       │   ├── history.rs         Local scan history
│       │   ├── model.rs           Shared data types
│       │   ├── drives.rs          Windows drive enumeration
│       │   └── error.rs           Error types
│       └── tests/engine.rs        Integration tests
├── src-tauri/                     Tauri application shell
│   ├── src/                       main.rs, commands.rs, views.rs, state.rs
│   ├── capabilities/default.json  Window permissions
│   ├── icons/                     Application icons
│   └── tauri.conf.json            Product, window and bundle settings
├── src/                           React interface
│   ├── App.tsx                    Application state and navigation
│   ├── api.ts                     Typed wrappers around Tauri commands
│   ├── types.ts                   Shared TypeScript types
│   ├── treemap.ts                 Squarified treemap layout
│   ├── theme.ts · format.ts       Theme handling and formatting
│   ├── styles.css                 Design tokens and layout
│   └── components/                Sidebar, ScanBar, Overview, Explorer, Treemap,
│                                  FileInsights, Duplicates, History, Ui
├── docs/                          Architecture and privacy notes
├── .github/                       Issue and PR templates, CI and release workflows
└── LICENSE · CHANGELOG.md · CONTRIBUTING.md · CODE_OF_CONDUCT.md · SECURITY.md · SUPPORT.md
```

Key source files: [engine core](crates/dyscora-core/src/lib.rs), [scanner](crates/dyscora-core/src/scanner.rs), [duplicates](crates/dyscora-core/src/duplicates.rs), [reports](crates/dyscora-core/src/report.rs), [Tauri commands](src-tauri/src/commands.rs), [application state](src/App.tsx), [treemap](src/components/Treemap.tsx).

## Rust backend documentation

- `scan(root, &ScanOptions, &AtomicBool, progress)` returns a `ScanSnapshot`. Cancellation is checked before every directory and every entry; a cancelled scan returns a partial snapshot with `cancelled: true`.
- `find_duplicates(&snapshot, min_size, &AtomicBool)` works from the snapshot, so no second walk is needed.
- `render_report` / `write_report` accept `ReportFormat::{Csv, Json, Html}`.
- `ScanHistory` persists entries as JSON using a temporary file and an atomic rename.
- Errors use `CoreError`. Permission and read failures are recorded per path and never abort a scan.

Symbolic links are skipped by default. On Windows, junctions and other reparse-point directories are also skipped, which prevents loops and double counting.

## Frontend documentation

- `src/api.ts` is the only module that calls Tauri commands.
- Long-running work reports through events (`scan-progress`, `scan-finished`, `scan-failed`).
- Theme colours are CSS custom properties on `:root`, with a light theme under `[data-theme="light"]`.
- The treemap uses the squarified algorithm in `src/treemap.ts`; tiles beyond 160 are grouped into one non-interactive tile.

## Privacy policy

Dyscora processes everything on your computer.

- **No data leaves your device.** Dyscora makes no network requests for scanning, analysis or reporting.
- **No telemetry, analytics or crash reporting.**
- **Local data only:** scan history is stored in the application data folder (`%APPDATA%\com.dyscora.desktop\history.json`). You can clear it from the History screen at any time.
- **Exports are yours:** reports are written only to the location you choose and contain file paths and sizes from your scan.

## Screenshots

Screenshots will be added to `docs/screenshots/` once captured from a Windows build.

## License

Dyscora is released under the [MIT License](LICENSE).

Third-party dependencies are listed in [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md). Run `cargo license` and `npx license-checker` before each release to confirm dependency licence compatibility with MIT.

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md) and the [Code of Conduct](CODE_OF_CONDUCT.md). Report security problems through [SECURITY.md](SECURITY.md) and general help requests through [SUPPORT.md](SUPPORT.md).

## GitHub Releases

Tagged versions (`v*.*.*`) trigger [`.github/workflows/release.yml`](.github/workflows/release.yml), which builds on Windows and attaches the portable executable and installers to the release. Continuous integration runs in [`.github/workflows/ci.yml`](.github/workflows/ci.yml).
