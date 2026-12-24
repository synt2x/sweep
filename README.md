<div align="center">
  <img src="assets/banner.png" alt="Sweep" width="100%" />

  <p>
    <a href="https://github.com/synt2x/sweep/releases/latest"><img src="https://img.shields.io/badge/Download-Windows-1f2a18?style=for-the-badge&logo=github&logoColor=B8FF66" alt="Download" /></a>
    <img src="https://img.shields.io/badge/Windows%20%7C%20macOS%20%7C%20Linux-1f2a18?style=for-the-badge&logoColor=D4FF8A" alt="Platforms" />
    <img src="https://img.shields.io/badge/Rust%20%2B%20Tauri-1f2a18?style=for-the-badge&logo=rust&logoColor=B8FF66" alt="Rust" />
    <a href="LICENSE"><img src="https://img.shields.io/badge/MIT-License-1f2a18?style=for-the-badge&logoColor=D4FF8A" alt="MIT" /></a>
  </p>
</div>

<br/>

<p align="center">
  <img src="assets/screenshot.png" alt="Sweep app" width="90%" />
</p>

<br/>

## What is Sweep?

**Sweep** is a fast desktop junk cleaner for **Windows, macOS and Linux**.  
It scans known junk locations, shows what can be removed, and cleans only what you confirm.

No telemetry. No accounts. No "magic optimizer".

## Highlights

- **Analyze → Clean** — preview before deleting
- **Safe scope** — known cache/temp locations only
- **System integration** — tray, hotkey, scheduled auto-clean, admin elevation
- **Cross-platform** — Windows / macOS / Linux
- **12 languages** in the interface

## Cleanup areas

- **Windows:** Temp, Windows Temp, Recycle Bin, browser caches, crash dumps, Prefetch, thumbnails, DNS cache, WER/log leftovers, Delivery Optimization / Update cache (optional)
- **macOS:** Caches, Logs, Trash, browser caches, Xcode DerivedData (optional), old iOS backups (optional)
- **Linux:** User cache, thumbnails, Trash, browser caches, `/tmp` / `/var/tmp` (optional)

## Get Sweep

Download the latest Windows build from [Releases](https://github.com/synt2x/sweep/releases/latest).

## Build from source

```bash
npm install
npm run tauri dev
```

```bash
npx tauri build --no-bundle
```

## Safety

- Deletes only known junk/cache paths
- Does not touch personal files
- Skips locked files
- Advanced categories are off by default

## License

[MIT](LICENSE)
