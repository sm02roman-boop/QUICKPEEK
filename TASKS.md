# Tasks

Status words: **Done** (verified as described), **Builds, untested**, **Todo**, **Blocked**.

## Phase 1 — Research and architecture
- [x] Assess development environment — Done (commands run on the host, 2026-11-28)
- [x] Research Explorer integration, media backends, licences, versions — Done (desk research; nothing run on Windows)
- [x] PRD, architecture, technical decisions, roadmap — Done (drafts)
- [x] Owner chooses the Windows test environment — Done: VM on the Mac
- [ ] Owner reviews the architecture and proposed decisions — Todo

## Windows VM (see `docs/WINDOWS-VM.md`)
- [ ] Owner: install VMware Fusion Pro — Todo
- [ ] Owner: download Windows 11 x64 ISO and install the VM — Todo
- [ ] Developer tools inside the VM — Todo

## Phase 2A — Foundation (in progress)
- [x] Install Rust toolchain on the Mac — Done: 1.100.1 with the `x86_64-pc-windows-msvc` target
- [x] Cargo workspace — Done
- [x] `qp-core`: classify, key decision, settings, range — Done: 52 unit tests pass on macOS; clippy clean for the macOS and Windows targets. Also verified on Windows in CI, including a check with the minimum Rust 1.90
- [x] Tauri 2 + React + TypeScript + Tailwind — Done
- [x] Tray, preview window, logging, single instance — Done: verified by the Windows CI smoke test (starts, interface loads, hook thread starts, picture visible with the expected pixel colour, second copy hands over its file). Tray menu not tested by hand
- [x] About screen with the credit line — Builds; shown on the welcome screen
- [x] Launch at startup — Builds; registry code tested on the build machine; tray item not tested by hand
- [ ] Settings window; theme choice; remember window size
- [ ] Idle memory measured
- [ ] Windows build verified and idle memory measured

## Phase 2B — Explorer spike (running it is blocked: VM not set up)
- [x] `qp-probe` written — Builds on Windows; plain logic tested; hook and Explorer code have no automated tests
- [x] Link and start on Windows — Done: CI run on `windows-latest` (builds, 69 tests pass, program starts and stays running with both hooks, no Visual C++ runtime needed)
- [x] CI workflow that builds and uploads `qp-probe.exe` — Done
- [ ] Spike checklist in `docs/SPIKE.md` — In progress, first results from the owner's physical Windows PC (2026-11-28, observe mode, one screenshot):
  - Row 1, partly: Details view, folders selected: file list recognised, Space would be intercepted, correct path
  - Row 2: `IFolderView` and `DataObject` both returned the correct path
  - Row 8, partly: view matched as `ActiveTab` (switching between tabs not tested)
  - Row 14: 3 ms in the three lookups shown
  - Not yet tested: other view modes, files, typing safety (rows 4-7), desktop, act mode (rows 15-20)

## Phase 3 — Preview engine
- [x] Image — Builds, CI smoke-tested; awaiting test on a real PC (`docs/APP-TEST.md`). TIFF not done
- [x] PDF, text/code, video, audio — Builds; awaiting test on a real PC (`docs/APP-TEST.md`). No syntax colouring, audio tags, fullscreen or PDF text selection
- [ ] libmpv spike

## Phases 4–7
- [ ] Explorer integration — built into the app; awaiting test on a real PC
- [ ] UI refinement  - [ ] Optimisation and testing
- [x] Installer — Builds on CI; silent install and uninstall checked there; not tried by hand

## Release (after testing; gate in `docs/ROADMAP.md`)
- [x] Compile the Windows installer `.exe` — Done by CI
- [x] Publish it to GitHub — Done: release `v0.2.0` from commit f62b90d, checksums verified
- [ ] Owner: test on a real PC (`docs/APP-TEST.md`) — Todo
- [ ] Owner: choose a repository licence — Todo

## Progress log
- 2026-11-28: PDF, text, video and audio, start with Windows and the installer added; Windows CI passed, including key presses in a real File Explorer window and a silent install and uninstall.
- 2026-11-28: released `v0.2.0` at the owner's request, before testing on a real PC.
- 2026-11-28: first app build (picture preview) passed the Windows CI smoke test.
- 2026-11-28: Phase 1 documents written and published to GitHub. No application code yet.
- 2026-11-28: VM chosen for testing; setup guide written (not yet executed).
- 2026-11-28: Rust installed on the Mac; `qp-core` written and tested. Review found and fixed two bugs (text containing a file signature classified as media; AltGr not counted as typing).
- 2026-11-28: `qp-win` and `qp-probe` written; 69 tests pass on macOS.
- 2026-11-28: first Windows CI run passed; `qp-probe.exe` available as a build artifact.
- 2026-11-28: published [pre-release `qp-probe-v0.1.0`](https://github.com/sm02roman-boop/QUICKPEEK/releases/tag/qp-probe-v0.1.0) (test tool only, owner request). This is not the app release.
- 2026-11-28: GitHub page redesigned (banner, README, About). The `qp-probe` release was marked as a regular release at the owner's request, so that its name shows on the repository page.
