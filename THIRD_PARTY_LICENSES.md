# Third-party licenses

Dyscora depends on open-source components. Their licences are reproduced in their
respective packages; the list below summarises the direct dependencies.

## Rust crates

| Crate | Licence |
| ----- | ------- |
| blake3 | CC0-1.0 OR Apache-2.0 OR MIT |
| rayon | MIT OR Apache-2.0 |
| serde, serde_json | MIT OR Apache-2.0 |
| thiserror | MIT OR Apache-2.0 |
| windows-sys | MIT OR Apache-2.0 |
| tauri, tauri-build, tauri-plugin-dialog, tauri-plugin-opener | MIT OR Apache-2.0 |
| tempfile (tests only) | MIT OR Apache-2.0 |

## npm packages

| Package | Licence |
| ------- | ------- |
| react, react-dom | MIT |
| @tauri-apps/api, @tauri-apps/plugin-dialog, @tauri-apps/plugin-opener, @tauri-apps/cli | MIT OR Apache-2.0 |
| lucide-react | ISC |
| vite, @vitejs/plugin-react, vitest, typescript | MIT or Apache-2.0 |

Run `cargo license` and `npx license-checker --summary` to regenerate the full
inventory for a release.

## Icons

The application icon was provided by the project maintainers for Dyscora.
Lucide icons are used under the ISC licence.
