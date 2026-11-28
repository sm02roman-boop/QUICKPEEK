# QuickPeek — Roadmap

One change from the original order: a **Windows validation spike (Phase 2B) comes before the preview engine**. The Explorer integration is the product and the least certain part. Finding out in Phase 4 that it does not work would waste Phase 3.

Size: S (small), M (medium), L (large). Sizes are relative, not time estimates.

| Phase | Size | Needs Windows | Exit gate |
|---|---|---|---|
| 1. Research and architecture | S | No | Documents reviewed, test environment chosen |
| 2A. Foundation | M | Build only | App builds on Windows; tray, settings window, preview window, logging, errors; idle memory measured |
| 2B. Explorer spike (`qp-probe`) | M | **Yes** | Spike checklist passes, or architecture revised |
| 3. Preview engine: image → PDF → text → video → audio | L | For final testing | Each renderer tested with good, large, corrupt and Unicode-named files |
| 3V. libmpv spike (optional) | M | **Yes** | Go / no-go with measured size and behaviour |
| 4. Explorer integration in the app | M | **Yes** | Test matrix below passes |
| 5. UI/UX refinement | M | Yes | Themes, DPI, positioning, animation, fullscreen, info panel |
| 6. Optimisation and testing | M | Yes | Performance budgets met or revised with reasons |
| 7. Production build | S | Yes | Installer installs, upgrades and uninstalls cleanly on a clean machine |

## Phase 2B spike checklist
`qp-probe` is a console tool that logs the foreground class, focus chain, caret flags and resolved selection, without suppressing keys at first. Step-by-step instructions: [SPIKE.md](SPIKE.md).

- [ ] Selection path correct in Details, List, Icons and Tiles views
- [ ] Two windows, and several tabs in one window: always the active one
- [ ] Desktop selection, including OneDrive-redirected Desktop
- [ ] Focus classes recorded for file view, rename box, address bar, search box, navigation pane, context menu, Home, Gallery
- [ ] Bengali, emoji and spaced file names; a path longer than 260 characters
- [ ] Search results, Library, zip folder, phone device
- [ ] Suppression on: Space intercepted only in the file view; typing unaffected everywhere else
- [ ] Select next/previous follows the view's sort order
- [ ] A selection-change event source identified
- [ ] Hook still alive after sleep, lock/unlock and 24 hours

## Phase 4 / 6 test matrix
Small files · very large images · large video · corrupt files · unsupported formats · Unicode names · long paths · network and cloud files · multiple monitors · 100–250 % scaling · 100 open/close cycles · memory and CPU · shortcut conflicts, including Peek and QuickLook installed · standard and elevated Explorer · sleep and resume.

## Release gate (Phase 7)
Owner instruction: once testing is done, compile the `.exe` and publish it to GitHub. All of these come first.

Version 0.2.0 was released at the owner's request with the real-PC testing and the repository licence still open (`DECISIONS.md` D22). The gate applies to the next release.

- [ ] Phase 4 / 6 test matrix run and results recorded; no open crash, data-loss or typing-interference bug
- [ ] Installer installs, upgrades and uninstalls cleanly on a clean VM snapshot
- [ ] Source for the build is committed and pushed, and the version is tagged
- [ ] Release holds the `-setup.exe` and its SHA-256 checksum
- [ ] Release notes say the build is unsigned and list what was not tested (anything only a physical PC can prove)
- [ ] A repository licence is chosen
- [ ] Licence texts of all bundled third-party code ship with the installer

The binary goes into GitHub Releases, not into the repository: files committed to git stay in its history, and GitHub rejects files over 100 MB.

## Next step (Phase 2A)
1. Set up the Windows VM: [WINDOWS-VM.md](WINDOWS-VM.md).
2. Install Rust (rustup, stable ≥ 1.90) on the development machine; on Windows also MSVC Build Tools and WebView2.
3. Build and run `qp-probe` in the VM ([SPIKE.md](SPIKE.md)).
4. Create the Tauri project once the spike confirms the design.
