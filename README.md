<div align="center">
  <img src="assets/banner.png" alt="Rinse" width="100%" />

  <p><strong>A fresh, safe junk cleaner for Windows, macOS & Linux.</strong></p>

  <p>
    <a href="https://github.com/synt2x/rinse/releases/latest"><img src="https://img.shields.io/badge/Download-v0.1.0-1a2a32?style=for-the-badge&logo=github&logoColor=6EE7D8" alt="Download" /></a>
    <img src="https://img.shields.io/badge/Platform-Windows%20%7C%20macOS%20%7C%20Linux-1a2a32?style=for-the-badge&logoColor=7DD3FC" alt="Platform" />
    <img src="https://img.shields.io/badge/Made%20with-Rust%20%2B%20Tauri-1a2a32?style=for-the-badge&logo=rust&logoColor=6EE7D8" alt="Rust + Tauri" />
    <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-1a2a32?style=for-the-badge&logoColor=86EFAC" alt="License" /></a>
  </p>
</div>

<p align="center">
  <img src="assets/screenshot.png" alt="Rinse preview" width="92%" />
</p>

---

## Why Rinse

- **Analyze first** — see what will be removed before cleaning.
- **Safe by default** — only known junk/cache locations. No documents, no passwords.
- **You control it** — pick categories, confirm cleanup, skip locked files.
- **Local & lightweight** — Rust core, Tauri app, no telemetry.

## What it cleans

| Platform | Examples |
|---|---|
| **Windows** | Temp, Windows temp, crash dumps, minidumps, Recycle Bin, Prefetch, browser caches, WER, DNS cache, thumbnails, spooler/log leftovers, Delivery Optimization / Update cache (optional) |
| **macOS** | User caches/logs, Trash, browser caches, Xcode DerivedData (optional), old iOS backups (optional) |
| **Linux** | User cache, thumbnails, Trash, browser caches, `/tmp` and `/var/tmp` (optional) |

## Features

- **Analyze → Clean** two-step flow
- Per-category results and progress
- System tray, global hotkey, scheduled auto-clean
- Admin elevation for protected system folders
- 12 UI languages: EN / RU / UK / DE / ES / FR / PT / PL / TR / ZH / JA / KO
- Works on Windows, macOS and Linux

## Download

**Windows:** grab `Rinse-v0.1.0-windows-x64.exe` from [Releases](https://github.com/synt2x/rinse/releases/latest).

**macOS / Linux:** build from source (instructions below).

## Build

```bash
npm install
npm run tauri dev
```

Release build:

```bash
npx tauri build --no-bundle
```

Linux build deps (Debian/Ubuntu):

```bash
sudo apt-get install -y libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev patchelf libgtk-3-dev
```

## Safety notes

- Rinse deletes only known junk/cache paths.
- It never follows symlinks/junctions outside targets.
- Locked files are skipped.
- Advanced categories are off by default.

## License

[MIT](LICENSE) — made by [synt2x](https://github.com/synt2x)
