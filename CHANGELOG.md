# Changelog

All notable changes to Dyscora are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/).

## [1.0.0] - 2026-12-10

### Added
- Recursive scanning of drives and folders with live progress and cancellation.
- Folder size roll-up, interactive treemap and sortable contents list.
- Largest files, file categories and per-extension space analysis.
- Duplicate detection with BLAKE3 hashing and a partial-hash pre-check.
- Name search across the current scan.
- Scan history stored locally, with the ability to repeat past scans.
- CSV, JSON and HTML report export.
- Dark and light themes.
- Windows build scripts: INSTALL.bat, BUILD.bat, RUN.bat and CLEAN.bat.
- Automated tests for scanning, sizes, categories, duplicates, permissions,
  cancellation and report generation.
