# QuickPeek — Product Requirements

Status: Phase 1 draft · 2026-11-28

## 1. Objective

Select a file in Windows File Explorer, press **Space**, see it instantly. Press **Space** or **Esc** to close.

QuickPeek is a tray utility. It is not a media player, editor or file manager.

## 2. Existing alternatives

This product category is already served. Checked 2026-11-28.

| Tool | Cost / license | Notes |
|---|---|---|
| [PowerToys Peek](https://learn.microsoft.com/en-us/windows/powertoys/peek) | Free, MIT (Microsoft) | `Space` is the default shortcut since PowerToys 0.95. Arrow navigation, images, video, PDF, Markdown, code, Office, folders, SQLite. |
| [QuickLook (QL-Win)](https://github.com/QL-Win/QuickLook) | Free, GPL-3.0 | About 25.9k GitHub stars, on the Microsoft Store, actively maintained. |

**Consequence:** "Spacebar preview on Windows" is not a differentiator. If QuickPeek is meant to be distributed or sold, it needs a reason to exist beyond parity. Candidates, none validated with users yet:

1. Small and fast: single-purpose, no suite to install.
2. Better design quality.
3. Reliability around typing, tabs and the desktop.
4. A format or workflow the others handle badly (needs user research).

Phase 1 assumption: build it as requested, optimise for 1 and 3, and keep dependencies free of GPL so commercial distribution stays possible.

**Never run QuickPeek alongside Peek or QuickLook on the same shortcut.** QuickPeek should detect them and warn.

## 3. Users and platforms

- Windows 11 x64: primary target.
- Windows 10 22H2 x64: best effort. Windows 10 left standard support on 2025-10-14; consumer security updates (ESU) end 2027-10-12.
- Windows on ARM, 32-bit, Windows S mode: out of scope for v1.

## 4. v1 scope

### Must have
- Explorer (including Windows 11 tabs and multiple windows) and Desktop selection detection.
- Space to toggle, Esc to close, Left/Right to move between files in the folder's visible order.
- Previews: images, PDF, text/code/Markdown/JSON/XML/CSV/log, audio, video in natively playable formats.
- Info card for every other file, folder or unreadable item. No crashes.
- Tray menu, settings, autostart, single instance, dark/light theme.
- Installer with clean uninstall.

### Later
- libmpv fallback for AVI, WMV and codecs WebView2 cannot play (decided by a Phase 3 spike).
- Context-menu entry in the Windows 11 top-level menu (needs package identity and signing).
- Windows Share sheet, multi-selection, Open/Save dialogs, third-party file managers.
- Office documents, archives.

### About screen
Tray menu → **About QuickPeek** shows the app name, version, licence information and this credit line:

> Made with Love ❤️ by Roman

## 5. Behaviour and keyboard

| Key | Explorer focused | Preview window focused |
|---|---|---|
| Space | Open / close | Close |
| Esc | Close (only while preview is visible) | Close |
| Left / Right | Previous / next (only while preview is visible) | Previous / next |
| Up / Down | Explorer handles it; preview follows the selection | Scroll content |
| F, I, O | Not intercepted (Explorer type-to-select) | Fullscreen, info panel, open with default app |
| Ctrl + wheel | — | Zoom |
| PgUp / PgDn | — | PDF pages |
| J / K / L | — | Seek back, play/pause, seek forward |

## 6. Conflicts in the original brief and how they are resolved

| Conflict | Resolution |
|---|---|
| Space closes the preview, but video needs play/pause | Space always closes (Quick Look behaviour). K or click plays/pauses. |
| Left/Right change file, but players and documents also use arrows | Left/Right always change file. Seek and paging use other keys. |
| F, I, O shortcuts would break type-to-select in Explorer | They work only when the preview window has focus. |
| "Remember last size" vs "preserve aspect ratio" | Remember a maximum bounding box; fit each file inside it at its own ratio. |
| Instant opening vs minimal RAM | Keep one hidden, pre-warmed preview window and measure its cost in Phase 2. |
| "Never load whole large images" vs decoders needing the pixels | Enforce size limits; downscale very large images in Rust. |
| "Main application window" in a tray utility | A settings window, created only when opened. |
| "Share or Open With" | v1 ships Open With. |

## 7. Performance targets

Proposed budgets, **not yet measured**. Revise after Phase 2.

| Metric | Target |
|---|---|
| Space to first paint, warm, local image under 10 MB | ≤ 150 ms |
| Space to first paint, first PDF page under 10 MB | ≤ 400 ms |
| Idle CPU | ~0 %, no polling |
| Idle memory, all QuickPeek and WebView2 processes | ≤ 150 MB private working set |
| Memory after 100 open/close cycles | Within 10 % of the level after 10 cycles |
| Installer size without libmpv | ≤ 15 MB |

## 8. Definition of done for any feature

Implemented, unit-tested where logic exists, exercised on a real Windows desktop, and recorded in `TASKS.md` with what was tested. Code that only compiles is reported as "builds, untested".

## 9. Privacy

No telemetry, no network requests for previews. Remote resources referenced inside documents (for example images in Markdown or SVG) are blocked. Logs do not record file paths at the default level.
