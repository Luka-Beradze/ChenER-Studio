# ChenER Studio Lite

Draw Chen notation diagrams on Windows, macOS and Linux. The Rust backend manages local files and backups. The React canvas uses your system webview.

[All Lite downloads](https://github.com/Luka-Beradze/ChenER-Studio/releases/tag/lite-v1.1.0) · [Full Windows edition](https://github.com/Luka-Beradze/ChenER-Studio/releases/tag/v1.1.0) · [Original Rust port](https://github.com/Luka-Beradze/ChenER-Studio-Rust)

| Platform | Installation |
| --- | --- |
| Windows x64 | Choose Setup or run the standalone EXE with WebView2 installed. |
| macOS | Unzip the universal app and move it to Applications. It supports Apple silicon and Intel. |
| Linux x64 | On Ubuntu 24.04 or newer with WebKitGTK 4.1, run `sudo apt install ./ChenER-Studio-Lite-1.1.0-amd64.deb`. |

Windows binaries are unsigned. The Mac application uses an ad hoc signature and is not notarized.

## Workbooks

The Rust edition stores workbook.json and its last distinct save, previous.json, under com.lukaberadze.chener.rust in the user data directory (%APPDATA% on Windows, ~/Library/Application Support on macOS, ~/.local/share by default on Linux). Back up both files before restoring a previous save. This edition shares storage with the original Rust port. Electron workbooks remain separate.

## Build

Install the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/), Node 24 and stable Rust. Run `npm ci`, `npm test`, `npm run build` and `cargo test --release --locked --manifest-path src-tauri/Cargo.toml`. Use `npx --yes --package @tauri-apps/cli@2 tauri build --bundles deb` for Linux, substituting nsis for Windows or app for macOS. See the Lite workflow for the universal Mac target and startup tests.
