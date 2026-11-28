<div align="center">

<img src="docs/assets/banner.svg" alt="QuickPeek: select a file, press Space, see it. Made with love by Roman." width="100%">

<br>

[![CI](https://github.com/sm02roman-boop/QUICKPEEK/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/sm02roman-boop/QUICKPEEK/actions/workflows/ci.yml)
![Platform](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078D4)
![Rust](https://img.shields.io/badge/Rust-1.90%2B-CE422B?logo=rust&logoColor=white)
![Status](https://img.shields.io/badge/status-in%20development-F59E0B)

**The macOS Quick Look experience, being built for Windows.**

[What it does](#-what-quickpeek-does) · [Progress](#-progress) · [Built with](#-built-with) · [Try the test tool](#-try-the-test-tool) · [Docs](#-documentation)

</div>

> [!IMPORTANT]
> **QuickPeek is in development. There is no app to install yet.**
> The core engine and a Windows diagnostic tool are written. The preview window has not been built, and Explorer integration has not been tested on a real desktop.

---

## 👀 What QuickPeek does

QuickPeek is designed to show you a file without opening its application.

<div align="center">

**1.** Select a file in File Explorer &nbsp;➜&nbsp; **2.** Press <kbd>Space</kbd> &nbsp;➜&nbsp; **3.** See it instantly

</div>

### Planned previews

| | Type | Formats | Planned features |
|:-:|---|---|---|
| 🖼️ | **Images** | JPG, PNG, WebP, GIF, BMP, TIFF, SVG, ICO | Zoom, pan, rotate, GIF animation |
| 🎬 | **Video** | MP4, MKV, MOV, WebM | Playback, timeline, volume, fullscreen |
| 🎵 | **Audio** | MP3, WAV, FLAC, AAC, OGG, M4A | Player, tags, album art |
| 📕 | **PDF** | PDF | Pages, zoom, text selection |
| 📝 | **Text and code** | TXT, MD, JSON, XML, CSV, LOG, source code | Syntax highlighting, Markdown, JSON formatting |
| 📦 | **Everything else** | Any file | Name, type, size, dates, location |

AVI and WMV are recognised but will not play in version 1. Video playback also depends on the codec.

### Planned shortcuts

| Key | Action |
|---|---|
| <kbd>Space</kbd> | Open or close the preview |
| <kbd>Esc</kbd> | Close |
| <kbd>←</kbd> <kbd>→</kbd> | Previous or next file |
| <kbd>F</kbd> | Fullscreen |
| <kbd>I</kbd> | File information |
| <kbd>O</kbd> | Open with the default app |
| <kbd>Ctrl</kbd> + scroll | Zoom |

<kbd>F</kbd>, <kbd>I</kbd> and <kbd>O</kbd> will work when the preview window has focus.

---

## 🚀 Progress

✅ written and unit-tested &nbsp;·&nbsp; 🧪 written, awaiting a real-desktop test &nbsp;·&nbsp; 🗓️ planned

| | Feature | What it means |
|:-:|---|---|
| ✅ | **File type detection** | Uses the extension and the file's own signature, and flags types that can run code when opened |
| ✅ | **Typing-safe key rules** | Space is meant to act only in the file list, never while renaming, searching or typing |
| ✅ | **Large-file serving rules** | Hands out big files in limited chunks |
| ✅ | **Settings storage** | Saves safely and backs up a damaged file |
| 🧪 | **Keyboard hook** | Watches Space, Esc and the arrow keys |
| 🧪 | **Explorer selection** | Finds the selected file, designed for Windows 11 tabs and the Desktop |
| 🧪 | **File navigation** | Moves the selection in the folder's visible order |
| 🗓️ | **Preview window** | Floating window with dark and light themes |
| 🗓️ | **Media and document viewers** | Images, PDF, text, video, audio |
| 🗓️ | **Tray, startup and installer** | Runs quietly in the background |

### Roadmap

- [x] Research and architecture
- [x] Core library (`qp-core`)
- [x] Windows build pipeline
- [x] Explorer diagnostic tool (`qp-probe`)
- [ ] Explorer validation on a real Windows desktop
- [ ] App foundation and preview window
- [ ] Preview engine
- [ ] Polish, performance and testing
- [ ] Installer and first app release

---

## 🧰 Built with

| Technology | Used for | Status |
|---|---|:-:|
| **Rust** | Core logic and Windows integration | ✅ In use |
| **windows-rs** | Win32 and Shell COM APIs | ✅ In use |
| **GitHub Actions** | Windows build and tests | ✅ In use |
| **Tauri 2** | Desktop app framework | 🗓️ Planned |
| **React + TypeScript** | User interface | 🗓️ Planned |
| **Tailwind CSS** | Styling | 🗓️ Planned |
| **pdf.js** and **CodeMirror** | PDF and code previews | 🗓️ Planned |

### How it fits together

```mermaid
flowchart LR
    A[File Explorer] <--> B["qp-win<br/>keyboard and shell"]
    B --> C["qp-core<br/>rules and file types"]
    B -.-> D["Preview window<br/>(planned)"]
    style D stroke-dasharray: 5 5
```

### Design principles

- 🛡️ **Fail open.** If QuickPeek is not sure a key was meant for a file, the key passes through.
- 🔒 **Private.** No telemetry. Which letters you type is never stored.
- 🧩 **Contained.** All `unsafe` code lives in one crate, and every block explains why it is sound.

---

## 🧪 Try the test tool

[**qp-probe**](https://github.com/sm02roman-boop/QUICKPEEK/releases/tag/qp-probe-v0.1.0) is for testers. It previews nothing: it reports what QuickPeek would detect in File Explorer.

> [!WARNING]
> It is unsigned, installs a system-wide keyboard hook, and writes the names of selected files to a log. Read the [test guide](docs/SPIKE.md) first.

### Build from source

Requires Rust 1.90 or newer.

```bash
cargo test
```

On Windows, with the Visual Studio C++ Build Tools:

```bash
cargo build --release -p qp-win
```

---

## 📚 Documentation

| Document | Contents |
|---|---|
| [Product requirements](docs/PRD.md) | Scope, keyboard behaviour, performance targets, existing alternatives |
| [Architecture](docs/ARCHITECTURE.md) | Modules, Explorer integration, security |
| [Technical decisions](docs/TECHNICAL-DECISIONS.md) | Backend choices, dependencies, risks |
| [Roadmap](docs/ROADMAP.md) | Phases, exit gates, test matrix |
| [Explorer test guide](docs/SPIKE.md) | How to run `qp-probe` and what to check |
| [Windows VM setup](docs/WINDOWS-VM.md) | Test environment on a Mac |
| [Tasks](TASKS.md) · [Decisions](DECISIONS.md) · [Changelog](CHANGELOG.md) | Project history |

## ⚖️ Licence

No licence has been chosen yet, so all rights are reserved.

---

<div align="center">

### Made with Love ❤️ by Roman

</div>
