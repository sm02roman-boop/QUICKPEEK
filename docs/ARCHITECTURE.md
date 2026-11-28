# QuickPeek — Architecture

Status: Phase 1 draft, **not yet validated on Windows** · 2026-11-28

## 1. Overview

```
 Windows                      Rust process                          WebView2
┌──────────────┐   key     ┌───────────────────┐
│ File Explorer│──────────▶│ hook thread       │
│ / Desktop    │           │  decide (pure fn) │
│              │           └─────────┬─────────┘
│              │                     │ message (non-blocking)
│              │   COM     ┌─────────▼─────────┐
│              │◀─────────▶│ shell thread (STA)│
└──────────────┘           │  selection, order │
                           └─────────┬─────────┘
                                     │ path
                           ┌─────────▼─────────┐   event + token   ┌──────────────┐
                           │ preview session   │──────────────────▶│ React preview│
                           │  classify, probe  │◀──────────────────│ window       │
                           │  qp:// protocol   │   range requests  └──────────────┘
                           └───────────────────┘
```

## 2. Repository layout

This changes the suggested structure in one important way: platform-independent logic and Win32 code live in separate crates.

```
quickpeek/
├── Cargo.toml                 # workspace
├── crates/
│   ├── qp-core/               # no OS or Tauri dependencies; unit-tested anywhere
│   │   └── src/
│   │       ├── classify.rs    # file kind from extension + magic bytes
│   │       ├── keys.rs        # "should this key be intercepted?" pure function
│   │       ├── navigate.rs    # next / previous logic
│   │       ├── metadata.rs        # planned, as are the modules below except settings
│   │       ├── text.rs        # encoding detection, size-limited reads
│   │       ├── range.rs       # HTTP range parsing and capping
│   │       ├── image.rs       # probe, TIFF conversion, downscale
│   │       ├── audio.rs       # tags and artwork
│   │       ├── cache.rs
│   │       └── settings.rs
│   └── qp-win/                # all `unsafe` code in the project lives here
│       └── src/
│           ├── hook.rs        # WH_KEYBOARD_LL
│           ├── focus.rs       # foreground / focus snapshot
│           ├── explorer.rs    # COM selection and view order
│           ├── watch.rs       # selection-change events
│           ├── shell.rs       # open, open-with, cloud-file attributes (planned)
│           ├── focus_info.rs, views.rs, report.rs, options.rs
│           │                  # plain logic, testable on any machine
│           └── bin/qp-probe.rs# diagnostic tool for the validation spike
├── src-tauri/                 # composition only: windows, tray, commands, protocol
│   ├── src/{main.rs, lib.rs, commands.rs, protocol.rs, session.rs, tray.rs, windows.rs}
│   ├── capabilities/
│   └── tauri.conf.json
├── src/                       # React + TypeScript + Tailwind
│   ├── components/  previews/  hooks/  services/  styles/
│   └── App.tsx
├── docs/  tests/
├── TASKS.md  CHANGELOG.md  DECISIONS.md
└── package.json
```

Why: `qp-core` can be tested on the current macOS machine, and `qp-win` should be type-checkable from macOS with `cargo check --target x86_64-pc-windows-msvc` (to be confirmed in Phase 2). Neither replaces testing on Windows.

## 3. Explorer integration

### 3.1 Principle: fail open
If QuickPeek is not certain that Space was meant for a file, the key passes through untouched. A missed preview is annoying; a swallowed space while typing is unacceptable.

### 3.2 Keyboard hook (`hook.rs`)
- `SetWindowsHookExW(WH_KEYBOARD_LL)` on a dedicated thread with its own message loop.
- Windows removes a slow low-level hook silently (Windows 7+); the timeout is capped at 1000 ms since Windows 10 1709. The callback therefore does no COM, file, lock-waiting or logging work. COM calls are also not permitted during input-synchronous callbacks.
- The callback only looks at Space, Esc, Left, Right, plus the timestamp of other character keys.
- A watchdog re-installs the hook after resume from sleep and session unlock.

### 3.3 Decision rules (`keys.rs`)
Space is intercepted only when **all** are true:

1. The shortcut is enabled.
2. No Ctrl, Alt, Shift or Win modifier; not an auto-repeat.
3. Foreground window class is `CabinetWClass`, or `Progman` / `WorkerW` containing `SHELLDLL_DefView`.
4. The focused control is the file view itself: `DirectUIHWND` or `SysListView32` **with `SHELLDLL_DefView` in its parent chain**. This is an allow-list.
5. No caret, menu or move/size loop is active (`GetGUIThreadInfo`).
6. No character key was pressed in the last 1000 ms (Explorer type-to-select, e.g. "my report").

The allow-list in rule 4 excludes the rename box (`Edit`), address bar, search box and navigation tree without having to recognise each one. A deny-list (as used by [QuickLook](https://github.com/QL-Win/QuickLook), which checks for the search box class and caret flags) breaks whenever Windows adds a new input control.

Esc, Left and Right are intercepted only while the preview is visible and rules 3–5 hold. The matching key-up of an intercepted key-down is swallowed too.

**Unverified:** the exact window classes on current Windows 11 builds, especially the Home and Gallery pages, which may not use `SHELLDLL_DefView` at all. `qp-probe` must confirm this first.

### 3.4 Selection detection (`explorer.rs`)
Runs on a single COM STA thread.

1. `CoCreateInstance(ShellWindows)` → iterate `IShellWindows`.
2. Per entry: `IServiceProvider::QueryService(SID_STopLevelBrowser)` → `IShellBrowser` → `GetWindow`.
3. Match the window. Windows 11 tabs share one top-level window, so compare against the first `ShellTabWindowClass` child (the active tab). Windows 10: compare the top-level handle.
4. `QueryActiveShellView` → `IFolderView2` → selection as `IShellItemArray`.
5. `IShellItem::GetDisplayName(SIGDN_FILESYSPATH)`.

Desktop: `IShellWindows::FindWindowSW(SWC_DESKTOP, SWFO_NEEDDISPATCH)`, then steps 2, 4 and 5.

The tab-matching technique is the same one QuickLook uses in production. It relies on undocumented window structure and can break with a Windows update.

### 3.5 Navigation and following the selection
- Left/Right: read the view's item count and order from `IFolderView` (view order, so the user's sort is respected), then `SelectItem` with select, deselect-others, ensure-visible and focus flags. Explorer and the preview stay in step.
- Following mouse and Up/Down changes: version 0.1.0 re-reads the selection every 200 ms **while a preview is visible**, and never while hidden. An event source (`DShellFolderViewEvents.SelectionChanged` or `SetWinEventHook`) can replace this once one is shown to fire reliably.
- The preview behaviour is a platform-independent state machine, `qp-core/src/controller.rs`, tested with a fake desktop.

### 3.6 Coverage

| Context | v1 | Notes |
|---|---|---|
| Folder windows, all view modes | Yes | |
| Multiple windows and Windows 11 tabs | Yes | Verify in spike |
| Desktop | Yes | |
| Search results, Libraries | Expected | Items usually resolve to real paths |
| Home / Gallery | Unknown | Spike |
| Zip folders, phones (MTP), Control Panel items | Info card | No file-system path |
| Open / Save dialogs | No | Needs a different technique |
| Explorer running as administrator | No | A non-elevated hook does not see its input |

### 3.7 Fallback
- `quickpeek.exe "<path>"`, forwarded to the running instance.
- Classic context-menu verb under `HKCU\Software\Classes\*\shell\QuickPeek`. On Windows 11 it appears under **Show more options**. The top-level menu requires `IExplorerCommand` plus package identity ([Microsoft](https://blogs.windows.com/windowsdeveloper/2021/07/19/extending-the-context-menu-and-share-dialog-in-windows-11/)) and is deferred.

## 4. Preview window

- One hidden window is created at start-up and reused.
- Shown **without activation**, always on top, so Explorer keeps focus and arrow keys stay natural. Clicking it gives it focus.
- Centred on the monitor of the Explorer window; sized per monitor DPI.
- On close: stop media, drop the document, revoke the token, release file handles. Hidden-window memory is lowered where WebView2 allows it.
- Must not keep files locked, so the user can rename or delete them while previewing.

## 5. Content delivery and security

- The webview never receives file-system permission. No `fs` or `shell` plugin.
- Rust registers a `qp` protocol. Each preview gets a random token mapped to exactly one file. URLs contain the token, never a path, which removes path traversal from the frontend surface. Tauri's `asset` protocol is not used because it would need a scope covering the whole disk.
- Range responses are capped (start at 4 MB). Responses are fully buffered, and very large custom-protocol bodies are known to crash WebView2 ([wry#1906](https://github.com/tauri-apps/wry/pull/1906)).
- Responses can be read by a script only from the app's own origin.
- Strict CSP: only app and `qp` origins. Remote loads blocked. SVG is rendered through `<img>`, Markdown without raw HTML, PDF without document scripting.
- Capabilities are declared per window with only the commands that window needs.
- Open with default app asks for confirmation on executable and script types.
- Cloud placeholder files (OneDrive and similar) are detected by file attributes and shown as an info card with an explicit "Download and preview" action, so Space never triggers a silent download.
- Slow network paths are read off the UI thread with cancellation; a newer selection supersedes an older load.

## 6. Preview engine

`classify` → `PreviewDescriptor { kind, token, metadata, warnings }` → React picks the renderer.

| Kind | Rust | Frontend |
|---|---|---|
| Image | Probe dimensions; TIFF → PNG; downscale above a pixel limit | `<img>` with fit, 1:1, zoom, pan, rotate |
| PDF | Range serving | pdf.js: pages, zoom, text layer |
| Text / code | Serves the requested part of the file | Encoding detection, first 2 MB with a notice, own line view; react-markdown; CSV table; indented JSON |
| Audio | Range serving | The webview's player (tags and artwork planned) |
| Video | Range serving, container info | `<video>`; clear fallback card when the codec is unsupported |
| Other | File metadata | Info card |

Every renderer has an error state. A decoder failure falls back to the info card.

## 7. Known weak points

1. Everything in section 3 depends on Explorer internals and is unproven until the spike runs.
2. Custom-protocol throughput for 4K video is unmeasured. If it fails, video moves to libmpv or a native surface.
3. WebView2 may miss the idle memory target. The alternative is destroying the window after idle time, trading first-open speed.
4. Hosting libmpv's native video surface together with a WebView2 overlay is the hardest UI problem in the plan; this is why it is optional and spiked separately.
