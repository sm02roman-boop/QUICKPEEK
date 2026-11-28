# Changelog

All notable changes to QuickPeek.

## qp-probe 0.1.0 — 2026-11-28

Diagnostic tool only, not the QuickPeek app. [Release page](https://github.com/sm02roman-boop/QUICKPEEK/releases/tag/qp-probe-v0.1.0).

## 0.2.0 — 2026-11-28

First release of the app. [Release page](https://github.com/sm02roman-boop/QUICKPEEK/releases/tag/v0.2.0). Not yet tested by a person on a real PC.

### Fixed
- Pressing Space with nothing selected logged a warning.

### Changed
- Third-party licences ship with the installer; pdf.js's GPL fonts are not included.

### Added
- Previews for PDF (pdf.js), text, Markdown, CSV, JSON and source code, video and audio.
- "Start with Windows" in the tray menu.
- Per-user installer; uninstalling removes the start-up entry.
- Windows build checks that open every viewer, press keys in a real File Explorer window, and install and uninstall.

### Added (0.1.0 test build)
- First QuickPeek app (test build, pictures only): Space preview, Esc, arrow navigation, selection following, zoom and rotate, information card, tray icon, single instance, welcome screen, open from the command line.
- Redesigned repository front page with a banner.
- Phase 1 documents: PRD, architecture, technical decisions, roadmap, task list, decision log.
- Windows VM setup guide.
- `qp-win` crate and the `qp-probe` diagnostic tool for the Explorer spike, with instructions in `docs/SPIKE.md` (not yet tried against a real Explorer window).
- GitHub Actions workflow: lint, test and build on Windows, minimum Rust check, `qp-probe.exe` artifact.
- `qp-core` library: file classification, Space/Esc/arrow interception rules, HTTP range handling and settings storage, with unit tests.
