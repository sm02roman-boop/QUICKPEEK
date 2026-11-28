# QuickPeek — Technical Evaluation

Researched 2026-11-28. Confidence labels: **High** (documented or directly observed), **Medium** (credible but unverified here), **Low** (assumption).

## 1. Development environment (observed on this machine)

| Item | Result |
|---|---|
| Host OS | macOS 15, Intel x86_64 |
| Windows | **Not available.** No virtual machine software found in `/Applications` or on PATH |
| rustc / cargo / rustup | Not installed at first assessment; 1.100.1 installed later the same day, with the `x86_64-pc-windows-msvc` target |
| Node.js / npm | 24.22.3 / 11.19.1 |
| git | 2.39.5 |
| GitHub CLI | 2.106.0 |
| VS Code | Not found in `/Applications` or on PATH |
| Xcode Command Line Tools | Present |
| MSVC Build Tools, WebView2 | Windows-only; cannot be checked here |
| Project folder | Empty at the start of Phase 1 |

### What this means

| Task | On this Mac | On Windows |
|---|---|---|
| `qp-core` build and tests | Yes, after installing Rust | Yes |
| Frontend build and tests | Yes | Yes |
| Type-check `qp-win` for Windows | Yes (confirmed 2026-11-28); linking fails without MSVC, so GitHub Actions builds the program | Yes |
| Build and run the app | No | Yes |
| Explorer integration, DPI, multi-monitor, performance | **No** | Real machine preferred |
| Installer | NSIS cross-build is possible with caveats ([Tauri docs](https://v2.tauri.app/distribute/windows-installer/)); MSI no | Yes |

## 2. Windows test environment options

| Option | Good | Bad |
|---|---|---|
| **A. Real Windows PC** (recommended) | True Explorer, GPU decoding, DPI, multi-monitor, performance | Needs the hardware; simplest if Claude Code runs on that PC |
| B. VM on this Mac (VMware Fusion or VirtualBox, Windows 11 x64) | No new hardware; Intel host runs x64 Windows natively | Video, DPI, memory and timing results are not representative; needs a Windows licence or evaluation image |
| C. GitHub Actions `windows-latest` only | Builds installers, runs unit tests | No trustworthy interactive Explorer testing. Cannot validate the core feature |
| D. Boot Camp on this Mac | Native performance | Officially Windows 10 only; repartitions the disk; no side-by-side development |

C is a useful complement to A or B, never a substitute.

**Chosen: B** (2026-11-28). Setup and limits: [WINDOWS-VM.md](WINDOWS-VM.md).

## 3. Stack

Tauri 2 + Rust + React, as requested. **Trade-off:** WebView2 gives a fast UI with mature PDF, text and image rendering, at the cost of memory (several processes) that a native WinUI or Win32 app would not pay. Accepted for v1, with a measurement gate in Phase 2.

## 4. Keyboard and selection strategy

| Approach | Verdict |
|---|---|
| Low-level keyboard hook | **Use.** Only option that can decide per keystroke and pass the key through |
| `RegisterHotKey` / Tauri global-shortcut plugin for Space | **Reject.** Takes Space away from other input; re-injecting keys is fragile |
| Raw Input | Reject: observes keys, cannot suppress them |
| Shell COM (`IShellWindows`, `IShellBrowser`, `IFolderView2`) | **Use** for selection, view order and selecting items |
| UI Automation | Not primary: slower and yields display names, not paths. Keep as a diagnostic fallback |
| Shell extension / injected DLL | Reject: crashes would take Explorer with them |
| Context-menu verb | Fallback only |

## 5. Video backend

| | WebView2 `<video>` | libmpv (LGPL build) | Media Foundation |
|---|---|---|---|
| Extra size | None | `libmpv` x64 LGPL zip: 56.3 MB (v0.42.0) | None |
| Format coverage | MP4/MOV, WebM, Matroska container; codec-dependent. No AVI/WMV | Very broad | MP4, MOV, AVI, WMV; others depend on installed codecs |
| Licence | Part of the runtime | LGPLv3 obligations | Part of Windows |
| Integration effort | Low | High (native surface under a webview) | High |

**Decision (proposed):**
1. v1 uses WebView2 and shows an honest "can't play this codec" card with Open With.
2. A Phase 3 spike evaluates libmpv as an optional fallback. Adding it needs your approval.

Notes:
- Chromium lists Matroska as a supported container ([source](https://www.chromium.org/audio-video/)). Whether a given WebView2 build plays a given MKV must be tested (Medium).
- H.264 and AAC are expected to work in WebView2; HEVC depends on hardware and installed Windows extensions (Medium).
- libmpv: use the official **LGPL** builds from [mpv releases](https://github.com/mpv-player/mpv/releases). Default mpv and the common GPL builds would impose GPL on distribution ([mpv Copyright](https://github.com/mpv-player/mpv/blob/master/Copyright)). Ship licence texts, link dynamically, keep the DLL replaceable, point to the matching source. Get legal advice before selling. Codec patent obligations are separate from copyright licences (Medium).
- The community plugin `tauri-plugin-libmpv` 0.3.2 (MPL-2.0, last release 2025-11) is a candidate to study, not yet a chosen dependency.

## 6. Other backends

| Area | Choice | Rejected, and why |
|---|---|---|
| PDF | `pdfjs-dist` (Apache-2.0) | WebView2 built-in viewer: little control over UI. `pdfium-render`: ships a native DLL and needs a custom text layer |
| Images | WebView2 native; `image` crate for TIFF and downscaling | Windows Imaging Component: more `unsafe`, not testable on macOS. Revisit if large-image speed is poor or HEIC is wanted |
| Text view | CodeMirror 6 (virtualised) | Monaco: heavy. Highlighting whole files to HTML: stalls on large logs |
| Audio tags | `lofty` | Hand-written parsers |
| Settings | Small `serde` JSON module with atomic writes | A plugin adds little |
| Autostart, single instance, logging | Official Tauri plugins | Hand-rolled equivalents |

Changes made while building (see `DECISIONS.md` D18–D20): the text view is our own instead of CodeMirror, audio tags are not read yet, and autostart does not use the plugin.

## 7. Dependencies

Latest stable versions at research time. Exact versions get pinned by lock files in Phase 2.

### Rust (needs rustc ≥ 1.90, set by Tauri)
| Crate | Version | Licence |
|---|---|---|
| tauri | 2.12.7 | MIT / Apache-2.0 |
| tauri-build | 2.7.6 | MIT / Apache-2.0 |
| tauri-plugin-single-instance | 2.5.5 | MIT / Apache-2.0 |
| tauri-plugin-autostart | 2.7.0 | MIT / Apache-2.0 |
| tauri-plugin-log | 2.10.2 | MIT / Apache-2.0 |
| windows | 0.62.2 | MIT / Apache-2.0 |
| serde | 1.0.229 | MIT / Apache-2.0 |
| thiserror | 2.0.21 | MIT / Apache-2.0 |
| image (only needed codecs enabled) | 0.25.10 | MIT / Apache-2.0 |
| encoding_rs | 0.8.44 | (MIT / Apache-2.0) and BSD-3-Clause |
| lofty | 0.25.5 | MIT / Apache-2.0 |

`serde_json`, a random-token crate and `log` will be added as needed. Check with `cargo tree` that the `windows` version matches the one Tauri pulls in.

### npm
| Package | Version | Licence |
|---|---|---|
| @tauri-apps/cli | 2.12.6 | MIT / Apache-2.0 |
| @tauri-apps/api | 2.12.5 | MIT / Apache-2.0 |
| react | 19.3.1 | MIT |
| vite | 8.4.0 | MIT |
| typescript | 7.0.2 | Apache-2.0 |
| tailwindcss | 4.3.5 | MIT |
| pdfjs-dist | 6.5.438 | Apache-2.0 |
| codemirror | 6.0.2 | MIT |
| react-markdown | 10.1.0 | MIT |
| remark-gfm | 4.0.1 | MIT |
| papaparse | 5.7.1 | MIT |
| @tanstack/react-virtual | 3.14.28 | MIT |
| vitest | 5.1.2 | MIT |

TypeScript 7 is a recent major. If any tool in the chain does not support it, pin the previous major. Use npm, not pnpm, to keep one package manager.

**Licence rule:** no GPL dependencies, and no code copied from QuickLook (GPL-3.0). Its behaviour may be studied. PowerToys is MIT.

## 8. Risks

| # | Risk | Likelihood | Impact | Mitigation |
|---|---|---|---|---|
| R1 | No Windows environment, so core features cannot be validated | Certain today | Blocks the project | Decide on option A or B before Phase 2 ends |
| R2 | Free established alternatives make the product redundant | High | High if commercial | Decide purpose and differentiator (PRD §2) |
| R3 | Space swallowed while the user types | Medium | High | Allow-list, fail open, test matrix |
| R4 | Windows updates change Explorer window structure | Medium | High | Isolate in `qp-win`, diagnostics tool, fail open |
| R5 | Antivirus or SmartScreen flags an unsigned app with a keyboard hook | Medium | High | Code signing (recurring cost), no keystroke storage, publish privacy statement |
| R6 | Idle memory exceeds target with WebView2 | Medium | Medium | Measure in Phase 2; destroy-when-idle option |
| R7 | Custom protocol too slow for large video | Medium | Medium | Spike; libmpv or native surface |
| R8 | Video codec gaps disappoint users | High | Medium | Clear fallback; libmpv spike |
| R9 | Conflict with PowerToys Peek or QuickLook | Medium | Medium | Detect and warn |
| R10 | Malicious or corrupt files exploit a parser | Low | High | Memory-safe decoders, limits, keep pdf.js and WebView2 current, no scripting |
| R11 | Slow, network or cloud files freeze or trigger downloads | Medium | Medium | Off-thread reads, cancellation, placeholder detection |
