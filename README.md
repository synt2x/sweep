<div align="center">
  <img src="assets/banner.png" alt="Rinse — a fresh, safe junk cleaner" width="100%" />
</div>

<p align="center">
  <strong>English</strong> · <a href="#languages">12 languages in app</a>
</p>

<p align="center">
  <img src="https://readme-typing-svg.demolab.com?font=Inter&weight=600&size=19&pause=1400&color=6EE7D8&center=true&vCenter=true&width=780&lines=A+fresh%2C+safe+junk+cleaner+for+Windows%2C+macOS+%26+Linux.;Analyze+first.+Clean+only+what+you+choose.;Rust+%2B+Tauri.+Small%2C+transparent%2C+local-first.;12+languages.+No+surprises." alt="Typing SVG" />
</p>

<p align="center">
  <a href="https://github.com/synt2x/rinse/releases/latest"><img src="https://img.shields.io/badge/release-v0.1.0-1a2a32?style=for-the-badge&logo=github&logoColor=6EE7D8" alt="Latest release" /></a>
  <img src="https://img.shields.io/badge/platform-Windows_%7C_macOS_%7C_Linux-1a2a32?style=for-the-badge&logo=windows&logoColor=7DD3FC" alt="Platform" />
  <img src="https://img.shields.io/badge/Rust-Tauri_2-1a2a32?style=for-the-badge&logo=rust&logoColor=6EE7D8" alt="Rust + Tauri" />
  <img src="https://img.shields.io/badge/12_languages-UI-1a2a32?style=for-the-badge&logo=googletranslate&logoColor=86EFAC" alt="12 languages" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-1a2a32?style=for-the-badge&logo=opensourceinitiative&logoColor=7DD3FC" alt="MIT License" /></a>
</p>

## { About }

**Rinse** is a fast, open-source junk cleaner for **Windows, macOS and Linux**: a small native app with a Rust core and a calm Tauri interface. It scans known junk locations, shows exactly what was found, and removes only what you confirm.

- **Analyze before cleaning** — see how much space each category takes before anything is removed.
- **Safe by default** — no registry "magic", no documents, no browser passwords, no surprises.
- **Honest cleanup** — locked files are skipped and reported, not turned into fake errors.
- **Local & transparent** — everything runs on your machine; categories are explicit and configurable.
- **Built for everyday use** — tray mode, global hotkey, auto-clean schedule, admin elevation.

## { Preview }

<p align="center">
  <img src="assets/screenshot.png" alt="Rinse app preview" width="100%" />
</p>

## { Features }

| Area | What it does |
| :--- | :--- |
| **Analyze → Clean** | Two-step flow: scan first, review per-category sizes, then clean only selected categories. |
| **Safe engine** | Removes known cache/temp locations only. Never follows symlinks/junctions outside targets. Deletes contents, not the folders themselves. |
| **Windows cleanup** | User temp, Windows temp, crash dumps, minidumps, Recycle Bin, Prefetch, browser caches (Chrome/Edge/Brave/Vivaldi/Arc/Opera/Firefox), WER reports, DNS cache, thumbnails, spooler/log leftovers, Delivery Optimization, Windows Update cache (optional), font cache, Panther leftovers. |
| **macOS cleanup** | User caches, logs, Trash, browser caches, Xcode DerivedData (optional), old iOS backups (optional), Mail downloads. |
| **Linux cleanup** | User cache, thumbnails, Trash, browser caches, recent-docs traces, `/tmp` and `/var/tmp` (optional). |
| **System integration** | System tray, close/minimize to tray, start with system, global hotkey, scheduled auto-clean (recommended set), one-click restart as Administrator. |
| **Interface** | Dark cyan/ink UI, smooth transitions, progress feedback, responsive layout, 12 UI languages. |
| **Privacy** | No telemetry, no accounts, no network dependency for cleaning. |

## { Languages }

The interface includes **12 languages**:

`English` · `Русский` · `Українська` · `Deutsch` · `Español` · `Français` · `Português` · `Polski` · `Türkçe` · `中文` · `日本語` · `한국어`

## { Download }

Grab the latest build from **[Releases](https://github.com/synt2x/rinse/releases/latest)**:

- **Windows:** `Rinse.exe` — portable desktop app (Tauri + WebView2).
- **macOS / Linux:** build from source (Tauri bundle) or use CI artifacts.

> Windows note: WebView2 Runtime is required (included with Windows 11 / current Windows 10).

## { Build }

```powershell
# Windows (dev)
npm install
npm run tauri dev

# Release exe (no installer bundle)
npx tauri build --no-bundle
```

```bash
# Linux (Debian/Ubuntu deps for Tauri)
sudo apt-get install -y libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev patchelf libgtk-3-dev
npm install
npm run tauri build
```

```bash
# macOS
npm install
npm run tauri build
```

## { Safety }

- Rinse cleans only known junk/cache locations.
- It never touches documents, photos, projects, passwords, or browser profiles.
- Locked files are skipped (common for Temp while apps are running).
- Some system categories require Administrator rights — use **Elevate** in the app.
- Advanced categories (Windows Update cache, Delivery Optimization, iOS backups, etc.) are off by default.

## { Stack }

<p align="center">
  <img src="https://img.shields.io/badge/Rust-1a2a32?style=for-the-badge&logo=rust&logoColor=6EE7D8" alt="Rust" />
  <img src="https://img.shields.io/badge/Tauri_2-1a2a32?style=for-the-badge&logo=tauri&logoColor=7DD3FC" alt="Tauri 2" />
  <img src="https://img.shields.io/badge/React-1a2a32?style=for-the-badge&logo=react&logoColor=86EFAC" alt="React" />
  <img src="https://img.shields.io/badge/TypeScript-1a2a32?style=for-the-badge&logo=typescript&logoColor=7DD3FC" alt="TypeScript" />
  <img src="https://img.shields.io/badge/Vite-1a2a32?style=for-the-badge&logo=vite&logoColor=6EE7D8" alt="Vite" />
</p>

<details>
<summary><b>Repository layout</b></summary>

```text
src/                    # React + TypeScript UI
  App.tsx               # main app UI/state
  i18n.ts               # 12-language dictionary
  styles.css            # Rinse visual system
src-tauri/
  src/
    cleaner/            # scan/clean engine + OS-specific categories
    commands.rs         # Tauri commands
    settings.rs         # persisted settings
    lib.rs              # tray, hotkey, autostart, app setup
assets/                 # README banner/screenshot
```

</details>

## { Links }

- **Author** — [synt2x](https://github.com/synt2x)
- **Repository** — [synt2x/rinse](https://github.com/synt2x/rinse)
- **Releases** — [synt2x/rinse/releases](https://github.com/synt2x/rinse/releases)
- **License** — [MIT](LICENSE)

---

<p align="center">
  <sub>{ Rinse — clean system, clear mind. }</sub>
</p>
