# Contributing to Dyscora

Thank you for helping improve Dyscora. Please read the
[Code of Conduct](CODE_OF_CONDUCT.md) first.

## Ground rules

- Dyscora targets Windows 10 (1809 or later) and Windows 11, 64-bit only.
- Filesystem work belongs in Rust (`crates/dyscora-core`). The React layer only
  renders results and calls Tauri commands.
- Never add code that deletes, modifies or uploads user files.
- Do not add telemetry.
- Keep source files free of explanatory comments. Put explanations in the
  documentation.

## Setup

1. Install the prerequisites listed in the [README](README.md#requirements).
2. Run `INSTALL.bat`.
3. Run `RUN.bat` to start the app in development mode.

## Before opening a pull request

Run these checks, all of which are part of `BUILD.bat`:

```bat
npm run build
cargo test -p dyscora-core
cargo clippy -p dyscora-core --all-targets -- -D warnings
npx vitest run
```

## Pull requests

- Keep each pull request focused on one change.
- Add or update tests for behaviour changes.
- Update `CHANGELOG.md` under "Unreleased".
- Fill in the pull request template.
