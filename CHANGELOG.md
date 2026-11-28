# Changelog

All notable changes to QuickPeek.

## qp-probe 0.1.0 — 2026-11-28

Diagnostic tool only, not the QuickPeek app. [Release page](https://github.com/sm02roman-boop/QUICKPEEK/releases/tag/qp-probe-v0.1.0).

## [Unreleased]

### Added
- First QuickPeek app (test build, pictures only): Space preview, Esc, arrow navigation, selection following, zoom and rotate, information card, tray icon, single instance, welcome screen, open from the command line.
- Redesigned repository front page with a banner.
- Phase 1 documents: PRD, architecture, technical decisions, roadmap, task list, decision log.
- Windows VM setup guide.
- `qp-win` crate and the `qp-probe` diagnostic tool for the Explorer spike, with instructions in `docs/SPIKE.md` (not yet tried against a real Explorer window).
- GitHub Actions workflow: lint, test and build on Windows, minimum Rust check, `qp-probe.exe` artifact.
- `qp-core` library: file classification, Space/Esc/arrow interception rules, HTTP range handling and settings storage, with unit tests.
