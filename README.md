# MDLuma

MDLuma is a lightweight, read-only desktop Markdown viewer for Windows, written in Rust.

![Windows 11](https://img.shields.io/badge/Windows%2011-0078D4?logo=windows11&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-000000?logo=rust&logoColor=white)
![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)

It focuses on **fast startup and low memory usage** — built compactly with Rust and rendering via [Sciter](https://sciter.com) (a compact HTML/CSS/JS engine), avoiding the overhead of full WebView-based or Electron-based approaches. Japanese translation: [README-ja.md](README-ja.md).

![screenshot](images/mdluma-top.jpg)

## Features

- CommonMark and GFM rendering (tables, strikethrough, task lists, autolinks, `[!NOTE]`-style alerts, heading anchor links)
- Syntax highlighting for fenced code blocks
- YAML / TOML front matter highlighting
- In-document search (`Ctrl+F`) and dark/light theme switching
- File open (`Ctrl+O`), drag-and-drop, command-line file paths, recent files, and reload (`Ctrl+R`)
- External editor integration (configurable executable, defaults to Notepad)
- Body font customization and display settings (such as content maximum width)

## Building

MDLuma targets Windows 10 / 11 (x64) with the `x86_64-pc-windows-msvc` target.

Requirements:

- Rust toolchain (edition 2024, Rust 1.89 or later)
- Visual Studio 2022 Build Tools with the MSVC C++ build tools (`link.exe`, etc.)
- Sciter.js SDK 6.0 runtime (`sciter.dll` placed at `vendor/sciter-js-sdk-main/bin/windows/x64/sciter.dll` — see [Developer Resources](#developer-resources))

Build in a Visual Studio Developer PowerShell (or after loading the MSVC build environment with `Enter-Vs`):

```bash
cargo build --release --target x86_64-pc-windows-msvc
```

The build script embeds the application icon and copies `sciter.dll` from `vendor/` next to `mdluma.exe` in the target profile directory (`target/x86_64-pc-windows-msvc/release/`). UI HTML/CSS/JS and icons are embedded into the executable.

Test (in the same MSVC environment):

```bash
cargo test
```

To run a built executable directly from `target/`, pass Markdown file paths as arguments (up to 10 files per launch; multiple files open in separate windows) or drop files onto the window.

## Releases

Releases are automated with GitHub Actions (`.github/workflows/release.yml`).
Pushing a `v*` tag builds a Windows release zip and publishes a GitHub release
with auto-generated release notes:

```bash
# 1. Bump version in Cargo.toml to match the tag (e.g. "0.4.12"; Cargo.lock updates on the next cargo command)
# 2. Commit, then tag and push
git tag v0.4.12
git push origin v0.4.12
```

For non-prerelease tags, the workflow verifies that the tag version matches the
version in `Cargo.toml` (prerelease tags such as `v0.4.12-rc.1` skip this strict check).

The workflow attaches `mdluma-<tag>.zip` containing `mdluma.exe`, `sciter.dll`,
`README.md`, and Sciter license files under `licenses/`. Re-pushing a tag refreshes
the release assets in place.

## Developer Resources

This project uses [Sciter.js SDK](https://gitlab.com/sciter-engine/sciter-js-sdk) for its desktop UI.

To set up the development environment:

1. Download the Sciter.js SDK from the [official download page](https://sciter.com/download/)
2. Extract the contents into `vendor/sciter-js-sdk-main/` so that the runtime DLL is at `vendor/sciter-js-sdk-main/bin/windows/x64/sciter.dll`

The Sciter SDK documentation (`docs/` folder) can also be placed at `vendor/sciter-js-sdk-main/docs/` for offline reference on Sciter's APIs, behaviors, and specifics.

> **Note:** Only `sciter.dll` and the Sciter license files are tracked under `vendor/` in this repository. The full SDK must be obtained separately in compliance with Sciter's license terms.

### Updating sciter.dll

When updating `sciter.dll` to a new version, the Rust bindings must be regenerated using bindgen. See `tools/bindgen/README.md` for instructions.

## Runtime Notes

MDLuma uses the Sciter runtime for its embedded desktop UI. At runtime, `sciter.dll` must be located in the same directory as `mdluma.exe` (no external HTML/CSS/JS asset files are required).

### Sciter DLL Version Checking

MDLuma performs version checking on the Sciter DLL at startup to ensure compatibility with the API used during build.

- The full DLL version (e.g., `6.0.4.9`) is queried and logged for debugging purposes
- Compatibility is verified against the major and minor version numbers only (expected `6.0`)
- If the major or minor version does not match the expected version, MDLuma will fail fast with a user-friendly error message

This approach allows for patch and build number differences while ensuring API-level compatibility.

## Configuration

Settings are stored in `%LOCALAPPDATA%\MDLuma\settings.json` (typically `C:\Users\<user>\AppData\Local\MDLuma\settings.json`).

Most settings (theme, body font, external editor, recent files, window geometry) are changed and saved through the application UI. The main exceptions to edit manually are:

- `content_max_width_px`: controls the maximum content width in pixels (default: `1040`, valid range: `640`-`2400`; invalid values fall back to `1040`)
- `cjk_friendly_emphasis`: enables Comrak's CJK-friendly emphasis parsing by default (`true`) for cases such as `注意：__注意事項__`; set it to `false` if you want stricter CommonMark/GFM-compatible underscore parsing

If you need to adjust them, add or modify entries like these in `settings.json`:

```json
{
  "content_max_width_px": 1100,
  "cjk_friendly_emphasis": false
}
```

## Tech Stack

- Rust (edition 2024)
- [Comrak](https://github.com/kivikakk/comrak) 1.3 for Markdown (CommonMark / GFM) to HTML conversion
- Syntect (via Comrak's `syntect-onig` feature) for code block syntax highlighting
- [Sciter.js SDK](https://gitlab.com/sciter-engine/sciter-js-sdk) 6.0 for HTML/CSS/JS-based desktop UI rendering

## License

The MDLuma project source code is dual-licensed under:

- MIT
- Apache License 2.0

You may use this project under either license at your option. See `LICENSE-MIT` and `LICENSE-APACHE` for details.

## Third-Party Runtime: Sciter

MDLuma uses Sciter.js SDK internally for rendering the desktop UI.

Sciter is a third-party component and is not covered by the MDLuma project license. Any Sciter runtime files, SDK files, or related binaries are subject to Sciter's own license and redistribution terms.

If you distribute MDLuma with Sciter runtime files, you are responsible for complying with the applicable Sciter license terms.

For reference, the Sciter SDK distribution includes separate license documents for different parts of Sciter:

- `LICENSE` — Sciter SDK source distribution license (BSD 3-Clause)
- `SCITER-ENGINE-EULA.md` — Sciter Engine runtime license terms for engine binaries such as `sciter.dll`

Refer to the official Sciter SDK download page for the SDK package and its accompanying license files:

- [https://sciter.com/download/](https://sciter.com/download/)

When evaluating redistribution, packaging, or commercial/non-commercial usage conditions, review the Sciter Engine EULA carefully, especially for the runtime binary that is shipped with the application.
