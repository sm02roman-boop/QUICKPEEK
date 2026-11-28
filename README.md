<div align="center">

<img src="docs/assets/banner.svg" alt="QuickPeek: select a file, press Space, see it. Made with love by Roman." width="100%">

<br>

[![CI](https://github.com/sm02roman-boop/QUICKPEEK/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/sm02roman-boop/QUICKPEEK/actions/workflows/ci.yml)
![Platform](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078D4)
![Rust](https://img.shields.io/badge/Rust-1.90%2B-CE422B?logo=rust&logoColor=white)
[![Release](https://img.shields.io/github/v/release/sm02roman-boop/QUICKPEEK?color=10B981)](https://github.com/sm02roman-boop/QUICKPEEK/releases/latest)

**The macOS Quick Look experience for Windows.**

## [⬇️ Download QuickPeek](https://github.com/sm02roman-boop/QUICKPEEK/releases/latest)

[What it does](#-what-quickpeek-does) · [Progress](#-progress) · [Built with](#-built-with) · [Install](#-install) · [Docs](#-documentation)

</div>

> [!IMPORTANT]
> **QuickPeek 0.2.0 is the first release.** It has passed automated checks on a Windows build machine, but has not yet been tested by a person on a real PC.
> If typing is ever disturbed in any program, quit QuickPeek from the tray icon and [report it](https://github.com/sm02roman-boop/QUICKPEEK/issues).

---

## 👀 What QuickPeek does

QuickPeek is designed to show you a file without opening its application.

<div align="center">

**1.** Select a file in File Explorer &nbsp;➜&nbsp; **2.** Press <kbd>Space</kbd> &nbsp;➜&nbsp; **3.** See it instantly

</div>

### Previews

What version 0.2.0 does:

| | Type | Formats | Now | Not yet |
|:-:|---|---|---|---|
| 🖼️ | **Images** | JPG, PNG, WebP, GIF, BMP, SVG, ICO | Zoom, pan, rotate, GIF animation | TIFF |
| 📕 | **PDF** | PDF | Scroll through pages, zoom | Text selection, passwords |
| 📝 | **Text and code** | TXT, MD, JSON, XML, CSV, LOG, source code | Line numbers, Markdown layout, CSV table, JSON indenting; first 2 MB | Syntax colouring |
| 🎬 | **Video** | MP4, MKV, MOV, WebM | The webview's player: play, timeline, volume | Fullscreen |
| 🎵 | **Audio** | MP3, WAV, FLAC, AAC, OGG, M4A | Player | Tags, album art |
| 📦 | **Everything else** | Any file | Name, type, size, dates, location | |

AVI and WMV are recognised but do not play. Whether a video or audio file plays also depends on the codec inside it.

### Shortcuts

| Key | Action |
|---|---|
| <kbd>Space</kbd> | Open or close the preview |
| <kbd>Esc</kbd> | Close |
| <kbd>←</kbd> <kbd>→</kbd> | Previous or next file |
| <kbd>F</kbd> | Fullscreen (planned) |
| <kbd>I</kbd> | File information |
| <kbd>O</kbd> | Open with the default app |
| <kbd>↑</kbd> <kbd>↓</kbd> <kbd>PgUp</kbd> <kbd>PgDn</kbd> | Scroll a PDF or text, when the preview has focus |
| Mouse wheel | Zoom a picture, scroll a document |
| <kbd>Ctrl</kbd> + wheel | Zoom a PDF or change the text size |

<kbd>I</kbd> and <kbd>O</kbd> work when the preview window has focus.

---

## 🚀 Progress

✅ written and unit-tested &nbsp;·&nbsp; 🧪 written, awaiting a real-desktop test &nbsp;·&nbsp; 🗓️ planned

| | Feature | What it means |
|:-:|---|---|
| ✅ | **File type detection** | Uses the extension and the file's own signature, and flags types that can run code when opened |
| ✅ | **Typing-safe key rules** | Space is meant to act only in the file list, never while renaming, searching or typing |
| ✅ | **Preview behaviour** | Open, close, next and previous, follow the selection |
| ✅ | **Settings storage** | Saves safely and backs up a damaged file |
| 🧪 | **Preview window and viewers** | Pictures, PDF, text, video and audio, checked on the build machine |
| 🧪 | **Keyboard hook and Explorer selection** | Selection detection also confirmed on one Windows 11 PC with the test tool |
| 🧪 | **Tray icon** | Turn the shortcut off, start with Windows, About, Exit |
| 🧪 | **Installer** | Per-user install and uninstall, no administrator rights |
| 🗓️ | **Settings window** | Theme, preview size, supported types |

### Roadmap

- [x] Research and architecture
- [x] Core library (`qp-core`)
- [x] Windows build pipeline
- [x] Explorer diagnostic tool (`qp-probe`)
- [ ] Explorer validation on a real Windows desktop (started)
- [x] App foundation and preview window (first build)
- [x] Preview engine (first version)
- [ ] Polish, performance and testing
- [x] Installer
- [x] First app release (0.2.0)

---

## 🧰 Built with

| Technology | Used for | Status |
|---|---|:-:|
| **Rust** | Core logic and Windows integration | ✅ In use |
| **windows-rs** | Win32 and Shell COM APIs | ✅ In use |
| **GitHub Actions** | Windows build and tests | ✅ In use |
| **Tauri 2** | Desktop app framework | ✅ In use |
| **React + TypeScript** | User interface | ✅ In use |
| **Tailwind CSS** | Styling | ✅ In use |
| **pdf.js** | PDF previews | ✅ In use |
| **react-markdown** | Markdown previews | ✅ In use |

### How it fits together

```mermaid
flowchart LR
    A[File Explorer] <--> B["qp-win<br/>keyboard and shell"]
    B --> C["qp-core<br/>rules and file types"]
    B <--> D["QuickPeek app<br/>tray and preview window"]
    D --> C
```

### Design principles

- 🛡️ **Fail open.** If QuickPeek is not sure a key was meant for a file, the key passes through.
- 🔒 **Private.** No telemetry. Which letters you type is never stored.
- 🧩 **Contained.** All `unsafe` code lives in one crate, and every block explains why it is sound.

---

## 📥 Install

1. Open the [latest release](https://github.com/sm02roman-boop/QUICKPEEK/releases/latest) and download `QuickPeek_…_x64-setup.exe`. It installs for your user only. `QuickPeek.exe` runs without installing.
2. Quit PowerToys Peek, QuickLook or Seer if you use them.
3. Run it, select a file in File Explorer and press <kbd>Space</kbd>.

> [!WARNING]
> The programs are not code-signed, so Windows SmartScreen or antivirus software may warn about them. QuickPeek installs a system-wide keyboard hook; it acts only on Space, Esc, Left and Right while File Explorer or the desktop is in front. Compare the checksum published with the release.

The [app test guide](docs/APP-TEST.md) lists what still needs checking. [**qp-probe**](https://github.com/sm02roman-boop/QUICKPEEK/releases/tag/qp-probe-v0.1.0) is a separate diagnostic tool: it previews nothing and writes the names of selected files to a log ([guide](docs/SPIKE.md)).

### Build from source

Requires Rust 1.90 or newer and Node.js 24. Build the interface first; the app embeds it.

```bash
npm ci
```

```bash
npm run build
```

```bash
cargo test
```

On Windows, with the Visual Studio C++ Build Tools, this builds the program and its installer:

```bash
npm run tauri build
```

---

## 📚 Documentation

| Document | Contents |
|---|---|
| [Product requirements](docs/PRD.md) | Scope, keyboard behaviour, performance targets, existing alternatives |
| [Architecture](docs/ARCHITECTURE.md) | Modules, Explorer integration, security |
| [Technical decisions](docs/TECHNICAL-DECISIONS.md) | Backend choices, dependencies, risks |
| [Roadmap](docs/ROADMAP.md) | Phases, exit gates, test matrix |
| [App test guide](docs/APP-TEST.md) | How to test the app on a real PC |
| [Explorer test guide](docs/SPIKE.md) | How to run `qp-probe` and what to check |
| [Windows VM setup](docs/WINDOWS-VM.md) | Test environment on a Mac |
| [Tasks](TASKS.md) · [Decisions](DECISIONS.md) · [Changelog](CHANGELOG.md) | Project history |

## ⚖️ Licence

No licence has been chosen yet, so all rights are reserved.

---

<div align="center">

### Made with Love ❤️ by Roman

</div>
